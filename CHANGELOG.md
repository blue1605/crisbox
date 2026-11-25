# Changelog

All notable changes to **CrisBox** are documented in this file.

## [0.1.0] - 2026-11-25

### Added
- Native Windows messaging & webmail aggregator built with Rust, Tauri v2, and WebView2.
- Built-in Chat services (WhatsApp, Discord, Telegram, Messenger, Google Messages) and Mail services (Gmail, Yahoo Mail, Outlook.com) with shared profile authentication.
- Custom Services support (`+ Adaugă serviciu custom`) with automatic monogram icons, dynamic same-domain/OAuth routing, and removal controls.
- Separate **Auto-Sleep** inactivity timers for **Chat** and **Mail**, manual Sleep/Wake, tray low-memory mode, and automatic renderer crash recovery.
- Dynamic Windows Taskbar overlay badge, dynamic System Tray badge/tooltip, and native Windows Toast notifications with click-to-focus.
- Per-service Mute, Zoom (50%–200%), navigation controls, and Custom CSS/JS editor with toggleable UI cleanup presets (Messenger, Yahoo, Outlook).
- Download starting toast feedback (`ICoreWebView2_4::add_DownloadStarting`) with one-click folder reveal.
- Disk storage usage inspector and Global Cache Cleaner (preserving logins and cookies).
- Dual Export/Import for multi-PC transfer: Settings-only (`.json`) and passphrase-encrypted full session archive (`.crisbox`, AES-256-GCM + PBKDF2-HMAC-SHA256).

### Security
- Scoped Tauri capabilities strictly to the `"shell"` webview and configured a strict CSP.
- Added external URL scheme allowlist (`http`, `https`, `mailto`, `tel`) and custom service URL validation during config normalization.
- Bound `CRISBOX_IPC:` origin service IDs in Rust and restricted automatic media/filesystem permission grants to built-in Chat services.
- Upgraded `zip` crate to `9.8.2` (`cargo audit`: 0 vulnerabilities; `npm audit`: 0 vulnerabilities).
