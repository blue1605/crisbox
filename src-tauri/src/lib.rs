mod backup;
mod config;
mod i18n;
mod inject;
mod notifications;
mod services;
mod state;
mod tray;
mod webview_manager;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::menu::{ContextMenu, MenuBuilder, MenuItemBuilder};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    WebviewBuilder, WebviewUrl, WindowBuilder, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as AutostartManagerExt};
use tauri_plugin_opener::OpenerExt;
use url::Url;

use crate::config::{ServiceConfig, WindowState};
use crate::services::{default_cleanup_preset_css, find_service_def, ServiceCategory};
use crate::state::{now_epoch_secs, AppState, ServiceRuntime, ServiceStatus, ShellSnapshot};

static LAST_WINDOW_EVENT_SECS: AtomicU64 = AtomicU64::new(0);
static PENDING_WINDOW_SAVE_SEQ: AtomicU64 = AtomicU64::new(0);

#[tauri::command]
async fn get_state(app: AppHandle) -> Result<ShellSnapshot, String> {
    Ok(app.state::<AppState>().snapshot())
}

#[tauri::command]
async fn switch_service(app: AppHandle, service_id: String) -> Result<(), String> {
    webview_manager::switch_service(&app, &service_id)
}

#[tauri::command]
async fn hibernate_service(app: AppHandle, service_id: String) -> Result<(), String> {
    webview_manager::hibernate_service(&app, &service_id).await
}

#[tauri::command]
async fn hibernate_inactive(app: AppHandle) -> Result<(), String> {
    webview_manager::hibernate_inactive_services(&app).await
}

#[tauri::command]
async fn reload_service(app: AppHandle, service_id: String) -> Result<(), String> {
    webview_manager::reload_service(&app, &service_id)
}

#[tauri::command]
async fn set_service_muted(app: AppHandle, service_id: String, muted: bool) -> Result<(), String> {
    webview_manager::set_service_muted(&app, &service_id, muted)
}

#[tauri::command]
async fn set_service_zoom(app: AppHandle, service_id: String, zoom: f64) -> Result<(), String> {
    webview_manager::set_service_zoom(&app, &service_id, zoom)
}

#[tauri::command]
async fn set_overlay_open(app: AppHandle, open: bool) -> Result<(), String> {
    webview_manager::set_overlay_open(&app, open)
}

#[tauri::command]
async fn quit_app(app: AppHandle) -> Result<(), String> {
    capture_window_state(&app, true);
    app.state::<AppState>()
        .is_quitting
        .store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn reorder_services(app: AppHandle, ordered_ids: Vec<String>) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.reorder_services(&ordered_ids);
        config::save_config(&app, &guard.config)?;
    }
    webview_manager::emit_state(&app);
    Ok(())
}

#[tauri::command]
async fn save_general_settings(
    app: AppHandle,
    auto_hibernate_minutes: u32,
    auto_hibernate_mail_minutes: u32,
    minimize_to_tray: bool,
    start_minimized_to_tray: bool,
    autostart_enabled: bool,
    language: Option<String>,
) -> Result<(), String> {
    let autolaunch = app.autolaunch();
    if autostart_enabled {
        autolaunch
            .enable()
            .map_err(|e| format!("Nu pot activa pornirea automată cu Windows: {e}"))?;
    } else {
        let _ = autolaunch.disable();
    }
    let actual_autostart = autolaunch.is_enabled().unwrap_or(autostart_enabled);

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.auto_hibernate_minutes = auto_hibernate_minutes;
        guard.config.auto_hibernate_mail_minutes = auto_hibernate_mail_minutes;
        guard.config.minimize_to_tray = minimize_to_tray;
        guard.config.start_minimized_to_tray = start_minimized_to_tray;
        guard.config.autostart_enabled = actual_autostart;
        if let Some(lang) = language {
            guard.config.language = lang;
            guard.config.normalize();
        }
        config::save_config(&app, &guard.config)?;
    }

    tray::refresh_tray_menu(&app);
    tray::update_tray_and_title(&app);
    webview_manager::emit_state(&app);
    Ok(())
}

