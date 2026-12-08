export type SupportedLocale = 'en' | 'ro';

export const SUPPORTED_LOCALES: readonly SupportedLocale[] = ['en', 'ro'];

const TRANSLATIONS = {
  "aria.sidebar": ["Messaging services", "Servicii de mesagerie"],
  "aria.appList": ["Application list", "Lista aplicații"],
  "aria.navGroup": ["Page navigation", "Navigare pagină"],
  "aria.zoomGroup": ["Zoom control", "Control Zoom"],
  "aria.settings": ["CrisBox Settings", "Setări CrisBox"],
  "sidebar.sleepInactiveTitle": ["Sleep inactive services (save RAM)", "Hibernează serviciile inactive (economisește RAM)"],
  "sidebar.settingsTitle": ["Settings & Custom CSS/JS (Ctrl+,)", "Setări & Custom CSS/JS (Ctrl+,)"],
  "sidebar.quitTitle": ["Quit CrisBox completely (also exits System Tray)", "Închidere completă CrisBox (oprește și din System Tray)"],
  "sidebar.sleepSuffix": [" — Sleep", " — Sleep"],
  "sidebar.dragHint": ["Drag to reorder", "Trage pentru reordonare"],
  "sidebar.mutedTag": ["Muted", "Mut"],
  "topbar.status.active": ["Active", "Activ"],
  "topbar.status.sleeping": ["Sleep", "Sleep"],
  "topbar.pill.muted": ["Muted", "Mut"],
  "topbar.pill.offline": ["Offline", "Fără internet"],
  "topbar.sleepBtn.sleep": ["Sleep", "Sleep"],
  "topbar.sleepBtn.wake": ["Wake", "Trezește"],
  "topbar.dl.hideTitle": ["Hide", "Ascunde"],
  "topbar.dl.started": ["Downloading: {filename}", "Se descarcă: {filename}"],
  "topbar.dl.completed": ["Saved: {filename}", "Salvat: {filename}"],
  "topbar.dl.interrupted": ["Interrupted: {filename}", "Întrerupt: {filename}"],
  "topbar.dl.openHint": ["{path} • Click to reveal in folder", "{path} • Click pentru a deschide în folder"],
  "topbar.dl.defaultOpenTitle": ["Click to reveal file in folder", "Click pentru a deschide fișierul în folder"],
  "topbar.btn.back": ["Go back", "Înapoi în pagină"],
  "topbar.btn.forward": ["Go forward", "Înainte în pagină"],
  "topbar.btn.home": ["Return to service home page", "Revino la pagina principală a serviciului"],
  "topbar.btn.reload": ["Reload service (Ctrl+R)", "Reîncarcă serviciul (Ctrl+R)"],
  "topbar.btn.zoomOut": ["Zoom out (Ctrl+-)", "Micșorează zoom (Ctrl+-)"],
  "topbar.btn.zoomReset": ["Reset zoom to 100% (Ctrl+0)", "Resetează zoom la 100% (Ctrl+0)"],
  "topbar.btn.zoomIn": ["Zoom in (Ctrl++)", "Mărește zoom (Ctrl++)"],
  "topbar.btn.mute": ["Mute / Unmute sound & notifications", "Mut / Activează sunetul și notificările"],
  "topbar.btn.sleepToggle": ["Sleep / Wake service", "Hibernează / Trezește serviciul"],
  "topbar.btn.customCode": ["Custom CSS / JS editor for this service", "Editor Custom CSS / JS pentru acest serviciu"],
  "topbar.btn.openDownloads": ["Open downloads folder", "Deschide folderul de descărcări"],
  "topbar.btn.openExternal": ["Open in default browser", "Deschide în browserul implicit"],
  "stage.loading.title": ["Loading service...", "Se încarcă serviciul..."],
  "stage.loading.desc": ["Initializing service in WebView2.", "Se inițializează serviciul în WebView2."],
  "stage.sleeping.title": ["{name} is sleeping", "{name} este în modul Sleep"],
  "stage.sleeping.defaultTitle": ["Service is sleeping", "Serviciu în modul Sleep"],
  "stage.sleeping.desc": ["The WebView2 process was closed to free RAM. Your session and login stay safely stored on disk.", "Procesul WebView2 a fost închis pentru a elibera memoria RAM. Sesiunea și autentificarea sunt păstrate în siguranță pe disc."],
  "stage.sleeping.wakeNow": ["Wake now", "Trezește acum"],
  "tabs.general": ["General", "General"],
  "tabs.services": ["Services", "Servicii"],
  "tabs.custom": ["Custom CSS & JS", "Custom CSS & JS"],
  "settings.backToChat": ["Back to chat ✕", "Înapoi la chat ✕"],
  "settings.backToChatTitle": ["Back to messages (Esc)", "Înapoi la mesaje (Esc)"],
  "general.sectionBehavior": ["App & Windows Behavior", "Comportament aplicație & Windows"],
  "general.lang.title": ["Interface language", "Limbă interfață"],
  "general.lang.desc": ["Automatically follows your Windows display language, or choose a specific language.", "Urmează automat limba Windows sau alege manual limba preferată."],
  "general.lang.auto": ["Auto (Windows)", "Automat (Windows)"],
  "general.lang.en": ["English", "English"],
  "general.lang.ro": ["Română", "Română"],
  "general.autostart.title": ["Start automatically with Windows", "Pornire automată cu Windows"],
  "general.autostart.descHtml": ["Adds CrisBox to Windows startup (with <code>--minimized</code> argument).", "Adaugă CrisBox la pornirea Windows (cu argumentul <code>--minimized</code>)."],
  "general.startMin.title": ["Start minimized to System Tray", "Pornește minimizat în System Tray"],
  "general.startMin.desc": ["Launch directly into the Windows tray without showing the window.", "Deschide aplicația direct în bara de sistem la lansare."],
  "general.minTray.title": ["Minimize to System Tray on close (X)", "Minimizează în System Tray la închidere (X)"],
  "general.minTray.desc": ["Keep services running in the background for instant notifications.", "Păstrează serviciile active în fundal pentru notificări instant."],
  "general.hibChat.title": ["Auto-Sleep — Chat", "Hibernare automată — Chat"],
  "general.hibChat.desc": ["Closes inactive chat WebView2 processes to reduce RAM usage.", "Închide procesele WebView2 de chat inactive pentru a reduce RAM-ul."],
  "general.hibMail.title": ["Auto-Sleep — Mail", "Hibernare automată — Mail"],
  "general.hibMail.desc": ["Separate timer for Gmail, Yahoo, and Outlook (frees ~500 MB when you are not reading mail).", "Cronometru separat pentru Gmail, Yahoo și Outlook (eliberează ~500 MB când nu citești mailuri)."],
  "hib.off": ["Disabled", "Dezactivat"],
  "hib.sameAsChat": ["Same as Chat", "La fel ca Chat"],
  "hib.after5": ["After 5 minutes", "După 5 minute"],
  "hib.after10": ["After 10 minutes", "După 10 minute"],
  "hib.after15": ["After 15 minutes", "După 15 minute"],
  "hib.after30": ["After 30 minutes", "După 30 minute"],
  "hib.after60": ["After 60 minutes", "După 60 minute"],
  "general.downloadDir.title": ["Downloads folder", "Folder descărcări"],
  "general.downloadDir.default": ["Windows default", "Implicit Windows"],
  "general.downloadDir.defaultWithPath": ["Windows default ({path})", "Implicit Windows ({path})"],
  "general.downloadDir.pick": ["Choose folder...", "Alege folder..."],
  "general.downloadDir.reset": ["Windows default", "Implicit Windows"],
  "general.downloadDir.open": ["Open", "Deschide"],
  "general.quitBtn": ["Quit CrisBox completely", "Închidere completă CrisBox"],
  "general.saveBtn": ["Save general settings", "Salvează setările generale"],
  "general.sectionBackup": ["Transfer & Backup (Home ↔ Work)", "Transfer & Backup (Acasă ↔ Serviciu)"],
  "general.backupSettings.titleHtml": ["Settings (<code>.json</code>)", "Setări (<code>.json</code>)"],
  "general.backupSettings.desc": ["Transfers service list, sidebar order, custom apps, zoom, mute, and CSS/JS (no credentials).", "Transferă lista de servicii, ordinea, aplicațiile custom, zoom, mute și CSS/JS (fără date de login)."],
  "general.backupSettings.export": ["Export settings", "Exportă setări"],
  "general.backupSettings.import": ["Import settings", "Importă setări"],
  "general.backupFull.titleHtml": ["Full package with sessions (<code>.crisbox</code>, password encrypted)", "Pachet complet cu sesiuni (<code>.crisbox</code>, criptat cu parolă)"],
  "general.backupFull.desc": ["Includes settings + cookies and logged-in sessions (AES-256-GCM). CrisBox restarts automatically on import.", "Include setările + cookie-uri și sesiuni logate (AES-256-GCM). La import, CrisBox repornește automat."],
  "general.backupFull.passPlaceholder": ["Encryption passphrase (min 8 chars)", "Parolă criptare (minim 8 caractere)"],
  "general.backupFull.exportBtn": ["Full export (.crisbox)", "Export complet (.crisbox)"],
  "general.backupFull.importBtn": ["Full import (.crisbox)", "Import complet (.crisbox)"],
  "general.backupFull.multiPcHtml": ["<strong>Using two PCs at the same time:</strong> Gmail, Outlook, Yahoo, Discord, and Messenger tolerate transferred sessions directly. For WhatsApp, Telegram, and Google Messages, do not run the exact same cloned session simultaneously on two PCs (it may sign out both); for simultaneous use, import settings only (<code>.json</code>) and scan the QR code on the second PC.", "<strong>Atenție la folosirea simultană pe 2 PC-uri:</strong> Pentru Gmail, Outlook, Yahoo, Discord și Messenger transferul sesiunilor funcționează direct. Pentru WhatsApp, Telegram și Google Messages nu rula simultan aceeași sesiune clonată pe 2 PC-uri în același timp (poate deloga ambele PC-uri); dacă folosești ambele PC-uri simultan, importă doar setările (<code>.json</code>) și scanează codul QR pe al doilea PC."],
  "general.sectionStorage": ["Storage & Cache", "Stocare & Cache"],
  "general.storage.title": ["Disk space used", "Spațiu utilizat pe disc"],
  "general.storage.calculating": ["Calculating profile and cache disk usage...", "Se calculează spațiul ocupat de profil și cache..."],
  "general.storage.summary": ["Shared profile: {profile} • Reclaimable cache: {cache}", "Profil partajat: {profile} • Cache recuperabil: {cache}"],
  "general.storage.error": ["Could not compute disk sizes.", "Nu s-au putut calcula dimensiunile de pe disc."],
  "general.storage.clearCache": ["Clear global cache (keep logins)", "Curăță cache global (păstrează login-urile)"],
  "general.storage.cleanLegacy": ["Delete old RustBox backup", "Șterge backup vechi RustBox"],
  "general.storage.cleanLegacyWithSize": ["Delete old backup ({size})", "Șterge backup vechi ({size})"],
  "general.sectionShortcuts": ["Keyboard Shortcuts", "Scurtături de tastatură"],
  "shortcut.switch": ["Quickly switch between enabled services", "Comută rapid între serviciile active"],
  "shortcut.reload": ["Reload active service", "Reîncarcă serviciul activ"],
  "shortcut.zoom": ["Zoom in / Zoom out", "Mărește / Micșorează zoom-ul"],
  "shortcut.zoomReset": ["Reset zoom to 100%", "Resetează zoom-ul la 100%"],
  "shortcut.settings": ["Open / Close settings", "Deschide / Închide setările"],
  "shortcut.rightClick": ["Right-click", "Click dreapta"],
  "shortcut.contextMenu": ["Quick context menu on any sidebar service", "Meniu rapid pe orice serviciu din sidebar"],
  "services.addTitle": ["+ Add custom service", "+ Adaugă serviciu custom"],
  "services.namePlaceholder": ["Name (e.g. Second Gmail, Proton Mail, Slack)", "Nume (ex: Gmail Secundar, Proton Mail, Slack)"],
  "services.urlPlaceholder": ["URL (e.g. https://mail.google.com/mail/u/1/)", "URL (ex: https://mail.google.com/mail/u/1/)"],
  "services.catAria": ["Service category", "Categorie serviciu"],
  "services.addBtn": ["Add", "Adaugă"],
  "services.status.hidden": ["Hidden", "Ascuns"],
  "services.status.sleep": ["Sleep", "Sleep"],
  "services.status.loaded": ["Loaded", "Încărcat"],
  "services.customPill": ["Custom", "Custom"],
  "services.removeBtn": ["Delete", "Șterge"],
  "services.moveUpTitle": ["Move up", "Mută mai sus"],
  "services.moveDownTitle": ["Move down", "Mută mai jos"],
  "services.enabledLabel": ["Visible in sidebar", "Activ în sidebar"],
  "services.atLeastOneTitle": ["At least one enabled service must remain", "Trebuie să rămână cel puțin un serviciu activ"],
  "services.autoLoadLabel": ["Auto-load on startup (for notifications)", "Încarcă automat la pornire (pt. notificări)"],
  "services.preventHibLabel": ["Keep awake (disable auto-sleep)", "Nu hiberna automat"],
  "services.mutedLabel": ["Muted (no sound or notifications)", "Mut (fără sunet și notificări)"],
  "services.tgVariantLabel": ["Telegram Web version", "Versiune Telegram Web"],
  "services.tgVariantK": ["Web K (classic)", "Web K (clasic)"],
  "services.tgVariantA": ["Web A (React — stable on video/sleep)", "Web A (React — stabil la video/sleep)"],
  "services.btnWake": ["Wake", "Trezește"],
  "services.btnSleep": ["Sleep", "Sleep"],
  "services.btnReload": ["Reload", "Reîncarcă"],
  "services.btnClearCache": ["Clear cache", "Curăță cache"],
  "services.btnResetSession": ["Reset session", "Reset sesiune"],
  "services.btnResetSessionTitle": ["Deletes all data and cookies for this service", "Șterge toate datele și cookie-urile acestui serviciu"],
  "services.btnCustomCssJs": ["CSS / JS", "CSS / JS"],
  "custom.enablePrefix": ["Enable Custom CSS / JS for ", "Activează Custom CSS / JS pentru "],
  "custom.enableDesc": ["Scripts are automatically injected every time this service loads.", "Scripturile se injectează automat la fiecare încărcare a acestui serviciu."],
  "custom.cleanupTitle": ["Automatic UI cleanup", "Curățare automată UI"],
  "custom.copyPreset": ["Copy preset into CSS", "Copiază preset în CSS"],
  "custom.cssLabel": ["Custom CSS", "Custom CSS"],
  "custom.cssHint": ["Live apply updates the page immediately without reloading", "Aplicarea live actualizează imediat pagina fără reload"],
  "custom.cssPlaceholder": ["/* e.g. hide elements or tweak fonts/colors */", "/* Ex: ascunde elemente sau schimbă fontul/culorile */"],
  "custom.jsLabel": ["Custom JavaScript", "Custom JavaScript"],
  "custom.jsHint": ["Runs at DOMContentLoaded (requires reload)", "Rulează la DOMContentLoaded (necesită reîncărcare)"],
  "custom.jsPlaceholder": ["// e.g. console.log('CrisBox custom JS active');", "// Ex: console.log('CrisBox custom JS activ');"],
  "custom.applyLive": ["Apply CSS live", "Aplică CSS live"],
  "custom.saveReload": ["Save & Reload", "Salvează & Reîncarcă"],
  "preset.messenger.title": ["Auto-clean Facebook UI (hides Facebook top bar)", "Curățare automată UI Facebook (ascunde header-ul Facebook)"],
  "preset.messenger.desc": ["Applies strictly on /messages routes; never affects login or 2FA.", "Se aplică strict pe rutele /messages; nu afectează login-ul sau 2FA."],
  "preset.yahoo.title": ["Auto-hide Yahoo Mail ads", "Curățare automată reclame Yahoo Mail"],
  "preset.yahoo.desc": ["Hides the right-rail ad column and promotional slots.", "Ascunde coloana laterală de reclame și sloturile promoționale."],
  "preset.outlook.title": ["Auto-hide Outlook.com ads", "Curățare automată reclame Outlook.com"],
  "preset.outlook.desc": ["Hides the ad panel and Microsoft 365 upsell banners.", "Ascunde panoul de reclame și bannerele Microsoft 365."],
  "toast.error": ["Error: {err}", "Eroare: {err}"],
  "toast.tgSwitched": ["Telegram switched to Web {variant} (if login is requested, scan the QR code once).", "Telegram a fost comutat pe Web {variant} (dacă cere login, scanează codul QR o singură dată)."],
  "toast.reloading": ["Reloading {name}...", "Se reîncarcă {name}..."],
  "toast.cacheCleared": ["Cache cleared for {name} (session preserved).", "Cache-ul pentru {name} a fost curățat (sesiunea păstrată)."],
  "toast.sessionReset": ["Session for {name} has been completely reset.", "Sesiunea pentru {name} a fost resetată complet."],
  "toast.serviceRemoved": ["Service {name} has been deleted.", "Serviciul {name} a fost șters."],
  "toast.sleepInactive": ["Inactive services have been put to sleep.", "Serviciile inactive au fost puse în modul Sleep."],
  "toast.downloadDirSet": ["Downloads folder set to: {dir}", "Folderul de descărcări a fost setat: {dir}"],
  "toast.downloadDirReset": ["Downloads folder reset to default ({dir}).", "Folderul de descărcări a revenit la implicit ({dir})."],
  "toast.generalSaved": ["General settings saved.", "Setările generale au fost salvate."],
  "toast.languageChanged": ["Language updated.", "Limba interfeței a fost actualizată."],
  "toast.settingsExported": ["Settings exported to .json.", "Setările au fost exportate în .json."],
  "toast.settingsExportErr": ["Settings export error: {err}", "Eroare export setări: {err}"],
  "toast.settingsImported": ["Settings imported ({count} services configured).", "Setările au fost importate ({count} servicii configurate)."],
  "toast.settingsImportErr": ["Settings import error: {err}", "Eroare import setări: {err}"],
  "toast.passphraseMin": ["Enter an encryption passphrase of at least 8 characters.", "Introdu o parolă de minim 8 caractere pentru criptare."],
  "toast.exportPreparing": ["Preparing encrypted export (services temporarily go to sleep)...", "Se pregătește exportul criptat (serviciile trec temporar pe Sleep)..."],
  "toast.exportSaved": ["Encrypted backup saved ({cookies} cookies, {size}).", "Backup criptat salvat ({cookies} cookie-uri, {size})."],
  "toast.exportErr": ["Full export error: {err}", "Eroare export complet: {err}"],
  "toast.importNeedPass": ["Enter the .crisbox file passphrase to import.", "Introdu parola fișierului .crisbox pentru import."],
  "toast.importPreparing": ["Import staged ({cookies} cookies, {services} services). CrisBox is restarting...", "Import pregătit ({cookies} cookie-uri, {services} servicii). CrisBox repornește..."],
  "toast.importErr": ["Full import error: {err}", "Eroare import complet: {err}"],
  "toast.globalCacheCleared": ["Cache cleared ({freed} freed; logins preserved).", "Cache curățat ({freed} eliberați; login-urile au fost păstrate)."],
  "toast.globalCacheErr": ["Cache cleanup error: {err}", "Eroare curățare cache: {err}"],
  "toast.legacyDeleted": ["Old backup deleted ({freed} freed).", "Backup vechi șters ({freed} eliberați)."],
  "toast.legacyDeleteErr": ["Failed to delete old backup: {err}", "Eroare la ștergerea backup-ului: {err}"],
  "toast.customNeedFields": ["Enter both service name and URL.", "Completează atât numele cât și URL-ul serviciului."],
  "toast.customAdded": ["Service \"{name}\" added!", "Serviciul „{name}” a fost adăugat!"],
  "toast.presetCopied": ["Cleanup preset copied into CSS editor.", "Presetul de curățare a fost copiat în editor."],
  "toast.customSavedReload": ["Custom code saved and service reloaded.", "Codul custom a fost salvat și serviciul reîncărcat."],
  "toast.customSavedLive": ["CSS applied live!", "CSS-ul a fost aplicat live!"],
  "toast.importApplied": ["Sessions and settings restored ({cookies} cookies).", "Sesiunile și setările au fost restaurate ({cookies} cookie-uri)."],
  "confirm.resetSession": ["Are you sure you want to completely reset the session for {name}? You will need to sign in again.", "Sigur dorești să resetezi complet sesiunea pentru {name}? Va trebui să te autentifici din nou."],
  "confirm.removeService": ["Delete custom service \"{name}\" from CrisBox?", "Ștergi serviciul custom „{name}” din CrisBox?"],
  "confirm.importFull": ["Full import will replace your local settings and sessions with the .crisbox archive and restart CrisBox. Continue?", "Importul complet va înlocui setările și sesiunile locale cu cele din arhiva .crisbox și va reporni CrisBox. Continui?"],
  "confirm.cleanLegacy": ["Permanently delete the old RustBox backup and temporary folder? Active CrisBox sessions are NOT affected.", "Ștergi definitiv vechiul backup RustBox și folderul temporar vechi? Sesiunile active CrisBox NU sunt afectate."],
} as const satisfies Record<string, readonly [string, string]>;

