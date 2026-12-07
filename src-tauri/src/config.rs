use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use url::Url;

use crate::services::{find_service_def, ServiceCategory, DEFAULT_SERVICES};

fn default_true() -> bool {
    true
}

fn default_language() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub category: ServiceCategory,
    #[serde(default)]
    pub is_custom: bool,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub muted: bool,
    pub zoom: f64,
    pub prevent_hibernate: bool,
    #[serde(default)]
    pub auto_load_on_start: bool,
    #[serde(default, alias = "messenger_cleanup_enabled")]
    pub cleanup_preset_enabled: bool,
    pub custom_code_enabled: bool,
    pub custom_css: String,
    pub custom_js: String,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_service: String,
    pub auto_hibernate_minutes: u32,
    #[serde(default)]
    pub auto_hibernate_mail_minutes: u32,
    pub minimize_to_tray: bool,
    pub start_minimized_to_tray: bool,
    pub autostart_enabled: bool,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub download_dir: Option<String>,
    #[serde(default)]
    pub window_state: Option<WindowState>,
    pub services: Vec<ServiceConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let services = DEFAULT_SERVICES
            .iter()
            .map(|def| ServiceConfig {
                id: def.id.to_string(),
                name: def.name.to_string(),
                url: def.url.to_string(),
                category: def.category,
                is_custom: false,
                enabled: true,
                muted: false,
                zoom: 1.0,
                prevent_hibernate: false,
                auto_load_on_start: def.default_auto_load,
                cleanup_preset_enabled: def.has_cleanup_preset,
                custom_code_enabled: true,
                custom_css: String::new(),
                custom_js: String::new(),
                user_agent: def.default_user_agent.map(|s| s.to_string()),
            })
            .collect();

        Self {
            active_service: "whatsapp".to_string(),
            auto_hibernate_minutes: 0,
            auto_hibernate_mail_minutes: 0,
            minimize_to_tray: true,
            start_minimized_to_tray: false,
            autostart_enabled: false,
            language: "auto".to_string(),
            download_dir: None,
            window_state: None,
            services,
        }
    }
}

impl AppConfig {
    /// Ensures all default services exist and removes invalid active_service references.
    pub fn normalize(&mut self) {
        let defaults = AppConfig::default();
        for def_svc in defaults.services {
            if !self.services.iter().any(|s| s.id == def_svc.id) {
                self.services.push(def_svc);
            }
        }
        for svc in &mut self.services {
            svc.zoom = svc.zoom.clamp(0.5, 2.0);
            if svc.id == "messenger" && svc.url == "https://www.facebook.com/messages" {
                svc.url = "https://www.facebook.com/messages/t/".to_string();
            }
            if let Some(def) = find_service_def(&svc.id) {
                svc.category = def.category;
                svc.is_custom = false;
            } else {
                svc.is_custom = true;
            }
        }
        self.services.retain(|svc| {
            if !svc.is_custom {
                return true;
            }
            Url::parse(&svc.url)
                .map(|u| (u.scheme() == "http" || u.scheme() == "https") && u.host_str().is_some())
                .unwrap_or(false)
        });
        self.language = match self.language.trim().to_ascii_lowercase().as_str() {
            "en" => "en".to_string(),
            "ro" => "ro".to_string(),
            _ => "auto".to_string(),
        };
        self.download_dir = self
            .download_dir
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        if !self.services.iter().any(|s| s.enabled) {
            if let Some(first) = self.services.first_mut() {
                first.enabled = true;
            }
        }
        let active_is_valid = self
            .services
            .iter()
            .any(|s| s.enabled && s.id == self.active_service);
        if !active_is_valid {
            self.active_service = self
                .services
                .iter()
                .find(|s| s.enabled)
                .map(|s| s.id.clone())
                .unwrap_or_else(|| "whatsapp".to_string());
        }
    }

    pub fn service(&self, service_id: &str) -> Option<&ServiceConfig> {
        self.services.iter().find(|s| s.id == service_id)
    }

    pub fn service_mut(&mut self, service_id: &str) -> Option<&mut ServiceConfig> {
        self.services.iter_mut().find(|s| s.id == service_id)
    }