#[tauri::command]
async fn save_service_settings(
    app: AppHandle,
    service_id: String,
    enabled: bool,
    prevent_hibernate: bool,
    auto_load_on_start: bool,
    muted: bool,
    zoom: f64,
) -> Result<(), String> {
    let clamped_zoom = zoom.clamp(0.5, 2.0);
    let (needs_hibernate, was_active_switched) = {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        if !enabled {
            let remaining_enabled = guard
                .config
                .services
                .iter()
                .filter(|s| s.id != service_id && s.enabled)
                .count();
            if remaining_enabled == 0 {
                return Err("Trebuie să rămână cel puțin un serviciu activ în bară.".to_string());
            }
        }

        {
            let svc = guard
                .config
                .service_mut(&service_id)
                .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?;
            svc.enabled = enabled;
            svc.prevent_hibernate = prevent_hibernate;
            svc.auto_load_on_start = auto_load_on_start;
        }

        let switched = if !enabled && guard.config.active_service == service_id {
            if let Some(next_id) = guard
                .config
                .services
                .iter()
                .find(|s| s.enabled)
                .map(|s| s.id.clone())
            {
                guard.config.active_service = next_id;
                true
            } else {
                false
            }
        } else {
            false
        };

        config::save_config(&app, &guard.config)?;
        (!enabled, switched)
    };
    webview_manager::set_service_muted(&app, &service_id, muted)?;
    webview_manager::set_service_zoom(&app, &service_id, clamped_zoom)?;
    if needs_hibernate {
        webview_manager::hibernate_service(&app, &service_id).await?;
        if was_active_switched {
            webview_manager::emit_state(&app);
        }
    }
    Ok(())
}

#[tauri::command]
async fn navigate_back(app: AppHandle, service_id: String) -> Result<(), String> {
    webview_manager::navigate_back(&app, &service_id)
}

#[tauri::command]
async fn navigate_forward(app: AppHandle, service_id: String) -> Result<(), String> {
    webview_manager::navigate_forward(&app, &service_id)
}

#[tauri::command]
async fn navigate_home(app: AppHandle, service_id: String) -> Result<(), String> {
    webview_manager::navigate_home(&app, &service_id)
}

#[tauri::command]
async fn clear_service_cache(
    app: AppHandle,
    service_id: String,
    full_reset: bool,
) -> Result<(), String> {
    webview_manager::clear_service_cache(&app, &service_id, full_reset).await
}

#[tauri::command]
async fn save_custom_code(
    app: AppHandle,
    service_id: String,
    custom_code_enabled: bool,
    cleanup_preset_enabled: bool,
    custom_css: String,
    custom_js: String,
    reload_service_now: bool,
) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let svc = guard
            .config
            .service_mut(&service_id)
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?;
        svc.custom_code_enabled = custom_code_enabled;
        svc.cleanup_preset_enabled = cleanup_preset_enabled;
        svc.custom_css = custom_css;
        svc.custom_js = custom_js;
        config::save_config(&app, &guard.config)?;
    }

    if reload_service_now {
        webview_manager::recreate_service_webview(&app, &service_id).await?;
    } else {
        webview_manager::apply_live_css(&app, &service_id)?;
        webview_manager::emit_state(&app);
    }
    Ok(())
}

#[tauri::command]
async fn get_service_cleanup_preset(service_id: String) -> Result<String, String> {
    Ok(default_cleanup_preset_css(&service_id).trim().to_string())
}

#[tauri::command]
async fn open_service_external(app: AppHandle, service_id: String) -> Result<(), String> {
    let url = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard
            .config
            .service(&service_id)
            .map(|s| s.url.clone())
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?
    };
    if !services::is_safe_external_url(&url) {
        return Err("URL nesigur blocat la deschiderea în browser.".to_string());
    }
    webview_manager::open_external_url(&app, url);
    Ok(())
}

