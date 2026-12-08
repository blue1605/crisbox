use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::webview::Color;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, Webview, WebviewBuilder,
    WebviewUrl,
};
use tauri_plugin_opener::OpenerExt;
use url::Url;

const DARK_BG_COLOR: Color = Color(13, 15, 24, 255);
static SYSTEM_DEFAULT_DOWNLOAD_DIR: OnceLock<String> = OnceLock::new();
static LAST_EXTERNAL_OPEN: OnceLock<Mutex<(String, Instant)>> = OnceLock::new();

use crate::backup::ExportedCookie;
use crate::config::{self, ServiceConfig};
use crate::inject::{effective_cleanup_css, effective_custom_css};
use crate::services::{
    find_service_def, is_allowed_internal_url_for_service, is_internal_popup_url_for_service,
    is_safe_external_url, parse_unread_for_service, should_navigate_in_place_for_popup,
    unwrap_external_url, ServiceCategory,
};
use crate::state::{now_epoch_secs, AppState, ServiceStatus};
use crate::{inject, notifications, tray};

#[derive(Debug, Clone, Serialize)]
struct DownloadUpdatedPayload {
    service_id: String,
    filename: String,
    path: String,
    state: &'static str,
}

pub fn shared_webview_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let local_data = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("Nu pot obține app_local_data_dir: {e}"))?;
    let shared_dir = local_data.join("webview-shared");
    std::fs::create_dir_all(&shared_dir)
        .map_err(|e| format!("Nu pot crea directorul partajat WebView2: {e}"))?;
    Ok(shared_dir)
}

fn append_diagnostic_log(app: &AppHandle, line: &str) {
    let Ok(local_data) = app.path().app_local_data_dir() else {
        return;
    };
    let _ = std::fs::create_dir_all(&local_data);
    let log_path = local_data.join("diagnostics.log");
    if let Ok(meta) = std::fs::symlink_metadata(&log_path) {
        if meta.file_type().is_symlink() {
            return;
        }
        if meta.len() > 262_144 {
            let _ = std::fs::remove_file(&log_path);
        }
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        let _ = writeln!(file, "[{}] {line}", now_epoch_secs());
    }
}

#[cfg(windows)]
fn shell_execute_open(url: &str) -> Result<isize, String> {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_coinit: u32) -> i32;
        fn CoUninitialize();
    }

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    // COINIT_APARTMENTTHREADED (0x2) | COINIT_DISABLE_OLE1DDE (0x4)
    let hr = unsafe { CoInitializeEx(std::ptr::null_mut(), 0x2 | 0x4) };
    let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let target: Vec<u16> = OsStr::new(url).encode_wide().chain(Some(0)).collect();
    let res = unsafe {
        ShellExecuteW(
            0,
            op.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        )
    };
    if hr == 0 || hr == 1 {
        unsafe { CoUninitialize() };
    }

    if res > 32 {
        Ok(res)
    } else {
        Err(format!("ShellExecuteW code={res}"))
    }
}

fn should_dedup_external_open(url: &str) -> bool {
    let lock = LAST_EXTERNAL_OPEN.get_or_init(|| {
        Mutex::new((
            String::new(),
            Instant::now()
                .checked_sub(Duration::from_secs(10))
                .unwrap_or_else(Instant::now),
        ))
    });
    let Ok(mut guard) = lock.lock() else {
        return false;
    };
    let now = Instant::now();
    if guard.0 == url && now.duration_since(guard.1) < Duration::from_millis(800) {
        return true;
    }
    guard.0 = url.to_string();
    guard.1 = now;
    false
}

pub fn open_external_url_via(app: &AppHandle, url: String, via: &'static str) {
    if !is_safe_external_url(&url) || should_dedup_external_open(&url) {
        return;
    }
    let host = Url::parse(&url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| "unknown".to_string());
    let app_bg = app.clone();
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            match shell_execute_open(&url) {
                Ok(code) => {
                    append_diagnostic_log(&app_bg, &format!("OpenExternal via={via} host={host} ok={code}"));
                }
                Err(err) => {
                    append_diagnostic_log(
                        &app_bg,
                        &format!("OpenExternal via={via} host={host} fallback err={err}"),
                    );
                    let _ = app_bg.opener().open_url(&url, None::<&str>);
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = via;
            let _ = host;
            let _ = app_bg.opener().open_url(&url, None::<&str>);
        }
    });
}

pub fn open_external_url(app: &AppHandle, url: String) {
    open_external_url_via(app, url, "api");
}

pub fn service_webview_label(service_id: &str) -> String {
    format!("svc-{service_id}")
}

fn uses_dom_unread_observer(service_id: &str) -> bool {
    matches!(service_id, "messenger" | "gmail" | "outlook")
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum BridgeEvent {
    Notification {
        #[allow(dead_code)]
        #[serde(default)]
        service_id: String,
        title: String,
        body: String,
        #[allow(dead_code)]
        tag: String,
    },
    Title {
        #[allow(dead_code)]
        #[serde(default)]
        service_id: String,
        title: String,
    },
    Unread {
        #[allow(dead_code)]
        #[serde(default)]
        service_id: String,
        count: u32,
        dot: bool,
    },
    Shortcut {
        action: String,
        index: Option<usize>,
    },
    OpenExternal {
        url: String,
    },
}

fn content_bounds(window: &tauri::Window) -> Option<(LogicalPosition<f64>, LogicalSize<f64>)> {
    let size = window.inner_size().ok()?;
    if size.width == 0 || size.height == 0 {
        return None;
    }
    let scale = window.scale_factor().unwrap_or(1.0);
    let logical: LogicalSize<f64> = size.to_logical(scale);
    let w = (logical.width - crate::state::SIDEBAR_WIDTH).max(1.0);
    let h = (logical.height - crate::state::TOPBAR_HEIGHT).max(1.0);
    Some((
        LogicalPosition::new(crate::state::SIDEBAR_WIDTH, crate::state::TOPBAR_HEIGHT),
        LogicalSize::new(w, h),
    ))
}

fn apply_content_bounds(wv: &Webview, pos: LogicalPosition<f64>, dim: LogicalSize<f64>) {
    let _ = wv.set_bounds(Rect {
        position: pos.into(),
        size: dim.into(),
    });
}

pub fn emit_state(app: &AppHandle) {
    let snapshot = app.state::<AppState>().snapshot();
    let _ = app.emit_to("shell", "crisbox://state-changed", snapshot);
    tray::update_tray_and_title(app);
}

pub fn resize_all_webviews(app: &AppHandle) {
    let Some(window) = app.get_window("main") else {
        return;
    };
    let Ok(size) = window.inner_size() else {
        return;
    };
    if size.width == 0 || size.height == 0 {
        return;
    }
    let scale = window.scale_factor().unwrap_or(1.0);
    let logical: LogicalSize<f64> = size.to_logical(scale);

    if let Some(shell) = app.get_webview("shell") {
        let _ = shell.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: logical.into(),
        });
    }

    if let Some((pos, dim)) = content_bounds(&window) {
        let service_ids: Vec<String> = {
            let state = app.state::<AppState>();
            let guard = state.inner.lock().expect("AppState mutex poisoned");
            guard.config.services.iter().map(|s| s.id.clone()).collect()
        };
        for id in service_ids {
            if let Some(wv) = app.get_webview(&service_webview_label(&id)) {
                apply_content_bounds(&wv, pos, dim);
            }
        }
    }
}

