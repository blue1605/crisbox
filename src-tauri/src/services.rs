use serde::{Deserialize, Serialize};
use url::Url;

pub const DEFAULT_MESSENGER_CLEANUP_CSS: &str = r#"
/* CrisBox preset: ascunde header-ul global Facebook doar pe rutele /messages */
html.crisbox-messenger-clean,
html.crisbox-messenger-clean :root,
body.crisbox-messenger-clean {
  --header-height: 0px !important;
  --global-panel-width: 0px !important;
}

html.crisbox-messenger-clean [role="banner"],
body.crisbox-messenger-clean [role="banner"] {
  display: none !important;
  visibility: hidden !important;
  height: 0 !important;
  min-height: 0 !important;
  max-height: 0 !important;
  overflow: hidden !important;
  pointer-events: none !important;
}

html.crisbox-messenger-clean [role="main"],
body.crisbox-messenger-clean [role="main"] {
  top: 0 !important;
  margin-top: 0 !important;
  padding-top: 0 !important;
}
"#;

pub const DEFAULT_YAHOO_CLEANUP_CSS: &str = r#"
/* CrisBox preset: ascunde panoul de reclame din Yahoo Mail */
[data-test-id="mail-right-rail"],
[data-test-id="right-rail-ad"],
[data-test-id="ad-slot"],
#right-rail-ad,
.ad-container {
  display: none !important;
}
"#;

pub const DEFAULT_OUTLOOK_CLEANUP_CSS: &str = r#"
/* CrisBox preset: ascunde panoul de reclame și promovare Microsoft 365 din Outlook.com */
[data-app-section="AdPanel"],
[data-testid="right-rail-ad"],
div[aria-label*="Advert" i],
div[aria-label*="Reclam" i],
a[href*="microsoft365.com/buy"] {
  display: none !important;
}
"#;

pub fn default_cleanup_preset_css(service_id: &str) -> &'static str {
    match service_id {
        "messenger" => DEFAULT_MESSENGER_CLEANUP_CSS,
        "yahoo" => DEFAULT_YAHOO_CLEANUP_CSS,
        "outlook" => DEFAULT_OUTLOOK_CLEANUP_CSS,
        _ => "",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceCategory {
    #[default]
    Chat,
    Mail,
}

#[derive(Debug, Clone, Copy)]
pub struct ServiceDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub category: ServiceCategory,
    pub default_auto_load: bool,
    pub has_cleanup_preset: bool,
    pub allowed_hosts: &'static [&'static str],
    pub default_user_agent: Option<&'static str>,
}