    /// Reorders services according to `ordered_ids`, ignoring duplicates or unknown IDs
    /// and appending any existing service not mentioned in `ordered_ids` at the end.
    pub fn reorder_services(&mut self, ordered_ids: &[String]) {
        let mut remaining = std::mem::take(&mut self.services);
        let mut reordered = Vec::with_capacity(remaining.len());

        for id in ordered_ids {
            if let Some(pos) = remaining.iter().position(|s| &s.id == id) {
                reordered.push(remaining.remove(pos));
            }
        }

        reordered.extend(remaining);
        self.services = reordered;
    }
}

pub fn config_file_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("Nu pot determina directorul de configurare: {e}"))?;
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Nu pot crea directorul de configurare: {e}"))?;
    Ok(dir.join("config.json"))
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    let Ok(path) = config_file_path(app) else {
        return AppConfig::default();
    };
    if !path.exists() {
        if let Some(app_data_root) = path.parent().and_then(|p| p.parent()) {
            let legacy_rustbox_cfg = app_data_root.join("com.rustbox.app").join("config.json");
            if legacy_rustbox_cfg.exists() {
                return migrate_legacy_rustbox_config(&legacy_rustbox_cfg, &path);
            }
        }
    }
    load_config_from_path(&path)
}

pub fn migrate_legacy_rustbox_config(legacy_path: &Path, new_path: &Path) -> AppConfig {
    let mut cfg = load_config_from_path(legacy_path);
    if cfg.auto_hibernate_minutes == 30 {
        cfg.auto_hibernate_minutes = 0;
    }
    for svc in &mut cfg.services {
        svc.auto_load_on_start = true;
    }
    let _ = save_config_to_path(new_path, &cfg);
    cfg
}

pub fn load_config_from_path(path: &Path) -> AppConfig {
    if !path.exists() {
        let cfg = AppConfig::default();
        let _ = save_config_to_path(path, &cfg);
        return cfg;
    }

    match fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<AppConfig>(&raw) {
            Ok(mut cfg) => {
                cfg.normalize();
                cfg
            }
            Err(_) => AppConfig::default(),
        },
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_file_path(app)?;
    save_config_to_path(&path, config)
}

