use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use pbkdf2::pbkdf2_hmac;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tauri::{AppHandle, Manager};
use zeroize::Zeroize;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::config::{self, AppConfig};
use crate::state::now_epoch_secs;
use crate::webview_manager;

const MAGIC: &[u8; 8] = b"CRISBOX1";
const PBKDF2_ITERS: u32 = 600_000;
const SALT_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const HEADER_LEN: usize = 8 + 4 + SALT_LEN + NONCE_LEN;
const MIN_PASSPHRASE_CHARS: usize = 8;
const MAX_BACKUP_FILE_BYTES: u64 = 512 * 1024 * 1024;
const MAX_ZIP_ENTRIES: usize = 10_000;
const MAX_ZIP_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ZIP_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

const PROFILE_SESSION_DIRS: &[&str] = &["Local Storage", "IndexedDB", "WebStorage", "File System"];

const CACHE_SUBDIRS: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "Service Worker\\CacheStorage",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExportedCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub expires: f64,
    pub is_http_only: bool,
    pub is_secure: bool,
    pub is_session: bool,
    pub same_site: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub version: u32,
    pub exported_at_epoch: u64,
    pub cookie_count: usize,
    pub service_count: usize,
    pub profile_file_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupExportResult {
    pub path: String,
    pub cookie_count: usize,
    pub file_count: usize,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupImportResult {
    pub cookie_count: usize,
    pub service_count: usize,
    pub restarting: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StorageStats {
    pub shared_profile_bytes: u64,
    pub cache_bytes: u64,
    pub legacy_rustbox_bytes: u64,
    pub legacy_empty_bak_bytes: u64,
}

fn app_local_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map_err(|e| format!("Nu pot obține app_local_data_dir: {e}"))
}

fn pending_import_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app_local_data_dir(app)?.join("pending-import"))
}

fn pending_cookies_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(webview_manager::shared_webview_data_dir(app)?.join("pending-cookies.json"))
}

fn webview_default_profile_dir(shared_dir: &Path) -> PathBuf {
    shared_dir.join("EBWebView").join("Default")
}

pub fn encrypt_crisbox_blob(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    if passphrase.chars().count() < MIN_PASSPHRASE_CHARS {
        return Err(format!(
            "Parola de criptare trebuie să aibă cel puțin {MIN_PASSPHRASE_CHARS} caractere."
        ));
    }

    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce_bytes);

    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(passphrase.as_bytes(), &salt, PBKDF2_ITERS, &mut key);

    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&PBKDF2_ITERS.to_be_bytes());
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce_bytes);

    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("Eroare la inițializarea cheii AES: {e}"))?;
    key.zeroize();
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: plaintext,
                aad: &header,
            },
        )
        .map_err(|e| format!("Eroare la criptarea arhivei: {e}"))?;

    let mut out = Vec::with_capacity(header.len() + ciphertext.len());
    out.extend_from_slice(&header);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn decrypt_crisbox_blob(blob: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    if passphrase.is_empty() {
        return Err("Introdu parola de decriptare a fișierului .crisbox.".to_string());
    }
    if blob.len() < HEADER_LEN + 16 {
        return Err("Fișierul .crisbox este invalid sau incomplet.".to_string());
    }
    if &blob[..8] != MAGIC {
        return Err("Format nerecunoscut: fișierul nu este un backup CrisBox valid.".to_string());
    }

    let iters = u32::from_be_bytes([blob[8], blob[9], blob[10], blob[11]]);
    if !(100_000..=5_000_000).contains(&iters) {
        return Err("Parametri de criptare invalizi în fișierul .crisbox.".to_string());
    }

    let salt = &blob[12..12 + SALT_LEN];
    let nonce_bytes = &blob[12 + SALT_LEN..HEADER_LEN];
    let header = &blob[..HEADER_LEN];
    let ciphertext = &blob[HEADER_LEN..];

    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(passphrase.as_bytes(), salt, iters, &mut key);

    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("Eroare la inițializarea cheii AES: {e}"))?;
    key.zeroize();
    cipher
        .decrypt(
            Nonce::from_slice(nonce_bytes),
            Payload {
                msg: ciphertext,
                aad: header,
            },
        )
        .map_err(|_| "Parolă incorectă sau fișier .crisbox corupt.".to_string())
}