fn handle_bridge_message(app: &AppHandle, source_service_id: &str, raw: &str) {
    let Some(json_str) = raw.strip_prefix("CRISBOX_IPC:") else {
        return;
    };
    let Ok(event) = serde_json::from_str::<BridgeEvent>(json_str) else {
        return;
    };

    match event {
        BridgeEvent::Title { title, .. } => {
            if !uses_dom_unread_observer(source_service_id) {
                update_service_unread(app, source_service_id, &title);
            }
        }
        BridgeEvent::Unread { count, dot, .. } => {
            set_service_unread_values(app, source_service_id, count, dot);
        }
        BridgeEvent::Notification { title, body, .. } => {
            let (muted, service_name, active_service, overlay_open) = {
                let state = app.state::<AppState>();
                let guard = state.inner.lock().expect("AppState mutex poisoned");
                let svc = guard.config.service(source_service_id);
                (
                    svc.map(|s| s.muted).unwrap_or(false),
                    svc.map(|s| s.name.clone())
                        .unwrap_or_else(|| source_service_id.to_string()),
                    guard.config.active_service.clone(),
                    guard.overlay_open,
                )
            };

            if muted {
                return;
            }

            let window_focused = app
                .get_window("main")
                .map(|w| {
                    w.is_visible().unwrap_or(false)
                        && !w.is_minimized().unwrap_or(false)
                        && w.is_focused().unwrap_or(false)
                })
                .unwrap_or(false);

            if !window_focused || active_service != source_service_id || overlay_open {
                notifications::show_service_notification(
                    app,
                    source_service_id,
                    &service_name,
                    &title,
                    &body,
                );
            }
        }
        BridgeEvent::Shortcut { action, index } => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                handle_shortcut(&app_clone, &action, index);
            });
        }
        BridgeEvent::OpenExternal { url } => {
            let Ok(parsed) = Url::parse(&url) else {
                return;
            };
            let home_url = {
                let state = app.state::<AppState>();
                let guard = state.inner.lock().expect("AppState mutex poisoned");
                guard
                    .config
                    .service(source_service_id)
                    .map(|s| s.url.clone())
                    .unwrap_or_default()
            };
            if is_internal_popup_url_for_service(source_service_id, &home_url, &parsed) {
                return;
            }
            let external = unwrap_external_url(&parsed);
            open_external_url_via(app, external, "ipc");
        }
    }
}

pub fn handle_shortcut(app: &AppHandle, action: &str, index: Option<usize>) {
    match action {
        "switch_index" => {
            if let Some(idx) = index {
                let target_id = {
                    let state = app.state::<AppState>();
                    let guard = state.inner.lock().expect("AppState mutex poisoned");
                    guard
                        .config
                        .services
                        .iter()
                        .filter(|s| s.enabled)
                        .nth(idx)
                        .map(|s| s.id.clone())
                };
                if let Some(id) = target_id {
                    let _ = switch_service(app, &id);
                }
            }
        }
        "reload" => {
            let active = {
                let state = app.state::<AppState>();
                let guard = state.inner.lock().expect("AppState mutex poisoned");
                guard.config.active_service.clone()
            };
            let _ = reload_service(app, &active);
        }
        "zoom_in" | "zoom_out" | "zoom_reset" => {
            let (active, current_zoom) = {
                let state = app.state::<AppState>();
                let guard = state.inner.lock().expect("AppState mutex poisoned");
                let id = guard.config.active_service.clone();
                let z = guard.config.service(&id).map(|s| s.zoom).unwrap_or(1.0);
                (id, z)
            };
            let next_zoom = match action {
                "zoom_in" => (current_zoom + 0.1).min(2.0),
                "zoom_out" => (current_zoom - 0.1).max(0.5),
                _ => 1.0,
            };
            let rounded = (next_zoom * 100.0).round() / 100.0;
            let _ = set_service_zoom(app, &active, rounded);
        }
        "toggle_settings" => {
            let currently_open = {
                let state = app.state::<AppState>();
                let guard = state.inner.lock().expect("AppState mutex poisoned");
                guard.overlay_open
            };
            let _ = set_overlay_open(app, !currently_open);
        }
        _ => {}
    }
}

fn set_service_unread_values(app: &AppHandle, service_id: &str, count: u32, dot: bool) {
    let changed = {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let rt = guard
            .runtime
            .entry(service_id.to_string())
            .or_insert_with(Default::default);
        if rt.unread_count != count || rt.unread_dot != dot {
            rt.unread_count = count;
            rt.unread_dot = dot;
            true
        } else {
            false
        }
    };
    if changed {
        emit_state(app);
    }
}

fn update_service_unread(app: &AppHandle, service_id: &str, title: &str) {
    let (count, dot) = parse_unread_for_service(service_id, title);
    set_service_unread_values(app, service_id, count, dot);
}

