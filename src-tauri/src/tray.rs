use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::i18n::{self, Lang};
use crate::state::AppState;
use crate::webview_manager;

const ICON_SIZE: u32 = 32;

const BASE_ICON_BYTES: &[u8] = include_bytes!("../icons/32x32.png");

fn load_base_rgba() -> Vec<u8> {
    if let Ok(img) = Image::from_bytes(BASE_ICON_BYTES) {
        if img.width() == ICON_SIZE && img.height() == ICON_SIZE {
            return img.rgba().to_vec();
        }
    }
    // Fallback solid icon if decode ever fails
    [24, 28, 42, 255].repeat((ICON_SIZE * ICON_SIZE) as usize)
}

fn blend_px(buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, alpha: f32) {
    if x < 0 || y < 0 || x >= ICON_SIZE as i32 || y >= ICON_SIZE as i32 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let idx = ((y as u32 * ICON_SIZE + x as u32) * 4) as usize;
    let da = buf[idx + 3] as f32 / 255.0;
    let out_a = a + da * (1.0 - a);
    if out_a <= 0.0 {
        return;
    }
    buf[idx] = ((r as f32 * a + buf[idx] as f32 * da * (1.0 - a)) / out_a).round() as u8;
    buf[idx + 1] = ((g as f32 * a + buf[idx + 1] as f32 * da * (1.0 - a)) / out_a).round() as u8;
    buf[idx + 2] = ((b as f32 * a + buf[idx + 2] as f32 * da * (1.0 - a)) / out_a).round() as u8;
    buf[idx + 3] = (out_a * 255.0).round() as u8;
}

const FONT_3X5: [[u8; 5]; 11] = [
    [0b111, 0b101, 0b101, 0b101, 0b111], // 0
    [0b010, 0b110, 0b010, 0b010, 0b111], // 1
    [0b111, 0b001, 0b111, 0b100, 0b111], // 2
    [0b111, 0b001, 0b111, 0b001, 0b111], // 3
    [0b101, 0b101, 0b111, 0b001, 0b001], // 4
    [0b111, 0b100, 0b111, 0b001, 0b111], // 5
    [0b111, 0b100, 0b111, 0b101, 0b111], // 6
    [0b111, 0b001, 0b001, 0b010, 0b010], // 7
    [0b111, 0b101, 0b111, 0b101, 0b111], // 8
    [0b111, 0b101, 0b111, 0b001, 0b111], // 9
    [0b000, 0b010, 0b111, 0b010, 0b000], // + (10)
];

fn draw_glyph(buf: &mut [u8], glyph_idx: usize, ox: i32, oy: i32) {
    let rows = FONT_3X5[glyph_idx];
    for (dy, row) in rows.iter().enumerate() {
        for dx in 0..3 {
            if (row >> (2 - dx)) & 1 == 1 {
                blend_px(buf, ox + dx, oy + dy as i32, 255, 255, 255, 1.0);
            }
        }
    }
}

