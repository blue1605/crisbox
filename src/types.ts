export type ServiceStatus = 'active' | 'loaded' | 'sleeping';
export type ServiceCategory = 'chat' | 'mail';
export type LanguageSetting = 'auto' | 'en' | 'ro';

export interface WindowState {
  x: number;
  y: number;
  width: number;
  height: number;
  maximized: boolean;
}

export interface ServiceConfig {
  id: string;
  name: string;
  url: string;
  category: ServiceCategory;
  is_custom: boolean;
  enabled: boolean;
  muted: boolean;
  zoom: number;
  prevent_hibernate: boolean;
  auto_load_on_start: boolean;
  cleanup_preset_enabled: boolean;
  custom_code_enabled: boolean;
  custom_css: string;
  custom_js: string;
  user_agent: string | null;
}

export interface AppConfig {
  active_service: string;
  auto_hibernate_minutes: number;
  auto_hibernate_mail_minutes: number;
  minimize_to_tray: boolean;
  start_minimized_to_tray: boolean;
  autostart_enabled: boolean;
  language?: LanguageSetting;
  download_dir?: string | null;
  window_state?: WindowState | null;
  services: ServiceConfig[];
}

export interface ServiceRuntimeSnapshot {
  id: string;
  status: ServiceStatus;
  unread_count: number;
  unread_dot: boolean;
}

export interface ShellSnapshot {
  config: AppConfig;
  runtime: ServiceRuntimeSnapshot[];
  total_unread: number;
  any_unread_dot: boolean;
  overlay_open: boolean;
}

export interface StorageStats {
  shared_profile_bytes: number;
  cache_bytes: number;
  legacy_rustbox_bytes: number;
  legacy_empty_bak_bytes: number;
}

export interface BackupExportResult {
  path: string;
  cookie_count: number;
  file_count: number;
  size_bytes: number;
}

export interface BackupImportResult {
  cookie_count: number;
  service_count: number;
  restarting: boolean;
}

export interface DownloadUpdatedEvent {
  service_id: string;
  filename: string;
  path: string;
  state: 'started' | 'completed' | 'interrupted';
}