#[cfg(windows)]
fn configure_windows_webview2(app: &AppHandle, webview: &Webview, service_id: &str, muted: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Profile3, ICoreWebView2_13, ICoreWebView2_4, ICoreWebView2_8,
        COREWEBVIEW2_DOWNLOAD_STATE, COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED,
        COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED, COREWEBVIEW2_PERMISSION_KIND,
        COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ, COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE,
        COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
        COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS,
        COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
        COREWEBVIEW2_PROCESS_FAILED_KIND,
        COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
        COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_NONE,
    };
    use webview2_com::{
        take_pwstr, DownloadStartingEventHandler, PermissionRequestedEventHandler,
        ProcessFailedEventHandler, StateChangedEventHandler, WebMessageReceivedEventHandler,
    };
    use windows_core::Interface;

    let app_for_msg = app.clone();
    let svc_for_msg = service_id.to_string();
    let app_for_pf = app.clone();
    let svc_for_pf = service_id.to_string();
    let app_for_dl = app.clone();
    let svc_for_dl = service_id.to_string();
    let is_builtin_chat = find_service_def(service_id)
        .map(|d| d.category == ServiceCategory::Chat)
        .unwrap_or(false);
    let last_reload_epoch = Arc::new(AtomicU64::new(0));

    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        let Ok(core) = controller.CoreWebView2() else {
            return;
        };

        // 0. Disable Edge Tracking Prevention on this isolated profile so E2EE key sync,
        //    Service Workers and Meta/WhatsApp CDNs are never throttled or blocked.
        if let Ok(core13) = core.cast::<ICoreWebView2_13>() {
            if let Ok(profile) = core13.Profile() {
                if let Ok(profile3) = profile.cast::<ICoreWebView2Profile3>() {
                    let _ = profile3.SetPreferredTrackingPreventionLevel(
                        COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_NONE,
                    );
                }
            }
        }

        // 1. Apply initial mute state
        if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
            let _ = core8.SetIsMuted(muted);
        }

        // 2. Listen for JS -> Rust postMessage IPC bridge (always bind source service_id in Rust)
        let mut msg_token: i64 = 0;
        let msg_handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut pwstr = windows_core::PWSTR::null();
                if args.TryGetWebMessageAsString(&mut pwstr).is_ok() && !pwstr.is_null() {
                    let message = take_pwstr(pwstr);
                    if message.starts_with("CRISBOX_IPC:") {
                        let app_bg = app_for_msg.clone();
                        let svc_bg = svc_for_msg.clone();
                        tauri::async_runtime::spawn(async move {
                            handle_bridge_message(&app_bg, &svc_bg, &message);
                        });
                    }
                }
            }
            Ok(())
        }));
        let _ = core.add_WebMessageReceived(&msg_handler, &mut msg_token);

        // 3. Auto-grant notifications/clipboard/autoplay/fonts everywhere; restrict mic/camera/files
        //    auto-grant strictly to built-in Chat services (Mail & custom services prompt interactively).
        let mut perm_token: i64 = 0;
        let perm_handler = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut kind = COREWEBVIEW2_PERMISSION_KIND(0);
                if args.PermissionKind(&mut kind).is_ok() {
                    let base_allowed = kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS
                        || kind == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ
                        || kind == COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY
                        || kind == COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS;
                    let chat_media_allowed = is_builtin_chat
                        && (kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                            || kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA
                            || kind == COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE
                            || kind == COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS);
                    if base_allowed || chat_media_allowed {
                        let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                    }
                }
            }
            Ok(())
        }));
        let _ = core.add_PermissionRequested(&perm_handler, &mut perm_token);

        // 4. Recover automatically if the renderer/frame/GPU process crashes or hangs
        let mut pf_token: i64 = 0;
        let pf_handler = ProcessFailedEventHandler::create(Box::new(move |sender, args| {
            if let Some(args) = args {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND(0);
                if args.ProcessFailedKind(&mut kind).is_ok() {
                    append_diagnostic_log(
                        &app_for_pf,
                        &format!("ProcessFailed service={svc_for_pf} kind={}", kind.0),
                    );
                    let should_reload = kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                        || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE
                        || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED
                        || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED;
                    if should_reload {
                        let now = now_epoch_secs();
                        let prev = last_reload_epoch.load(Ordering::Relaxed);
                        if now.saturating_sub(prev) >= 5
                            && last_reload_epoch
                                .compare_exchange(prev, now, Ordering::SeqCst, Ordering::Relaxed)
                                .is_ok()
                        {
                            if let Some(wv) = sender {
                                let _ = wv.Reload();
                            }
                        }
                    }
                }
            }
            Ok(())
        }));
        let _ = core.add_ProcessFailed(&pf_handler, &mut pf_token);

        // 5. Notify shell UI when a file download starts and track completion in Topbar
        if let Ok(core4) = core.cast::<ICoreWebView2_4>() {
            let mut dl_token: i64 = 0;
            let dl_handler = DownloadStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut pwstr = windows_core::PWSTR::null();
                    if args.ResultFilePath(&mut pwstr).is_ok() && !pwstr.is_null() {
                        let initial_path = take_pwstr(pwstr);
                        let initial_filename = Path::new(&initial_path)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .filter(|n| !n.is_empty())
                            .unwrap_or_else(|| initial_path.clone());
                        let _ = app_for_dl.emit_to(
                            "shell",
                            "crisbox://download-updated",
                            DownloadUpdatedPayload {
                                service_id: svc_for_dl.clone(),
                                filename: initial_filename.clone(),
                                path: initial_path.clone(),
                                state: "started",
                            },
                        );

                        if let Ok(op) = args.DownloadOperation() {
                            let app_for_state = app_for_dl.clone();
                            let svc_for_state = svc_for_dl.clone();
                            let fallback_path = initial_path;
                            let mut st_token: i64 = 0;
                            let st_handler = StateChangedEventHandler::create(Box::new(
                                move |sender, _| {
                                    if let Some(dl_op) = sender {
                                        let mut st = COREWEBVIEW2_DOWNLOAD_STATE(0);
                                        if dl_op.State(&mut st).is_ok() {
                                            let next_state =
                                                if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                                                    Some("completed")
                                                } else if st
                                                    == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED
                                                {
                                                    Some("interrupted")
                                                } else {
                                                    None
                                                };
                                            if let Some(state_str) = next_state {
                                                let mut final_p = windows_core::PWSTR::null();
                                                let final_path = if dl_op
                                                    .ResultFilePath(&mut final_p)
                                                    .is_ok()
                                                    && !final_p.is_null()
                                                {
                                                    take_pwstr(final_p)
                                                } else {
                                                    fallback_path.clone()
                                                };
                                                let final_name = Path::new(&final_path)
                                                    .file_name()
                                                    .map(|n| n.to_string_lossy().into_owned())
                                                    .filter(|n| !n.is_empty())
                                                    .unwrap_or_else(|| initial_filename.clone());
                                                let _ = app_for_state.emit_to(
                                                    "shell",
                                                    "crisbox://download-updated",
                                                    DownloadUpdatedPayload {
                                                        service_id: svc_for_state.clone(),
                                                        filename: final_name,
                                                        path: final_path,
                                                        state: state_str,
                                                    },
                                                );
                                            }
                                        }
                                    }
                                    Ok(())
                                },
                            ));
                            let _ = op.add_StateChanged(&st_handler, &mut st_token);
                        }
                    }
                }
                Ok(())
            }));
            let _ = core4.add_DownloadStarting(&dl_handler, &mut dl_token);
        }
    });
}

#[cfg(windows)]
fn apply_webview2_mute(webview: &Webview, muted: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows_core::Interface;

    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
                let _ = core8.SetIsMuted(muted);
            }
        }
    });
}

#[cfg(not(windows))]
fn apply_webview2_mute(_webview: &Webview, _muted: bool) {}

#[cfg(windows)]
fn set_webview2_memory_target(webview: &Webview, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows_core::Interface;

    let level = if low {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };

    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let _ = core19.SetMemoryUsageTargetLevel(level);
            }
        }
    });
}

#[cfg(not(windows))]
fn set_webview2_memory_target(_webview: &Webview, _low: bool) {}

#[cfg(windows)]
fn wake_webview2_surface(webview: &Webview) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows_core::Interface;

    let _ = webview.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
                let _ =
                    core19.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL);
            }
        }
        let _ = controller.SetIsVisible(true);
        let _ = controller.NotifyParentWindowPositionChanged();
    });
    let _ = webview.eval(
        "requestAnimationFrame(() => { try { window.dispatchEvent(new Event('resize')); const el = document.documentElement; if (el) { const prev = el.style.transform; el.style.transform = 'translateZ(0)'; requestAnimationFrame(() => { el.style.transform = prev; }); } } catch (_) {} });",
    );
}

