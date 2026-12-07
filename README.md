# CrisBox

[![Release](https://img.shields.io/github/v/release/blue1605/crisbox?color=f97316&label=Release)](https://github.com/blue1605/crisbox/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078d4)](https://github.com/blue1605/crisbox/releases/latest)
[![Built With](https://img.shields.io/badge/Built%20with-Rust%20%2B%20Tauri%20v2%20%2B%20WebView2-1f2937)](src-tauri/Cargo.toml)
[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](LICENSE)
[![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-Support-FFDD00?logo=buy-me-a-coffee&logoColor=000)](https://buymeacoffee.com/blue1605)
[![GitHub Sponsors](https://img.shields.io/badge/GitHub%20Sponsors-blue1605-ea4aaa?logo=github-sponsors)](https://github.com/sponsors/blue1605)

**CrisBox** is a fast, lightweight, native Windows desktop aggregator for messaging and webmail services built with **Rust**, **Tauri v2**, and **Microsoft Edge WebView2**.

It is designed as a lean, ad-free, zero-paywall alternative to Electron-based multi-messenger wrappers. By sharing a single native WebView2 runtime profile and supporting per-service and category-aware hibernation, CrisBox keeps RAM usage significantly lower while keeping your chat accounts responsive.

*(Available in **English** and **Română** — automatically follows your Windows display language or can be switched anytime in Settings.)*

---

## Download (Windows x64)

Download the latest build directly from [**GitHub Releases**](https://github.com/blue1605/crisbox/releases/latest):

- **Installer (`CrisBox_0.1.0_x64-setup.exe`, ~2.6 MB)** — standard Windows per-user setup with Start Menu / Desktop shortcut support.
- **Portable (`crisbox.exe`, ~12.8 MB)** — single standalone executable; no installation required.

> [!NOTE]
> **Windows SmartScreen notice:** Because CrisBox is an independent open-source project without a paid EV code-signing certificate, Windows SmartScreen may show *"Windows protected your PC"* on the first launch. Click **More info → Run anyway**, verify the **SHA-256 checksums** listed on the [Release page](https://github.com/blue1605/crisbox/releases/latest), or inspect and compile the binary yourself from source (`npm run build:kit`).

---

## Screenshots

| Service Workspace, Live Download Pill & Sleep Card | Settings, Language Selector & Backup |
| --- | --- |
| ![CrisBox Shell](docs/screenshot-shell.png) | ![CrisBox Settings](docs/screenshot-settings.png) |

---

## Built-in Services & Custom Apps

### Chat (`auto_load_on_start: true` by default)
- **WhatsApp** (`https://web.whatsapp.com`)
- **Discord** (`https://discord.com/app`)
- **Telegram** (`https://web.telegram.org/k/` or switchable to `/a/` for Web A)
- **Messenger** (`https://www.facebook.com/messages/t/`)
- **Google Messages** (`https://messages.google.com/web`)

### Mail (`auto_load_on_start: false` by default)
- **Gmail** (`https://mail.google.com/mail/u/0/`)
- **Yahoo Mail** (`https://mail.yahoo.com/`)
- **Outlook** (`https://outlook.live.com/mail/0/`)

### Custom Services
- Add any web app (such as a second Gmail `/mail/u/1/`, Proton Mail, Slack, Microsoft Teams, ChatGPT, etc.) under **Settings → Services → + Add custom service**, choosing **Chat** or **Mail** categorization.

---

## Key Features

- **Low-RAM Native Architecture:**
  - Single shared WebView2 profile (`webview-shared`) for fast cross-service Google authentication and reduced Chromium overhead.
  - Separate **Auto-Sleep** inactivity timers for **Chat** and **Mail** so heavy webmail tabs hibernate after inactivity while chat apps stay alive for instant notifications.
  - Manual **Sleep / Wake** per service, **Sleep all inactive**, and Windows **Tray low-memory mode** (`COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW`).
  - Automatic renderer crash/unresponsive recovery (`ProcessFailedEventHandler`) with safe diagnostics logging.
- **Notifications & Unread Badges:**
  - Live unread counts and indicators across the sidebar, dynamic Windows Taskbar overlay badge, and dynamic 32x32 System Tray icon + tooltip.
  - Native Windows Toast notifications with click-to-focus directly into the originating service.
  - Smart unread parsing (ignores Discord non-mention server channel `•` dots; reads Facebook Messenger nav/unread rows without counting Facebook's global notification bell; reads Gmail & Outlook inbox counts accurately).
- **Per-Service Controls, Downloads & Multi-Language UI:**
  - **English / Română** interface (`Auto (Windows)`, `English`, or `Română`) across the shell UI, tray menu, context menus, and native dialogs, backed by a lightweight extensible dictionary (`src/i18n.ts`, `src-tauri/src/i18n.rs`).
  - Drag-and-drop sidebar reordering, enable/disable toggle per service, zoom (50%–200%), per-service mute, page navigation (`Back` / `Forward` / `Home` / `Reload`), and **Telegram Web K / Web A** switcher.
  - **Custom CSS & JS** editor per service with live CSS updates and toggleable built-in UI cleanup presets (Facebook Messenger header removal on `/messages/*`, Yahoo Mail right-rail ad hiding, Outlook ad panel hiding).
  - Visible **Topbar download tracker** (`ICoreWebView2_4::add_DownloadStarting`) with one-click file reveal and configurable **Downloads folder**.
  - Reliable external link opening in your default Windows browser (`ShellExecuteW`) and deep session reset (`IndexedDB` + cache cleanup).
- **Storage & Cache Management:**
  - Live disk usage summary for the shared WebView2 profile and reclaimable cache directories.
  - One-click **Global Cache Cleaner** (`Cache`, `Code Cache`, `GPUCache`, `DawnGraphiteCache`, `DawnWebGPUCache`, `Service Worker\CacheStorage`) without touching cookies or logins.
- **Portable Backup & Multi-PC Transfer (Home ↔ Work):**
  - **Settings Export / Import (`.json`)**: transfers service list, sidebar order, custom services, zoom, mute, language, auto-sleep timers, and Custom CSS/JS with zero credentials.
  - **Encrypted Full Backup with Sessions (`.crisbox`)**: exports configuration, live cookies collected directly from WebView2 `CookieManager`, and session storage (`Local Storage`, `IndexedDB`, `WebStorage`, `File System`) encrypted with **AES-256-GCM** + **PBKDF2-HMAC-SHA256** (`600,000` iterations). Works across different Windows machines without relying on the source machine's DPAPI key.
  - **Multi-PC Note:** Gmail, Outlook, Yahoo, Discord, and Messenger tolerate transferred sessions directly. For **WhatsApp**, **Telegram**, and **Google Messages**, do not run the exact same cloned session simultaneously on two PCs at the same time; for simultaneous two-PC usage, import `.json` settings only and link the second PC via QR code.

---

## Security Highlights

- **Strict Capability Scoping:** Tauri IPC permissions in [`src-tauri/capabilities/default.json`](src-tauri/capabilities/default.json) are restricted strictly to the local `"shell"` webview; remote service webviews (`svc-*`) cannot invoke native Tauri commands.
- **Strict Content Security Policy:** [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json) enforces `default-src 'self'` and `script-src 'self'` on the local `"shell"` UI.
- **External URL Allowlist:** `on_navigation`, `on_new_window`, and link unwrapping (`l.facebook.com`, `google.com/url`, `*.safelinks.protection.outlook.com`) validate destination schemes via `is_safe_external_url` (`http`, `https`, `mailto`, `tel` only), blocking `file:`, `javascript:`, `ms-msdt:`, `search-ms:`, and `smb:`.
- **Rust-Enforced IPC Source Identity:** The `CRISBOX_IPC:` message bridge binds the originating `service_id` in Rust per WebView2 controller rather than trusting the message payload.
- **Tiered WebView2 Permissions:** Microphone, camera, and file read/write auto-grants are limited strictly to built-in Chat services; Mail and Custom services require standard interactive prompts.
- **Authenticated Backup Encryption:** `.crisbox` archives authenticate both header and payload (AES-256-GCM AAD) and reject path traversal / ZipSlip entries during staging.
- **Clean Release Binaries:** `npm run build:kit` strips debug symbols and remaps local filesystem paths (`--remap-path-prefix`) so no local machine paths leak into released binaries.

See [`SECURITY.md`](SECURITY.md) for more details.

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl` + `1..9` | Switch between enabled services |
| `Ctrl` + `R` / `F5` | Reload active service |
| `Ctrl` + `+` / `-` | Zoom in / Zoom out |
| `Ctrl` + `0` | Reset zoom to 100% |
| `Ctrl` + `,` | Open / Close settings overlay |
| `Right-click` | Quick context menu on any sidebar service |

---

## Development & Building

### Prerequisites (Windows)
- [Rust toolchain](https://rustup.rs/) (stable MSVC)
- [Node.js](https://nodejs.org/) (v20+ / v22+)
- Microsoft Edge WebView2 Runtime (pre-installed on Windows 10/11)

### Setup & Commands

```powershell
# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev

# Build clean release executable and NSIS installer (with stripped symbols & path remapping)
npm run build:kit
```

Built outputs on Windows:
- Portable executable: `src-tauri/target/release/crisbox.exe`
- Windows installer (NSIS): `src-tauri/target/release/bundle/nsis/CrisBox_0.1.0_x64-setup.exe`

### Verification & Security Checks

```powershell
npx tsc --noEmit
npm audit
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo audit --file src-tauri/Cargo.lock
```

---

## Project Structure

```text
├── index.html                   # CrisBox shell UI markup
├── docs/                        # Clean UI screenshots for documentation
├── scripts/build-clean-kit.mjs  # Path-remapped release build wrapper
├── src/                         # TypeScript frontend shell
│   ├── main.ts
│   ├── i18n.ts                  # Extensible frontend localization (EN / RO)
│   ├── icons.ts
│   ├── styles.css
│   └── types.ts
├── src-tauri/                   # Rust + Tauri v2 backend
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   └── src/
│       ├── lib.rs               # App setup, window lifecycle & Tauri IPC commands
│       ├── i18n.rs              # Native Windows locale detection, tray/menu/dialog strings
│       ├── config.rs            # AppConfig / ServiceConfig persistence & normalization
│       ├── services.rs          # Built-in definitions, OAuth/SafeLinks routing & unread parsers
│       ├── webview_manager.rs   # WebView2 controllers, hibernation, downloads & cookies
│       ├── backup.rs            # Encrypted .crisbox bundles, staging & cache management
│       ├── inject.rs            # Notification, shortcut, external link & custom CSS/JS injection
│       ├── notifications.rs     # Native Windows Toast notifications
│       ├── state.rs             # Thread-safe runtime snapshot state
│       └── tray.rs              # Dynamic taskbar badge & system tray rendering
├── .github/
│   ├── FUNDING.yml              # Buy Me a Coffee & GitHub Sponsors links
│   └── workflows/ci.yml         # Automated Windows CI checks
├── CHANGELOG.md
├── SECURITY.md
└── LICENSE
```

---

## Support

CrisBox is free and open-source with zero paywalls. If it saves you RAM and time every day, you can support ongoing development via:

- **Buy Me a Coffee:** https://buymeacoffee.com/blue1605
- **GitHub Sponsors:** https://github.com/sponsors/blue1605

---

## License

Licensed under the [MIT License](LICENSE).