#[tauri::command]
async fn add_custom_service(
    app: AppHandle,
    name: String,
    url: String,
    category: ServiceCategory,
) -> Result<String, String> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("Numele serviciului nu poate fi gol.".to_string());
    }
    if trimmed_name.chars().count() > 40 {
        return Err("Numele serviciului poate avea maxim 40 de caractere.".to_string());
    }

    let raw_url = url.trim();
    if raw_url.is_empty() {
        return Err("URL-ul serviciului nu poate fi gol.".to_string());
    }
    let normalized_url = if raw_url.contains("://") {
        raw_url.to_string()
    } else {
        format!("https://{raw_url}")
    };
    let parsed = Url::parse(&normalized_url)
        .map_err(|e| format!("URL invalid: {e}"))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("URL-ul trebuie să folosească http:// sau https://.".to_string());
    }
    if parsed.host_str().is_none() {
        return Err("URL-ul trebuie să conțină un domeniu valid.".to_string());
    }

    let slug: String = trimmed_name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let base_id = if slug.is_empty() {
        "custom-app".to_string()
    } else {
        format!("custom-{slug}")
    };

    let new_id = {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let mut candidate = base_id.clone();
        let mut n = 2u32;
        while guard.config.services.iter().any(|s| s.id == candidate) {
            candidate = format!("{base_id}-{n}");
            n += 1;
        }
        guard.config.services.push(ServiceConfig {
            id: candidate.clone(),
            name: trimmed_name.to_string(),
            url: parsed.to_string(),
            category,
            is_custom: true,
            enabled: true,
            muted: false,
            zoom: 1.0,
            prevent_hibernate: false,
            auto_load_on_start: false,
            cleanup_preset_enabled: false,
            custom_code_enabled: true,
            custom_css: String::new(),
            custom_js: String::new(),
            user_agent: None,
        });
        guard
            .runtime
            .insert(candidate.clone(), ServiceRuntime::default());
        config::save_config(&app, &guard.config)?;
        candidate
    };

    webview_manager::emit_state(&app);
    Ok(new_id)
}

#[tauri::command]
async fn remove_custom_service(app: AppHandle, service_id: String) -> Result<(), String> {
    if find_service_def(&service_id).is_some() {
        return Err("Serviciile integrate nu pot fi șterse; le poți ascunde din sidebar.".to_string());
    }

    {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        if guard.config.service(&service_id).is_none() {
            return Err(format!("Serviciu necunoscut: {service_id}"));
        }
        let remaining_enabled = guard
            .config
            .services
            .iter()
            .filter(|s| s.id != service_id && s.enabled)
            .count();
        if remaining_enabled == 0 {
            return Err("Trebuie să rămână cel puțin un serviciu activ în bară.".to_string());
        }
    }

    let _ = webview_manager::hibernate_service(&app, &service_id).await;

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.services.retain(|s| s.id != service_id);
        guard.runtime.remove(&service_id);
        guard.config.normalize();
        config::save_config(&app, &guard.config)?;
    }

    webview_manager::emit_state(&app);
    Ok(())
}

#[tauri::command]
async fn get_storage_stats(app: AppHandle) -> Result<backup::StorageStats, String> {
    let app_bg = app.clone();
    tokio::task::spawn_blocking(move || backup::compute_storage_stats(&app_bg))
        .await
        .map_err(|e| format!("Eroare task stocare: {e}"))?
}

#[tauri::command]
async fn clear_global_cache(app: AppHandle) -> Result<(u64, backup::StorageStats), String> {
    let _ = webview_manager::hibernate_inactive_services(&app).await;
    let app_bg = app.clone();
    tokio::task::spawn_blocking(move || {
        let freed = backup::clear_disk_cache_dirs(&app_bg)?;
        let stats = backup::compute_storage_stats(&app_bg)?;
        Ok((freed, stats))
    })
    .await
    .map_err(|e| format!("Eroare task curățare cache: {e}"))?
}

#[tauri::command]
async fn cleanup_legacy_backups(app: AppHandle) -> Result<(u64, backup::StorageStats), String> {
    let app_bg = app.clone();
    tokio::task::spawn_blocking(move || {
        let freed = backup::delete_legacy_backups(&app_bg)?;
        let stats = backup::compute_storage_stats(&app_bg)?;
        Ok((freed, stats))
    })
    .await
    .map_err(|e| format!("Eroare task curățare backup vechi: {e}"))?
}

#[tauri::command]
async fn reveal_path(app: AppHandle, path: String) -> Result<(), String> {
    let p = Path::new(&path);
    if p.exists() {
        app.opener()
            .reveal_item_in_dir(p)
            .map_err(|e| format!("Nu pot deschide locația fișierului: {e}"))
    } else if let Some(parent) = p.parent().filter(|dir| dir.exists()) {
        app.opener()
            .open_path(parent.to_string_lossy().into_owned(), None::<&str>)
            .map_err(|e| format!("Nu pot deschide folderul: {e}"))
    } else {
        Err("Fișierul sau folderul nu există pe disc.".to_string())
    }
}

#[tauri::command]
async fn get_download_dir(app: AppHandle) -> Result<(Option<String>, String), String> {
    let custom = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.download_dir.clone()
    };
    let effective = webview_manager::get_effective_download_folder(&app).await?;
    Ok((custom, effective))
}