pub const DEFAULT_SERVICES: &[ServiceDefinition] = &[
    ServiceDefinition {
        id: "messages",
        name: "Google Messages",
        url: "https://messages.google.com/web",
        category: ServiceCategory::Chat,
        default_auto_load: true,
        has_cleanup_preset: false,
        allowed_hosts: &[
            "messages.google.com",
            "accounts.google.com",
            "accounts.google.ro",
            "accounts.youtube.com",
            "myaccount.google.com",
            "gds.google.com",
            "consent.google.com",
            "consent.youtube.com",
            "ogs.google.com",
            "apis.google.com",
            "clients6.google.com",
            "play.google.com",
            "gstatic.com",
            "googleapis.com",
        ],
        default_user_agent: None,
    },
    ServiceDefinition {
        id: "messenger",
        name: "Messenger",
        url: "https://www.facebook.com/messages/t/",
        category: ServiceCategory::Chat,
        default_auto_load: true,
        has_cleanup_preset: true,
        allowed_hosts: &["facebook.com", "messenger.com", "fbcdn.net", "meta.com"],
        default_user_agent: None,
    },
    ServiceDefinition {
        id: "discord",
        name: "Discord",
        url: "https://discord.com/app",
        category: ServiceCategory::Chat,
        default_auto_load: true,
        has_cleanup_preset: false,
        allowed_hosts: &[
            "discord.com",
            "discordapp.com",
            "discord.gg",
            "hcaptcha.com",
            "challenges.cloudflare.com",
            "stripe.com",
        ],
        default_user_agent: None,
    },
    ServiceDefinition {
        id: "telegram",
        name: "Telegram",
        url: "https://web.telegram.org/k/",
        category: ServiceCategory::Chat,
        default_auto_load: true,
        has_cleanup_preset: false,
        allowed_hosts: &["web.telegram.org"],
        default_user_agent: None,
    },
    ServiceDefinition {
        id: "whatsapp",
        name: "WhatsApp",
        url: "https://web.whatsapp.com",
        category: ServiceCategory::Chat,
        default_auto_load: true,
        has_cleanup_preset: false,
        allowed_hosts: &["web.whatsapp.com", "whatsapp.net"],
        default_user_agent: None,
    },
    ServiceDefinition {
        id: "gmail",
        name: "Gmail",
        url: "https://mail.google.com/mail/u/0/",
        category: ServiceCategory::Mail,
        default_auto_load: false,
        has_cleanup_preset: false,
        allowed_hosts: &[
            "mail.google.com",
            "accounts.google.com",
            "accounts.google.ro",
            "accounts.youtube.com",
            "myaccount.google.com",
            "gds.google.com",
            "consent.google.com",
            "consent.youtube.com",
            "ogs.google.com",
            "apis.google.com",
            "clients6.google.com",
            "contacts.google.com",
            "gstatic.com",
            "googleapis.com",
            "googleusercontent.com",
        ],
        default_user_agent: None,
    },
    ServiceDefinition {
        id: "yahoo",
        name: "Yahoo Mail",
        url: "https://mail.yahoo.com/",
        category: ServiceCategory::Mail,
        default_auto_load: false,
        has_cleanup_preset: true,
        allowed_hosts: &[
            "mail.yahoo.com",
            "login.yahoo.com",
            "account.yahoo.com",
            "member.yahoo.com",
            "guce.yahoo.com",
            "consent.yahoo.com",
            "oidc.idp.login.yahoo.com",
            "api.login.yahoo.com",
            "challenges.cloudflare.com",
            "edit.yahoo.com",
            "attachment.mail.yahoo.com",
            "dl-mail.ymail.com",
            "ymail.com",
            "yimg.com",
        ],
        default_user_agent: None,
    },
    ServiceDefinition {
        id: "outlook",
        name: "Outlook",
        url: "https://outlook.live.com/mail/0/",
        category: ServiceCategory::Mail,
        default_auto_load: false,
        has_cleanup_preset: true,
        allowed_hosts: &[
            "outlook.live.com",
            "outlook.office.com",
            "outlook.office365.com",
            "outlook.cloud.microsoft",
            "m365.cloud.microsoft",
            "login.live.com",
            "login.microsoftonline.com",
            "login.microsoft.com",
            "login.windows.net",
            "oauth.live.com",
            "signup.live.com",
            "account.live.com",
            "account.microsoft.com",
            "msauth.net",
            "msftauth.net",
            "res.cdn.office.net",
            "attachments.office.net",
            "substrate.office.com",
        ],
        default_user_agent: None,
    },
];

pub fn find_service_def(service_id: &str) -> Option<&'static ServiceDefinition> {
    DEFAULT_SERVICES.iter().find(|s| s.id == service_id)
}

fn host_matches(host: &str, allowed: &str) -> bool {
    let host_l = host.to_ascii_lowercase();
    let allowed_l = allowed.to_ascii_lowercase();
    host_l == allowed_l || host_l.ends_with(&format!(".{allowed_l}"))
}

fn is_google_auth_host_and_path(host_l: &str, path: &str) -> bool {
    let is_google_apex = host_l == "google.com"
        || host_l == "www.google.com"
        || host_l == "google.ro"
        || host_l == "www.google.ro";
    is_google_apex
        && (path.starts_with("/accounts")
            || path.starts_with("/ServiceLogin")
            || path.starts_with("/CheckCookie")
            || path.starts_with("/signin")
            || path.starts_with("/SetSID")
            || path.starts_with("/a/"))
}

