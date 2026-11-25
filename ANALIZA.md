# Analiză proiect: Alternativă în Rust la Rambox

## Scopul proiectului

Construirea unei aplicații desktop în **Rust** (alternativă rapidă, ușoară și fără restricții paywall la Rambox) pentru accesarea centralizată a celor 5 servicii de mesagerie:

1. **Mesaje telefon (SMS / RCS)**
2. **Facebook Messenger**
3. **Discord**
4. **Telegram**
5. **WhatsApp**

---

## 1. Ce oferă Rambox (și ce blochează în planul Pro)

Rambox este un agregator desktop construit pe Electron/Chromium care împachetează aplicații web într-o singură fereastră. Funcționalitățile lui se împart în 5 categorii:

| Categorie | Ce oferă Rambox | Free (Basic) vs. Pro |
| :--- | :--- | :--- |
| **Aplicații & Sesiuni** | Catalog de aplicații + URL-uri custom; **conturi multiple izolate** pentru aceeași aplicație (ex. 2 conturi WhatsApp/Discord); **Workspaces** (ex. Personal / Muncă); layout **Split-Screen** (mai multe chat-uri simultan). | Max 2 instanțe/aplicație și max 2 custom apps pe Free; nelimitat pe Pro. |
| **Notificări & Badge-uri** | Badge cu numărul de mesaje necitite per aplicație + total pe iconița din System Tray / Taskbar; **Notification Center** centralizat (istoric notificări cu click-to-jump); mute individual per serviciu. | Inclus (cu opțiuni avansate pe Pro). |
| **Productivitate & Control** | **Focus Mode / Do Not Disturb** (cu timer); **Quick Search** (`Ctrl+K` / launcher rapid); scurtături de tastatură (`Ctrl+1..9`); minimizare în System Tray; pornire la startup; Pomodoro + sunete ambientale. | Focus de bază pe Free; Pomodoro & sunete ambientale pe Pro. |
| **Optimizare resurse** | **Hibernare / Sleep** automată sau manuală (suspendă aplicațiile inactive ca să elibereze RAM/CPU); dezactivare temporară a unui tab. | De bază pe Free; control avansat pe Pro. |
| **Personalizare & Securitate** | **Injectare Custom CSS & JS** (teme dark, ascundere elemente UI); **App Lock** (blocare cu parolă/PIN); proxy per aplicație; zoom individual; User-Agent custom; spellchecker; extensii browser; sincronizare cloud între PC-uri. | Aproape toate sunt blocate pe **Pro**. |

**Dezavantajul principal al Rambox:** fiind bazat pe Electron + telemetrie/sync/paywall, pornește greu, ocupă mult spațiu și memorie RAM și cere abonament pentru funcții simple (CSS custom, mai mult de 2 instanțe, App Lock).

---

## 2. Analiza tehnică a celor 5 servicii

Pentru aceste 5 servicii, o abordare pur nativă prin API-uri ar fi fragilă sau imposibilă (WhatsApp, Messenger și SMS/RCS nu au API-uri publice de client personal, iar protocoalele reverse-engineered riscă blocarea contului). O abordare **multi-webview în Rust** oferă compatibilitate completă (apeluri audio/video, E2EE, reacții, fișiere) și actualizări automate.

1. **Mesajele de pe telefon (SMS / RCS):**
   - **Android:** **Google Messages for Web** (`https://messages.google.com/web`) funcționează foarte bine într-un WebView (conectare prin cont Google sau cod QR, suportă SMS și RCS). *Notă tehnică:* necesită cookie-uri persistente (inclusiv cookie-uri third-party) și background Service Workers activi, altfel poate rămâne blocat la *„Trying to reach your phone”*.
   - **iPhone (iOS):** Apple nu oferă interfață web pentru iMessage/SMS; pe Windows nu poate fi integrat direct într-un WebView (doar prin soluții externe precum Phone Link prin Bluetooth sau un server relay pe un Mac).
2. **Facebook Messenger:**
   - **Context actual:** Meta a retras aplicațiile desktop (decembrie 2025) și domeniul standalone `messenger.com` (aprilie 2026), redirecționând totul către **`https://www.facebook.com/messages`** (necesită autentificare în contul de Facebook).
   - **Avantajul aplicației noastre:** prin **injectare CSS** putem ascunde header-ul/distragerile Facebook și să păstrăm doar fereastra curată de Messenger. Păstrarea locală a `IndexedDB` va menține și sesiunea/criptarea E2EE (PIN-ul de backup nu va trebui reintrodus la fiecare pornire).
3. **WhatsApp (`https://web.whatsapp.com`):**
   - Funcționează complet în WebView2, cu condiția să aibă un **User-Agent** modern de Edge/Chrome (altfel uneori afișează eroarea de browser nesuportat) și un profil de date persistent pe disc (`data_directory`) ca să nu ceară rescanarea codului QR.