/// Renders a 32x32 RGBA system tray icon with an optional unread count badge or dot.
pub fn render_tray_icon_rgba(unread_total: u32, has_dot: bool) -> Vec<u8> {
    let mut rgba = load_base_rgba();
    if unread_total == 0 && !has_dot {
        return rgba;
    }

    if unread_total == 0 && has_dot {
        let cx = 25.0_f32;
        let cy = 25.0_f32;
        let r_outer = 5.5_f32;
        let r_inner = 4.2_f32;
        for y in 18..32 {
            for x in 18..32 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                if d <= r_outer {
                    if d <= r_inner {
                        blend_px(&mut rgba, x, y, 239, 68, 68, 1.0);
                    } else {
                        let a = (r_outer - d).clamp(0.0, 1.0);
                        blend_px(&mut rgba, x, y, 20, 24, 38, a);
                    }
                }
            }
        }
        return rgba;
    }

    let glyphs: Vec<usize> = if unread_total > 99 {
        vec![9, 9, 10]
    } else if unread_total >= 10 {
        vec![(unread_total / 10) as usize, (unread_total % 10) as usize]
    } else {
        vec![unread_total as usize]
    };

    let text_w = (glyphs.len() as i32) * 4 - 1;
    let badge_w = (text_w + 5).max(11);
    let badge_h = 11;
    let x1 = ICON_SIZE as i32 - 1;
    let y1 = ICON_SIZE as i32 - 1;
    let x0 = x1 - badge_w;
    let y0 = y1 - badge_h;

    for y in (y0 - 1)..=31 {
        for x in (x0 - 1)..=31 {
            let cx = x0 as f32 + badge_w as f32 / 2.0;
            let cy = y0 as f32 + badge_h as f32 / 2.0;
            let hw = badge_w as f32 / 2.0 - 4.5;
            let hh = badge_h as f32 / 2.0 - 4.5;
            let dx = ((x as f32 + 0.5 - cx).abs() - hw).max(0.0);
            let dy = ((y as f32 + 0.5 - cy).abs() - hh).max(0.0);
            let dist = (dx * dx + dy * dy).sqrt() - 4.5;
            if dist <= 1.2 {
                if dist <= 0.0 {
                    blend_px(&mut rgba, x, y, 239, 68, 68, 1.0);
                } else {
                    blend_px(&mut rgba, x, y, 16, 18, 28, (1.2 - dist).clamp(0.0, 1.0));
                }
            }
        }
    }

    let start_x = x0 + (badge_w - text_w) / 2;
    let start_y = y0 + (badge_h - 5) / 2;
    for (i, g) in glyphs.iter().enumerate() {
        draw_glyph(&mut rgba, *g, start_x + (i as i32) * 4, start_y);
    }

    rgba
}

pub fn render_tray_icon(unread_total: u32, has_dot: bool) -> Image<'static> {
    let rgba = render_tray_icon_rgba(unread_total, has_dot);
    Image::new_owned(rgba, ICON_SIZE, ICON_SIZE)
}

fn draw_glyph_scaled(buf: &mut [u8], glyph_idx: usize, ox: i32, oy: i32, scale: i32) {
    let rows = FONT_3X5[glyph_idx];
    for (dy, row) in rows.iter().enumerate() {
        for dx in 0..3 {
            if (row >> (2 - dx)) & 1 == 1 {
                for sy in 0..scale {
                    for sx in 0..scale {
                        blend_px(
                            buf,
                            ox + dx * scale + sx,
                            oy + (dy as i32) * scale + sy,
                            255,
                            255,
                            255,
                            1.0,
                        );
                    }
                }
            }
        }
    }
}

/// Renders a 32x32 transparent RGBA badge for the Windows taskbar overlay icon.
pub fn render_taskbar_overlay_rgba(unread_total: u32, has_dot: bool) -> Option<Vec<u8>> {
    if unread_total == 0 && !has_dot {
        return None;
    }

    let mut rgba = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    let cx = 16.0_f32;
    let cy = 16.0_f32;
    let r_outer = 15.0_f32;
    let r_inner = 13.0_f32;

    for y in 0..ICON_SIZE as i32 {
        for x in 0..ICON_SIZE as i32 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            if d <= r_outer {
                if d <= r_inner {
                    blend_px(&mut rgba, x, y, 239, 68, 68, 1.0);
                } else {
                    let a = (r_outer - d).clamp(0.0, 1.0);
                    blend_px(&mut rgba, x, y, 255, 255, 255, a * 0.9);
                }
            }
        }
    }

    if unread_total > 0 {
        let glyphs: Vec<usize> = if unread_total > 99 {
            vec![9, 9, 10]
        } else if unread_total >= 10 {
            vec![(unread_total / 10) as usize, (unread_total % 10) as usize]
        } else {
            vec![unread_total as usize]
        };

        let scale = if glyphs.len() == 1 { 3 } else { 2 };
        let char_w = 3 * scale;
        let char_h = 5 * scale;
        let gap = scale;
        let total_w = (glyphs.len() as i32) * char_w + ((glyphs.len() as i32) - 1) * gap;
        let start_x = ((ICON_SIZE as i32) - total_w) / 2;
        let start_y = ((ICON_SIZE as i32) - char_h) / 2;

        for (i, g) in glyphs.iter().enumerate() {
            draw_glyph_scaled(&mut rgba, *g, start_x + (i as i32) * (char_w + gap), start_y, scale);
        }
    }

    Some(rgba)
}

pub fn render_taskbar_overlay_icon(unread_total: u32, has_dot: bool) -> Option<Image<'static>> {
    render_taskbar_overlay_rgba(unread_total, has_dot)
        .map(|rgba| Image::new_owned(rgba, ICON_SIZE, ICON_SIZE))
}