fn is_facebook_messenger_internal_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.starts_with("/messages")
        || lower.starts_with("/groupcall")
        || lower.starts_with("/login")
        || lower.starts_with("/checkpoint")
        || lower.starts_with("/two_step_verification")
        || lower.starts_with("/cookie")
        || lower.starts_with("/privacy")
        || lower.starts_with("/dialog")
        || lower.starts_with("/recover")
        || lower.starts_with("/r.php")
        || lower.starts_with("/device")
        || lower.starts_with("/oidc")
        || lower.starts_with("/ajax")
        || lower.starts_with("/intern")
        || lower.starts_with("/zero")
        || lower.contains("/dialog/")
}

fn is_microsoft_outlook_landing_or_auth(host_l: &str, path: &str) -> bool {
    let path_l = path.to_ascii_lowercase();
    if host_l == "www.microsoft.com" || host_l == "microsoft.com" {
        return path_l.contains("/outlook")
            || path_l.contains("/signin")
            || path_l.contains("/login")
            || path_l.contains("/auth");
    }
    if host_l == "go.microsoft.com" {
        return path_l.starts_with("/fwlink");
    }
    false
}

/// Checks whether a navigation inside a service webview should stay internal.
pub fn is_allowed_internal_url(service_id: &str, url: &Url) -> bool {
    let scheme = url.scheme();
    if scheme == "about" || scheme == "blob" || scheme == "data" {
        return true;
    }
    if scheme != "http" && scheme != "https" {
        return false;
    }

    let Some(host) = url.host_str() else {
        return false;
    };
    let host_l = host.to_ascii_lowercase();

    // Facebook external link shim must always open in the system default browser.
    if service_id == "messenger" {
        if host_l == "l.facebook.com"
            || host_l == "lm.facebook.com"
            || host_l == "l.messenger.com"
        {
            return false;
        }
        if host_l == "facebook.com"
            || host_l == "www.facebook.com"
            || host_l == "m.facebook.com"
            || host_l == "web.facebook.com"
        {
            return is_facebook_messenger_internal_path(url.path());
        }
    }

    if (service_id == "messages" || service_id == "gmail")
        && is_google_auth_host_and_path(&host_l, url.path())
    {
        return true;
    }

    if service_id == "outlook" && is_microsoft_outlook_landing_or_auth(&host_l, url.path()) {
        return true;
    }

    let Some(def) = find_service_def(service_id) else {
        return false;
    };

    def.allowed_hosts.iter().any(|allowed| host_matches(&host_l, allowed))
}

/// Checks whether a popup window request should open internally (calls, OAuth/consent, or attachments)
/// rather than launching the system default browser.
pub fn is_internal_popup_url(service_id: &str, url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let host_l = host.to_ascii_lowercase();
    let path = url.path();

    match service_id {
        "messenger"
            if (host_matches(&host_l, "facebook.com") || host_matches(&host_l, "messenger.com"))
                && path.starts_with("/groupcall") =>
        {
            return true;
        }
        "discord" if host_matches(&host_l, "discord.com") && path.starts_with("/popout") => {
            return true;
        }
        _ => {}
    }

    if !is_allowed_internal_url(service_id, url) {
        return false;
    }

    host_l.starts_with("accounts.google.")
        || host_l == "accounts.youtube.com"
        || host_l == "myaccount.google.com"
        || host_l.starts_with("consent.google.")
        || host_l == "consent.youtube.com"
        || (host_l == "play.google.com" && !path.starts_with("/store"))
        || host_l == "login.live.com"
        || host_l == "login.microsoftonline.com"
        || host_l == "login.microsoft.com"
        || host_l == "login.windows.net"
        || host_matches(&host_l, "msauth.net")
        || host_matches(&host_l, "msftauth.net")
        || host_l == "account.live.com"
        || host_l == "account.microsoft.com"
        || (service_id == "outlook"
            && (host_l == "outlook.live.com"
                || host_l == "outlook.office.com"
                || host_l == "outlook.office365.com"
                || host_l == "outlook.cloud.microsoft"
                || host_l == "m365.cloud.microsoft"
                || host_l == "oauth.live.com"
                || host_l == "signup.live.com"
                || is_microsoft_outlook_landing_or_auth(&host_l, path)))
        || host_l == "login.yahoo.com"
        || host_l == "account.yahoo.com"
        || host_l == "member.yahoo.com"
        || host_l == "guce.yahoo.com"
        || host_l == "consent.yahoo.com"
        || host_l == "oidc.idp.login.yahoo.com"
        || host_l == "api.login.yahoo.com"
        || host_matches(&host_l, "challenges.cloudflare.com")
        || host_l == "mail-attachment.googleusercontent.com"
        || host_l == "attachments.office.net"
        || host_l == "attachment.mail.yahoo.com"
        || host_l == "dl-mail.ymail.com"
        || is_google_auth_host_and_path(&host_l, path)
}