#[cfg(not(windows))]
fn wake_webview2_surface(_webview: &Webview) {}

pub fn set_all_services_memory_low(app: &AppHandle) {
    let ids: Vec<String> = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.services.iter().map(|s| s.id.clone()).collect()
    };
    for id in ids {
        if let Some(wv) = app.get_webview(&service_webview_label(&id)) {
            set_webview2_memory_target(&wv, true);
        }
    }
}

pub fn restore_active_service_memory_normal(app: &AppHandle) {
    resize_all_webviews(app);
    let (active_id, overlay_open, is_sleeping) = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        let id = guard.config.active_service.clone();
        let sleeping = guard
            .runtime
            .get(&id)
            .map(|r| r.status == ServiceStatus::Sleeping)
            .unwrap_or(true);
        (id, guard.overlay_open, sleeping)
    };
    if overlay_open || is_sleeping {
        return;
    }
    if let Some(wv) = app.get_webview(&service_webview_label(&active_id)) {
        if let Some(window) = app.get_window("main") {
            if let Some((pos, dim)) = content_bounds(&window) {
                apply_content_bounds(&wv, pos, dim);
            }
        }
        wake_webview2_surface(&wv);
        let _ = wv.show();
    }
}

pub fn ensure_service_webview(app: &AppHandle, service_id: &str) -> Result<Webview, String> {
    let label = service_webview_label(service_id);
    if let Some(existing) = app.get_webview(&label) {
        if let Some(window) = app.get_window("main") {
            if let Some((pos, dim)) = content_bounds(&window) {
                apply_content_bounds(&existing, pos, dim);
            }
        }
        return Ok(existing);
    }

    let svc_cfg: ServiceConfig = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard
            .config
            .service(service_id)
            .cloned()
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?
    };

    let window = app
        .get_window("main")
        .ok_or_else(|| "Fereastra principală nu există".to_string())?;

    let (pos, dim) = content_bounds(&window).unwrap_or((
        LogicalPosition::new(crate::state::SIDEBAR_WIDTH, crate::state::TOPBAR_HEIGHT),
        LogicalSize::new(1100.0, 740.0),
    ));

    let parsed_url = Url::parse(&svc_cfg.url)
        .map_err(|e| format!("URL invalid pentru {}: {e}", svc_cfg.name))?;

    let shared_dir = shared_webview_data_dir(app)?;

    let init_script = inject::build_init_script(&svc_cfg);

    let svc_id_for_title = svc_cfg.id.clone();
    let app_for_title = app.clone();

    let svc_id_for_nav = svc_cfg.id.clone();
    let svc_url_for_nav = svc_cfg.url.clone();
    let app_for_nav = app.clone();

    let svc_id_for_popup = svc_cfg.id.clone();
    let svc_url_for_popup = svc_cfg.url.clone();
    let app_for_popup = app.clone();

    let mut builder = WebviewBuilder::new(&label, WebviewUrl::External(parsed_url))
        .data_directory(shared_dir)
        .background_color(DARK_BG_COLOR)
        .initialization_script(&init_script)
        .on_document_title_changed(move |_wv, title| {
            if uses_dom_unread_observer(&svc_id_for_title) {
                return;
            }
            let app_bg = app_for_title.clone();
            let id_bg = svc_id_for_title.clone();
            tauri::async_runtime::spawn(async move {
                update_service_unread(&app_bg, &id_bg, &title);
            });
        })
        .on_navigation(move |url| {
            if is_allowed_internal_url_for_service(&svc_id_for_nav, &svc_url_for_nav, url) {
                true
            } else {
                let external = unwrap_external_url(url);
                open_external_url_via(&app_for_nav, external, "nav");
                false
            }
        })
        .on_new_window(move |url, _features| {
            if should_navigate_in_place_for_popup(&svc_id_for_popup, &url) {
                append_diagnostic_log(
                    &app_for_popup,
                    &format!(
                        "NewWindowInPlace service={} host={}",
                        svc_id_for_popup,
                        url.host_str().unwrap_or("")
                    ),
                );
                let app_nav = app_for_popup.clone();
                let label_nav = service_webview_label(&svc_id_for_popup);
                let target_url = url.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(25)).await;
                    if let Some(wv) = app_nav.get_webview(&label_nav) {
                        let _ = wv.navigate(target_url);
                    }
                });
                tauri::webview::NewWindowResponse::Deny
            } else if is_internal_popup_url_for_service(&svc_id_for_popup, &svc_url_for_popup, &url)
            {
                tauri::webview::NewWindowResponse::Allow
            } else {
                let external = unwrap_external_url(&url);
                open_external_url_via(&app_for_popup, external, "new_window");
                tauri::webview::NewWindowResponse::Deny
            }
        });

    if let Some(ua) = svc_cfg.user_agent.as_deref() {
        builder = builder.user_agent(ua);
    }

    let webview = window
        .add_child(builder, pos, dim)
        .map_err(|e| format!("Eroare la crearea webview-ului {}: {e}", svc_cfg.id))?;

    let _ = webview.set_zoom(svc_cfg.zoom);

    #[cfg(windows)]
    configure_windows_webview2(app, &webview, &svc_cfg.id, svc_cfg.muted);

    Ok(webview)
}

pub fn switch_service(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let (prev_active, all_ids) = {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        if guard.config.service(service_id).is_none() {
            return Err(format!("Serviciu necunoscut: {service_id}"));
        }
        let prev = guard.config.active_service.clone();
        guard.overlay_open = false;
        guard.config.active_service = service_id.to_string();
        let ids: Vec<String> = guard.config.services.iter().map(|s| s.id.clone()).collect();
        let _ = config::save_config(app, &guard.config);
        (prev, ids)
    };

    for id in &all_ids {
        if id != service_id {
            if let Some(wv) = app.get_webview(&service_webview_label(id)) {
                let _ = wv.hide();
                set_webview2_memory_target(&wv, true);
            }
        }
    }

    let wv = ensure_service_webview(app, service_id)?;
    if let Some(window) = app.get_window("main") {
        if let Some((pos, dim)) = content_bounds(&window) {
            apply_content_bounds(&wv, pos, dim);
        }
    }
    wake_webview2_surface(&wv);
    let _ = wv.show();
    let _ = wv.set_focus();

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let now = now_epoch_secs();
        if prev_active != service_id {
            if let Some(prev_rt) = guard.runtime.get_mut(&prev_active) {
                if app.get_webview(&service_webview_label(&prev_active)).is_some() {
                    prev_rt.status = ServiceStatus::Loaded;
                    prev_rt.last_active_epoch_secs = now;
                } else {
                    prev_rt.status = ServiceStatus::Sleeping;
                }
            }
        }
        let cur_rt = guard
            .runtime
            .entry(service_id.to_string())
            .or_insert_with(Default::default);
        cur_rt.status = ServiceStatus::Active;
        cur_rt.last_active_epoch_secs = now;
    }

    emit_state(app);
    Ok(())
}