4. **Discord (`https://discord.com/app`):**
   - Funcționează complet în WebView2, inclusiv apeluri voice/video (WebRTC), cu condiția să gestionăm corect permisiunile de microfon, cameră și screen-share (și eventualele probleme de accelerare GPU în WebView2).
5. **Telegram (`https://web.telegram.org/k/`):**
   - **Telegram Web K** este recomandat ca implicit (în locul versiunii Web A), fiind mai ușor pe resurse și mai stabil pe conexiunile WebSocket din WebView2.

---

## 3. Arhitectura recomandată în Rust

Pe Windows, cea mai solidă variantă în Rust este **Tauri v2** (sau `tao` + `wry` direct) peste **Microsoft Edge WebView2**:

- **Binar mic și pornire rapidă:** ~10–15 MB în loc de ~200 MB (folosește WebView2 deja prezent în Windows, fără să împacheteze un Chromium separat).
- **Izolare reală pe sesiuni:** fiecare serviciu/cont primește propriul `data_directory` pe disc (cookie-uri, cache, `localStorage`, `IndexedDB` complet separate — permite și rularea mai multor conturi ale aceluiași serviciu în paralel; important de evitat partajarea concurentă a aceluiași `data_directory` între două webview-uri active).
- **Multi-WebView într-o singură fereastră:** un sidebar compact (UI propriu) + zona principală unde comutăm instant webview-ul activ (fără reîncărcare, recalculând limitele la redimensionare).
- **Bridge JS → Rust (IPC):** un script injectat în fiecare serviciu interceptează `Notification` și badge-urile din titlu/DOM (`MutationObserver`), apoi trimite prin `window.ipc.postMessage` (sau bridge Tauri) către Rust pentru a actualiza:
  - badge-urile din sidebar și contorul total din **Taskbar / System Tray**;
  - notificările native Windows (click pe notificare → aduce fereastra în față direct pe serviciul respectiv);
  - regula de **Mute / Focus Mode** (blochează notificările și sunetul direct la sursă).
- **Notă realistă despre RAM:** paginile web (Discord, WhatsApp, Facebook) tot rulează în procese WebView2/Chromium pentru randare. Economia reală de memorie față de Rambox vine din lipsa overhead-ului Electron + **hibernarea** tab-urilor inactive (când adormi un serviciu, îi eliberezi complet procesul din RAM).

---

## 4. Propunere de funcționalități

### Pachetul de bază (MVP recomandat)
- [ ] Cele 5 servicii preconfigurate într-un sidebar curat (iconițe + indicator activ + badge mesaje necitite).
- [ ] Sesiuni persistente și izolate per serviciu (nu te deloghează la restart).
- [ ] Notificări native Windows + click pe notificare deschide direct aplicația/serviciul respectiv.
- [ ] Minimizare în **System Tray** (la închiderea ferestrei rămâne în fundal și primește mesaje) + badge pe iconiță.
- [ ] Scurtături rapide (`Ctrl+1..5` pentru schimbare serviciu, `Ctrl+R` reload, zoom `Ctrl+/-`).
- [ ] Link-urile externe din chat-uri să se deschidă în browserul implicit al sistemului, nu să strice tab-ul aplicației.
- [ ] Suport complet pentru microfon, cameră (apeluri), upload/download fișiere și paste de imagini din clipboard.
- [ ] **CSS cleanup automat pentru Facebook Messenger** (ascundere elemente inutile din `facebook.com/messages`).

### Opționale („Rambox Pro” gratis)
1. **Hibernare / Sleep** (manuală sau automată după X minute de inactivitate, pentru economie de RAM).
2. **Focus Mode / Do Not Disturb** (buton rapid + timer, plus Mute individual per aplicație).
3. **Adăugare de servicii custom / conturi multiple** (posibilitatea de a adăuga un al doilea WhatsApp, Gmail, Slack sau orice URL).
4. **Notification Center** (panou cu istoricul ultimelor mesaje/notificări primite din toate cele 5 aplicații).
5. **Split View** (afișarea a 2 servicii unul lângă altul în aceeași fereastră).
6. **App Lock** (blocare rapidă cu PIN / parolă când pleci de la PC).
7. **Quick Switcher** (`Ctrl+K` pentru a sări rapid la un serviciu sau o acțiune).
8. **Pornire automată odată cu Windows** (Autostart în tray).
9. **Custom CSS/JS editabil din interfață** pentru fiecare serviciu.
10. **Tehnologia pentru UI-ul shell (sidebar/setări):** HTML/CSS minimalist (vanilla/Svelte/React în Tauri) vs. UI pur Rust (ex. `egui` / Leptos).

---

## 5. Întrebări deschise de decis la începutul noii sesiuni

1. **Ce telefon folosești?** (Android cu Google Messages for Web sau iPhone?)
2. **Ce funcții din lista de opționale (1–9) dorești incluse din prima fază** și ce lăsăm pentru versiuni ulterioare?
3. **Ce nume preferi pentru aplicație?**
4. **Preferința pentru UI-ul shell (sidebar/setări, punctul 10):** HTML/CSS minimalist în Tauri sau o variantă pur Rust?