fn should_skip_profile_file(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    lower == "lock" || lower == "log" || lower == "log.old"
}

fn is_transient_journal(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    lower.ends_with("-journal") || lower.ends_with("-wal") || lower.ends_with("-shm")
}

fn collect_dir_files(base: &Path, current: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_dir_files(base, &path, out);
        } else if file_type.is_file() {
            let fname = entry.file_name().to_string_lossy().into_owned();
            if should_skip_profile_file(&fname) {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(base) {
                let rel_slash = rel
                    .components()
                    .filter_map(|c| match c {
                        Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("/");
                if !rel_slash.is_empty() {
                    out.push((rel_slash, path));
                }
            }
        }
    }
}

pub fn build_zip_bundle(
    cfg: &AppConfig,
    cookies: &[ExportedCookie],
    profile_default_dir: &Path,
) -> Result<(Vec<u8>, usize), String> {
    let mut cfg_clean = cfg.clone();
    cfg_clean.window_state = None;
    cfg_clean.download_dir = None;

    let cfg_bytes = serde_json::to_vec_pretty(&cfg_clean)
        .map_err(|e| format!("Eroare la serializarea config.json: {e}"))?;
    let cookies_bytes = serde_json::to_vec(cookies)
        .map_err(|e| format!("Eroare la serializarea cookies.json: {e}"))?;

    let mut profile_files: Vec<(String, PathBuf)> = Vec::new();
    for dir_name in PROFILE_SESSION_DIRS {
        let dir_path = profile_default_dir.join(dir_name);
        if dir_path.is_dir() {
            collect_dir_files(profile_default_dir, &dir_path, &mut profile_files);
        }
    }

    let cursor = Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(cursor);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    zip.start_file("config.json", opts)
        .map_err(|e| format!("Eroare ZIP config.json: {e}"))?;
    zip.write_all(&cfg_bytes)
        .map_err(|e| format!("Eroare scriere ZIP config.json: {e}"))?;

    zip.start_file("cookies.json", opts)
        .map_err(|e| format!("Eroare ZIP cookies.json: {e}"))?;
    zip.write_all(&cookies_bytes)
        .map_err(|e| format!("Eroare scriere ZIP cookies.json: {e}"))?;

    let mut written_profile_files = 0usize;
    for (rel_path, abs_path) in &profile_files {
        let fname = abs_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let data = match fs::read(abs_path) {
            Ok(d) => d,
            Err(err) if is_transient_journal(fname) => {
                let _ = err;
                continue;
            }
            Err(err) => {
                return Err(format!(
                    "Nu pot citi fișierul de sesiune `{rel_path}` (posibil blocat): {err}"
                ));
            }
        };

        zip.start_file(format!("profile/{rel_path}"), opts)
            .map_err(|e| format!("Eroare ZIP {rel_path}: {e}"))?;
        zip.write_all(&data)
            .map_err(|e| format!("Eroare scriere ZIP {rel_path}: {e}"))?;
        written_profile_files += 1;
    }

    let manifest = BackupManifest {
        version: 1,
        exported_at_epoch: now_epoch_secs(),
        cookie_count: cookies.len(),
        service_count: cfg_clean.services.len(),
        profile_file_count: written_profile_files,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|e| format!("Eroare la serializarea manifest.json: {e}"))?;
    zip.start_file("manifest.json", opts)
        .map_err(|e| format!("Eroare ZIP manifest.json: {e}"))?;
    zip.write_all(&manifest_bytes)
        .map_err(|e| format!("Eroare scriere ZIP manifest.json: {e}"))?;

    let finished = zip
        .finish()
        .map_err(|e| format!("Eroare la finalizarea arhivei ZIP: {e}"))?;
    Ok((finished.into_inner(), written_profile_files))
}

fn sanitize_zip_rel_path(name: &str) -> Result<PathBuf, String> {
    if name.starts_with('/') || name.starts_with('\\') || name.contains(':') {
        return Err(format!("Cale nesigură în arhivă: {name}"));
    }
    let mut out = PathBuf::new();
    for comp in Path::new(name).components() {
        match comp {
            Component::Normal(seg) => out.push(seg),
            Component::CurDir => {}
            _ => return Err(format!("Cale nepermisă în arhivă: {name}")),
        }
    }
    if out.as_os_str().is_empty() {
        return Err("Cale goală în arhivă.".to_string());
    }
    Ok(out)
}

fn is_allowed_profile_zip_path(raw_name: &str) -> bool {
    let Some(rest) = raw_name.strip_prefix("profile/") else {
        return false;
    };
    let Some(top_dir) = rest.split('/').next() else {
        return false;
    };
    PROFILE_SESSION_DIRS.contains(&top_dir)
}

fn read_zip_entry_bounded<R: Read>(
    entry: R,
    raw_name: &str,
    max_entry_bytes: u64,
    total_extracted: &mut u64,
    max_total_bytes: u64,
) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    entry
        .take(max_entry_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("Eroare la extragerea `{raw_name}`: {e}"))?;
    if (buf.len() as u64) > max_entry_bytes {
        return Err(format!(
            "Fișierul `{raw_name}` depășește limita maximă permisă ({max_entry_bytes} bytes)."
        ));
    }
    let next_total = total_extracted.saturating_add(buf.len() as u64);
    if next_total > max_total_bytes {
        return Err("Arhiva .crisbox depășește limita totală de dezarhivare.".to_string());
    }
    *total_extracted = next_total;
    Ok(buf)
}