pub async fn hibernate_service(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let label = service_webview_label(service_id);
    if let Some(wv) = app.get_webview(&label) {
        let _ = wv.hide();
        let _ = wv.eval(
            "try { window.dispatchEvent(new Event('pagehide')); window.dispatchEvent(new Event('beforeunload')); } catch (_) {}",
        );
        if let Ok(blank) = Url::parse("about:blank") {
            let _ = wv.navigate(blank);
        }
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        let _ = wv.close();
    }

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let rt = guard
            .runtime
            .entry(service_id.to_string())
            .or_insert_with(Default::default);
        rt.status = ServiceStatus::Sleeping;
        rt.unread_count = 0;
        rt.unread_dot = false;
    }

    emit_state(app);
    Ok(())
}

pub async fn hibernate_inactive_services(app: &AppHandle) -> Result<(), String> {
    let target_ids: Vec<String> = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        let active = &guard.config.active_service;
        guard
            .config
            .services
            .iter()
            .filter(|s| &s.id != active && !s.prevent_hibernate)
            .filter(|s| app.get_webview(&service_webview_label(&s.id)).is_some())
            .map(|s| s.id.clone())
            .collect()
    };

    let targets: Vec<(String, Webview)> = target_ids
        .into_iter()
        .filter_map(|id| {
            app.get_webview(&service_webview_label(&id))
                .map(|wv| (id, wv))
        })
        .collect();

    if targets.is_empty() {
        return Ok(());
    }

    for (_, wv) in &targets {
        let _ = wv.hide();
        let _ = wv.eval(
            "try { window.dispatchEvent(new Event('pagehide')); window.dispatchEvent(new Event('beforeunload')); } catch (_) {}",
        );
        if let Ok(blank) = Url::parse("about:blank") {
            let _ = wv.navigate(blank);
        }
    }

    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    for (_, wv) in &targets {
        let _ = wv.close();
    }

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        for (id, _) in targets {
            let rt = guard.runtime.entry(id).or_insert_with(Default::default);
            rt.status = ServiceStatus::Sleeping;
            rt.unread_count = 0;
            rt.unread_dot = false;
        }
    }

    emit_state(app);
    Ok(())
}

pub async fn hibernate_all_services(app: &AppHandle) -> Result<(), String> {
    let target_ids: Vec<String> = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard
            .config
            .services
            .iter()
            .filter(|s| app.get_webview(&service_webview_label(&s.id)).is_some())
            .map(|s| s.id.clone())
            .collect()
    };

    let targets: Vec<(String, Webview)> = target_ids
        .into_iter()
        .filter_map(|id| {
            app.get_webview(&service_webview_label(&id))
                .map(|wv| (id, wv))
        })
        .collect();

    if targets.is_empty() {
        return Ok(());
    }

    for (_, wv) in &targets {
        let _ = wv.hide();
        let _ = wv.eval(
            "try { window.dispatchEvent(new Event('pagehide')); window.dispatchEvent(new Event('beforeunload')); } catch (_) {}",
        );
        if let Ok(blank) = Url::parse("about:blank") {
            let _ = wv.navigate(blank);
        }
    }

    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    for (_, wv) in &targets {
        let _ = wv.close();
    }

    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        for (id, _) in targets {
            let rt = guard.runtime.entry(id).or_insert_with(Default::default);
            rt.status = ServiceStatus::Sleeping;
            rt.unread_count = 0;
            rt.unread_dot = false;
        }
    }

    emit_state(app);
    Ok(())
}

pub async fn auto_hibernate_tick(app: &AppHandle) {
    let now = now_epoch_secs();
    let targets: Vec<String> = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        let chat_mins = guard.config.auto_hibernate_minutes;
        let mail_mins = guard.config.auto_hibernate_mail_minutes;
        if chat_mins == 0 && mail_mins == 0 {
            return;
        }
        let active = &guard.config.active_service;
        guard
            .config
            .services
            .iter()
            .filter(|s| &s.id != active && !s.prevent_hibernate)
            .filter(|s| app.get_webview(&service_webview_label(&s.id)).is_some())
            .filter(|s| {
                let mins = match s.category {
                    ServiceCategory::Mail if mail_mins > 0 => mail_mins,
                    _ => chat_mins,
                };
                if mins == 0 {
                    return false;
                }
                let threshold_secs = u64::from(mins) * 60;
                guard
                    .runtime
                    .get(&s.id)
                    .map(|rt| now.saturating_sub(rt.last_active_epoch_secs) >= threshold_secs)
                    .unwrap_or(false)
            })
            .map(|s| s.id.clone())
            .collect()
    };

    for id in targets {
        let _ = hibernate_service(app, &id).await;
    }
}

pub fn set_overlay_open(app: &AppHandle, open: bool) -> Result<(), String> {
    let (active_id, is_sleeping) = {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.overlay_open = open;
        let id = guard.config.active_service.clone();
        let sleeping = guard
            .runtime
            .get(&id)
            .map(|r| r.status == ServiceStatus::Sleeping)
            .unwrap_or(true);
        (id, sleeping)
    };

    if open {
        if let Some(wv) = app.get_webview(&service_webview_label(&active_id)) {
            let _ = wv.hide();
            set_webview2_memory_target(&wv, true);
        }
        if let Some(shell) = app.get_webview("shell") {
            let _ = shell.set_focus();
        }
    } else if !is_sleeping {
        if let Some(wv) = app.get_webview(&service_webview_label(&active_id)) {
            if let Some(window) = app.get_window("main") {
                if let Some((pos, dim)) = content_bounds(&window) {
                    apply_content_bounds(&wv, pos, dim);
                }
            }
            wake_webview2_surface(&wv);
            let _ = wv.show();
            let _ = wv.set_focus();
        }
    }

    emit_state(app);
    Ok(())
}

pub fn set_service_muted(app: &AppHandle, service_id: &str, muted: bool) -> Result<(), String> {
    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let svc = guard
            .config
            .service_mut(service_id)
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?;
        svc.muted = muted;
        config::save_config(app, &guard.config)?;
    }

    if let Some(wv) = app.get_webview(&service_webview_label(service_id)) {
        apply_webview2_mute(&wv, muted);
    }

    emit_state(app);
    Ok(())
}

pub fn set_service_zoom(app: &AppHandle, service_id: &str, zoom: f64) -> Result<(), String> {
    let clamped = zoom.clamp(0.5, 2.0);
    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let svc = guard
            .config
            .service_mut(service_id)
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?;
        svc.zoom = clamped;
        config::save_config(app, &guard.config)?;
    }

    if let Some(wv) = app.get_webview(&service_webview_label(service_id)) {
        let _ = wv.set_zoom(clamped);
    }

    emit_state(app);
    Ok(())
}

pub fn reload_service(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let label = service_webview_label(service_id);
    if let Some(wv) = app.get_webview(&label) {
        wake_webview2_surface(&wv);
        if wv.reload().is_err() {
            let _ = wv.eval("window.location.reload();");
        }
        Ok(())
    } else {
        switch_service(app, service_id)
    }
}

