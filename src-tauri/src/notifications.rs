use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::webview_manager;

static RECENT_TOASTS: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
static SERVICE_RATE_WINDOW: OnceLock<Mutex<HashMap<String, Vec<Instant>>>> = OnceLock::new();

const MAX_TOAST_MAP_ENTRIES: usize = 64;
const MAX_TOASTS_PER_SERVICE_WINDOW: usize = 5;

fn sanitize_toast_text(raw: &str, max_chars: usize) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= max_chars {
        collapsed
    } else {
        let mut truncated: String = collapsed.chars().take(max_chars.saturating_sub(1)).collect();
        truncated.push('…');
        truncated
    }
}

fn check_service_rate_limit(service_id: &str) -> bool {
    let lock = SERVICE_RATE_WINDOW.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = lock.lock().expect("SERVICE_RATE_WINDOW mutex poisoned");
    let now = Instant::now();
    let entries = guard.entry(service_id.to_string()).or_default();
    entries.retain(|ts| now.duration_since(*ts) < Duration::from_secs(5));
    if entries.len() >= MAX_TOASTS_PER_SERVICE_WINDOW {
        return false;
    }
    entries.push(now);
    true
}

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
    if guard.len() >= MAX_TOAST_MAP_ENTRIES {
        guard.clear();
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
    let clean_title = sanitize_toast_text(title, 120);
    let clean_body = sanitize_toast_text(body, 300);
    let clean_name = sanitize_toast_text(service_name, 60);
    let dedup_key = format!("{service_id}|{clean_title}|{clean_body}");
    if should_dedup(&dedup_key) || !check_service_rate_limit(service_id) {
        return;
    }

    #[cfg(windows)]
    {
        use tauri_winrt_notification::Toast;

        let display_title = if clean_title.is_empty() {
            clean_name
        } else if clean_title
            .to_ascii_lowercase()
            .contains(&clean_name.to_ascii_lowercase())
        {
            clean_title
        } else {
            format!("{clean_name} — {clean_title}")
        };
        let display_body = clean_body;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_and_bounds_toast_text() {
        assert_eq!(
            sanitize_toast_text("  Hello\0\r\n\tWorld  ", 50),
            "Hello World"
        );
        let long = "a".repeat(200);
        let out = sanitize_toast_text(&long, 20);
        assert_eq!(out.chars().count(), 20);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn rate_limits_flooding_per_service() {
        for _ in 0..MAX_TOASTS_PER_SERVICE_WINDOW {
            assert!(check_service_rate_limit("test-spam-svc"));
        }
        assert!(!check_service_rate_limit("test-spam-svc"));
    }
}
