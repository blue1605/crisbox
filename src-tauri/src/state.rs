use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::config::AppConfig;

pub const SIDEBAR_WIDTH: f64 = 64.0;
pub const TOPBAR_HEIGHT: f64 = 36.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStatus {
    Active,
    Loaded,
    Sleeping,
}

#[derive(Debug, Clone)]
pub struct ServiceRuntime {
    pub status: ServiceStatus,
    pub unread_count: u32,
    pub unread_dot: bool,
    pub last_active_epoch_secs: u64,
}

impl Default for ServiceRuntime {
    fn default() -> Self {
        Self {
            status: ServiceStatus::Sleeping,
            unread_count: 0,
            unread_dot: false,
            last_active_epoch_secs: now_epoch_secs(),
        }
    }
}

pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub struct AppState {
    pub inner: Mutex<AppStateInner>,
    pub is_quitting: AtomicBool,
}

pub struct AppStateInner {
    pub config: AppConfig,
    pub runtime: HashMap<String, ServiceRuntime>,
    pub overlay_open: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceRuntimeSnapshot {
    pub id: String,
    pub status: ServiceStatus,
    pub unread_count: u32,
    pub unread_dot: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShellSnapshot {
    pub config: AppConfig,
    pub runtime: Vec<ServiceRuntimeSnapshot>,
    pub total_unread: u32,
    pub any_unread_dot: bool,
    pub overlay_open: bool,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        let mut runtime = HashMap::new();
        for svc in &config.services {
            runtime.insert(svc.id.clone(), ServiceRuntime::default());
        }
        Self {
            inner: Mutex::new(AppStateInner {
                config,
                runtime,
                overlay_open: false,
            }),
            is_quitting: AtomicBool::new(false),
        }
    }

    pub fn snapshot(&self) -> ShellSnapshot {
        let guard = self.inner.lock().expect("AppState mutex poisoned");
        let mut total_unread = 0u32;
        let mut any_unread_dot = false;
        let runtime = guard
            .config
            .services
            .iter()
            .map(|svc| {
                let rt = guard.runtime.get(&svc.id).cloned().unwrap_or_default();
                if svc.enabled {
                    total_unread = total_unread.saturating_add(rt.unread_count);
                    if rt.unread_dot {
                        any_unread_dot = true;
                    }
                }
                ServiceRuntimeSnapshot {
                    id: svc.id.clone(),
                    status: rt.status,
                    unread_count: rt.unread_count,
                    unread_dot: rt.unread_dot,
                }
            })
            .collect();

        ShellSnapshot {
            config: guard.config.clone(),
            runtime,
            total_unread,
            any_unread_dot,
            overlay_open: guard.overlay_open,
        }
    }
}