pub fn preload_service_hidden(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let label = service_webview_label(service_id);
    if app.get_webview(&label).is_some() {
        return Ok(());
    }

    let wv = ensure_service_webview(app, service_id)?;
    let is_active = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.active_service == service_id && !guard.overlay_open
    };
    if !is_active {
        let _ = wv.hide();
        set_webview2_memory_target(&wv, true);
    } else {
        set_webview2_memory_target(&wv, false);
    }

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let is_svc_active = guard.config.active_service == service_id;
        let rt = guard
            .runtime
            .entry(service_id.to_string())
            .or_insert_with(Default::default);
        rt.status = if is_svc_active {
            ServiceStatus::Active
        } else {
            ServiceStatus::Loaded
        };
        rt.last_active_epoch_secs = now_epoch_secs();
    }

    emit_state(app);
    Ok(())
}

pub fn navigate_back(app: &AppHandle, service_id: &str) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&service_webview_label(service_id)) {
        let _ = wv.eval("window.history.back();");
    }
    Ok(())
}

pub fn navigate_forward(app: &AppHandle, service_id: &str) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&service_webview_label(service_id)) {
        let _ = wv.eval("window.history.forward();");
    }
    Ok(())
}

pub fn navigate_home(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let label = service_webview_label(service_id);
    if let Some(wv) = app.get_webview(&label) {
        let home_url = {
            let state = app.state::<AppState>();
            let guard = state.inner.lock().expect("AppState mutex poisoned");
            guard
                .config
                .service(service_id)
                .map(|s| s.url.clone())
                .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?
        };
        let parsed = Url::parse(&home_url).map_err(|e| format!("URL invalid: {e}"))?;
        if wv.navigate(parsed).is_err() {
            if let Ok(url_json) = serde_json::to_string(&home_url) {
                let _ = wv.eval(format!("window.location.href = {url_json};"));
            }
        }
        Ok(())
    } else {
        switch_service(app, service_id)
    }
}

pub fn apply_live_css(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let svc_cfg = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard
            .config
            .service(service_id)
            .cloned()
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?
    };

    if let Some(wv) = app.get_webview(&service_webview_label(service_id)) {
        let cleanup_json =
            serde_json::to_string(&effective_cleanup_css(&svc_cfg)).map_err(|e| e.to_string())?;
        let custom_json =
            serde_json::to_string(&effective_custom_css(&svc_cfg)).map_err(|e| e.to_string())?;
        let js = format!(
            "window.__CRISBOX_SET_CSS__ && window.__CRISBOX_SET_CSS__({cleanup_json}, {custom_json});"
        );
        let _ = wv.eval(&js);
    }
    Ok(())
}

pub async fn recreate_service_webview(app: &AppHandle, service_id: &str) -> Result<(), String> {
    let was_loaded = app.get_webview(&service_webview_label(service_id)).is_some();
    if !was_loaded {
        return Ok(());
    }

    let (is_active, overlay_open) = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        (guard.config.active_service == service_id, guard.overlay_open)
    };

    hibernate_service(app, service_id).await?;
    let wv = ensure_service_webview(app, service_id)?;
    if !is_active || overlay_open {
        let _ = wv.hide();
        set_webview2_memory_target(&wv, true);
    } else {
        wake_webview2_surface(&wv);
        let _ = wv.show();
    }

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        if let Some(rt) = guard.runtime.get_mut(service_id) {
            rt.status = if is_active {
                ServiceStatus::Active
            } else {
                ServiceStatus::Loaded
            };
            rt.last_active_epoch_secs = now_epoch_secs();
        }
    }

    emit_state(app);
    Ok(())
}

#[cfg(windows)]
fn delete_service_cookies(webview: &Webview, uris: Vec<String>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_2;
    use webview2_com::GetCookiesCompletedHandler;
    use windows_core::{Interface, HSTRING};

    let _ = webview.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(core2) = core.cast::<ICoreWebView2_2>() {
                if let Ok(cookie_mgr) = core2.CookieManager() {
                    for uri in uris {
                        let mgr_clone = cookie_mgr.clone();
                        let handler = GetCookiesCompletedHandler::create(Box::new(move |hr, list| {
                            if hr.is_ok() {
                                if let Some(list) = list {
                                    let mut count = 0u32;
                                    if list.Count(&mut count).is_ok() {
                                        for i in 0..count {
                                            if let Ok(cookie) = list.GetValueAtIndex(i) {
                                                let _ = mgr_clone.DeleteCookie(&cookie);
                                            }
                                        }
                                    }
                                }
                            }
                            Ok(())
                        }));
                        let _ = cookie_mgr.GetCookies(&HSTRING::from(uri), &handler);
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
fn delete_service_cookies(_webview: &Webview, _uris: Vec<String>) {}

pub async fn clear_service_cache(
    app: &AppHandle,
    service_id: &str,
    full_reset: bool,
) -> Result<(), String> {
    let (home_url, was_active) = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        let url = guard
            .config
            .service(service_id)
            .map(|s| s.url.clone())
            .ok_or_else(|| format!("Serviciu necunoscut: {service_id}"))?;
        (url, guard.config.active_service == service_id)
    };

    let wv = ensure_service_webview(app, service_id)?;

    if full_reset {
        let mut uris = vec![home_url.clone()];
        if let Some(def) = find_service_def(service_id) {
            for host in def.allowed_hosts {
                uris.push(format!("https://{host}/"));
                uris.push(format!("https://www.{host}/"));
            }
        } else if let Ok(parsed_home) = Url::parse(&home_url) {
            if let Some(host) = parsed_home.host_str() {
                uris.push(format!("https://{host}/"));
            }
        }
        delete_service_cookies(&wv, uris);
        let _ = wv.eval(
            r#"(async () => {
                try { localStorage.clear(); } catch (_) {}
                try { sessionStorage.clear(); } catch (_) {}
                try {
                    if (indexedDB && indexedDB.databases) {
                        const dbs = await indexedDB.databases();
                        for (const db of dbs) {
                            if (db.name) indexedDB.deleteDatabase(db.name);
                        }
                    }
                } catch (_) {}
                try {
                    if ("caches" in window) {
                        const keys = await caches.keys();
                        await Promise.all(keys.map((k) => caches.delete(k)));
                    }
                } catch (_) {}
                try {
                    if ("serviceWorker" in navigator) {
                        const regs = await navigator.serviceWorker.getRegistrations();
                        await Promise.all(regs.map((r) => r.unregister()));
                    }
                } catch (_) {}
            })();"#,
        );
        tokio::time::sleep(std::time::Duration::from_millis(350)).await;
        hibernate_service(app, service_id).await?;
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;

        if let Ok(shared_dir) = shared_webview_data_dir(app) {
            if let Ok(parsed_home) = Url::parse(&home_url) {
                if let Some(host) = parsed_home.host_str() {
                    let host_l = host.to_ascii_lowercase();
                    let idb_root = shared_dir.join("EBWebView").join("Default").join("IndexedDB");
                    let _ = tokio::task::spawn_blocking(move || {
                        for suffix in ["leveldb", "blob"] {
                            let dir = idb_root.join(format!("https_{host_l}_0.indexeddb.{suffix}"));
                            if dir.exists() {
                                let _ = std::fs::remove_dir_all(&dir);
                            }
                        }
                    })
                    .await;
                }
            }
        }

        if was_active {
            let _ = switch_service(app, service_id);
        }
    } else {
        let _ = wv.eval(
            r#"(async () => {
                try {
                    if ("caches" in window) {
                        const keys = await caches.keys();
                        await Promise.all(keys.map((k) => caches.delete(k)));
                    }
                } catch (_) {}
                try {
                    if ("serviceWorker" in navigator) {
                        const regs = await navigator.serviceWorker.getRegistrations();
                        await Promise.all(regs.map((r) => r.unregister()));
                    }
                } catch (_) {}
            })();"#,
        );
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        wake_webview2_surface(&wv);
        if wv.reload().is_err() {
            let _ = wv.eval("window.location.reload();");
        }
    }

    emit_state(app);
    Ok(())
}

