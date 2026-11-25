# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| 0.1.x   | Yes       |

## Security Architecture

CrisBox isolates untrusted third-party web applications (`svc-*` WebView2 instances) from native desktop capabilities:

1. **Strict Tauri Capability Scoping:**
   - Only the local `"shell"` webview is granted access to Tauri commands in `src-tauri/capabilities/default.json`.
   - Remote service webviews have zero access to Tauri command IPC, filesystem plugins, or opener commands.
2. **Content Security Policy:**
   - `src-tauri/tauri.conf.json` enforces `default-src 'self'; script-src 'self'` with explicit IPC origin restrictions on the local shell UI.
3. **External Navigation & Redirect Filtering:**
   - External URLs handed off to the default OS handler are strictly filtered by `is_safe_external_url` (`http`, `https`, `mailto`, `tel` only) after link unwrapping (`l.facebook.com`, `google.com/url`, `*.safelinks.protection.outlook.com`), preventing execution of `file:`, `javascript:`, `ms-msdt:`, `search-ms:`, or `smb:` URIs.
   - Imported custom service configurations reject any URL without `http`/`https` and a valid host during `AppConfig::normalize()`.
4. **Rust-Bound IPC Identity:**
   - Web-to-Rust bridge messages (`CRISBOX_IPC:`) bind the originating `service_id` on the Rust WebView2 listener side rather than trusting the JSON field supplied by the page.
5. **Tiered WebView2 Permissions:**
   - Media/file permissions (`MICROPHONE`, `CAMERA`, `FILE_READ_WRITE`, `MULTIPLE_AUTOMATIC_DOWNLOADS`) are auto-allowed only for built-in Chat services; Mail and Custom services fall back to standard interactive prompts.
6. **Passphrase-Encrypted Session Backups (`.crisbox`):**
   - Magic header `CRISBOX1` + random 32-byte salt + random 12-byte nonce + `PBKDF2-HMAC-SHA256` (`600,000` iterations) + `AES-256-GCM` with authenticated header AAD.
   - Archive extraction validates every entry path (`sanitize_zip_rel_path`) to prevent ZipSlip / directory traversal and clears temporary `pending-cookies.json` immediately after cookie injection.

## Reporting a Vulnerability

If you discover a security issue in CrisBox, please report it privately via **GitHub Security Advisories** on the repository rather than opening a public issue.