export type I18nKey = keyof typeof TRANSLATIONS;
let activeLocale: SupportedLocale = detectBrowserLocale();

export function detectBrowserLocale(): SupportedLocale {
  const nav =
    typeof navigator !== 'undefined'
      ? (navigator.language || navigator.languages?.[0] || 'en').toLowerCase()
      : 'en';
  return nav.startsWith('ro') ? 'ro' : 'en';
}

export function resolveLocale(setting?: string | null): SupportedLocale {
  const normalized = (setting ?? 'auto').trim().toLowerCase();
  if (normalized === 'en' || normalized === 'ro') {
    return normalized;
  }
  return detectBrowserLocale();
}

export function getLocale(): SupportedLocale {
  return activeLocale;
}

export function setLocale(locale: SupportedLocale) {
  activeLocale = locale;
  if (typeof document !== 'undefined') {
    document.documentElement.lang = locale;
  }
}

export function t(key: I18nKey, params?: Record<string, string | number>): string {
  const pair = TRANSLATIONS[key];
  let text: string = (activeLocale === 'ro' ? pair?.[1] : pair?.[0]) ?? pair?.[0] ?? key;
  if (params) {
    for (const [k, v] of Object.entries(params)) {
      text = text.replaceAll(`{${k}}`, String(v));
    }
  }
  return text;
}

