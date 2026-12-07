use crate::config::ServiceConfig;
use crate::services::default_cleanup_preset_css;

pub fn effective_cleanup_css(service: &ServiceConfig) -> String {
    if service.cleanup_preset_enabled {
        default_cleanup_preset_css(&service.id).to_string()
    } else {
        String::new()
    }
}

pub fn effective_custom_css(service: &ServiceConfig) -> String {
    if service.custom_code_enabled {
        service.custom_css.clone()
    } else {
        String::new()
    }
}

/// Builds the initialization JavaScript injected before page scripts inside each service WebView2.
pub fn build_init_script(service: &ServiceConfig) -> String {
    let service_id_json = serde_json::to_string(&service.id).unwrap_or_else(|_| "\"\"".into());
    let cleanup_css_json =
        serde_json::to_string(&effective_cleanup_css(service)).unwrap_or_else(|_| "\"\"".into());
    let custom_css_json =
        serde_json::to_string(&effective_custom_css(service)).unwrap_or_else(|_| "\"\"".into());
    let custom_js_json = if service.custom_code_enabled {
        serde_json::to_string(&service.custom_js).unwrap_or_else(|_| "\"\"".into())
    } else {
        "\"\"".to_string()
    };

    format!(
        r##"(() => {{
  if (window.__CRISBOX_INITIALIZED__) return;
  window.__CRISBOX_INITIALIZED__ = true;

  const SERVICE_ID = {service_id_json};
  let cleanupCss = {cleanup_css_json};
  let customCss = {custom_css_json};
  const customJs = {custom_js_json};

  const post = (payload) => {{
    try {{
      window.chrome?.webview?.postMessage("CRISBOX_IPC:" + JSON.stringify(payload));
    }} catch (_) {{}}
  }};

  // 0. Capture external links reliably (click capture + window.open) while leaving OAuth/calls/downloads untouched.
  try {{
    const OriginalOpen = window.open;
    const isExternalScheme = (u) =>
      typeof u === "string" &&
      (u.startsWith("http://") || u.startsWith("https://") || u.startsWith("mailto:") || u.startsWith("tel:"));

    const baseDomain = (h) => {{
      const clean = String(h || "").toLowerCase();
      const parts = clean.split(".").filter(Boolean);
      if (parts.length <= 2) return clean;
      return parts.slice(-2).join(".");
    }};

    const shouldOpenExternally = (rawUrl) => {{
      if (!rawUrl || typeof rawUrl !== "string") return false;
      const trimmed = rawUrl.trim();
      const lowerTrimmed = trimmed.toLowerCase();
      if (lowerTrimmed.startsWith("mailto:") || lowerTrimmed.startsWith("tel:")) return true;
      let u;
      try {{
        u = new URL(trimmed, location.href);
      }} catch (_) {{
        return false;
      }}
      if (u.protocol !== "http:" && u.protocol !== "https:") return false;
      const host = u.hostname.toLowerCase();
      const path = u.pathname.toLowerCase();

      // Redirect shims always open externally (Rust unwraps destination)
      if (
        host === "l.facebook.com" ||
        host === "lm.facebook.com" ||
        host === "l.messenger.com" ||
        host === "safelinks.protection.outlook.com" ||
        host.endsWith(".safelinks.protection.outlook.com") ||
        ((host === "google.com" || host === "www.google.com" || host === "google.ro" || host === "www.google.ro") &&
          path === "/url")
      ) {{
        return true;
      }}

      // Never hijack OAuth / 2FA / CAPTCHA / call popouts / mail attachments
      if (
        host.startsWith("accounts.google.") ||
        host === "accounts.youtube.com" ||
        host === "myaccount.google.com" ||
        host.startsWith("consent.google.") ||
        host === "consent.youtube.com" ||
        host === "login.live.com" ||
        host === "login.microsoftonline.com" ||
        host === "login.microsoft.com" ||
        host === "login.windows.net" ||
        host === "oauth.live.com" ||
        host === "signup.live.com" ||
        host === "account.live.com" ||
        host === "account.microsoft.com" ||
        host === "msauth.net" ||
        host.endsWith(".msauth.net") ||
        host === "msftauth.net" ||
        host.endsWith(".msftauth.net") ||
        host === "login.yahoo.com" ||
        host === "account.yahoo.com" ||
        host === "member.yahoo.com" ||
        host === "guce.yahoo.com" ||
        host === "consent.yahoo.com" ||
        host === "oidc.idp.login.yahoo.com" ||
        host === "api.login.yahoo.com" ||
        host === "challenges.cloudflare.com" ||
        host.endsWith(".challenges.cloudflare.com") ||
        host === "hcaptcha.com" ||
        host.endsWith(".hcaptcha.com") ||
        host === "mail-attachment.googleusercontent.com" ||
        host === "attachments.office.net" ||
        host === "attachment.mail.yahoo.com" ||
        host === "dl-mail.ymail.com" ||
        path.startsWith("/groupcall") ||
        path.startsWith("/popout")
      ) {{
        return false;
      }}

      if (
        (host === "google.com" || host === "www.google.com" || host === "google.ro" || host === "www.google.ro") &&
        (path.startsWith("/accounts") ||
          path.startsWith("/servicelogin") ||
          path.startsWith("/checkcookie") ||
          path.startsWith("/signin") ||
          path.startsWith("/setsid") ||
          path.startsWith("/a/"))
      ) {{
        return false;
      }}

      if (host === "play.google.com") {{
        return path.startsWith("/store");
      }}

      if (SERVICE_ID === "messenger") {{
        if (
          host === "facebook.com" ||
          host === "www.facebook.com" ||
          host === "m.facebook.com" ||
          host === "web.facebook.com"
        ) {{
          const internalFb =
            path.startsWith("/messages") ||
            path.startsWith("/groupcall") ||
            path.startsWith("/login") ||
            path.startsWith("/checkpoint") ||
            path.startsWith("/two_step_verification") ||
            path.startsWith("/cookie") ||
            path.startsWith("/privacy") ||
            path.startsWith("/dialog") ||
            path.startsWith("/recover") ||
            path.startsWith("/r.php") ||
            path.startsWith("/device") ||
            path.startsWith("/oidc") ||
            path.startsWith("/ajax") ||
            path.startsWith("/intern") ||
            path.startsWith("/zero") ||
            path.includes("/dialog/");
          return !internalFb;
        }}
        return host !== "messenger.com" && !host.endsWith(".messenger.com") && !host.endsWith(".fbcdn.net") && !host.endsWith(".meta.com");
      }}

      if (SERVICE_ID === "whatsapp") {{
        return host !== "web.whatsapp.com" && !host.endsWith(".whatsapp.net");
      }}

      if (SERVICE_ID === "telegram") {{
        return host !== "web.telegram.org";
      }}

      if (SERVICE_ID === "outlook") {{
        if (
          host === "outlook.live.com" ||
          host === "outlook.office.com" ||
          host === "outlook.office365.com" ||
          host === "outlook.cloud.microsoft" ||
          host === "m365.cloud.microsoft" ||
          host === "res.cdn.office.net" ||
          host === "attachments.office.net" ||
          host === "substrate.office.com" ||
          (host === "go.microsoft.com" && path.startsWith("/fwlink")) ||
          ((host === "www.microsoft.com" || host === "microsoft.com") &&
            (path.includes("/outlook") ||
              path.includes("/signin") ||
              path.includes("/login") ||
              path.includes("/auth")))
        ) {{
          return false;
        }}
        return true;
      }}

      const curBase = baseDomain(location.hostname);
      const targetBase = baseDomain(host);
      return curBase !== "" && targetBase !== curBase;
    }};

    window.open = function(url, target, features) {{
      const trimmed = url === undefined || url === null ? "" : String(url).trim();
      const curHost = String(location.hostname || "").toLowerCase();
      if (trimmed !== "" && trimmed.toLowerCase() !== "about:blank") {{
        if (shouldOpenExternally(trimmed)) {{
          try {{
            const resolved = new URL(trimmed, location.href).href;
            post({{ type: "open_external", url: resolved }});
          }} catch (_) {{}}
          return null;
        }}
        if (
          SERVICE_ID === "outlook" &&
          (curHost === "www.microsoft.com" || curHost === "microsoft.com")
        ) {{
          try {{
            window.location.assign(new URL(trimmed, location.href).href);
          }} catch (_) {{}}
          return window;
        }}
        return OriginalOpen.apply(window, arguments);
      }}
      let pendingHref = "";
      const forwardExternal = (nextUrl) => {{
        const s = nextUrl === undefined || nextUrl === null ? "" : String(nextUrl).trim();
        if (isExternalScheme(s)) {{
          pendingHref = s;
          if (shouldOpenExternally(s)) {{
            post({{ type: "open_external", url: s }});
          }} else {{
            try {{
              window.location.assign(s);
            }} catch (_) {{}}
          }}
        }}
      }};
      const fakeLoc = {{
        assign: forwardExternal,
        replace: forwardExternal,
        reload: () => {{}},
        toString: () => pendingHref
      }};
      Object.defineProperty(fakeLoc, "href", {{
        get: () => pendingHref,
        set: forwardExternal
      }});
      const fakeWin = {{
        closed: false,
        opener: window,
        close: () => {{ fakeWin.closed = true; }},
        focus: () => {{}}
      }};
      Object.defineProperty(fakeWin, "location", {{
        get: () => fakeLoc,
        set: forwardExternal
      }});
      return fakeWin;
    }};

    document.addEventListener(
      "click",
      (e) => {{
        if (e.button !== 0 || e.metaKey || e.altKey) return;
        const rawTarget = e.target;
        const a = rawTarget && rawTarget.closest ? rawTarget.closest("a[href]") : null;
        if (!a || a.hasAttribute("download")) return;
        const href = a.href;
        if (!href) return;
        const curHost = String(location.hostname || "").toLowerCase();
        if (!shouldOpenExternally(href)) {{
          if (
            SERVICE_ID === "outlook" &&
            (curHost === "www.microsoft.com" || curHost === "microsoft.com") &&
            a.getAttribute("target")
          ) {{
            e.preventDefault();
            e.stopImmediatePropagation();
            window.location.assign(href);
          }}
          return;
        }}
        e.preventDefault();
        e.stopImmediatePropagation();
        post({{ type: "open_external", url: href }});
      }},
      true
    );
  }} catch (_) {{}}

  // 1. Intercept Web Notifications so Windows Toasts can trigger click-to-focus in CrisBox.
  try {{
    const OriginalNotification = window.Notification;
    const CrisBoxNotification = function(title, options = {{}}) {{
      post({{
        type: "notification",
        service_id: SERVICE_ID,
        title: String(title ?? ""),
        body: String(options?.body ?? ""),
        tag: String(options?.tag ?? "")
      }});
      const fake = {{
        title: String(title ?? ""),
        body: String(options?.body ?? ""),
        tag: String(options?.tag ?? ""),
        onclick: null,
        onclose: null,
        onerror: null,
        onshow: null,
        close: () => {{}}
      }};
      return fake;
    }};
    Object.defineProperty(CrisBoxNotification, "permission", {{
      get: () => "granted",
      configurable: true
    }});
    CrisBoxNotification.requestPermission = (cb) => {{
      if (typeof cb === "function") try {{ cb("granted"); }} catch (_) {{}}
      return Promise.resolve("granted");
    }};
    if (OriginalNotification) {{
      CrisBoxNotification.maxActions = OriginalNotification.maxActions || 2;
    }}
    window.Notification = CrisBoxNotification;
  }} catch (_) {{}}

  // 1b. Intercept ServiceWorkerRegistration.showNotification (WhatsApp, Google Messages, Telegram Web K).
  try {{
    if ("ServiceWorkerRegistration" in window && ServiceWorkerRegistration.prototype) {{
      ServiceWorkerRegistration.prototype.showNotification = function(title, options = {{}}) {{
        post({{
          type: "notification",
          service_id: SERVICE_ID,
          title: String(title ?? ""),
          body: String(options?.body ?? ""),
          tag: String(options?.tag ?? "")
        }});
        return Promise.resolve();
      }};
    }}
  }} catch (_) {{}}

  // 2. Observe document.title for unread counts + dedicated DOM unread readers for
  //    Messenger (ignoring Facebook notifications bell), Gmail, and Outlook.com.
  const USES_DOM_UNREAD =
    SERVICE_ID === "messenger" || SERVICE_ID === "gmail" || SERVICE_ID === "outlook";

  let lastTitle = "";
  const emitTitle = () => {{
    if (USES_DOM_UNREAD) return;
    const current = String(document.title || "");
    if (current !== lastTitle) {{
      lastTitle = current;
      post({{
        type: "title",
        service_id: SERVICE_ID,
        title: current
      }});
    }}
  }};

  const readMessengerUnreadCount = () => {{
    // 1. Primary source: Messenger nav button inside Facebook's banner (React updates its aria-label
    //    even while [role="banner"] is hidden). Never reads the global Notifications bell.
    const bannerBtn = document.querySelector('[role="banner"] [aria-label*="Messenger" i]');
    if (bannerBtn) {{
      const label = bannerBtn.getAttribute("aria-label") || "";
      const match = label.match(/(\d+)/);
      if (match) {{
        return Number(match[1]) || 0;
      }}
      const badgeEl = bannerBtn.querySelector('[aria-hidden="true"]');
      const badgeNum = badgeEl ? Number((badgeEl.textContent || "").trim()) : NaN;
      if (Number.isFinite(badgeNum) && badgeNum > 0) {{
        return badgeNum;
      }}
      return 0;
    }}

    // 2. Fallback: count conversation rows explicitly marked unread in the chat list.
    const rows = document.querySelectorAll('[role="grid"] [role="row"], [role="navigation"] [role="row"]');
    let unreadRows = 0;
    for (const row of rows) {{
      if (row.querySelector('[aria-label*="necitit" i], [aria-label*="unread" i]')) {{
        unreadRows += 1;
      }}
    }}
    return unreadRows;
  }};

  const readGmailUnreadCount = () => {{
    const inboxLink = document.querySelector('a[href*="#inbox"]');
    if (inboxLink) {{
      const navRow =
        inboxLink.closest('[role="treeitem"], .TN, tr, div') ||
        inboxLink.parentElement?.parentElement;
      const badgeEl = navRow?.querySelector(".bsU");
      if (badgeEl) {{
        const n = Number((badgeEl.textContent || "").replace(/[^\d]/g, ""));
        if (Number.isFinite(n) && n > 0) return n;
      }}
      const label =
        inboxLink.getAttribute("aria-label") || navRow?.getAttribute("aria-label") || "";
      const m = label.match(/(\d[\d.,\s]*)/);
      if (m) {{
        const n = Number(m[1].replace(/[^\d]/g, ""));
        if (Number.isFinite(n) && n > 0) return n;
      }}
    }}

    const titleMatch = String(document.title || "").match(
      /^(?:Inbox|Mesaje primite|Priority Inbox|Posteingang|Bo[iî]te de r[eé]ception|Bandeja de entrada)\s*\(([\d.,\s]+)\)/i
    );
    if (titleMatch) {{
      const n = Number(titleMatch[1].replace(/[^\d]/g, ""));
      if (Number.isFinite(n)) return n;
    }}
    return 0;
  }};

  const readOutlookUnreadCount = () => {{
    const inboxItem = document.querySelector(
      '[role="treeitem"][data-folder-name="inbox" i], [role="treeitem"][aria-label*="Inbox" i], [role="treeitem"][aria-label*="Mesaje primite" i], [role="treeitem"][aria-label*="Primite" i]'
    );
    if (inboxItem) {{
      const label = inboxItem.getAttribute("aria-label") || "";
      const labeledMatch =
        label.match(/(\d[\d.,]*)\s*(?:unread|necitit)/i) ||
        label.match(/(?:unread|necitit)[^0-9]*(\d[\d.,]*)/i);
      if (labeledMatch) {{
        const n = Number(labeledMatch[1].replace(/[^\d]/g, ""));
        if (Number.isFinite(n)) return n;
      }}
      const badgeSpan = inboxItem.querySelector('[aria-hidden="true"], span[title]');
      const textNum = badgeSpan ? (badgeSpan.textContent || "").trim() : "";
      if (/^\d[\d.,]*$/.test(textNum)) {{
        const n = Number(textNum.replace(/[^\d]/g, ""));
        if (Number.isFinite(n)) return n;
      }}
    }}
    return 0;
  }};

  const readDomUnreadCount = () => {{
    if (SERVICE_ID === "messenger") return readMessengerUnreadCount();
    if (SERVICE_ID === "gmail") return readGmailUnreadCount();
    if (SERVICE_ID === "outlook") return readOutlookUnreadCount();
    return 0;
  }};

  let lastDomUnread = -1;
  const emitDomUnread = () => {{
    if (!USES_DOM_UNREAD) return;
    const count = readDomUnreadCount();
    if (count !== lastDomUnread) {{
      lastDomUnread = count;
      post({{
        type: "unread",
        service_id: SERVICE_ID,
        count,
        dot: false
      }});
    }}
  }};

  const installTitleObserver = () => {{
    if (USES_DOM_UNREAD) {{
      const intervalMs = SERVICE_ID === "messenger" ? 1500 : 2000;
      emitDomUnread();
      setInterval(emitDomUnread, intervalMs);
      window.addEventListener("click", () => setTimeout(emitDomUnread, 300), true);
      document.addEventListener("visibilitychange", emitDomUnread);
      return;
    }}

    emitTitle();
    const titleEl = document.querySelector("title");
    if (titleEl) {{
      const obs = new MutationObserver(() => emitTitle());
      obs.observe(titleEl, {{ subtree: true, childList: true, characterData: true }});
    }}
    setInterval(emitTitle, 2000);
  }};

  // 3. Forward CrisBox global shortcuts even when keyboard focus is inside a service WebView2.
  window.addEventListener("keydown", (e) => {{
    if (e.ctrlKey && !e.altKey && !e.shiftKey) {{
      if (e.key >= "1" && e.key <= "9") {{
        e.preventDefault();
        e.stopPropagation();
        post({{ type: "shortcut", action: "switch_index", index: Number(e.key) - 1 }});
        return;
      }}
      const k = e.key.toLowerCase();
      if (k === "r") {{
        e.preventDefault();
        e.stopPropagation();
        post({{ type: "shortcut", action: "reload" }});
        return;
      }}
      if (e.key === "=" || e.key === "+") {{
        e.preventDefault();
        e.stopPropagation();
        post({{ type: "shortcut", action: "zoom_in" }});
        return;
      }}
      if (e.key === "-") {{
        e.preventDefault();
        e.stopPropagation();
        post({{ type: "shortcut", action: "zoom_out" }});
        return;
      }}
      if (e.key === "0") {{
        e.preventDefault();
        e.stopPropagation();
        post({{ type: "shortcut", action: "zoom_reset" }});
        return;
      }}
      if (e.key === ",") {{
        e.preventDefault();
        e.stopPropagation();
        post({{ type: "shortcut", action: "toggle_settings" }});
        return;
      }}
    }} else if (e.key === "F5" && !e.ctrlKey && !e.altKey) {{
      e.preventDefault();
      e.stopPropagation();
      post({{ type: "shortcut", action: "reload" }});
    }}
  }}, true);

  // 4. Manage Messenger cleanup class strictly on /messages routes (never hide login/2FA/PIN UI).
  const syncMessengerClass = () => {{
    if (SERVICE_ID !== "messenger") return;
    const isMessagesRoute = location.pathname === "/messages" || location.pathname.startsWith("/messages/");
    if (document.documentElement) {{
      document.documentElement.classList.toggle("crisbox-messenger-clean", isMessagesRoute);
    }}
    if (document.body) {{
      document.body.classList.toggle("crisbox-messenger-clean", isMessagesRoute);
    }}
  }};

  // 5. Inject and live-update cleanup & custom CSS.
  const ensureStyleTag = (id, css) => {{
    const parent = document.head || document.documentElement;
    if (!parent) return;
    let tag = document.getElementById(id);
    if (!tag) {{
      tag = document.createElement("style");
      tag.id = id;
      parent.appendChild(tag);
    }}
    if (tag.textContent !== css) {{
      tag.textContent = css;
    }}
  }};

  const applyStyles = () => {{
    syncMessengerClass();
    ensureStyleTag("crisbox-cleanup-css", cleanupCss);
    ensureStyleTag("crisbox-custom-css", customCss);
  }};

  window.__CRISBOX_SET_CSS__ = (nextCleanup, nextCustom) => {{
    cleanupCss = String(nextCleanup ?? "");
    customCss = String(nextCustom ?? "");
    applyStyles();
  }};

  const onReady = () => {{
    installTitleObserver();
    applyStyles();

    if (SERVICE_ID === "messenger") {{
      window.addEventListener("popstate", applyStyles);
      setInterval(() => {{
        applyStyles();
      }}, 1000);
    }}

    if (customJs && customJs.trim().length > 0) {{
      try {{
        (new Function(customJs))();
      }} catch (err) {{
        console.error("[CrisBox Custom JS]", err);
      }}
    }}
  }};

  if (document.readyState === "loading") {{
    document.addEventListener("DOMContentLoaded", onReady, {{ once: true }});
  }} else {{
    onReady();
  }}
}})();"##,
    )
}