pub fn stage_zip_bundle_to_dir(zip_bytes: &[u8], staging_dir: &Path) -> Result<(usize, usize), String> {
    if staging_dir.exists() {
        fs::remove_dir_all(staging_dir)
            .map_err(|e| format!("Nu pot curăța directorul temporar de import: {e}"))?;
    }
    fs::create_dir_all(staging_dir)
        .map_err(|e| format!("Nu pot crea directorul temporar de import: {e}"))?;

    let mut archive = ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|e| format!("Arhivă .crisbox coruptă după decriptare: {e}"))?;

    if archive.len() > MAX_ZIP_ENTRIES {
        return Err("Arhiva .crisbox conține prea multe fișiere.".to_string());
    }

    let mut parsed_cfg: Option<AppConfig> = None;
    let mut parsed_cookies: Option<Vec<ExportedCookie>> = None;
    let mut total_extracted: u64 = 0;

    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| format!("Eroare la citirea intrării ZIP #{i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let raw_name = entry
            .name()
            .map_err(|e| format!("Nume invalid pentru intrarea ZIP #{i}: {e}"))?
            .replace('\\', "/");
        let safe_rel = sanitize_zip_rel_path(&raw_name)?;

        let buf = read_zip_entry_bounded(
            entry,
            &raw_name,
            MAX_ZIP_ENTRY_BYTES,
            &mut total_extracted,
            MAX_ZIP_TOTAL_BYTES,
        )?;

        if raw_name == "config.json" {
            let mut cfg: AppConfig = serde_json::from_slice(&buf)
                .map_err(|e| format!("config.json invalid în backup: {e}"))?;
            cfg.normalize();
            cfg.window_state = None;
            cfg.download_dir = None;
            let normalized_bytes = serde_json::to_vec_pretty(&cfg)
                .map_err(|e| format!("Eroare la normalizarea config.json din backup: {e}"))?;
            parsed_cfg = Some(cfg);
            fs::write(staging_dir.join("config.json"), &normalized_bytes)
                .map_err(|e| format!("Eroare la scrierea config.json în staging: {e}"))?;
        } else if raw_name == "cookies.json" {
            let cookies: Vec<ExportedCookie> = serde_json::from_slice(&buf)
                .map_err(|e| format!("cookies.json invalid în backup: {e}"))?;
            parsed_cookies = Some(cookies);
            fs::write(staging_dir.join("cookies.json"), &buf)
                .map_err(|e| format!("Eroare la scrierea cookies.json în staging: {e}"))?;
        } else if raw_name.starts_with("profile/") {
            if !is_allowed_profile_zip_path(&raw_name) {
                return Err(format!(
                    "Subdirector nepermis în arhiva de profil: {raw_name}"
                ));
            }
            let dest = staging_dir.join(&safe_rel);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Eroare la crearea directorului staging: {e}"))?;
            }
            fs::write(&dest, &buf)
                .map_err(|e| format!("Eroare la scrierea `{raw_name}` în staging: {e}"))?;
        }
    }

    let cfg = parsed_cfg.ok_or_else(|| "Backup-ul nu conține config.json.".to_string())?;
    let cookies = parsed_cookies.ok_or_else(|| "Backup-ul nu conține cookies.json.".to_string())?;

    fs::write(staging_dir.join("READY"), b"1")
        .map_err(|e| format!("Nu pot finaliza staging-ul importului: {e}"))?;

    Ok((cookies.len(), cfg.services.len()))
}