#[tauri::command]
async fn pick_download_dir(app: AppHandle) -> Result<Option<String>, String> {
    let lang = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        i18n::resolve_lang(&guard.config.language)
    };
    let picked = rfd::AsyncFileDialog::new()
        .set_title(i18n::dlg_pick_download_dir(lang))
        .pick_folder()
        .await;
    let Some(handle) = picked else {
        return Ok(None);
    };
    let dir_str = handle.path().to_string_lossy().into_owned();
    let effective = webview_manager::init_and_apply_download_folder(&app, Some(dir_str.clone())).await?;
    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.download_dir = Some(effective.clone());
        config::save_config(&app, &guard.config)?;
    }
    webview_manager::emit_state(&app);
    Ok(Some(effective))
}

#[tauri::command]
async fn reset_download_dir(app: AppHandle) -> Result<String, String> {
    let effective = webview_manager::init_and_apply_download_folder(&app, None).await?;
    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.download_dir = None;
        config::save_config(&app, &guard.config)?;
    }
    webview_manager::emit_state(&app);
    Ok(effective)
}

#[tauri::command]
async fn open_download_dir(app: AppHandle) -> Result<(), String> {
    let dir = webview_manager::get_effective_download_folder(&app).await?;
    app.opener()
        .open_path(dir, None::<&str>)
        .map_err(|e| format!("Nu pot deschide folderul de descărcări: {e}"))
}

#[tauri::command]
async fn set_telegram_variant(app: AppHandle, variant: String) -> Result<String, String> {
    webview_manager::set_telegram_variant(&app, &variant)
}

#[tauri::command]
async fn export_settings_json(app: AppHandle) -> Result<Option<String>, String> {
    let lang = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        i18n::resolve_lang(&guard.config.language)
    };
    let picked = rfd::AsyncFileDialog::new()
        .set_title(i18n::dlg_export_settings(lang))
        .set_file_name("crisbox-settings.json")
        .add_filter("CrisBox Settings", &["json"])
        .save_file()
        .await;
    let Some(handle) = picked else {
        return Ok(None);
    };
    let dest = handle.path().to_path_buf();

    let mut cfg = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.clone()
    };
    cfg.window_state = None;
    cfg.download_dir = None;

    tokio::task::spawn_blocking(move || config::save_config_to_path(&dest, &cfg).map(|_| dest))
        .await
        .map_err(|e| format!("Eroare task export setări: {e}"))?
        .map(|p| Some(p.to_string_lossy().into_owned()))
}

#[tauri::command]
async fn import_settings_json(app: AppHandle) -> Result<Option<usize>, String> {
    let lang = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        i18n::resolve_lang(&guard.config.language)
    };
    let picked = rfd::AsyncFileDialog::new()
        .set_title(i18n::dlg_import_settings(lang))
        .add_filter("CrisBox Settings", &["json"])
        .pick_file()
        .await;
    let Some(handle) = picked else {
        return Ok(None);
    };
    let src = handle.path().to_path_buf();

    let raw = tokio::task::spawn_blocking(move || std::fs::read_to_string(&src))
        .await
        .map_err(|e| format!("Eroare task citire setări: {e}"))?
        .map_err(|e| format!("Nu pot citi fișierul selectat: {e}"))?;

    let mut imported: config::AppConfig = serde_json::from_str(&raw)
        .map_err(|e| format!("Fișier JSON de setări invalid: {e}"))?;
    imported.normalize();

    let to_hibernate: Vec<String> = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard
            .config
            .services
            .iter()
            .filter(|old_s| {
                !imported
                    .services
                    .iter()
                    .any(|new_s| new_s.id == old_s.id && new_s.enabled)
            })
            .map(|s| s.id.clone())
            .collect()
    };

    for id in to_hibernate {
        let _ = webview_manager::hibernate_service(&app, &id).await;
    }

    let svc_count = imported.services.len();
    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        imported.window_state = guard.config.window_state.clone();
        imported.download_dir = guard.config.download_dir.clone();
        imported.autostart_enabled = guard.config.autostart_enabled;
        for svc in &imported.services {
            guard
                .runtime
                .entry(svc.id.clone())
                .or_insert_with(ServiceRuntime::default);
        }
        guard.config = imported;
        config::save_config(&app, &guard.config)?;
    }

    webview_manager::emit_state(&app);
    Ok(Some(svc_count))
}