#[cfg(windows)]
pub async fn collect_all_cookies_from_shell(app: &AppHandle) -> Result<Vec<ExportedCookie>, String> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_2, COREWEBVIEW2_COOKIE_SAME_SITE_KIND,
        COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX, COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE,
        COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT,
    };
    use webview2_com::{take_pwstr, GetCookiesCompletedHandler};
    use windows_core::{Interface, BOOL, PCWSTR, PWSTR};

    let shell = app
        .get_webview("shell")
        .ok_or_else(|| "WebView-ul shell nu este disponibil.".to_string())?;

    let (tx, rx) = tokio::sync::oneshot::channel::<Result<Vec<ExportedCookie>, String>>();
    let tx_slot = Arc::new(Mutex::new(Some(tx)));
    let tx_err = tx_slot.clone();

    let dispatch_res = shell.with_webview(move |platform_wv| unsafe {
        let send_err = |msg: String| {
            if let Some(sender) = tx_err.lock().ok().and_then(|mut g| g.take()) {
                let _ = sender.send(Err(msg));
            }
        };

        let Ok(core) = platform_wv.controller().CoreWebView2() else {
            send_err("CoreWebView2 indisponibil.".to_string());
            return;
        };
        let Ok(core2) = core.cast::<ICoreWebView2_2>() else {
            send_err("ICoreWebView2_2 indisponibil.".to_string());
            return;
        };
        let Ok(cookie_mgr) = core2.CookieManager() else {
            send_err("CookieManager indisponibil.".to_string());
            return;
        };

        let tx_cb = tx_slot.clone();
        let handler = GetCookiesCompletedHandler::create(Box::new(move |hr, list| {
            let res = (|| -> Result<Vec<ExportedCookie>, String> {
                if !hr.is_ok() {
                    return Err(format!("Eroare GetCookies: {hr:?}"));
                }
                let Some(list) = list else {
                    return Ok(Vec::new());
                };
                let mut count = 0u32;
                list.Count(&mut count)
                    .map_err(|e| format!("Eroare la citirea numărului de cookie-uri: {e}"))?;
                let mut out = Vec::with_capacity(count as usize);
                for i in 0..count {
                    let Ok(cookie) = list.GetValueAtIndex(i) else {
                        continue;
                    };
                    let mut name_p = PWSTR::null();
                    let mut val_p = PWSTR::null();
                    let mut dom_p = PWSTR::null();
                    let mut path_p = PWSTR::null();
                    let _ = cookie.Name(&mut name_p);
                    let _ = cookie.Value(&mut val_p);
                    let _ = cookie.Domain(&mut dom_p);
                    let _ = cookie.Path(&mut path_p);

                    let name = if !name_p.is_null() { take_pwstr(name_p) } else { String::new() };
                    let value = if !val_p.is_null() { take_pwstr(val_p) } else { String::new() };
                    let domain = if !dom_p.is_null() { take_pwstr(dom_p) } else { String::new() };
                    let path = if !path_p.is_null() { take_pwstr(path_p) } else { "/".to_string() };

                    let mut expires = 0.0f64;
                    let _ = cookie.Expires(&mut expires);
                    let mut http_only = BOOL(0);
                    let _ = cookie.IsHttpOnly(&mut http_only);
                    let mut secure = BOOL(0);
                    let _ = cookie.IsSecure(&mut secure);
                    let mut session = BOOL(0);
                    let _ = cookie.IsSession(&mut session);
                    let mut same_site = COREWEBVIEW2_COOKIE_SAME_SITE_KIND(0);
                    let _ = cookie.SameSite(&mut same_site);

                    let ss_code = if same_site == COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT {
                        2
                    } else if same_site == COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX {
                        1
                    } else if same_site == COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE {
                        0
                    } else {
                        same_site.0
                    };

                    out.push(ExportedCookie {
                        name,
                        value,
                        domain,
                        path,
                        expires,
                        is_http_only: http_only.as_bool(),
                        is_secure: secure.as_bool(),
                        is_session: session.as_bool(),
                        same_site: ss_code,
                    });
                }
                Ok(out)
            })();

            if let Some(sender) = tx_cb.lock().ok().and_then(|mut g| g.take()) {
                let _ = sender.send(res);
            }
            Ok(())
        }));

        if let Err(e) = cookie_mgr.GetCookies(PCWSTR::null(), &handler) {
            if let Some(sender) = tx_err.lock().ok().and_then(|mut g| g.take()) {
                let _ = sender.send(Err(format!("Eroare la apelul GetCookies: {e}")));
            }
        }
    });

    if let Err(e) = dispatch_res {
        return Err(format!("Eroare with_webview la exportul cookie-urilor: {e}"));
    }

    tokio::time::timeout(std::time::Duration::from_secs(10), rx)
        .await
        .map_err(|_| "Timeout la citirea cookie-urilor din WebView2.".to_string())?
        .map_err(|_| "Canal închis înainte de primirea cookie-urilor.".to_string())?
}

#[cfg(not(windows))]
pub async fn collect_all_cookies_from_shell(_app: &AppHandle) -> Result<Vec<ExportedCookie>, String> {
    Ok(Vec::new())
}

