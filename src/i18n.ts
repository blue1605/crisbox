export type SupportedLocale = 'en' | 'ro';

export const SUPPORTED_LOCALES: readonly SupportedLocale[] = ['en', 'ro'];

const en = {
  'aria.sidebar': 'Messaging services',
  'aria.appList': 'Application list',
  'aria.navGroup': 'Page navigation',
  'aria.zoomGroup': 'Zoom control',
  'aria.settings': 'CrisBox Settings',

  'sidebar.sleepInactiveTitle': 'Sleep inactive services (save RAM)',
  'sidebar.settingsTitle': 'Settings & Custom CSS/JS (Ctrl+,)',
  'sidebar.quitTitle': 'Quit CrisBox completely (also exits System Tray)',
  'sidebar.sleepSuffix': ' — Sleep',
  'sidebar.dragHint': 'Drag to reorder',
  'sidebar.mutedTag': 'Muted',

  'topbar.status.active': 'Active',
  'topbar.status.sleeping': 'Sleep',
  'topbar.pill.muted': 'Muted',
  'topbar.pill.offline': 'Offline',
  'topbar.sleepBtn.sleep': 'Sleep',
  'topbar.sleepBtn.wake': 'Wake',
  'topbar.dl.hideTitle': 'Hide',
  'topbar.dl.started': 'Downloading: {filename}',
  'topbar.dl.completed': 'Saved: {filename}',
  'topbar.dl.interrupted': 'Interrupted: {filename}',
  'topbar.dl.openHint': '{path} • Click to reveal in folder',
  'topbar.dl.defaultOpenTitle': 'Click to reveal file in folder',

  'topbar.btn.back': 'Go back',
  'topbar.btn.forward': 'Go forward',
  'topbar.btn.home': 'Return to service home page',
  'topbar.btn.reload': 'Reload service (Ctrl+R)',
  'topbar.btn.zoomOut': 'Zoom out (Ctrl+-)',
  'topbar.btn.zoomReset': 'Reset zoom to 100% (Ctrl+0)',
  'topbar.btn.zoomIn': 'Zoom in (Ctrl++)',
  'topbar.btn.mute': 'Mute / Unmute sound & notifications',
  'topbar.btn.sleepToggle': 'Sleep / Wake service',
  'topbar.btn.customCode': 'Custom CSS / JS editor for this service',
  'topbar.btn.openDownloads': 'Open downloads folder',
  'topbar.btn.openExternal': 'Open in default browser',

  'stage.loading.title': 'Loading service...',
  'stage.loading.desc': 'Initializing service in WebView2.',
  'stage.sleeping.title': '{name} is sleeping',
  'stage.sleeping.defaultTitle': 'Service is sleeping',
  'stage.sleeping.desc':
    'The WebView2 process was closed to free RAM. Your session and login stay safely stored on disk.',
  'stage.sleeping.wakeNow': 'Wake now',

  'tabs.general': 'General',
  'tabs.services': 'Services',
  'tabs.custom': 'Custom CSS & JS',
  'settings.backToChat': 'Back to chat ✕',
  'settings.backToChatTitle': 'Back to messages (Esc)',

  'general.sectionBehavior': 'App & Windows Behavior',
  'general.lang.title': 'Interface language',
  'general.lang.desc':
    'Automatically follows your Windows display language, or choose a specific language.',
  'general.lang.auto': 'Auto (Windows)',
  'general.lang.en': 'English',
  'general.lang.ro': 'Română',

  'general.autostart.title': 'Start automatically with Windows',
  'general.autostart.descHtml':
    'Adds CrisBox to Windows startup (with <code>--minimized</code> argument).',
  'general.startMin.title': 'Start minimized to System Tray',
  'general.startMin.desc': 'Launch directly into the Windows tray without showing the window.',
  'general.minTray.title': 'Minimize to System Tray on close (X)',
  'general.minTray.desc': 'Keep services running in the background for instant notifications.',
  'general.hibChat.title': 'Auto-Sleep — Chat',
  'general.hibChat.desc': 'Closes inactive chat WebView2 processes to reduce RAM usage.',
  'general.hibMail.title': 'Auto-Sleep — Mail',
  'general.hibMail.desc':
    'Separate timer for Gmail, Yahoo, and Outlook (frees ~500 MB when you are not reading mail).',

  'hib.off': 'Disabled',
  'hib.sameAsChat': 'Same as Chat',
  'hib.after5': 'After 5 minutes',
  'hib.after10': 'After 10 minutes',
  'hib.after15': 'After 15 minutes',
  'hib.after30': 'After 30 minutes',
  'hib.after60': 'After 60 minutes',

  'general.downloadDir.title': 'Downloads folder',
  'general.downloadDir.default': 'Windows default',
  'general.downloadDir.defaultWithPath': 'Windows default ({path})',
  'general.downloadDir.pick': 'Choose folder...',
  'general.downloadDir.reset': 'Windows default',
  'general.downloadDir.open': 'Open',
  'general.quitBtn': 'Quit CrisBox completely',
  'general.saveBtn': 'Save general settings',

  'general.sectionBackup': 'Transfer & Backup (Home ↔ Work)',
  'general.backupSettings.titleHtml': 'Settings (<code>.json</code>)',
  'general.backupSettings.desc':
    'Transfers service list, sidebar order, custom apps, zoom, mute, and CSS/JS (no credentials).',
  'general.backupSettings.export': 'Export settings',
  'general.backupSettings.import': 'Import settings',

  'general.backupFull.titleHtml':
    'Full package with sessions (<code>.crisbox</code>, password encrypted)',
  'general.backupFull.desc':
    'Includes settings + cookies and logged-in sessions (AES-256-GCM). CrisBox restarts automatically on import.',
  'general.backupFull.passPlaceholder': 'Encryption passphrase (min 8 chars)',
  'general.backupFull.exportBtn': 'Full export (.crisbox)',
  'general.backupFull.importBtn': 'Full import (.crisbox)',
  'general.backupFull.multiPcHtml':
    '<strong>Using two PCs at the same time:</strong> Gmail, Outlook, Yahoo, Discord, and Messenger tolerate transferred sessions directly. For WhatsApp, Telegram, and Google Messages, do not run the exact same cloned session simultaneously on two PCs (it may sign out both); for simultaneous use, import settings only (<code>.json</code>) and scan the QR code on the second PC.',

  'general.sectionStorage': 'Storage & Cache',
  'general.storage.title': 'Disk space used',
  'general.storage.calculating': 'Calculating profile and cache disk usage...',
  'general.storage.summary': 'Shared profile: {profile} • Reclaimable cache: {cache}',
  'general.storage.error': 'Could not compute disk sizes.',
  'general.storage.clearCache': 'Clear global cache (keep logins)',
  'general.storage.cleanLegacy': 'Delete old RustBox backup',
  'general.storage.cleanLegacyWithSize': 'Delete old backup ({size})',

  'general.sectionShortcuts': 'Keyboard Shortcuts',
  'shortcut.switch': 'Quickly switch between enabled services',
  'shortcut.reload': 'Reload active service',
  'shortcut.zoom': 'Zoom in / Zoom out',
  'shortcut.zoomReset': 'Reset zoom to 100%',
  'shortcut.settings': 'Open / Close settings',
  'shortcut.rightClick': 'Right-click',
  'shortcut.contextMenu': 'Quick context menu on any sidebar service',

  'services.addTitle': '+ Add custom service',
  'services.namePlaceholder': 'Name (e.g. Second Gmail, Proton Mail, Slack)',
  'services.urlPlaceholder': 'URL (e.g. https://mail.google.com/mail/u/1/)',
  'services.catAria': 'Service category',
  'services.addBtn': 'Add',
  'services.status.hidden': 'Hidden',
  'services.status.sleep': 'Sleep',
  'services.status.loaded': 'Loaded',
  'services.customPill': 'Custom',
  'services.removeBtn': 'Delete',
  'services.moveUpTitle': 'Move up',
  'services.moveDownTitle': 'Move down',
  'services.enabledLabel': 'Visible in sidebar',
  'services.atLeastOneTitle': 'At least one enabled service must remain',
  'services.autoLoadLabel': 'Auto-load on startup (for notifications)',
  'services.preventHibLabel': 'Keep awake (disable auto-sleep)',
  'services.mutedLabel': 'Muted (no sound or notifications)',
  'services.tgVariantLabel': 'Telegram Web version',
  'services.tgVariantK': 'Web K (classic)',
  'services.tgVariantA': 'Web A (React — stable on video/sleep)',
  'services.btnWake': 'Wake',
  'services.btnSleep': 'Sleep',
  'services.btnReload': 'Reload',
  'services.btnClearCache': 'Clear cache',
  'services.btnResetSession': 'Reset session',
  'services.btnResetSessionTitle': 'Deletes all data and cookies for this service',
  'services.btnCustomCssJs': 'CSS / JS',

  'custom.enablePrefix': 'Enable Custom CSS / JS for ',
  'custom.enableDesc': 'Scripts are automatically injected every time this service loads.',
  'custom.cleanupTitle': 'Automatic UI cleanup',
  'custom.copyPreset': 'Copy preset into CSS',
  'custom.cssLabel': 'Custom CSS',
  'custom.cssHint': 'Live apply updates the page immediately without reloading',
  'custom.cssPlaceholder': '/* e.g. hide elements or tweak fonts/colors */',
  'custom.jsLabel': 'Custom JavaScript',
  'custom.jsHint': 'Runs at DOMContentLoaded (requires reload)',
  'custom.jsPlaceholder': "// e.g. console.log('CrisBox custom JS active');",
  'custom.applyLive': 'Apply CSS live',
  'custom.saveReload': 'Save & Reload',

  'preset.messenger.title': 'Auto-clean Facebook UI (hides Facebook top bar)',
  'preset.messenger.desc': 'Applies strictly on /messages routes; never affects login or 2FA.',
  'preset.yahoo.title': 'Auto-hide Yahoo Mail ads',
  'preset.yahoo.desc': 'Hides the right-rail ad column and promotional slots.',
  'preset.outlook.title': 'Auto-hide Outlook.com ads',
  'preset.outlook.desc': 'Hides the ad panel and Microsoft 365 upsell banners.',

  'toast.error': 'Error: {err}',
  'toast.tgSwitched':
    'Telegram switched to Web {variant} (if login is requested, scan the QR code once).',
  'toast.reloading': 'Reloading {name}...',
  'toast.cacheCleared': 'Cache cleared for {name} (session preserved).',
  'toast.sessionReset': 'Session for {name} has been completely reset.',
  'toast.serviceRemoved': 'Service {name} has been deleted.',
  'toast.sleepInactive': 'Inactive services have been put to sleep.',
  'toast.downloadDirSet': 'Downloads folder set to: {dir}',
  'toast.downloadDirReset': 'Downloads folder reset to default ({dir}).',
  'toast.generalSaved': 'General settings saved.',
  'toast.languageChanged': 'Language updated.',
  'toast.settingsExported': 'Settings exported to .json.',
  'toast.settingsExportErr': 'Settings export error: {err}',
  'toast.settingsImported': 'Settings imported ({count} services configured).',
  'toast.settingsImportErr': 'Settings import error: {err}',
  'toast.passphraseMin': 'Enter an encryption passphrase of at least 8 characters.',
  'toast.exportPreparing': 'Preparing encrypted export (services temporarily go to sleep)...',
  'toast.exportSaved': 'Encrypted backup saved ({cookies} cookies, {size}).',
  'toast.exportErr': 'Full export error: {err}',
  'toast.importNeedPass': 'Enter the .crisbox file passphrase to import.',
  'toast.importPreparing':
    'Import staged ({cookies} cookies, {services} services). CrisBox is restarting...',
  'toast.importErr': 'Full import error: {err}',
  'toast.globalCacheCleared': 'Cache cleared ({freed} freed; logins preserved).',
  'toast.globalCacheErr': 'Cache cleanup error: {err}',
  'toast.legacyDeleted': 'Old backup deleted ({freed} freed).',
  'toast.legacyDeleteErr': 'Failed to delete old backup: {err}',
  'toast.customNeedFields': 'Enter both service name and URL.',
  'toast.customAdded': 'Service "{name}" added!',
  'toast.presetCopied': 'Cleanup preset copied into CSS editor.',
  'toast.customSavedReload': 'Custom code saved and service reloaded.',
  'toast.customSavedLive': 'CSS applied live!',
  'toast.importApplied': 'Sessions and settings restored ({cookies} cookies).',

  'confirm.resetSession':
    'Are you sure you want to completely reset the session for {name}? You will need to sign in again.',
  'confirm.removeService': 'Delete custom service "{name}" from CrisBox?',
  'confirm.importFull':
    'Full import will replace your local settings and sessions with the .crisbox archive and restart CrisBox. Continue?',
  'confirm.cleanLegacy':
    'Permanently delete the old RustBox backup and temporary folder? Active CrisBox sessions are NOT affected.',
} as const;