#[tauri::command]
async fn export_full_backup(
    app: AppHandle,
    passphrase: String,
) -> Result<Option<backup::BackupExportResult>, String> {
    if passphrase.chars().count() < 8 {
        return Err("Parola de criptare trebuie să aibă cel puțin 8 caractere.".to_string());
    }

    let lang = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        i18n::resolve_lang(&guard.config.language)
    };
    let picked = rfd::AsyncFileDialog::new()
        .set_title(i18n::dlg_export_full(lang))
        .set_file_name("crisbox-backup.crisbox")
        .add_filter("CrisBox Encrypted Backup", &["crisbox"])
        .save_file()
        .await;
    let Some(handle) = picked else {
        return Ok(None);
    };
    let dest = handle.path().to_path_buf();

    webview_manager::hibernate_all_services(&app).await?;
    let cookies = webview_manager::collect_all_cookies_from_shell(&app).await?;

    let cfg = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.clone()
    };
    let shared_dir = webview_manager::shared_webview_data_dir(&app)?;

    let res = tokio::task::spawn_blocking(move || {
        backup::export_encrypted_bundle_to_file(&cfg, &cookies, &shared_dir, &dest, &passphrase)
    })
    .await
    .map_err(|e| format!("Eroare task export complet: {e}"))??;

    Ok(Some(res))
}

#[tauri::command]
async fn import_full_backup(
    app: AppHandle,
    passphrase: String,
) -> Result<Option<backup::BackupImportResult>, String> {
    if passphrase.is_empty() {
        return Err("Introdu parola fișierului .crisbox.".to_string());
    }

    let lang = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        i18n::resolve_lang(&guard.config.language)
    };
    let picked = rfd::AsyncFileDialog::new()
        .set_title(i18n::dlg_import_full(lang))
        .add_filter("CrisBox Encrypted Backup", &["crisbox"])
        .pick_file()
        .await;
    let Some(handle) = picked else {
        return Ok(None);
    };
    let src = handle.path().to_path_buf();

    let app_for_stage = app.clone();
    let result = tokio::task::spawn_blocking(move || {
        backup::stage_encrypted_import_from_file(&app_for_stage, &src, &passphrase)
    })
    .await
    .map_err(|e| format!("Eroare task import complet: {e}"))??;

    let app_bg = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(650)).await;
        capture_window_state(&app_bg, true);
        app_bg
            .state::<AppState>()
            .is_quitting
            .store(true, Ordering::SeqCst);
        app_bg.restart();
    });

    Ok(Some(result))
}

#[tauri::command]
async fn show_service_context_menu(app: AppHandle, service_id: String) -> Result<(), String> {
    let window = app
        .get_window("main")
        .ok_or_else(|| "Fereastra principală nu există".to_string())?;

    let (svc_name, svc_url, is_muted, is_sleeping, prevent_hibernate, lang) = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        let svc = guard
            .config
            .service(&service_id)
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?;
        let sleeping = guard
            .runtime
            .get(&service_id)
            .map(|r| r.status == ServiceStatus::Sleeping)
            .unwrap_or(true);
        (
            svc.name.clone(),
            svc.url.clone(),
            svc.muted,
            sleeping,
            svc.prevent_hibernate,
            i18n::resolve_lang(&guard.config.language),
        )
    };

    let sleep_label = if is_sleeping {
        i18n::ctx_wake(lang, &svc_name)
    } else {
        i18n::ctx_sleep(lang, &svc_name)
    };
    let sleep_action = if is_sleeping { "wake" } else { "sleep" };
    let mute_label = if is_muted {
        i18n::ctx_unmute(lang)
    } else {
        i18n::ctx_mute(lang)
    };
    let auto_hib_label = if prevent_hibernate {
        i18n::ctx_allow_auto_sleep(lang)
    } else {
        i18n::ctx_prevent_auto_sleep(lang)
    };

    let mut builder = MenuBuilder::new(&app)
        .item(
            &MenuItemBuilder::with_id(
                format!("ctx:open:{service_id}"),
                i18n::ctx_open(lang, &svc_name),
            )
            .build(&app)
            .map_err(|e| e.to_string())?,
        )
        .item(
            &MenuItemBuilder::with_id(format!("ctx:reload:{service_id}"), i18n::ctx_reload(lang))
                .build(&app)
                .map_err(|e| e.to_string())?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id(format!("ctx:{sleep_action}:{service_id}"), sleep_label)
                .build(&app)
                .map_err(|e| e.to_string())?,
        )
        .item(
            &MenuItemBuilder::with_id(format!("ctx:toggle_mute:{service_id}"), mute_label)
                .build(&app)
                .map_err(|e| e.to_string())?,
        )
        .item(
            &MenuItemBuilder::with_id(
                format!("ctx:toggle_prevent_hib:{service_id}"),
                auto_hib_label,
            )
            .build(&app)
            .map_err(|e| e.to_string())?,
        )
        .item(
            &MenuItemBuilder::with_id(
                format!("ctx:custom_code:{service_id}"),
                i18n::ctx_edit_custom_code(lang),
            )
            .build(&app)
            .map_err(|e| e.to_string())?,
        )
        .item(
            &MenuItemBuilder::with_id(
                format!("ctx:clear_cache:{service_id}"),
                i18n::ctx_clear_cache(lang),
            )
            .build(&app)
            .map_err(|e| e.to_string())?,
        );

    if service_id == "telegram" {
        let is_web_a = svc_url.contains("/a");
        let (tg_action, tg_label) = if is_web_a {
            ("tg_switch_k", i18n::ctx_tg_switch_k(lang))
        } else {
            ("tg_switch_a", i18n::ctx_tg_switch_a(lang))
        };
        builder = builder.item(
            &MenuItemBuilder::with_id(format!("ctx:{tg_action}:telegram"), tg_label)
                .build(&app)
                .map_err(|e| e.to_string())?,
        );
    }

    let menu = builder
        .separator()
        .item(
            &MenuItemBuilder::with_id(
                format!("ctx:open_ext:{service_id}"),
                i18n::ctx_open_external(lang),
            )
            .build(&app)
            .map_err(|e| e.to_string())?,
        )
        .build()
        .map_err(|e| e.to_string())?;

    menu.popup(window).map_err(|e| e.to_string())?;
    Ok(())
}