/// Returns true when a `target="_blank"` / `window.open` request for Outlook should navigate
/// the existing service webview in-place (e.g. "Sign in" button on microsoft.com/outlook)
/// instead of spawning a detached popup or opening externally.
pub fn should_navigate_in_place_for_popup(service_id: &str, url: &Url) -> bool {
    if service_id != "outlook" {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let host_l = host.to_ascii_lowercase();
    let path_l = url.path().to_ascii_lowercase();
    host_l == "outlook.live.com"
        || host_l == "outlook.office.com"
        || host_l == "outlook.office365.com"
        || host_l == "outlook.cloud.microsoft"
        || host_l == "m365.cloud.microsoft"
        || host_l == "login.live.com"
        || host_l == "login.microsoftonline.com"
        || host_l == "login.microsoft.com"
        || (host_l == "go.microsoft.com" && path_l.starts_with("/fwlink"))
}

const COMMON_AUTH_HOSTS: &[&str] = &[
    "accounts.google.com",
    "accounts.google.ro",
    "consent.google.com",
    "login.live.com",
    "login.microsoftonline.com",
    "login.microsoft.com",
    "login.windows.net",
    "msauth.net",
    "msftauth.net",
    "challenges.cloudflare.com",
    "hcaptcha.com",
];

fn registrable_base_domain(host: &str) -> String {
    let lower = host.trim().to_ascii_lowercase();
    if lower.parse::<std::net::IpAddr>().is_ok() {
        return lower;
    }
    let parts: Vec<&str> = lower.split('.').filter(|p| !p.is_empty()).collect();
    if parts.len() <= 2 {
        return lower;
    }
    format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1])
}

