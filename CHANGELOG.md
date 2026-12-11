# Changelog

All notable changes to **CrisBox** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2026-12-11

### Added
- **Offline status pill** (`#topbar-offline-pill`) in the top bar that alerts users when Windows reports loss of network connectivity (`offline` / `online` events).
- Frontend Vitest unit test suites (`src/i18n.test.ts` and `src/icons.test.ts`) verifying EN/RO translation key parity and SVG icon rendering.
- GitHub Actions CI (`ci.yml`), CodeQL static analysis (`codeql.yml`), `deny.toml` license/advisory policy, and Gitleaks secret scanning, with all GitHub Actions pinned to full 40-character commit SHAs.

### Changed
- Improved keyboard and screen-reader accessibility: visible `:focus-visible` focus rings across buttons/inputs/services, `@media (prefers-reduced-motion: reduce)` support, and explicit `<label for="...">` / `aria-label` associations across Settings and Custom Service inputs.
- Moved per-service `IndexedDB` directory cleanup onto `tokio::task::spawn_blocking` so async `clear_service_cache` never blocks the Tokio runtime.
- Updated `scripts/build-clean-kit.mjs` to invoke `@tauri-apps/cli` directly via `process.execPath` (`shell: false`) instead of `npx` over `PATH`.
- Unified EN/RO localization dictionaries into a single paired lookup table (`src/i18n.ts`), eliminating code duplication.

### Security
- Updated `serde_json` to `1.0.157` (resolving advisory for deep JSON recursion/stack consumption) and cleared sensitive AES key buffers from memory using `zeroize`.
- Enforced strict Zip-Bomb size/entry bounds, path-traversal checks, and profile allowlisting during encrypted backup import (`backup.rs`).
- Added toast notification sanitization/rate-limiting (`notifications.rs`), strict `https:`/`http:` URL validation for custom services (`services.rs`), and symlink rejection checks (`webview_manager.rs`).
- Replaced zero-initialized salt/nonce/key stack arrays in `backup.rs` with direct RNG and `pbkdf2_hmac_array` outputs (0 open CodeQL security alerts).

### Fixed
- Kept Microsoft Outlook unauthenticated landing and sign-in redirects (`www.microsoft.com/*/outlook|signin|login|auth`, `go.microsoft.com/fwlink*`, `m365.cloud.microsoft`, `oauth.live.com`, `signup.live.com`) inside the CrisBox Outlook webview instead of opening the external browser.
- Navigated Outlook `target="_blank"` / `window.open` sign-in triggers in-place asynchronously (avoiding WebView2 `NewWindowRequested` re-entrancy stalls without needing a manual refresh).

## [0.1.0] - 2026-12-07

### Added
- Native Windows messaging & webmail aggregator built with Rust, Tauri v2, and Microsoft Edge WebView2.
- Built-in Chat services (WhatsApp, Discord, Telegram with **Web K / Web A** switcher, Messenger, Google Messages), Mail services (Gmail, Yahoo Mail, Outlook.com), and **Custom Services** (`+ Add custom service`) with automatic monogram icons.
- Extensible **English / Romanian** UI (`Auto (Windows)`, `English`, `Română`) across the shell UI, Windows System Tray menu/tooltip, sidebar context menus, and native file dialogs.
- Separate **Auto-Sleep** inactivity timers for **Chat** and **Mail**, manual Sleep/Wake, System Tray low-memory mode (`COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW`), and automatic renderer crash recovery with diagnostics logging (`diagnostics.log`).
- Dynamic Windows Taskbar overlay badge, dynamic System Tray badge/tooltip, and native Windows Toast notifications with click-to-focus.
- Visible **Topbar download tracker** (`ICoreWebView2_4::add_DownloadStarting`) with one-click file reveal and configurable **Downloads folder**.
- Per-service Mute, Zoom (50%–200%), navigation controls (`Back` / `Forward` / `Home` / `Reload`), Custom CSS/JS editor with toggleable UI cleanup presets (Messenger, Yahoo, Outlook), Disk usage inspector, and Global Cache Cleaner.
- Dual Export/Import for multi-PC transfer: Settings-only (`.json`) and passphrase-encrypted full session archive (`.crisbox`, **AES-256-GCM + PBKDF2-HMAC-SHA256**).
- Clean release build script (`npm run build:kit`) stripping debug symbols and remapping local filesystem paths (`--remap-path-prefix`).

### Fixed
- Opened external links reliably in the user's default Windows browser via native `ShellExecuteW` (with COM STA initialization) and capture-phase click / `window.open` interception, while tightening service URL routing.
- Cleared on-disk `IndexedDB` stores during full per-service session reset (`Reset session`) to resolve stuck unread indicators (such as WhatsApp Web phantom unread badges).

### Security
- Scoped Tauri capabilities strictly to the `"shell"` webview and enforced a strict Content Security Policy (CSP).
- Added external URL scheme allowlist (`http`, `https`, `mailto`, `tel`) and custom service URL validation during config normalization.
- Bound `CRISBOX_IPC:` origin service IDs in Rust and restricted automatic media/filesystem permission grants to built-in Chat services.
- Upgraded `zip` crate to `9.8.2` (`cargo audit`: 0 vulnerabilities; `npm audit`: 0 vulnerabilities).

[Unreleased]: https://github.com/blue1605/crisbox/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/blue1605/crisbox/releases/tag/v0.1.0