pub fn export_encrypted_bundle_to_file(
    cfg: &AppConfig,
    cookies: &[ExportedCookie],
    shared_dir: &Path,
    dest_path: &Path,
    passphrase: &str,
) -> Result<BackupExportResult, String> {
    let default_dir = webview_default_profile_dir(shared_dir);
    let (zip_bytes, file_count) = build_zip_bundle(cfg, cookies, &default_dir)?;
    let encrypted = encrypt_crisbox_blob(&zip_bytes, passphrase)?;
    let tmp = dest_path.with_extension("crisbox.tmp");
    fs::write(&tmp, &encrypted).map_err(|e| format!("Eroare la scrierea backup-ului: {e}"))?;
    if dest_path.exists() {
        let _ = fs::remove_file(dest_path);
    }
    fs::rename(&tmp, dest_path).map_err(|e| format!("Eroare la salvarea fișierului .crisbox: {e}"))?;

    Ok(BackupExportResult {
        path: dest_path.to_string_lossy().into_owned(),
        cookie_count: cookies.len(),
        file_count,
        size_bytes: encrypted.len() as u64,
    })
}

pub fn stage_encrypted_import_from_file(
    app: &AppHandle,
    src_path: &Path,
    passphrase: &str,
) -> Result<BackupImportResult, String> {
    let meta = fs::metadata(src_path)
        .map_err(|e| format!("Nu pot accesa fișierul de backup: {e}"))?;
    if meta.len() > MAX_BACKUP_FILE_BYTES {
        return Err("Fișierul de backup depășește dimensiunea maximă permisă (512 MB).".to_string());
    }
    let encrypted = fs::read(src_path)
        .map_err(|e| format!("Nu pot citi fișierul de backup: {e}"))?;
    let zip_bytes = decrypt_crisbox_blob(&encrypted, passphrase)?;
    let staging_dir = pending_import_dir(app)?;
    let (cookie_count, service_count) = stage_zip_bundle_to_dir(&zip_bytes, &staging_dir)?;

    Ok(BackupImportResult {
        cookie_count,
        service_count,
        restarting: true,
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst)
        .map_err(|e| format!("Nu pot crea directorul destinație: {e}"))?;
    let entries = fs::read_dir(src)
        .map_err(|e| format!("Nu pot citi directorul sursă: {e}"))?;
    for entry in entries.flatten() {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else if ft.is_file() {
            fs::copy(&src_path, &dst_path)
                .map_err(|e| format!("Eroare la copierea fișierului de sesiune: {e}"))?;
        }
    }
    Ok(())
}

/// Applies a staged `.crisbox` import before any WebView2 controller is created so files are unlocked.
pub fn apply_pending_import_if_present(app: &AppHandle) -> bool {
    let Ok(staging_dir) = pending_import_dir(app) else {
        return false;
    };
    if !staging_dir.join("READY").is_file() {
        return false;
    }

    let Ok(cfg_path) = config::config_file_path(app) else {
        return false;
    };
    let (existing_autostart, existing_download_dir) = if cfg_path.exists() {
        let local_cfg = config::load_config_from_path(&cfg_path);
        (local_cfg.autostart_enabled, local_cfg.download_dir)
    } else {
        (false, None)
    };

    let staged_cfg_path = staging_dir.join("config.json");
    if let Ok(raw_cfg) = fs::read_to_string(&staged_cfg_path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw_cfg) {
            cfg.normalize();
            cfg.window_state = None;
            cfg.autostart_enabled = existing_autostart;
            cfg.download_dir = existing_download_dir;
            let _ = config::save_config_to_path(&cfg_path, &cfg);
        }
    }

    if let Ok(shared_dir) = webview_manager::shared_webview_data_dir(app) {
        let default_dir = webview_default_profile_dir(&shared_dir);
        let _ = fs::create_dir_all(&default_dir);

        for dir_name in [
            "Local Storage",
            "IndexedDB",
            "WebStorage",
            "File System",
            "Service Worker",
            "Cache",
            "Code Cache",
        ] {
            let target = default_dir.join(dir_name);
            if target.exists() {
                let _ = fs::remove_dir_all(&target);
            }
        }

        let staged_profile = staging_dir.join("profile");
        if staged_profile.is_dir() {
            let _ = copy_dir_recursive(&staged_profile, &default_dir);
        }

        let staged_cookies = staging_dir.join("cookies.json");
        if staged_cookies.is_file() {
            if let Ok(cookies_dest) = pending_cookies_path(app) {
                if fs::rename(&staged_cookies, &cookies_dest).is_err() {
                    let _ = fs::copy(&staged_cookies, &cookies_dest);
                }
            }
        }
    }

    let _ = fs::remove_dir_all(&staging_dir);
    true
}