/// Checks whether navigation inside either a built-in or a custom service webview should stay internal.
pub fn is_allowed_internal_url_for_service(service_id: &str, home_url: &str, url: &Url) -> bool {
    if find_service_def(service_id).is_some() {
        return is_allowed_internal_url(service_id, url);
    }

    let scheme = url.scheme();
    if scheme == "about" || scheme == "blob" || scheme == "data" {
        return true;
    }
    if scheme != "http" && scheme != "https" {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let host_l = host.to_ascii_lowercase();

    if let Ok(home_parsed) = Url::parse(home_url) {
        if let Some(home_host) = home_parsed.host_str() {
            let base_domain = registrable_base_domain(home_host);
            if host_matches(&host_l, &base_domain) {
                return true;
            }
        }
    }

    COMMON_AUTH_HOSTS
        .iter()
        .any(|allowed| host_matches(&host_l, allowed))
        || is_google_auth_host_and_path(&host_l, url.path())
}

/// Checks whether a popup window inside either a built-in or a custom service webview should stay internal.
pub fn is_internal_popup_url_for_service(service_id: &str, home_url: &str, url: &Url) -> bool {
    if find_service_def(service_id).is_some() {
        return is_internal_popup_url(service_id, url);
    }

    if !is_allowed_internal_url_for_service(service_id, home_url, url) {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let host_l = host.to_ascii_lowercase();
    let path_l = url.path().to_ascii_lowercase();

    COMMON_AUTH_HOSTS
        .iter()
        .any(|allowed| host_matches(&host_l, allowed))
        || is_google_auth_host_and_path(&host_l, url.path())
        || path_l.contains("/oauth")
        || path_l.contains("/auth")
        || path_l.contains("/login")
        || path_l.contains("/signin")
        || path_l.contains("/sso")
}

/// Unwraps Facebook, Google, and Outlook SafeLinks redirect shims to the real destination URL.
pub fn unwrap_external_url(url: &Url) -> String {
    if let Some(host) = url.host_str() {
        let host_l = host.to_ascii_lowercase();
        if host_l == "l.facebook.com"
            || host_l == "lm.facebook.com"
            || host_l == "l.messenger.com"
        {
            for (k, v) in url.query_pairs() {
                if k == "u" && (v.starts_with("http://") || v.starts_with("https://")) {
                    return v.into_owned();
                }
            }
        }
        if (host_l == "google.com"
            || host_l == "www.google.com"
            || host_l == "google.ro"
            || host_l == "www.google.ro")
            && url.path() == "/url"
        {
            for (k, v) in url.query_pairs() {
                if (k == "q" || k == "url")
                    && (v.starts_with("http://") || v.starts_with("https://"))
                {
                    return v.into_owned();
                }
            }
        }
        if host_l == "safelinks.protection.outlook.com"
            || host_l.ends_with(".safelinks.protection.outlook.com")
        {
            for (k, v) in url.query_pairs() {
                if k == "url" && (v.starts_with("http://") || v.starts_with("https://")) {
                    return v.into_owned();
                }
            }
        }
    }
    url.to_string()
}

/// Allows only safe external URI schemes to be handed off to the OS shell opener.
/// Blocks `file:`, `javascript:`, `ms-msdt:`, `search-ms:`, `smb:`, `cmd:`, etc.
pub fn is_safe_external_url(raw: &str) -> bool {
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return false;
    }
    let Ok(parsed) = Url::parse(raw) else {
        return false;
    };
    matches!(parsed.scheme(), "http" | "https" | "mailto" | "tel")
}

fn parse_numeric_token(raw: &str) -> Option<u32> {
    let token = raw.split_whitespace().next()?.trim();
    let stripped = token.strip_suffix('+').unwrap_or(token);
    if stripped.is_empty() {
        return None;
    }
    let mut digits = String::new();
    for ch in stripped.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if ch == ',' || ch == '.' {
            continue;
        } else {
            return None;
        }
    }
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u32>().ok()
}

/// Extracts unread count or dot indicator from a service document `<title>`.
/// Examples: "(3) WhatsApp" -> (3, false), "(5 unread) - Yahoo Mail" -> (5, false), "• Discord | #general" -> (0, true).
pub fn parse_unread_from_title(title: &str) -> (u32, bool) {
    let trimmed = title.trim();
    if trimmed.starts_with('(') {
        if let Some(end) = trimmed.find(')') {
            let inside = trimmed[1..end].trim();
            if let Some(n) = parse_numeric_token(inside) {
                return (n, false);
            }
        }
    }

    if trimmed.starts_with('•') || trimmed.starts_with('●') || trimmed.starts_with("· ") {
        return (0, true);
    }

    (0, false)
}

fn parse_gmail_inbox_title(title: &str) -> Option<u32> {
    let lower = title.trim().to_ascii_lowercase();
    const PREFIXES: &[&str] = &[
        "inbox",
        "mesaje primite",
        "priority inbox",
        "posteingang",
        "boîte de réception",
        "boite de reception",
        "bandeja de entrada",
    ];
    for prefix in PREFIXES {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let rest = rest.trim_start();
            if let Some(inner) = rest.strip_prefix('(') {
                if let Some(end) = inner.find(')') {
                    if let Some(n) = parse_numeric_token(&inner[..end]) {
                        return Some(n);
                    }
                }
            }
            return Some(0);
        }
    }
    None
}