#[cfg(windows)]
pub async fn restore_cookies_via_shell(
    app: &AppHandle,
    cookies: Vec<ExportedCookie>,
) -> Result<usize, String> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_2, COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX,
        COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE, COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT,
    };
    use windows_core::{Interface, HSTRING};

    if cookies.is_empty() {
        return Ok(0);
    }

    let shell = app
        .get_webview("shell")
        .ok_or_else(|| "WebView-ul shell nu este disponibil.".to_string())?;

    let (tx, rx) = tokio::sync::oneshot::channel::<Result<usize, String>>();
    let tx_slot = Arc::new(Mutex::new(Some(tx)));

    let dispatch_res = shell.with_webview(move |platform_wv| unsafe {
        let finish = |res: Result<usize, String>| {
            if let Some(sender) = tx_slot.lock().ok().and_then(|mut g| g.take()) {
                let _ = sender.send(res);
            }
        };

        let Ok(core) = platform_wv.controller().CoreWebView2() else {
            finish(Err("CoreWebView2 indisponibil.".to_string()));
            return;
        };
        let Ok(core2) = core.cast::<ICoreWebView2_2>() else {
            finish(Err("ICoreWebView2_2 indisponibil.".to_string()));
            return;
        };
        let Ok(cookie_mgr) = core2.CookieManager() else {
            finish(Err("CookieManager indisponibil.".to_string()));
            return;
        };

        let mut restored = 0usize;
        for c in &cookies {
            let Ok(cookie) = cookie_mgr.CreateCookie(
                &HSTRING::from(c.name.as_str()),
                &HSTRING::from(c.value.as_str()),
                &HSTRING::from(c.domain.as_str()),
                &HSTRING::from(c.path.as_str()),
            ) else {
                continue;
            };
            let _ = cookie.SetIsHttpOnly(c.is_http_only);
            let _ = cookie.SetIsSecure(c.is_secure);
            let ss = match c.same_site {
                2 => COREWEBVIEW2_COOKIE_SAME_SITE_KIND_STRICT,
                1 => COREWEBVIEW2_COOKIE_SAME_SITE_KIND_LAX,
                _ => COREWEBVIEW2_COOKIE_SAME_SITE_KIND_NONE,
            };
            let _ = cookie.SetSameSite(ss);
            if !c.is_session && c.expires.is_finite() && c.expires > 0.0 {
                let _ = cookie.SetExpires(c.expires);
            }
            if cookie_mgr.AddOrUpdateCookie(&cookie).is_ok() {
                restored += 1;
            }
        }
        finish(Ok(restored));
    });

    if let Err(e) = dispatch_res {
        return Err(format!("Eroare with_webview la restaurarea cookie-urilor: {e}"));
    }

    let count = tokio::time::timeout(std::time::Duration::from_secs(10), rx)
        .await
        .map_err(|_| "Timeout la restaurarea cookie-urilor în WebView2.".to_string())?
        .map_err(|_| "Canal închis la restaurarea cookie-urilor.".to_string())??;

    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    Ok(count)
}

#[cfg(not(windows))]
pub async fn restore_cookies_via_shell(
    _app: &AppHandle,
    _cookies: Vec<ExportedCookie>,
) -> Result<usize, String> {
    Ok(0)
}

#[cfg(windows)]
pub async fn init_and_apply_download_folder(
    app: &AppHandle,
    custom_dir: Option<String>,
) -> Result<String, String> {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_13;
    use webview2_com::take_pwstr;
    use windows_core::{Interface, HSTRING, PWSTR};

    let shell = app
        .get_webview("shell")
        .ok_or_else(|| "WebView-ul shell nu este disponibil.".to_string())?;

    let (tx, rx) = tokio::sync::oneshot::channel::<Result<String, String>>();
    let tx_slot = Arc::new(Mutex::new(Some(tx)));

    let dispatch_res = shell.with_webview(move |platform_wv| unsafe {
        let finish = |res: Result<String, String>| {
            if let Some(sender) = tx_slot.lock().ok().and_then(|mut g| g.take()) {
                let _ = sender.send(res);
            }
        };

        let Ok(core) = platform_wv.controller().CoreWebView2() else {
            finish(Err("CoreWebView2 indisponibil.".to_string()));
            return;
        };
        let Ok(core13) = core.cast::<ICoreWebView2_13>() else {
            finish(Err("ICoreWebView2_13 indisponibil.".to_string()));
            return;
        };
        let Ok(profile) = core13.Profile() else {
            finish(Err("Profile WebView2 indisponibil.".to_string()));
            return;
        };

        let sys_default = SYSTEM_DEFAULT_DOWNLOAD_DIR
            .get_or_init(|| {
                let mut pwstr = PWSTR::null();
                if profile.DefaultDownloadFolderPath(&mut pwstr).is_ok() && !pwstr.is_null() {
                    take_pwstr(pwstr)
                } else {
                    String::new()
                }
            })
            .clone();

        let target = custom_dir
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty() && Path::new(d).is_dir())
            .map(|d| d.to_string())
            .unwrap_or(sys_default);

        if target.is_empty() {
            finish(Err("Nu pot determina folderul de descărcări.".to_string()));
            return;
        }

        if let Err(e) = profile.SetDefaultDownloadFolderPath(&HSTRING::from(target.as_str())) {
            finish(Err(format!("Nu pot seta folderul de descărcări: {e}")));
            return;
        }
        finish(Ok(target));
    });

    if let Err(e) = dispatch_res {
        return Err(format!("Eroare with_webview la folderul de descărcări: {e}"));
    }

    tokio::time::timeout(std::time::Duration::from_secs(5), rx)
        .await
        .map_err(|_| "Timeout la configurarea folderului de descărcări.".to_string())?
        .map_err(|_| "Canal închis la configurarea folderului de descărcări.".to_string())?
}

#[cfg(not(windows))]
pub async fn init_and_apply_download_folder(
    _app: &AppHandle,
    custom_dir: Option<String>,
) -> Result<String, String> {
    Ok(custom_dir.unwrap_or_default())
}

pub async fn get_effective_download_folder(app: &AppHandle) -> Result<String, String> {
    let custom_dir = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.download_dir.clone()
    };
    if let Some(dir) = custom_dir.filter(|d| Path::new(d).is_dir()) {
        return Ok(dir);
    }
    if let Some(sys) = SYSTEM_DEFAULT_DOWNLOAD_DIR.get() {
        if !sys.is_empty() {
            return Ok(sys.clone());
        }
    }
    init_and_apply_download_folder(app, None).await
}

pub fn set_telegram_variant(app: &AppHandle, variant: &str) -> Result<String, String> {
    let target_url = match variant {
        "a" | "A" => "https://web.telegram.org/a/".to_string(),
        "k" | "K" => "https://web.telegram.org/k/".to_string(),
        _ => return Err("Variantă Telegram invalidă (alege Web K sau Web A).".to_string()),
    };

    {
        let state = app.state::<AppState>();
        let mut guard = state.inner.lock().expect("AppState mutex poisoned");
        let svc = guard
            .config
            .service_mut("telegram")
            .ok_or_else(|| "Serviciul Telegram nu există în configurație.".to_string())?;
        svc.url = target_url.clone();
        config::save_config(app, &guard.config)?;
    }

    if let Some(wv) = app.get_webview(&service_webview_label("telegram")) {
        wake_webview2_surface(&wv);
        if let Ok(parsed) = Url::parse(&target_url) {
            if wv.navigate(parsed).is_err() {
                if let Ok(url_json) = serde_json::to_string(&target_url) {
                    let _ = wv.eval(format!("window.location.href = {url_json};"));
                }
            }
        }
    }

    emit_state(app);
    Ok(target_url)
}