export type I18nKey = keyof typeof en;

const ro: Record<I18nKey, string> = {
  'aria.sidebar': 'Servicii de mesagerie',
  'aria.appList': 'Lista aplicații',
  'aria.navGroup': 'Navigare pagină',
  'aria.zoomGroup': 'Control Zoom',
  'aria.settings': 'Setări CrisBox',

  'sidebar.sleepInactiveTitle': 'Hibernează serviciile inactive (economisește RAM)',
  'sidebar.settingsTitle': 'Setări & Custom CSS/JS (Ctrl+,)',
  'sidebar.quitTitle': 'Închidere completă CrisBox (oprește și din System Tray)',
  'sidebar.sleepSuffix': ' — Sleep',
  'sidebar.dragHint': 'Trage pentru reordonare',
  'sidebar.mutedTag': 'Mut',

  'topbar.status.active': 'Activ',
  'topbar.status.sleeping': 'Sleep',
  'topbar.pill.muted': 'Mut',
  'topbar.pill.offline': 'Fără internet',
  'topbar.sleepBtn.sleep': 'Sleep',
  'topbar.sleepBtn.wake': 'Trezește',
  'topbar.dl.hideTitle': 'Ascunde',
  'topbar.dl.started': 'Se descarcă: {filename}',
  'topbar.dl.completed': 'Salvat: {filename}',
  'topbar.dl.interrupted': 'Întrerupt: {filename}',
  'topbar.dl.openHint': '{path} • Click pentru a deschide în folder',
  'topbar.dl.defaultOpenTitle': 'Click pentru a deschide fișierul în folder',

  'topbar.btn.back': 'Înapoi în pagină',
  'topbar.btn.forward': 'Înainte în pagină',
  'topbar.btn.home': 'Revino la pagina principală a serviciului',
  'topbar.btn.reload': 'Reîncarcă serviciul (Ctrl+R)',
  'topbar.btn.zoomOut': 'Micșorează zoom (Ctrl+-)',
  'topbar.btn.zoomReset': 'Resetează zoom la 100% (Ctrl+0)',
  'topbar.btn.zoomIn': 'Mărește zoom (Ctrl++)',
  'topbar.btn.mute': 'Mut / Activează sunetul și notificările',
  'topbar.btn.sleepToggle': 'Hibernează / Trezește serviciul',
  'topbar.btn.customCode': 'Editor Custom CSS / JS pentru acest serviciu',
  'topbar.btn.openDownloads': 'Deschide folderul de descărcări',
  'topbar.btn.openExternal': 'Deschide în browserul implicit',

  'stage.loading.title': 'Se încarcă serviciul...',
  'stage.loading.desc': 'Se inițializează serviciul în WebView2.',
  'stage.sleeping.title': '{name} este în modul Sleep',
  'stage.sleeping.defaultTitle': 'Serviciu în modul Sleep',
  'stage.sleeping.desc':
    'Procesul WebView2 a fost închis pentru a elibera memoria RAM. Sesiunea și autentificarea sunt păstrate în siguranță pe disc.',
  'stage.sleeping.wakeNow': 'Trezește acum',

  'tabs.general': 'General',
  'tabs.services': 'Servicii',
  'tabs.custom': 'Custom CSS & JS',
  'settings.backToChat': 'Înapoi la chat ✕',
  'settings.backToChatTitle': 'Înapoi la mesaje (Esc)',

  'general.sectionBehavior': 'Comportament aplicație & Windows',
  'general.lang.title': 'Limbă interfață',
  'general.lang.desc':
    'Urmează automat limba Windows sau alege manual limba preferată.',
  'general.lang.auto': 'Automat (Windows)',
  'general.lang.en': 'English',
  'general.lang.ro': 'Română',

  'general.autostart.title': 'Pornire automată cu Windows',
  'general.autostart.descHtml':
    'Adaugă CrisBox la pornirea Windows (cu argumentul <code>--minimized</code>).',
  'general.startMin.title': 'Pornește minimizat în System Tray',
  'general.startMin.desc': 'Deschide aplicația direct în bara de sistem la lansare.',
  'general.minTray.title': 'Minimizează în System Tray la închidere (X)',
  'general.minTray.desc': 'Păstrează serviciile active în fundal pentru notificări instant.',
  'general.hibChat.title': 'Hibernare automată — Chat',
  'general.hibChat.desc': 'Închide procesele WebView2 de chat inactive pentru a reduce RAM-ul.',
  'general.hibMail.title': 'Hibernare automată — Mail',
  'general.hibMail.desc':
    'Cronometru separat pentru Gmail, Yahoo și Outlook (eliberează ~500 MB când nu citești mailuri).',

  'hib.off': 'Dezactivat',
  'hib.sameAsChat': 'La fel ca Chat',
  'hib.after5': 'După 5 minute',
  'hib.after10': 'După 10 minute',
  'hib.after15': 'După 15 minute',
  'hib.after30': 'După 30 minute',
  'hib.after60': 'După 60 minute',

  'general.downloadDir.title': 'Folder descărcări',
  'general.downloadDir.default': 'Implicit Windows',
  'general.downloadDir.defaultWithPath': 'Implicit Windows ({path})',
  'general.downloadDir.pick': 'Alege folder...',
  'general.downloadDir.reset': 'Implicit Windows',
  'general.downloadDir.open': 'Deschide',
  'general.quitBtn': 'Închidere completă CrisBox',
  'general.saveBtn': 'Salvează setările generale',

  'general.sectionBackup': 'Transfer & Backup (Acasă ↔ Serviciu)',
  'general.backupSettings.titleHtml': 'Setări (<code>.json</code>)',
  'general.backupSettings.desc':
    'Transferă lista de servicii, ordinea, aplicațiile custom, zoom, mute și CSS/JS (fără date de login).',
  'general.backupSettings.export': 'Exportă setări',
  'general.backupSettings.import': 'Importă setări',

  'general.backupFull.titleHtml':
    'Pachet complet cu sesiuni (<code>.crisbox</code>, criptat cu parolă)',
  'general.backupFull.desc':
    'Include setările + cookie-uri și sesiuni logate (AES-256-GCM). La import, CrisBox repornește automat.',
  'general.backupFull.passPlaceholder': 'Parolă criptare (minim 8 caractere)',
  'general.backupFull.exportBtn': 'Export complet (.crisbox)',
  'general.backupFull.importBtn': 'Import complet (.crisbox)',
  'general.backupFull.multiPcHtml':
    '<strong>Atenție la folosirea simultană pe 2 PC-uri:</strong> Pentru Gmail, Outlook, Yahoo, Discord și Messenger transferul sesiunilor funcționează direct. Pentru WhatsApp, Telegram și Google Messages nu rula simultan aceeași sesiune clonată pe 2 PC-uri în același timp (poate deloga ambele PC-uri); dacă folosești ambele PC-uri simultan, importă doar setările (<code>.json</code>) și scanează codul QR pe al doilea PC.',

  'general.sectionStorage': 'Stocare & Cache',
  'general.storage.title': 'Spațiu utilizat pe disc',
  'general.storage.calculating': 'Se calculează spațiul ocupat de profil și cache...',
  'general.storage.summary': 'Profil partajat: {profile} • Cache recuperabil: {cache}',
  'general.storage.error': 'Nu s-au putut calcula dimensiunile de pe disc.',
  'general.storage.clearCache': 'Curăță cache global (păstrează login-urile)',
  'general.storage.cleanLegacy': 'Șterge backup vechi RustBox',
  'general.storage.cleanLegacyWithSize': 'Șterge backup vechi ({size})',

  'general.sectionShortcuts': 'Scurtături de tastatură',
  'shortcut.switch': 'Comută rapid între serviciile active',
  'shortcut.reload': 'Reîncarcă serviciul activ',
  'shortcut.zoom': 'Mărește / Micșorează zoom-ul',
  'shortcut.zoomReset': 'Resetează zoom-ul la 100%',
  'shortcut.settings': 'Deschide / Închide setările',
  'shortcut.rightClick': 'Click dreapta',
  'shortcut.contextMenu': 'Meniu rapid pe orice serviciu din sidebar',

  'services.addTitle': '+ Adaugă serviciu custom',
  'services.namePlaceholder': 'Nume (ex: Gmail Secundar, Proton Mail, Slack)',
  'services.urlPlaceholder': 'URL (ex: https://mail.google.com/mail/u/1/)',
  'services.catAria': 'Categorie serviciu',
  'services.addBtn': 'Adaugă',
  'services.status.hidden': 'Ascuns',
  'services.status.sleep': 'Sleep',
  'services.status.loaded': 'Încărcat',
  'services.customPill': 'Custom',
  'services.removeBtn': 'Șterge',
  'services.moveUpTitle': 'Mută mai sus',
  'services.moveDownTitle': 'Mută mai jos',
  'services.enabledLabel': 'Activ în sidebar',
  'services.atLeastOneTitle': 'Trebuie să rămână cel puțin un serviciu activ',
  'services.autoLoadLabel': 'Încarcă automat la pornire (pt. notificări)',
  'services.preventHibLabel': 'Nu hiberna automat',
  'services.mutedLabel': 'Mut (fără sunet și notificări)',
  'services.tgVariantLabel': 'Versiune Telegram Web',
  'services.tgVariantK': 'Web K (clasic)',
  'services.tgVariantA': 'Web A (React — stabil la video/sleep)',
  'services.btnWake': 'Trezește',
  'services.btnSleep': 'Sleep',
  'services.btnReload': 'Reîncarcă',
  'services.btnClearCache': 'Curăță cache',
  'services.btnResetSession': 'Reset sesiune',
  'services.btnResetSessionTitle': 'Șterge toate datele și cookie-urile acestui serviciu',
  'services.btnCustomCssJs': 'CSS / JS',

  'custom.enablePrefix': 'Activează Custom CSS / JS pentru ',
  'custom.enableDesc': 'Scripturile se injectează automat la fiecare încărcare a acestui serviciu.',
  'custom.cleanupTitle': 'Curățare automată UI',
  'custom.copyPreset': 'Copiază preset în CSS',
  'custom.cssLabel': 'Custom CSS',
  'custom.cssHint': 'Aplicarea live actualizează imediat pagina fără reload',
  'custom.cssPlaceholder': '/* Ex: ascunde elemente sau schimbă fontul/culorile */',
  'custom.jsLabel': 'Custom JavaScript',
  'custom.jsHint': 'Rulează la DOMContentLoaded (necesită reîncărcare)',
  'custom.jsPlaceholder': "// Ex: console.log('CrisBox custom JS activ');",
  'custom.applyLive': 'Aplică CSS live',
  'custom.saveReload': 'Salvează & Reîncarcă',

  'preset.messenger.title': 'Curățare automată UI Facebook (ascunde header-ul Facebook)',
  'preset.messenger.desc': 'Se aplică strict pe rutele /messages; nu afectează login-ul sau 2FA.',
  'preset.yahoo.title': 'Curățare automată reclame Yahoo Mail',
  'preset.yahoo.desc': 'Ascunde coloana laterală de reclame și sloturile promoționale.',
  'preset.outlook.title': 'Curățare automată reclame Outlook.com',
  'preset.outlook.desc': 'Ascunde panoul de reclame și bannerele Microsoft 365.',

  'toast.error': 'Eroare: {err}',
  'toast.tgSwitched':
    'Telegram a fost comutat pe Web {variant} (dacă cere login, scanează codul QR o singură dată).',
  'toast.reloading': 'Se reîncarcă {name}...',
  'toast.cacheCleared': 'Cache-ul pentru {name} a fost curățat (sesiunea păstrată).',
  'toast.sessionReset': 'Sesiunea pentru {name} a fost resetată complet.',
  'toast.serviceRemoved': 'Serviciul {name} a fost șters.',
  'toast.sleepInactive': 'Serviciile inactive au fost puse în modul Sleep.',
  'toast.downloadDirSet': 'Folderul de descărcări a fost setat: {dir}',
  'toast.downloadDirReset': 'Folderul de descărcări a revenit la implicit ({dir}).',
  'toast.generalSaved': 'Setările generale au fost salvate.',
  'toast.languageChanged': 'Limba interfeței a fost actualizată.',
  'toast.settingsExported': 'Setările au fost exportate în .json.',
  'toast.settingsExportErr': 'Eroare export setări: {err}',
  'toast.settingsImported': 'Setările au fost importate ({count} servicii configurate).',
  'toast.settingsImportErr': 'Eroare import setări: {err}',
  'toast.passphraseMin': 'Introdu o parolă de minim 8 caractere pentru criptare.',
  'toast.exportPreparing': 'Se pregătește exportul criptat (serviciile trec temporar pe Sleep)...',
  'toast.exportSaved': 'Backup criptat salvat ({cookies} cookie-uri, {size}).',
  'toast.exportErr': 'Eroare export complet: {err}',
  'toast.importNeedPass': 'Introdu parola fișierului .crisbox pentru import.',
  'toast.importPreparing':
    'Import pregătit ({cookies} cookie-uri, {services} servicii). CrisBox repornește...',
  'toast.importErr': 'Eroare import complet: {err}',
  'toast.globalCacheCleared': 'Cache curățat ({freed} eliberați; login-urile au fost păstrate).',
  'toast.globalCacheErr': 'Eroare curățare cache: {err}',
  'toast.legacyDeleted': 'Backup vechi șters ({freed} eliberați).',
  'toast.legacyDeleteErr': 'Eroare la ștergerea backup-ului: {err}',
  'toast.customNeedFields': 'Completează atât numele cât și URL-ul serviciului.',
  'toast.customAdded': 'Serviciul „{name}” a fost adăugat!',
  'toast.presetCopied': 'Presetul de curățare a fost copiat în editor.',
  'toast.customSavedReload': 'Codul custom a fost salvat și serviciul reîncărcat.',
  'toast.customSavedLive': 'CSS-ul a fost aplicat live!',
  'toast.importApplied': 'Sesiunile și setările au fost restaurate ({cookies} cookie-uri).',

  'confirm.resetSession':
    'Sigur dorești să resetezi complet sesiunea pentru {name}? Va trebui să te autentifici din nou.',
  'confirm.removeService': 'Ștergi serviciul custom „{name}” din CrisBox?',
  'confirm.importFull':
    'Importul complet va înlocui setările și sesiunile locale cu cele din arhiva .crisbox și va reporni CrisBox. Continui?',
  'confirm.cleanLegacy':
    'Ștergi definitiv vechiul backup RustBox și folderul temporar vechi? Sesiunile active CrisBox NU sunt afectate.',
};

const DICTIONARIES: Record<SupportedLocale, Record<I18nKey, string>> = {
  en,
  ro,
};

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
  const dict = DICTIONARIES[activeLocale] ?? DICTIONARIES.en;
  let text = dict[key] ?? DICTIONARIES.en[key] ?? key;
  if (params) {
    for (const [k, v] of Object.entries(params)) {
      text = text.replaceAll(`{${k}}`, String(v));
    }
  }
  return text;
}

export function getDictionaryKeys(locale: SupportedLocale): I18nKey[] {
  return Object.keys(DICTIONARIES[locale]) as I18nKey[];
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