pub fn take_pending_cookies(app: &AppHandle) -> Option<Vec<ExportedCookie>> {
    let path = pending_cookies_path(app).ok()?;
    if !path.is_file() {
        return None;
    }
    let raw = fs::read(&path).ok()?;
    let _ = fs::remove_file(&path);
    serde_json::from_slice::<Vec<ExportedCookie>>(&raw).ok()
}

fn dir_size_bytes(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    if path.is_file() {
        return path.metadata().map(|m| m.len()).unwrap_or(0);
    }
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            let p = entry.path();
            if ft.is_dir() {
                stack.push(p);
            } else if ft.is_file() {
                total = total.saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
            }
        }
    }
    total
}

fn clear_dir_best_effort(path: &Path) -> u64 {
    if !path.is_dir() {
        return 0;
    }
    let mut freed = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            freed = freed.saturating_add(clear_dir_best_effort(&p));
            let _ = fs::remove_dir(&p);
        } else if ft.is_file() {
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&p).is_ok() {
                freed = freed.saturating_add(len);
            }
        }
    }
    freed
}

pub fn compute_storage_stats(app: &AppHandle) -> Result<StorageStats, String> {
    let local_data = app_local_data_dir(app)?;
    let shared_dir = local_data.join("webview-shared");
    let default_dir = webview_default_profile_dir(&shared_dir);

    let shared_profile_bytes = dir_size_bytes(&shared_dir);
    let mut cache_bytes = 0u64;
    for sub in CACHE_SUBDIRS {
        cache_bytes = cache_bytes.saturating_add(dir_size_bytes(&default_dir.join(sub)));
    }

    let legacy_rustbox_bytes = local_data
        .parent()
        .map(|root| dir_size_bytes(&root.join("com.rustbox.app")))
        .unwrap_or(0);
    let legacy_empty_bak_bytes = dir_size_bytes(&local_data.join("webview-shared.empty-bak"));

    Ok(StorageStats {
        shared_profile_bytes,
        cache_bytes,
        legacy_rustbox_bytes,
        legacy_empty_bak_bytes,
    })
}

pub fn clear_disk_cache_dirs(app: &AppHandle) -> Result<u64, String> {
    let local_data = app_local_data_dir(app)?;
    let default_dir = webview_default_profile_dir(&local_data.join("webview-shared"));
    let mut freed = 0u64;
    for sub in CACHE_SUBDIRS {
        freed = freed.saturating_add(clear_dir_best_effort(&default_dir.join(sub)));
    }
    Ok(freed)
}