fn handle_menu_event(app: &AppHandle, event_id: &str) {
    match event_id {
        "tray:show" => {
            if let Some(win) = app.get_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
                webview_manager::restore_active_service_memory_normal(app);
            }
        }
        "tray:sleep_inactive" => {
            let app_bg = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = webview_manager::hibernate_inactive_services(&app_bg).await;
            });
        }
        "tray:quit" => {
            capture_window_state(app, true);
            app.state::<AppState>()
                .is_quitting
                .store(true, Ordering::SeqCst);
            app.exit(0);
        }
        other if other.starts_with("ctx:") => {
            let mut parts = other.splitn(3, ':');
            let _prefix = parts.next();
            let Some(action) = parts.next() else {
                return;
            };
            let Some(service_id) = parts.next().map(|s| s.to_string()) else {
                return;
            };
            let app_bg = app.clone();
            let action = action.to_string();
            tauri::async_runtime::spawn(async move {
                match action.as_str() {
                    "open" | "wake" => {
                        let _ = webview_manager::switch_service(&app_bg, &service_id);
                    }
                    "reload" => {
                        let _ = webview_manager::reload_service(&app_bg, &service_id);
                    }
                    "sleep" => {
                        let _ = webview_manager::hibernate_service(&app_bg, &service_id).await;
                    }
                    "tg_switch_a" => {
                        let _ = webview_manager::set_telegram_variant(&app_bg, "a");
                    }
                    "tg_switch_k" => {
                        let _ = webview_manager::set_telegram_variant(&app_bg, "k");
                    }
                    "toggle_mute" => {
                        let next_muted = {
                            let state = app_bg.state::<AppState>();
                            let guard = state.inner.lock().expect("AppState mutex poisoned");
                            !guard
                                .config
                                .service(&service_id)
                                .map(|s| s.muted)
                                .unwrap_or(false)
                        };
                        let _ = webview_manager::set_service_muted(&app_bg, &service_id, next_muted);
                    }
                    "toggle_prevent_hib" => {
                        {
                            let state = app_bg.state::<AppState>();
                            let mut guard = state.inner.lock().expect("AppState mutex poisoned");
                            if let Some(svc) = guard.config.service_mut(&service_id) {
                                svc.prevent_hibernate = !svc.prevent_hibernate;
                                let _ = config::save_config(&app_bg, &guard.config);
                            }
                        }
                        webview_manager::emit_state(&app_bg);
                    }
                    "custom_code" => {
                        let _ = webview_manager::set_overlay_open(&app_bg, true);
                        let _ = app_bg.emit_to("shell", "crisbox://open-custom-code", &service_id);
                    }
                    "clear_cache" => {
                        let _ = webview_manager::clear_service_cache(&app_bg, &service_id, false).await;
                    }
                    "open_ext" => {
                        let url = {
                            let state = app_bg.state::<AppState>();
                            let guard = state.inner.lock().expect("AppState mutex poisoned");
                            guard.config.service(&service_id).map(|s| s.url.clone())
                        };
                        if let Some(u) = url {
                            webview_manager::open_external_url(&app_bg, u);
                        }
                    }
                    _ => {}
                }
            });
        }
        _ => {}
    }
}

