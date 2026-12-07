#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ro,
}

#[cfg(windows)]
pub fn detect_system_lang() -> Lang {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    let primary = lang_id & 0x03FF;
    // LANG_ROMANIAN = 0x18
    if primary == 0x18 {
        Lang::Ro
    } else {
        Lang::En
    }
}

#[cfg(not(windows))]
pub fn detect_system_lang() -> Lang {
    let val = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    if val.starts_with("ro") {
        Lang::Ro
    } else {
        Lang::En
    }
}

pub fn resolve_lang(setting: &str) -> Lang {
    match setting.trim().to_ascii_lowercase().as_str() {
        "ro" => Lang::Ro,
        "en" => Lang::En,
        _ => detect_system_lang(),
    }
}

pub fn tray_open(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Open CrisBox",
        Lang::Ro => "Deschide CrisBox",
    }
}

pub fn tray_sleep_inactive(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Sleep inactive services",
        Lang::Ro => "Hibernează serviciile inactive",
    }
}

pub fn tray_quit(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Quit completely",
        Lang::Ro => "Ieșire completă",
    }
}

pub fn tray_tooltip_all_read(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "CrisBox — All caught up",
        Lang::Ro => "CrisBox — Toate mesajele citite",
    }
}

pub fn tray_tooltip_unread(lang: Lang, count: u32, details: &str) -> String {
    match lang {
        Lang::En => format!("CrisBox — {count} unread messages ({details})"),
        Lang::Ro => format!("CrisBox — {count} mesaje necitite ({details})"),
    }
}

pub fn tray_tooltip_new(lang: Lang, details: &str) -> String {
    match lang {
        Lang::En => format!("CrisBox — New messages ({details})"),
        Lang::Ro => format!("CrisBox — Mesaje noi ({details})"),
    }
}

pub fn ctx_open(lang: Lang, name: &str) -> String {
    match lang {
        Lang::En => format!("Open {name}"),
        Lang::Ro => format!("Deschide {name}"),
    }
}

pub fn ctx_reload(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Reload",
        Lang::Ro => "Reîncarcă",
    }
}

pub fn ctx_wake(lang: Lang, name: &str) -> String {
    match lang {
        Lang::En => format!("Wake {name}"),
        Lang::Ro => format!("Trezește {name}"),
    }
}

pub fn ctx_sleep(lang: Lang, name: &str) -> String {
    match lang {
        Lang::En => format!("Put {name} to Sleep"),
        Lang::Ro => format!("Hibernează {name} (Sleep)"),
    }
}

pub fn ctx_unmute(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Enable sound & notifications",
        Lang::Ro => "Activează sunet & notificări",
    }
}

pub fn ctx_mute(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Mute",
        Lang::Ro => "Pune pe Mut",
    }
}

pub fn ctx_allow_auto_sleep(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Allow auto-sleep",
        Lang::Ro => "Permite hibernarea automată",
    }
}

pub fn ctx_prevent_auto_sleep(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Keep awake (disable auto-sleep)",
        Lang::Ro => "Nu hiberna automat",
    }
}

pub fn ctx_edit_custom_code(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Edit Custom CSS / JS...",
        Lang::Ro => "Editează Custom CSS / JS...",
    }
}

pub fn ctx_clear_cache(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Clear cache (keep login)",
        Lang::Ro => "Curăță cache (păstrează login)",
    }
}

pub fn ctx_tg_switch_k(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Switch to Telegram Web K",
        Lang::Ro => "Comută pe Telegram Web K",
    }
}

pub fn ctx_tg_switch_a(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Switch to Telegram Web A",
        Lang::Ro => "Comută pe Telegram Web A",
    }
}

pub fn ctx_open_external(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Open URL in browser",
        Lang::Ro => "Deschide URL în browser",
    }
}

pub fn dlg_pick_download_dir(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Choose CrisBox downloads folder",
        Lang::Ro => "Alege folderul de descărcări CrisBox",
    }
}

pub fn dlg_export_settings(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Export CrisBox settings",
        Lang::Ro => "Exportă setări CrisBox",
    }
}

pub fn dlg_import_settings(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Import CrisBox settings",
        Lang::Ro => "Importă setări CrisBox",
    }
}

pub fn dlg_export_full(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Full backup with sessions (.crisbox)",
        Lang::Ro => "Export complet cu sesiuni (.crisbox)",
    }
}

pub fn dlg_import_full(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Import full backup with sessions (.crisbox)",
        Lang::Ro => "Import complet cu sesiuni (.crisbox)",
    }
}