pub fn delete_legacy_backups(app: &AppHandle) -> Result<u64, String> {
    let local_data = app_local_data_dir(app)?;
    let mut freed = 0u64;

    if let Some(root) = local_data.parent() {
        let rustbox_dir = root.join("com.rustbox.app");
        if rustbox_dir.exists() {
            let sz = dir_size_bytes(&rustbox_dir);
            if fs::remove_dir_all(&rustbox_dir).is_ok() {
                freed = freed.saturating_add(sz);
            }
        }
    }

    let empty_bak = local_data.join("webview-shared.empty-bak");
    if empty_bak.exists() {
        let sz = dir_size_bytes(&empty_bak);
        if fs::remove_dir_all(&empty_bak).is_ok() {
            freed = freed.saturating_add(sz);
        }
    }

    Ok(freed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_decrypt_roundtrip_and_wrong_passphrase() {
        let payload = b"CrisBox sensitive session archive payload";
        let encrypted = encrypt_crisbox_blob(payload, "ParolaPuternica123").unwrap();
        assert_eq!(&encrypted[..8], MAGIC);

        let decrypted = decrypt_crisbox_blob(&encrypted, "ParolaPuternica123").unwrap();
        assert_eq!(decrypted, payload);

        let wrong = decrypt_crisbox_blob(&encrypted, "AltaParola999");
        assert!(wrong.is_err());
    }

    #[test]
    fn rejects_short_passphrase_and_tampered_ciphertext() {
        assert!(encrypt_crisbox_blob(b"abc", "1234567").is_err());

        let mut encrypted = encrypt_crisbox_blob(b"session-data", "ParolaBuna!").unwrap();
        let last = encrypted.len() - 1;
        encrypted[last] ^= 0xFF;
        assert!(decrypt_crisbox_blob(&encrypted, "ParolaBuna!").is_err());

        let mut header_tampered = encrypt_crisbox_blob(b"session-data", "ParolaBuna!").unwrap();
        header_tampered[15] ^= 0x01;
        assert!(decrypt_crisbox_blob(&header_tampered, "ParolaBuna!").is_err());
    }

    #[test]
    fn zip_bundle_roundtrip_and_zipslip_rejection() {
        let temp_root = std::env::temp_dir().join("crisbox_test_backup_zip");
        let _ = fs::remove_dir_all(&temp_root);
        let profile_dir = temp_root.join("default_profile");
        let ls_dir = profile_dir.join("Local Storage").join("leveldb");
        fs::create_dir_all(&ls_dir).unwrap();
        fs::write(ls_dir.join("000003.ldb"), b"leveldb-bytes").unwrap();
        fs::write(ls_dir.join("LOCK"), b"locked").unwrap();

        let cfg = AppConfig::default();
        let cookies = vec![ExportedCookie {
            name: "SID".to_string(),
            value: "secret-val".to_string(),
            domain: ".google.com".to_string(),
            path: "/".to_string(),
            expires: 1_900_000_000.0,
            is_http_only: true,
            is_secure: true,
            is_session: false,
            same_site: 1,
        }];

        let (zip_bytes, file_count) = build_zip_bundle(&cfg, &cookies, &profile_dir).unwrap();
        assert_eq!(file_count, 1); // LOCK was skipped

        let staging = temp_root.join("staging");
        let (c_count, s_count) = stage_zip_bundle_to_dir(&zip_bytes, &staging).unwrap();
        assert_eq!(c_count, 1);
        assert_eq!(s_count, cfg.services.len());
        assert!(staging.join("READY").is_file());
        assert_eq!(
            fs::read(staging.join("profile/Local Storage/leveldb/000003.ldb")).unwrap(),
            b"leveldb-bytes"
        );
        assert!(!staging.join("profile/Local Storage/leveldb/LOCK").exists());

        assert!(sanitize_zip_rel_path("../evil.txt").is_err());
        assert!(sanitize_zip_rel_path("/abs/evil.txt").is_err());
        assert!(sanitize_zip_rel_path("C:\\evil.txt").is_err());

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn encryption_uses_unique_salt_and_nonce() {
        let c1 = encrypt_crisbox_blob(b"same-secret-payload", "ParolaSigura123").unwrap();
        let c2 = encrypt_crisbox_blob(b"same-secret-payload", "ParolaSigura123").unwrap();
        assert_ne!(c1, c2);
        assert_eq!(decrypt_crisbox_blob(&c1, "ParolaSigura123").unwrap(), b"same-secret-payload");
        assert_eq!(decrypt_crisbox_blob(&c2, "ParolaSigura123").unwrap(), b"same-secret-payload");
    }

    #[test]
    fn html_and_path_traversal_edge_cases() {
        assert!(sanitize_zip_rel_path("profile/../../evil").is_err());
        assert!(sanitize_zip_rel_path("profile\\..\\evil").is_err());
        assert!(sanitize_zip_rel_path("/etc/passwd").is_err());
        assert!(sanitize_zip_rel_path("C:/evil").is_err());
        assert!(sanitize_zip_rel_path("profile/Local Storage/leveldb/000003.ldb").is_ok());
    }

    #[test]
    fn rejects_disallowed_profile_subdirs_and_normalizes_staged_config() {
        let temp_root = std::env::temp_dir().join("crisbox_test_zip_allowlist");
        let _ = fs::remove_dir_all(&temp_root);
        fs::create_dir_all(&temp_root).unwrap();

        let mut cfg = AppConfig::default();
        cfg.services.push(crate::config::ServiceConfig {
            id: "custom-xss".to_string(),
            name: "Bad".to_string(),
            url: "javascript:alert(1)".to_string(),
            category: crate::services::ServiceCategory::Chat,
            is_custom: true,
            enabled: true,
            muted: false,
            zoom: 1.0,
            prevent_hibernate: false,
            auto_load_on_start: false,
            cleanup_preset_enabled: false,
            custom_code_enabled: false,
            custom_css: String::new(),
            custom_js: String::new(),
            user_agent: None,
        });

        let cursor = Cursor::new(Vec::new());
        let mut zip = ZipWriter::new(cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("config.json", opts).unwrap();
        zip.write_all(&serde_json::to_vec(&cfg).unwrap()).unwrap();
        zip.start_file("cookies.json", opts).unwrap();
        zip.write_all(b"[]").unwrap();
        zip.start_file("profile/Extensions/evil.js", opts).unwrap();
        zip.write_all(b"evil").unwrap();
        let bad_zip = zip.finish().unwrap().into_inner();

        let staging_bad = temp_root.join("staging_bad");
        assert!(stage_zip_bundle_to_dir(&bad_zip, &staging_bad).is_err());

        // Now valid profile subdir only, verifying staged config.json is normalized
        let cursor2 = Cursor::new(Vec::new());
        let mut zip2 = ZipWriter::new(cursor2);
        zip2.start_file("config.json", opts).unwrap();
        zip2.write_all(&serde_json::to_vec(&cfg).unwrap()).unwrap();
        zip2.start_file("cookies.json", opts).unwrap();
        zip2.write_all(b"[]").unwrap();
        zip2.start_file("profile/IndexedDB/ok.ldb", opts).unwrap();
        zip2.write_all(b"ok").unwrap();
        let ok_zip = zip2.finish().unwrap().into_inner();

        let staging_ok = temp_root.join("staging_ok");
        stage_zip_bundle_to_dir(&ok_zip, &staging_ok).unwrap();
        let staged_cfg = config::load_config_from_path(&staging_ok.join("config.json"));
        assert!(staged_cfg.service("custom-xss").is_none());

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn rejects_oversized_zip_entry() {
        let data = vec![b'A'; 128];
        let mut total = 0u64;
        assert!(read_zip_entry_bounded(Cursor::new(&data), "big.bin", 64, &mut total, 1024).is_err());

        let mut total2 = 900u64;
        assert!(read_zip_entry_bounded(Cursor::new(&data), "ok.bin", 256, &mut total2, 950).is_err());

        let mut total3 = 0u64;
        let out = read_zip_entry_bounded(Cursor::new(&data), "ok.bin", 256, &mut total3, 1024).unwrap();
        assert_eq!(out.len(), 128);
        assert_eq!(total3, 128);
    }
}