fn build_tray_menu(app: &AppHandle, lang: Lang) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    MenuBuilder::new(app)
        .item(&MenuItemBuilder::with_id("tray:show", i18n::tray_open(lang)).build(app)?)
        .item(
            &MenuItemBuilder::with_id("tray:sleep_inactive", i18n::tray_sleep_inactive(lang))
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("tray:quit", i18n::tray_quit(lang)).build(app)?)
        .build()
}

pub fn refresh_tray_menu(app: &AppHandle) {
    let lang_setting = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.language.clone()
    };
    let lang = i18n::resolve_lang(&lang_setting);
    if let Some(tray) = app.tray_by_id("main-tray") {
        if let Ok(menu) = build_tray_menu(app, lang) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let lang_setting = {
        let state = app.state::<AppState>();
        let guard = state.inner.lock().expect("AppState mutex poisoned");
        guard.config.language.clone()
    };
    let lang = i18n::resolve_lang(&lang_setting);
    let menu = build_tray_menu(app, lang)?;

    TrayIconBuilder::with_id("main-tray")
        .icon(render_tray_icon(0, false))
        .tooltip(i18n::tray_tooltip_all_read(lang))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle().clone();
                if let Some(win) = app.get_window("main") {
                    let visible = win.is_visible().unwrap_or(false);
                    let minimized = win.is_minimized().unwrap_or(false);
                    let focused = win.is_focused().unwrap_or(false);
                    if visible && !minimized && focused {
                        let _ = win.hide();
                        webview_manager::set_all_services_memory_low(&app);
                    } else {
                        let _ = win.show();
                        let _ = win.unminimize();
                        let _ = win.set_focus();
                        webview_manager::restore_active_service_memory_normal(&app);
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}

pub fn update_tray_and_title(app: &AppHandle) {
    let snapshot = app.state::<AppState>().snapshot();

    if let Some(win) = app.get_window("main") {
        let title = if snapshot.total_unread > 0 {
            format!("({}) CrisBox", snapshot.total_unread)
        } else if snapshot.any_unread_dot {
            "• CrisBox".to_string()
        } else {
            "CrisBox".to_string()
        };
        let _ = win.set_title(&title);
        #[cfg(windows)]
        {
            let overlay = render_taskbar_overlay_icon(snapshot.total_unread, snapshot.any_unread_dot);
            let _ = win.set_overlay_icon(overlay);
        }
    }

    if let Some(tray) = app.tray_by_id("main-tray") {
        let icon = render_tray_icon(snapshot.total_unread, snapshot.any_unread_dot);
        let _ = tray.set_icon(Some(icon));

        let mut parts = Vec::new();
        for svc in snapshot.config.services.iter().filter(|s| s.enabled) {
            if let Some(rt) = snapshot.runtime.iter().find(|r| r.id == svc.id) {
                if rt.unread_count > 0 {
                    parts.push(format!("{}: {}", svc.name, rt.unread_count));
                } else if rt.unread_dot {
                    parts.push(format!("{}: •", svc.name));
                }
            }
        }

        let lang = i18n::resolve_lang(&snapshot.config.language);
        let tooltip = if snapshot.total_unread > 0 {
            i18n::tray_tooltip_unread(lang, snapshot.total_unread, &parts.join(", "))
        } else if !parts.is_empty() {
            i18n::tray_tooltip_new(lang, &parts.join(", "))
        } else {
            i18n::tray_tooltip_all_read(lang).to_string()
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_exact_32x32_rgba_buffers() {
        for (count, dot) in [(0, false), (0, true), (5, false), (42, false), (120, false)] {
            let buf = render_tray_icon_rgba(count, dot);
            assert_eq!(buf.len(), (ICON_SIZE * ICON_SIZE * 4) as usize);
        }
    }

    #[test]
    fn renders_taskbar_overlay_rgba_buffers() {
        assert!(render_taskbar_overlay_rgba(0, false).is_none());
        for (count, dot) in [(0, true), (5, false), (42, false), (150, false)] {
            let buf = render_taskbar_overlay_rgba(count, dot).expect("overlay expected");
            assert_eq!(buf.len(), (ICON_SIZE * ICON_SIZE * 4) as usize);
        }
    }
}
