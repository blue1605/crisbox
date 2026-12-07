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

  // 0. Capture the blank-window external redirect pattern: const w = window.open("", "_blank"); w.location = url;
  try {{
    const OriginalOpen = window.open;
    const isExternalTarget = (u) =>
      typeof u === "string" &&
      (u.startsWith("http://") || u.startsWith("https://") || u.startsWith("mailto:") || u.startsWith("tel:"));
    window.open = function(url, target, features) {{
      const trimmed = url === undefined || url === null ? "" : String(url).trim();
      if (trimmed !== "" && trimmed.toLowerCase() !== "about:blank") {{
        return OriginalOpen.apply(window, arguments);
      }}
      let pendingHref = "";
      const forwardExternal = (nextUrl) => {{
        const s = nextUrl === undefined || nextUrl === null ? "" : String(nextUrl).trim();
        if (isExternalTarget(s)) {{
          pendingHref = s;
          post({{ type: "open_external", url: s }});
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
      document.documentElement.classList.toggle("rustbox-messenger-clean", isMessagesRoute);
    }}
    if (document.body) {{
      document.body.classList.toggle("rustbox-messenger-clean", isMessagesRoute);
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
    ensureStyleTag("rustbox-cleanup-css", cleanupCss);
    ensureStyleTag("rustbox-custom-css", customCss);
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