/// Service-aware unread parser. For Discord, ignores the generic `• ` bullet caused by
/// unread non-mention server channels while keeping numeric `(N)` counts for DMs and `@mentions`.
/// For Gmail, matches known inbox title prefixes so email subjects with numbers are ignored.
pub fn parse_unread_for_service(service_id: &str, title: &str) -> (u32, bool) {
    if service_id == "gmail" {
        return (parse_gmail_inbox_title(title).unwrap_or(0), false);
    }
    let (count, dot) = parse_unread_from_title(title);
    if service_id == "discord" && count == 0 {
        return (0, false);
    }
    (count, dot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unread_counts_and_dots() {
        assert_eq!(parse_unread_from_title("(3) WhatsApp"), (3, false));
        assert_eq!(parse_unread_from_title("(12) Messenger | Facebook"), (12, false));
        assert_eq!(parse_unread_from_title("(99+) Telegram"), (99, false));
        assert_eq!(parse_unread_from_title("(5 unread) - user@yahoo.com - Yahoo Mail"), (5, false));
        assert_eq!(parse_unread_from_title("(1,234 unread) - user@yahoo.com"), (1234, false));
        assert_eq!(parse_unread_from_title("• Discord | #general"), (0, true));
        assert_eq!(parse_unread_from_title("Telegram Web"), (0, false));
        assert_eq!(parse_unread_from_title("(abc) Test"), (0, false));
    }

    #[test]
    fn parses_service_specific_unread_titles() {
        assert_eq!(
            parse_unread_for_service("discord", "• Discord | #news"),
            (0, false)
        );
        assert_eq!(
            parse_unread_for_service("discord", "(2) Discord | @user"),
            (2, false)
        );
        assert_eq!(
            parse_unread_for_service("discord", "(99+) Discord"),
            (99, false)
        );
        assert_eq!(
            parse_unread_for_service("messages", "• Mesaje Google"),
            (0, true)
        );
        assert_eq!(
            parse_unread_for_service("whatsapp", "(3) WhatsApp"),
            (3, false)
        );
        assert_eq!(
            parse_unread_for_service("yahoo", "(7 unread) - test@yahoo.com - Yahoo Mail"),
            (7, false)
        );
        assert_eq!(
            parse_unread_for_service("gmail", "Mesaje primite (14) - user@gmail.com - Gmail"),
            (14, false)
        );
        assert_eq!(
            parse_unread_for_service("gmail", "Inbox (1,024) - user@gmail.com - Gmail"),
            (1024, false)
        );
        assert_eq!(
            parse_unread_for_service("gmail", "Factura (2026) - user@gmail.com - Gmail"),
            (0, false)
        );
    }

    #[test]
    fn unwraps_facebook_and_google_redirect_links() {
        let wrapped = Url::parse(
            "https://l.facebook.com/l.php?u=https%3A%2F%2Fexample.com%2Fabc%3Fx%3D1&h=AT0test",
        )
        .unwrap();
        assert_eq!(unwrap_external_url(&wrapped), "https://example.com/abc?x=1");

        let g_wrapped = Url::parse(
            "https://www.google.com/url?q=https%3A%2F%2Fexample.org%2Fdoc&sa=D",
        )
        .unwrap();
        assert_eq!(unwrap_external_url(&g_wrapped), "https://example.org/doc");

        let direct = Url::parse("https://rust-lang.org/learn").unwrap();
        assert_eq!(unwrap_external_url(&direct), "https://rust-lang.org/learn");

        let safelink = Url::parse(
            "https://eur01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fexample.com%2Fdoc%3Fa%3D1&data=xyz",
        )
        .unwrap();
        assert_eq!(unwrap_external_url(&safelink), "https://example.com/doc?a=1");
    }

    #[test]
    fn validates_new_auth_hosts_and_custom_services() {
        let ms_alt = Url::parse("https://login.microsoft.com/oauth2/authorize").unwrap();
        assert!(is_allowed_internal_url("outlook", &ms_alt));
        assert!(is_internal_popup_url("outlook", &ms_alt));

        let ms_auth_cdn = Url::parse("https://aadcdn.msauth.net/shared/1.0/content/js/app.js").unwrap();
        assert!(is_allowed_internal_url("outlook", &ms_auth_cdn));
        assert!(is_internal_popup_url("outlook", &ms_auth_cdn));

        let yahoo_acc = Url::parse("https://account.yahoo.com/?.src=ym").unwrap();
        assert!(is_allowed_internal_url("yahoo", &yahoo_acc));
        assert!(is_internal_popup_url("yahoo", &yahoo_acc));

        let cf_cap = Url::parse("https://challenges.cloudflare.com/cdn-cgi/challenge-platform").unwrap();
        assert!(is_allowed_internal_url("yahoo", &cf_cap));
        assert!(is_internal_popup_url("yahoo", &cf_cap));

        let home = "https://mail.proton.me/u/0/inbox";
        let proton_auth = Url::parse("https://account.proton.me/login").unwrap();
        assert!(is_allowed_internal_url_for_service("custom-proton", home, &proton_auth));
        assert!(is_internal_popup_url_for_service("custom-proton", home, &proton_auth));

        let google_oauth = Url::parse("https://accounts.google.com/o/oauth2/v2/auth").unwrap();
        assert!(is_allowed_internal_url_for_service("custom-proton", home, &google_oauth));
        assert!(is_internal_popup_url_for_service("custom-proton", home, &google_oauth));

        let external = Url::parse("https://example.org/news").unwrap();
        assert!(!is_allowed_internal_url_for_service("custom-proton", home, &external));
        assert!(!is_internal_popup_url_for_service("custom-proton", home, &external));
    }

    #[test]
    fn blocks_dangerous_external_schemes() {
        assert!(is_safe_external_url("https://example.com/path?a=1"));
        assert!(is_safe_external_url("http://localhost:8080"));
        assert!(is_safe_external_url("mailto:test@example.com"));
        assert!(is_safe_external_url("tel:+40712345678"));

        assert!(!is_safe_external_url("file:///C:/Windows/System32/calc.exe"));
        assert!(!is_safe_external_url("javascript:alert(1)"));
        assert!(!is_safe_external_url("ms-msdt:/id"));
        assert!(!is_safe_external_url("search-ms:query=test"));
        assert!(!is_safe_external_url("smb://evil/share"));
        assert!(!is_safe_external_url("data:text/html,<script>alert(1)</script>"));
        assert!(!is_safe_external_url("not a valid url"));
        assert!(!is_safe_external_url("https://example.com/\0evil"));
        assert!(!is_safe_external_url(&format!("https://example.com/{}", "a".repeat(4100))));

        let fb_js = Url::parse("https://l.facebook.com/l.php?u=javascript:alert(1)").unwrap();
        assert_eq!(
            unwrap_external_url(&fb_js),
            "https://l.facebook.com/l.php?u=javascript:alert(1)"
        );
    }

    #[test]
    fn validates_internal_external_and_popup_urls() {
        let g_auth = Url::parse("https://accounts.google.com/v3/signin").unwrap();
        assert!(is_allowed_internal_url("messages", &g_auth));
        assert!(is_internal_popup_url("messages", &g_auth));

        let g_ro_auth = Url::parse("https://www.google.ro/accounts/SetSID?continue=https://messages.google.com").unwrap();
        assert!(is_allowed_internal_url("messages", &g_ro_auth));
        assert!(is_internal_popup_url("messages", &g_ro_auth));

        let g_search = Url::parse("https://www.google.com/search?q=rust").unwrap();
        assert!(!is_allowed_internal_url("gmail", &g_search));
        assert!(!is_internal_popup_url("gmail", &g_search));

        let gmail_att = Url::parse("https://mail-attachment.googleusercontent.com/attachment/u/0/").unwrap();
        assert!(is_allowed_internal_url("gmail", &gmail_att));
        assert!(is_internal_popup_url("gmail", &gmail_att));

        let yahoo_consent = Url::parse("https://consent.yahoo.com/v2/collectConsent").unwrap();
        assert!(is_allowed_internal_url("yahoo", &yahoo_consent));
        assert!(is_internal_popup_url("yahoo", &yahoo_consent));

        let ms_login = Url::parse("https://login.microsoftonline.com/common/oauth2/v2.0/authorize").unwrap();
        assert!(is_allowed_internal_url("outlook", &ms_login));
        assert!(is_internal_popup_url("outlook", &ms_login));

        let ms_outlook_en = Url::parse(
            "https://www.microsoft.com/en-us/microsoft-365/outlook/email-and-calendar-software-microsoft-outlook",
        )
        .unwrap();
        assert!(is_allowed_internal_url("outlook", &ms_outlook_en));
        assert!(is_internal_popup_url("outlook", &ms_outlook_en));

        let ms_outlook_ro =
            Url::parse("https://www.microsoft.com/ro-ro/microsoft-365/outlook/log-in").unwrap();
        assert!(is_allowed_internal_url("outlook", &ms_outlook_ro));
        assert!(is_internal_popup_url("outlook", &ms_outlook_ro));

        let ms_fwlink = Url::parse("https://go.microsoft.com/fwlink/p/?LinkID=2125442").unwrap();
        assert!(is_allowed_internal_url("outlook", &ms_fwlink));
        assert!(should_navigate_in_place_for_popup("outlook", &ms_fwlink));

        let ms_login_live = Url::parse("https://login.live.com/login.srf").unwrap();
        assert!(should_navigate_in_place_for_popup("outlook", &ms_login_live));

        let ms_m365 = Url::parse("https://m365.cloud.microsoft/").unwrap();
        assert!(is_allowed_internal_url("outlook", &ms_m365));
        assert!(should_navigate_in_place_for_popup("outlook", &ms_m365));

        let ms_store = Url::parse("https://www.microsoft.com/en-us/store/b/home").unwrap();
        assert!(!is_allowed_internal_url("outlook", &ms_store));

        let safelink = Url::parse(
            "https://eur01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fexample.com",
        )
        .unwrap();
        assert!(!is_allowed_internal_url("outlook", &safelink));
        assert_eq!(unwrap_external_url(&safelink), "https://example.com");

        let fb_shim = Url::parse("https://l.facebook.com/l.php?u=https%3A%2F%2Fexample.com").unwrap();
        assert!(!is_allowed_internal_url("messenger", &fb_shim));

        let fb_reel = Url::parse("https://www.facebook.com/reel/123456").unwrap();
        assert!(!is_allowed_internal_url("messenger", &fb_reel));

        let fb_share = Url::parse("https://www.facebook.com/share/p/abc123/").unwrap();
        assert!(!is_allowed_internal_url("messenger", &fb_share));

        let fb_group = Url::parse("https://www.facebook.com/groups/rustlang/").unwrap();
        assert!(!is_allowed_internal_url("messenger", &fb_group));

        let fb_login = Url::parse("https://www.facebook.com/login/device-based/regular/login/").unwrap();
        assert!(is_allowed_internal_url("messenger", &fb_login));

        let wa_channel = Url::parse("https://whatsapp.com/channel/abc").unwrap();
        assert!(!is_allowed_internal_url("whatsapp", &wa_channel));

        let tg_blog = Url::parse("https://telegram.org/blog").unwrap();
        assert!(!is_allowed_internal_url("telegram", &tg_blog));

        let tg_a = Url::parse("https://web.telegram.org/a/").unwrap();
        assert!(is_allowed_internal_url("telegram", &tg_a));

        let play_store = Url::parse("https://play.google.com/store/apps/details?id=com.example").unwrap();
        assert!(!is_internal_popup_url("messages", &play_store));

        let g_url_param = Url::parse("https://www.google.com/url?url=https%3A%2F%2Fexample.com%2Fdocs").unwrap();
        assert_eq!(unwrap_external_url(&g_url_param), "https://example.com/docs");

        let ext = Url::parse("https://www.youtube.com/watch?v=123").unwrap();
        assert!(!is_allowed_internal_url("messenger", &ext));
        assert!(!is_internal_popup_url("gmail", &ext));

        let fb_msg = Url::parse("https://www.facebook.com/messages/t/12345").unwrap();
        assert!(is_allowed_internal_url("messenger", &fb_msg));

        let fb_call = Url::parse("https://www.facebook.com/groupcall/ROOM123/").unwrap();
        assert!(is_internal_popup_url("messenger", &fb_call));

        let discord_popout = Url::parse("https://discord.com/popout").unwrap();
        assert!(is_internal_popup_url("discord", &discord_popout));

        let wa = Url::parse("https://web.whatsapp.com/").unwrap();
        assert!(is_allowed_internal_url("whatsapp", &wa));
    }
}
