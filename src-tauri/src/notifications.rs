use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::webview_manager;

static RECENT_TOASTS: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();

fn should_dedup(key: &str) -> bool {
    let map = RECENT_TOASTS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map.lock().expect("RECENT_TOASTS mutex poisoned");
    let now = Instant::now();
    guard.retain(|_, ts| now.duration_since(*ts) < Duration::from_secs(5));
    if let Some(prev) = guard.get(key) {
        if now.duration_since(*prev) < Duration::from_millis(1500) {
            return true;
        }
    }
    guard.insert(key.to_string(), now);
    false
}

pub fn show_service_notification(
    app: &AppHandle,
    service_id: &str,
    service_name: &str,
    title: &str,
    body: &str,
) {
    let dedup_key = format!("{service_id}|{title}|{body}");
    if should_dedup(&dedup_key) {
        return;
    }

    #[cfg(windows)]
    {
        use tauri_winrt_notification::Toast;

        let display_title = if title.trim().is_empty() {
            service_name.to_string()
        } else if title
            .to_ascii_lowercase()
            .contains(&service_name.to_ascii_lowercase())
        {
            title.trim().to_string()
        } else {
            format!("{service_name} — {}", title.trim())
        };
        let display_body = body.trim().to_string();

        let app_handle = app.clone();
        let target_service = service_id.to_string();

        std::thread::spawn(move || {
            let show_with_aumid = |aumid: &str| {
                let app_for_click = app_handle.clone();
                let svc_for_click = target_service.clone();
                let mut toast = Toast::new(aumid).title(&display_title);
                if !display_body.is_empty() {
                    toast = toast.text1(&display_body);
                }
                toast
                    .on_activated(move |_| {
                        let app_inner = app_for_click.clone();
                        let svc_inner = svc_for_click.clone();
                        let _ = app_inner.clone().run_on_main_thread(move || {
                            if let Some(win) = app_inner.get_window("main") {
                                let _ = win.show();
                                let _ = win.unminimize();
                                let _ = win.set_focus();
                            }
                            let app_async = app_inner.clone();
                            tauri::async_runtime::spawn(async move {
                                let _ = webview_manager::set_overlay_open(&app_async, false);
                                let _ = webview_manager::switch_service(&app_async, &svc_inner);
                                webview_manager::restore_active_service_memory_normal(&app_async);
                            });
                        });
                        Ok(())
                    })
                    .show()
            };

            #[cfg(debug_assertions)]
            let primary_aumid = Toast::POWERSHELL_APP_ID;
            #[cfg(not(debug_assertions))]
            let primary_aumid = "com.crisbox.desktop";

            if show_with_aumid(primary_aumid).is_err() && primary_aumid != Toast::POWERSHELL_APP_ID
            {
                let _ = show_with_aumid(Toast::POWERSHELL_APP_ID);
            }
        });
    }

    #[cfg(not(windows))]
    {
        let _ = (app, service_id, service_name, title, body);
    }
}