pub fn save_config_to_path(path: &Path, config: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Nu pot crea directorul părinte: {e}"))?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Eroare la serializarea configurației: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Eroare la scrierea config.json.tmp: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Eroare la salvarea config.json: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorders_services_safely_with_duplicates_and_partials() {
        let mut cfg = AppConfig::default();
        let ordered = vec![
            "whatsapp".to_string(),
            "telegram".to_string(),
            "whatsapp".to_string(),
            "unknown".to_string(),
            "messages".to_string(),
        ];
        cfg.reorder_services(&ordered);
        let ids: Vec<&str> = cfg.services.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "whatsapp",
                "telegram",
                "messages",
                "messenger",
                "discord",
                "gmail",
                "yahoo",
                "outlook"
            ]
        );
    }

    #[test]
    fn migrates_legacy_config_without_losing_order_or_settings() {
        let legacy_json = r#"{
          "active_service": "messenger",
          "auto_hibernate_minutes": 15,
          "minimize_to_tray": true,
          "start_minimized_to_tray": false,
          "autostart_enabled": false,
          "services": [
            {
              "id": "whatsapp",
              "name": "WhatsApp",
              "url": "https://web.whatsapp.com",
              "muted": true,
              "zoom": 1.2,
              "prevent_hibernate": true,
              "messenger_cleanup_enabled": false,
              "custom_code_enabled": true,
              "custom_css": "",
              "custom_js": "",
              "user_agent": null
            },
            {
              "id": "messenger",
              "name": "Messenger",
              "url": "https://www.facebook.com/messages",
              "muted": false,
              "zoom": 1.0,
              "prevent_hibernate": false,
              "messenger_cleanup_enabled": true,
              "custom_code_enabled": true,
              "custom_css": "",
              "custom_js": "",
              "user_agent": null
            }
          ]
        }"#;

        let mut cfg: AppConfig = serde_json::from_str(legacy_json).unwrap();
        cfg.normalize();

        assert!(cfg.window_state.is_none());
        assert!(cfg.download_dir.is_none());
        assert_eq!(cfg.services[0].id, "whatsapp");
        assert!(cfg.services[0].enabled);
        assert!(cfg.services[0].muted);
        assert!(!cfg.services[0].auto_load_on_start);
        assert!(cfg.service("messenger").unwrap().cleanup_preset_enabled);
        assert_eq!(
            cfg.service("messenger").unwrap().url,
            "https://www.facebook.com/messages/t/"
        );
        assert_eq!(cfg.services.len(), 8);
        assert_eq!(cfg.auto_hibernate_mail_minutes, 0);
        assert!(!cfg.services[0].is_custom);
        assert_eq!(cfg.service("gmail").unwrap().category, ServiceCategory::Mail);
        assert!(!cfg.service("gmail").unwrap().auto_load_on_start);
        assert!(cfg.service("yahoo").unwrap().cleanup_preset_enabled);
        assert!(cfg.service("outlook").unwrap().cleanup_preset_enabled);
    }

    #[test]
    fn preserves_custom_services_and_mail_hibernate_setting() {
        let mut cfg = AppConfig {
            auto_hibernate_minutes: 30,
            auto_hibernate_mail_minutes: 10,
            ..Default::default()
        };
        cfg.services.push(ServiceConfig {
            id: "custom-proton".to_string(),
            name: "Proton Mail".to_string(),
            url: "https://mail.proton.me".to_string(),
            category: ServiceCategory::Mail,
            is_custom: false,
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
        cfg.normalize();

        assert_eq!(cfg.auto_hibernate_mail_minutes, 10);
        let custom = cfg.service("custom-proton").unwrap();
        assert!(custom.is_custom);
        assert_eq!(custom.category, ServiceCategory::Mail);
        assert!(!cfg.service("whatsapp").unwrap().is_custom);
    }

    #[test]
    fn normalize_drops_custom_services_with_unsafe_schemes() {
        let mut cfg = AppConfig::default();
        for (id, url) in [
            ("custom-xss", "javascript:alert(1)"),
            ("custom-file", "file:///etc/passwd"),
            ("custom-valid", "https://mail.proton.me/u/0/inbox"),
        ] {
            cfg.services.push(ServiceConfig {
                id: id.to_string(),
                name: id.to_string(),
                url: url.to_string(),
                category: ServiceCategory::Mail,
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
        }
        cfg.normalize();

        assert!(cfg.service("custom-xss").is_none());
        assert!(cfg.service("custom-file").is_none());
        assert!(cfg.service("custom-valid").is_some());
    }

    #[test]
    fn normalize_preserves_telegram_web_a_variant() {
        let mut cfg = AppConfig::default();
        cfg.service_mut("telegram").unwrap().url = "https://web.telegram.org/a/".to_string();
        cfg.normalize();
        assert_eq!(
            cfg.service("telegram").unwrap().url,
            "https://web.telegram.org/a/"
        );
    }

    #[test]
    fn defaults_and_migrates_from_legacy_rustbox_config() {
        let def = AppConfig::default();
        assert_eq!(def.auto_hibernate_minutes, 0);
        assert_eq!(def.services.len(), 8);
        assert!(def
            .services
            .iter()
            .filter(|s| s.category == ServiceCategory::Chat)
            .all(|s| s.auto_load_on_start));
        assert!(def
            .services
            .iter()
            .filter(|s| s.category == ServiceCategory::Mail)
            .all(|s| !s.auto_load_on_start));

        let temp_dir = std::env::temp_dir().join("crisbox_test_migrate");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let legacy_path = temp_dir.join("old_config.json");
        let new_path = temp_dir.join("new_config.json");

        let mut old = AppConfig {
            auto_hibernate_minutes: 30,
            ..Default::default()
        };
        for svc in &mut old.services {
            svc.auto_load_on_start = false;
        }
        old.reorder_services(&["messenger".into(), "whatsapp".into()]);
        save_config_to_path(&legacy_path, &old).unwrap();

        let migrated = migrate_legacy_rustbox_config(&legacy_path, &new_path);
        assert_eq!(migrated.auto_hibernate_minutes, 0);
        assert!(migrated.services.iter().all(|s| s.auto_load_on_start));
        assert_eq!(migrated.services[0].id, "messenger");
        assert!(new_path.exists());
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn normalizes_language_setting() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.language, "auto");

        cfg.language = " EN ".to_string();
        cfg.normalize();
        assert_eq!(cfg.language, "en");

        cfg.language = "Ro".to_string();
        cfg.normalize();
        assert_eq!(cfg.language, "ro");

        cfg.language = "fr".to_string();
        cfg.normalize();
        assert_eq!(cfg.language, "auto");
    }
}