export function getDictionaryKeys(locale: SupportedLocale): I18nKey[] {
  const idx = locale === 'ro' ? 1 : 0;
  return (Object.keys(TRANSLATIONS) as I18nKey[]).filter((k) => Boolean(TRANSLATIONS[k][idx]));
}

export function applyStaticTranslations() {
  if (typeof document === 'undefined') return;
  document.documentElement.lang = activeLocale;

  document.querySelectorAll<HTMLElement>('[data-i18n]').forEach((el) => {
    const key = el.dataset.i18n as I18nKey | undefined;
    if (key) el.textContent = t(key);
  });

  document.querySelectorAll<HTMLElement>('[data-i18n-html]').forEach((el) => {
    const key = el.dataset.i18nHtml as I18nKey | undefined;
    if (key) el.innerHTML = t(key);
  });

  document.querySelectorAll<HTMLElement>('[data-i18n-title]').forEach((el) => {
    const key = el.dataset.i18nTitle as I18nKey | undefined;
    if (key) el.title = t(key);
  });

  document
    .querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('[data-i18n-placeholder]')
    .forEach((el) => {
      const key = el.dataset.i18nPlaceholder as I18nKey | undefined;
      if (key) el.placeholder = t(key);
    });

  document.querySelectorAll<HTMLElement>('[data-i18n-aria]').forEach((el) => {
    const key = el.dataset.i18nAria as I18nKey | undefined;
    if (key) el.setAttribute('aria-label', t(key));
  });
}