fn is_position_on_any_monitor(
    window: &tauri::Window,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> bool {
    let Ok(monitors) = window.available_monitors() else {
        return false;
    };
    let w_right = x.saturating_add(width as i32);
    let w_bottom = y.saturating_add(height as i32);

    monitors.into_iter().any(|m| {
        let pos = m.position();
        let size = m.size();
        let m_right = pos.x.saturating_add(size.width as i32);
        let m_bottom = pos.y.saturating_add(size.height as i32);

        let overlap_w = w_right.min(m_right) - x.max(pos.x);
        let overlap_h = w_bottom.min(m_bottom) - y.max(pos.y);
        overlap_w >= 80 && overlap_h >= 60
    })
}

fn capture_window_state(app: &AppHandle, save_now: bool) {
    let Some(win) = app.get_window("main") else {
        return;
    };
    if win.is_minimized().unwrap_or(false) || !win.is_visible().unwrap_or(true) {
        return;
    }

    let maximized = win.is_maximized().unwrap_or(false);
    let state = app.state::<AppState>();
    let updated_cfg = {
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let prev = guard.config.window_state.clone().unwrap_or(WindowState {
            x: 100,
            y: 100,
            width: 1280,
            height: 820,
            maximized: false,
        });

        let next = if maximized {
            WindowState {
                x: prev.x,
                y: prev.y,
                width: prev.width,
                height: prev.height,
                maximized: true,
            }
        } else {
            let Ok(pos) = win.outer_position() else {
                return;
            };
            let Ok(size) = win.inner_size() else {
                return;
            };
            if size.width < 200 || size.height < 200 {
                return;
            }
            WindowState {
                x: pos.x,
                y: pos.y,
                width: size.width,
                height: size.height,
                maximized: false,
            }
        };

        guard.config.window_state = Some(next);
        guard.config.clone()
    };

    if save_now {
        let _ = config::save_config(app, &updated_cfg);
    } else {
        LAST_WINDOW_EVENT_SECS.store(now_epoch_secs(), Ordering::SeqCst);
        let seq = PENDING_WINDOW_SAVE_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        let app_bg = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(900)).await;
            if PENDING_WINDOW_SAVE_SEQ.load(Ordering::SeqCst) == seq {
                let cfg = {
                    let state = app_bg.state::<AppState>();
                    let guard = state.inner.lock().expect("AppState mutex poisoned");
                    guard.config.clone()
                };
                let _ = config::save_config(&app_bg, &cfg);
            }
        });
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 1. Single instance MUST be registered first
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(win) = app.get_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
                webview_manager::restore_active_service_memory_normal(app);
            }
        }))
        // 2. Windows Autostart with --minimized flag
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        // 3. System default browser opener for external links
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let applied_import = backup::apply_pending_import_if_present(app.handle());
            let mut loaded_cfg = config::load_config(app.handle());
            if let Ok(enabled) = app.autolaunch().is_enabled() {
                loaded_cfg.autostart_enabled = enabled;
            }
            let initial_service = loaded_cfg.active_service.clone();
            let preload_services: Vec<String> = loaded_cfg
                .services
                .iter()
                .filter(|s| s.enabled && s.auto_load_on_start && s.id != initial_service)
                .map(|s| s.id.clone())
                .collect();
            let saved_window = loaded_cfg.window_state.clone();
            let launch_minimized = loaded_cfg.start_minimized_to_tray
                || std::env::args().any(|arg| arg == "--minimized");

            app.manage(AppState::new(loaded_cfg));

            let window = WindowBuilder::new(app, "main")
                .title("CrisBox")
                .inner_size(1280.0, 820.0)
                .min_inner_size(860.0, 560.0)
                .visible(false)
                .build()?;

            if let Some(ws) = saved_window {
                let target_w = ws.width.max(860);
                let target_h = ws.height.max(560);
                let _ = window.set_size(PhysicalSize::new(target_w, target_h));
                if is_position_on_any_monitor(&window, ws.x, ws.y, target_w, target_h) {
                    let _ = window.set_position(PhysicalPosition::new(ws.x, ws.y));
                } else {
                    let _ = window.center();
                }
                if ws.maximized {
                    let _ = window.maximize();
                }
            } else {
                let _ = window.center();
            }

            let scale = window.scale_factor().unwrap_or(1.0);
            let shell_size: LogicalSize<f64> = window
                .inner_size()
                .map(|s| s.to_logical(scale))
                .unwrap_or(LogicalSize::new(1280.0, 820.0));

            let shared_dir = webview_manager::shared_webview_data_dir(app.handle())
                .map_err(std::io::Error::other)?;
            let shell_builder = WebviewBuilder::new("shell", WebviewUrl::App("index.html".into()))
                .data_directory(shared_dir)
                .background_color(tauri::webview::Color(13, 15, 24, 255));
            let _shell = window.add_child(
                shell_builder,
                LogicalPosition::new(0.0, 0.0),
                shell_size,
            )?;

            if !launch_minimized {
                let _ = window.show();
                let _ = window.set_focus();
            }

            let app_for_win = app.handle().clone();
            window.on_window_event(move |event| match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    webview_manager::resize_all_webviews(&app_for_win);
                    capture_window_state(&app_for_win, false);
                }
                WindowEvent::Moved(_) => {
                    capture_window_state(&app_for_win, false);
                }
                WindowEvent::CloseRequested { api, .. } => {
                    capture_window_state(&app_for_win, true);
                    let state = app_for_win.state::<AppState>();
                    let quitting = state.is_quitting.load(Ordering::SeqCst);
                    let minimize_to_tray = {
                        let guard = state.inner.lock().expect("AppState mutex poisoned");
                        guard.config.minimize_to_tray
                    };
                    if !quitting && minimize_to_tray {
                        api.prevent_close();
                        if let Some(win) = app_for_win.get_window("main") {
                            let _ = win.hide();
                        }
                        webview_manager::set_all_services_memory_low(&app_for_win);
                    }
                }
                _ => {}
            });

            tray::setup_tray(app.handle())?;

            app.on_menu_event(|app_handle, event| {
                handle_menu_event(app_handle, event.id().as_ref());
            });

            let app_for_init = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Some(pending_cookies) = backup::take_pending_cookies(&app_for_init) {
                    let count = webview_manager::restore_cookies_via_shell(&app_for_init, pending_cookies)
                        .await
                        .unwrap_or(0);
                    let _ = app_for_init.emit_to("shell", "crisbox://import-applied", count);
                } else if applied_import {
                    let _ = app_for_init.emit_to("shell", "crisbox://import-applied", 0usize);
                }
                let configured_dl_dir = {
                    let state = app_for_init.state::<AppState>();
                    let guard = state.inner.lock().expect("AppState mutex poisoned");
                    guard.config.download_dir.clone()
                };
                let _ = webview_manager::init_and_apply_download_folder(&app_for_init, configured_dl_dir).await;
                let _ = webview_manager::switch_service(&app_for_init, &initial_service);
                webview_manager::resize_all_webviews(&app_for_init);
                for svc_id in preload_services {
                    tokio::time::sleep(Duration::from_millis(800)).await;
                    let _ = webview_manager::preload_service_hidden(&app_for_init, &svc_id);
                }
            });

            let app_for_sleep = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(30));
                interval.tick().await;
                loop {
                    interval.tick().await;
                    webview_manager::auto_hibernate_tick(&app_for_sleep).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            switch_service,
            hibernate_service,
            hibernate_inactive,
            reload_service,
            navigate_back,
            navigate_forward,
            navigate_home,
            clear_service_cache,
            set_service_muted,
            set_service_zoom,
            set_overlay_open,
            quit_app,
            reorder_services,
            save_general_settings,
            save_service_settings,
            save_custom_code,
            get_service_cleanup_preset,
            open_service_external,
            show_service_context_menu,
            add_custom_service,
            remove_custom_service,
            get_storage_stats,
            clear_global_cache,
            cleanup_legacy_backups,
            reveal_path,
            get_download_dir,
            pick_download_dir,
            reset_download_dir,
            open_download_dir,
            set_telegram_variant,
            export_settings_json,
            import_settings_json,
            export_full_backup,
            import_full_backup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running CrisBox");
}
