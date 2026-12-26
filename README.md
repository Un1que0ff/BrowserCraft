# BrowserCraft

<a href="https://www.buymeacoffee.com/Un1que0ff"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-violet.png" alt="Buy me a coffee" height="50"></a>

**English** · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [中文](README.zh.md)

*Previously called **Suppa Browser**: renamed to BrowserCraft in version 0.15. Updating keeps everything - your settings, tabs, passwords, saved tabs and extensions move over by themselves.*

**A tiny, fast, private web browser for Windows (and now Linux) - a single 3 MB `.exe` with a built-in ad blocker, Chrome extensions, tab groups and a fully customisable interface.**

Written in Rust on top of Microsoft **WebView2**, the Chromium engine that is already part of Windows 10/11 - so pages render exactly like in Chrome/Edge, while BrowserCraft itself stays very small.

![BrowserCraft - dark theme](docs/screenshots/main-dark.png)

---

## Highlights

- **Tiny** - one `BrowserCraft.exe` of about **3 MB**. No DLLs, no background services. Use the small optional setup or just run the exe.
- **Fast** - the window and its toolbar are ready in about **0.2 s**; the ad blocker is ready in **25 ms**.
- **Light on CPU and RAM** - background tabs fall asleep and unload automatically; about **0.1 % of one CPU core** when idle.
- **Private** - no account, no telemetry, no analytics. BrowserCraft itself never sends anything about you anywhere (details below).
- **Ad and tracker blocker built in** - Brave's ad-block engine with EasyList, EasyPrivacy, uBlock filters and quick fixes and cookie-banner lists, plus your own rules.
- **No YouTube ad-blocker wall** - the player asks for videos the way YouTube plays them on a channel page, where there are no ads, so YouTube sends none and has nothing to notice: no "Ad blockers violate YouTube's Terms of Service" wall, with the ad blocker still on. If the wall comes anyway (it can come with the page itself), BrowserCraft loads the video again and clears what is left of the wall.
- **YouTube ads skipped** - ads that still get through are muted, jumped to their end and their **Skip** button is pressed for you (with a real click, which YouTube accepts); ad slots in the feed and next to videos are hidden.
- **Cookie popups handled for you** - **only necessary cookies** by default ("Reject all"), or "Accept all" if you prefer (Settings → Privacy; can be turned off).
- **Addresses, cards and PayPal** - save several addresses, payment cards and PayPal accounts (typed in Settings or saved from a form you send) and fill them in with one click; cards need Windows Hello first, security codes are never stored.
- **Strong passwords** - sign-up forms get a generated password like `A%$3G&8^ga12Kq` that BrowserCraft fills in and saves for that site.
- **Sync and share with Dropbox or Google Drive** (optional) - passwords, addresses, cards and saved tabs (bookmarks) in one file encrypted with your passphrase, through the Dropbox or Google Drive app; every PC, your phone with AndroidCraft and every person with the same file and passphrase gets them.
- **Player and per-tab volume** - a player button next to the downloads shows what plays (album cover from Spotify / Tidal, a small video preview from YouTube) with play / pause, next, and a volume slider for each tab, independent of the Windows volume. Tabs show a speaker you can click to mute.
- **Save video / Save as MP3** - right-click a video (or a YouTube page) and save it, or just its sound as an MP3.
- **Keep a tab awake** - tabs you choose never fall asleep in the background.
- **Chrome extensions** - install from the Chrome Web Store with **Add to BrowserCraft**, with buttons and popups next to the address bar.
- **Tab groups** - drag a tab onto another and hold: they form a coloured, collapsible group.
- **Saved tabs bar** with folders and drag & drop, a ☆ to save a site in one click.
- **Your layout** - put tabs, address bar and saved tabs each where you like: top, bottom, or a column on the left/right (e.g. address bar on top, tabs and saved tabs on the left).
- **Your language** - English, Russian, German, Spanish or Chinese (the Windows language by default; Settings → Appearance → Language).
- **Your look** - OLED (pure black) / darker / dark / light / lighter theme, a tint over the whole interface, any accent colour (or the Windows accent), every interface colour, round or squircle corners, which tab corners are rounded, five icon styles, interface scale, filled / outline / underline tabs and their width, glow and shadows, animations on or off.
- **Incognito tabs**, tab sorting, drag a tab out into a new window, crash recovery, backup & restore, bookmark import.
- **Password manager** - see, search, copy and delete saved passwords (Windows Hello or your Windows password is asked first); import them from Firefox, Chrome, Edge or Brave and export them to a `.csv` file.
- **History, downloads and shortcuts** - a searchable History page, a download button next to the address bar that fills with your accent colour as files download, and your most-used sites with their icons on a start page in your theme.
- **Site icons that fit your theme** - in tabs, saved tabs, History and on the start page; white icons turn dark in the light theme and black ones light in the dark theme.
- **Updates itself** - checks GitHub once a day; installed with the setup, it updates with one click and shows what is new.
- **Translate** - right-click selected text → *Translate*, or ≡ → **Translate page**: the words change right in the page, nothing reloads and the site keeps its look (GitHub and YouTube too); press it again for the original.
- **Safer and tidier** - a warning before sites without HTTPS (BrowserCraft tries the secure address first), desktop notifications for websites and finished downloads, and your choice of interface font and text size.
- **Linux too** - the same browser on GTK + WebKitGTK with history, downloads, the player, Save video, Translate and self-updates ([Linux](#linux)).
- **PDF and Flash** - PDFs open right in the tab (Windows: the engine's viewer; Linux: [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0)), and old Flash games and animations play again with [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0).
- **Site permissions** - camera, microphone, location, notifications and pop-ups are asked per site and remembered (Allow / Block); Settings → Privacy → Site permissions lists and changes them. Video calls (Meet, Discord, Zoom) work on Linux too. Pop-ups a page opens by itself are blocked until you allow them for that site.
- **Reader mode and tab search** - `F9` turns an article into clean text in your theme and font (with Translate page too); `Ctrl+Shift+A` finds any open tab, recently closed tab or page from your history as you type.
- **Hackable** - the whole interface is plain HTML/CSS/JS in a folder next to the exe; edit it and press **Update**.

---

## Screenshots

| | |
|---|---|
| ![Dark theme](docs/screenshots/main-dark.png) | ![Light theme](docs/screenshots/main-light.png) |
| **Dark theme** (blue accent) - tab group "Reading", saved tabs bar, download button next to the address bar | **Light theme** (indigo accent) - site icons adapt to the theme |
| ![Menu](docs/screenshots/menu.png) | ![Player](docs/screenshots/player.png) |
| **The ≡ menu** (orange accent) - an icon for every option, Translate page, Check for updates, Help and feedback | **Player** (blue accent) - live video preview, seek bar, Save video / MP3 and a volume for this tab only |
| ![Downloads](docs/screenshots/downloads.png) | ![Settings](docs/screenshots/settings.png) |
| **Downloads** (green accent) - the popup with a stop button for a running download, and the Downloads page | **Settings** (yellow accent) - icons for every page; Appearance with font and text size |
| ![Not secure warning](docs/screenshots/https-warning.png) | ![Side bar](docs/screenshots/side-tabs.png) |
| **Sites without HTTPS** (red accent) - BrowserCraft tries the secure address first and asks before opening an insecure site | **Bar on the left** (lime accent) - vertical tabs, address and saved tabs in one column |
| ![Saved tabs folder](docs/screenshots/saved-folder.png) | ![Password manager](docs/screenshots/passwords.png) |
| **Saved tabs** (pink accent) - folders open as menus; drag to sort | **Password manager** (red accent, demo entries) - search, show, copy, delete; import and export `.csv` |
| ![History](docs/screenshots/history.png) | ![Start page and downloads](docs/screenshots/downloads-start.png) |
| **History** (`Ctrl+H`, purple accent) - grouped by day, with site icons and search | **Start page** (teal accent) - your most-used sites with their icons, and a download filling the download button |
| ![Tabs on the left, red tint](docs/screenshots/layout-tint.png) | ![Custom colours](docs/screenshots/settings-colors.png) |
| **Your layout and look** (rose accent) - tabs on the left, address bar on top, dark theme with a 20% red tint | **Custom colours** (cyan accent) - change every colour of the interface, separately for the light and dark theme |

*The menu, player, downloads, Settings and HTTPS screenshots are from BrowserCraft 0.14 (the Linux version shows the same interface), with local demo pages.*

---

## Speed and memory

Measured on Windows 10 (WebView2 157), BrowserCraft 0.4, one web page open, 60 s after start:

| | |
|---|---|
| Program size | **3.0 MB** (`BrowserCraft.exe`, everything included) |
| Window + toolbar ready | **~0.19 s** after start |
| Ad blocker ready | **25 ms** after start (cached filter engine, 1-2 ms on the UI thread) |
| CPU when idle | **63 ms of CPU per minute** for all BrowserCraft processes together (≈ **0.1 %** of one core) |
| Memory of `BrowserCraft.exe` itself | **13 MB** |
| Whole browser (all engine processes, 1 page) | **~270 MB** private memory, 8 processes |

How it stays light:

- **Sleeping tabs** - tabs you haven't looked at for 5 minutes are frozen (0 % CPU); after 30 minutes they are unloaded and free their memory. Clicking the tab loads it again. Tabs playing audio and tabs kept awake are never put to sleep. (Times can be changed in Settings.)
- **Lazy restore** - tabs from your last session only load when you click them.
- **Quick start** - at start the UI thread only does what the first page needs: the Clean links rules and the ad blocker's filter engine are loaded on background threads, the engine is started first and the menu window is made after the first page. BrowserCraft 0.17.8 starts about 25% faster than 0.17.7 (measured on Linux with the ad blocker on: toolbar ready after 264 ms instead of 349 ms, first page loaded after 279 ms instead of 394 ms).
- **Fast ad blocker** - a request is checked in about 2.5 µs (Brave's adblock-rust engine, built with full optimisation, ~30% quicker than before 0.17.8); on Linux, WebKit applies the network rules itself.
- **Shared processes** - tabs of the same site share one renderer process; the toolbar and the menus share another.
- **Nothing runs in the background** - file changes are noticed through the system's change notifications (Windows; inotify on Linux) instead of polling; a minimized window renders nothing.
- **Fast drawing** - pages are drawn by 4 raster threads and on the graphics card; big downloads use several connections.

Most of the memory is the Chromium engine itself (page renderer, GPU process, network). BrowserCraft adds about 13 MB on top.

---

## Privacy

**BrowserCraft does not collect any data.** There is no account, no telemetry, no analytics, no crash reporting and no "phone home" in BrowserCraft's code. Everything stays on your PC in `%LOCALAPPDATA%\BrowserCraft`.

The only connections BrowserCraft itself makes:

| When | To | Why |
|---|---|---|
| First start, then every 4 days | easylist.to, ublockorigin.github.io, secure.fanboy.co.nz, raw.githubusercontent.com (and the lists you turn on: filters.adtidy.org, pgl.yoyo.org, malware-filter.gitlab.io, easylist-downloads.adblockplus.org) | download the ad-block filter lists |
| First start, then every 4 days; the files only when uBlock Origin has a new release | api.github.com (or data.jsdelivr.com), raw.githubusercontent.com | read uBlock Origin's newest version number and download its scriptlets and redirect files, which the uBlock lists use (for example against YouTube's ad-blocker wall) |
| Only when you click **Add to BrowserCraft** | clients2.google.com | download that extension from the Chrome Web Store |
| Once a day (can be turned off in Settings → Update and files), and when you click **Check for updates** | api.github.com, github.com | read the newest BrowserCraft version number and its release notes; download the update when you click **Update now** |
| What you type in the address bar | the search engine you chose (Google, DuckDuckGo, Bing, Brave) | your search |
| Only with **Search suggestions while typing** on (Settings → Start and search, on by default), while you type in the address bar | your search engine's suggestion service (suggestqueries.google.com, duckduckgo.com, api.bing.com, search.brave.com) | what you typed so far, to suggest searches (tabs and history are suggested on your computer only) |
| First start, then every 4 days, with **Clean links** on | raw.githubusercontent.com | download the ClearURLs rules (which address parts are tracking) |
| Only when you use **Translate** or **Translate page** | translate.googleapis.com, translate.google.com | the selected text or the page's text is sent to Google Translate to be translated |
| Only on a page that has Flash content, with **Play Flash content** on | cdn.jsdelivr.net | load Ruffle (the Flash emulator, a fixed version checked with its hash) |
| Only the first time you use **Save video / Save as MP3** (you are asked first), then a yt-dlp update check at most once a week when you save something | github.com | download yt-dlp and FFmpeg into BrowserCraft's data folder (`tools\`) |

**Dropbox / Google Drive sync** (off unless you turn it on) makes no connection itself: BrowserCraft writes one file into your Dropbox or Google Drive folder and the Dropbox or Google Drive app syncs it. The file is encrypted with your passphrase (PBKDF2-SHA256 + AES-256-GCM), so Dropbox and Google cannot read it.

Extra privacy built in: ads and trackers are blocked, tracking `<a ping>` requests are switched off, Edge shopping/translate/SmartScreen extras are disabled, incognito tabs keep nothing after closing.

*Web pages are displayed by Microsoft's WebView2 runtime (part of Windows). Like any Windows component, it follows Windows' own diagnostic-data settings (Settings → Privacy → Diagnostics & feedback) - that is between Windows and Microsoft, not BrowserCraft.*

---

## Features

### Tabs
- **New / close / reopen**: `Ctrl+T` (or `Ctrl+N`), `Ctrl+W` or middle-click, `Ctrl+Shift+T` reopens the last closed tab where it was.
- **Sort**: drag a tab left/right - the others slide aside. Smooth open/close animations; tabs only shrink when the row is full.
- **Tab groups**: drag a tab and **hold it over the middle of another tab** → they become a group (or the tab joins that tab's group). Each group has a coloured label: click it to collapse/expand, right-click to rename, change colour, ungroup or close the group. Grouped tabs are tinted with the group's colour. Right-click a tab → *Add to new group / Remove from group / Ungroup*. Groups are saved with the session.
- **New window**: drag a tab out of the window and let go - it opens in a new window (same logins and extensions).
- **All windows come back**: every window (tabs dragged out into their own windows, also on other monitors) keeps its tabs, place and size. Closing the main window closes BrowserCraft with all its windows, and next time (or after an update) each one reopens where it was. Closing just an extra window forgets it.
- **Incognito**: `Ctrl+Shift+N` - a separate private profile; nothing is saved.
- **Tab search**: `Ctrl+Shift+A` (≡ → Search tabs and history) - type a few letters to find open tabs, recently closed tabs and pages from your history; arrow keys and Enter (or click) switch to the tab or open the page. Without typing, the previous tab is chosen, so `Ctrl+Shift+A`, `Enter` switches back and forth.
- **Address bar suggestions**: as you type, `git` is completed to `github.com` (from the sites you visit most; keep typing to replace it), and a list under the address bar in BrowserCraft's theme shows open tabs (*Switch to tab*), pages from your history and searches from your search engine. ↑/↓ choose, Enter opens, Esc closes. The start page's search box suggests the same way (and an address typed there opens the site). Search suggestions can be turned off: Settings → Start and search.
- **Crash recovery**: open tabs and groups are saved 2 seconds after every change and always come back after a crash. If the WebView2 engine itself stops (seen after the PC sat idle for hours: the whole window turned black), BrowserCraft starts again by itself with the same tabs.
- **Stuck pages recover by themselves**: a page whose page process stops answering (it keeps loading, Reload doesn't help) gets a new one automatically, and Reload, Back and Forward do the same when the page doesn't answer within 3 seconds - no need to close and reopen the tab. A tab put to sleep in the background always wakes when you switch to it.
- **Pixel shift against OLED burn-in** (Settings → Appearance → Screen care, works with every theme): text and icons that never move slowly wear the pixels under them on an OLED screen. With pixel shift on, they move one pixel at a time inside a small square (every 30 seconds to 1 hour, default 1 minute; 1–4 px, default 2), too little to notice, like the pixel shift of OLED monitors and TVs. Web pages can move with them.

### Saved tabs (bookmarks)
- ☆ at the end of the address bar saves the current site (★ = saved, click again to remove), or right-click a tab → *Save*.
- Drag to sort. Drop one item on the middle of another → a folder with both. Drop on a folder → moves inside. Drag a link out of an open folder onto the bar to take it out.
- Right-click for *Open in new tab / incognito, Rename, Delete, New folder*.
- With **Dropbox / Google Drive sync** on (Settings → Passwords) they are the same on every PC, in the same encrypted file as the passwords.

### Ad blocker and cookie popups
- Network blocking, cosmetic hiding and anti-ad scriptlets (Brave's `adblock-rust` engine).
- ≡ → *Ad blocker*: see how many requests were blocked, allow ads on a site, update lists, and which uBlock Origin scriptlets are loaded (the uBlock lists use them on other sites).
- Your own rules: `scripts\filters\*.txt` (uBlock / AdBlock syntax).
- **Clean links** (Settings → Privacy, on by default): tracking parts are taken out of addresses before a page opens (`utm_…`, `fbclid`, `gclid`, Google's `ei` / `ved` / `sca_esv`…), and tracking redirects like `google.com/url?q=…` go straight to their target, so the address bar shows clean addresses. With the rules of [ClearURLs](https://github.com/ClearURLs/Rules).
- Cookie banners are answered automatically (many languages): **only necessary** cookies by default ("Reject all" / "Only necessary", or the banner's × when it has no such button), or **accept all** - Settings → Privacy. Turn off there too.
- YouTube: YouTube shows its "Ad blockers violate YouTube's Terms of Service" wall when its player finds something missing. So on YouTube the filter lists (and your own rules) block nothing, hide nothing and run no scriptlets; only BrowserCraft's own script (`youtube.js`) runs there. It asks for each video the way YouTube plays it on a channel page (no ads); if YouTube answers with its wall anyway (it can already come with the page), it loads the video again: first as it is, then in the other ways, each once per video, and clears what is left of the wall over the player. It also drops the player's "abnormality" report (which shows the wall), cuts short the 17-second wait YouTube puts before videos for ad-blocker users, takes any ads that still come out of the player's data, jumps over an ad stitched into the video stream, and hides the ad slots in the feed.
- YouTube: video ads that still come are muted, skipped to their end, and the **Skip** button is clicked with a real (trusted) mouse click, so you never have to press it.
- **More filter lists**: Settings → Privacy → *Filter lists* turns on more lists by group: ads and trackers (uBlock Privacy and Unbreak, AdGuard Base and Tracking Protection, Peter Lowe's), annoyances (Fanboy's Annoyance and Social, AdGuard Annoyances), safety (uBlock Badware and Resource abuse, Malicious URL Blocklist) and regional lists (German, Russian, Spanish, Chinese). YouTube: *Skip YouTube ads that get through* and *Hide YouTube Shorts*.
- **Spotify** (web player, on by default): its ad requests are blocked, an ad that still plays is muted and skipped, ad banners and "Upgrade" boxes are hidden (Settings → Privacy → *Block Spotify ads*). This is against Spotify's terms of use; the apps are not affected.

### Addresses, payments and passwords
- **Settings → Addresses and payments**: add as many addresses (Home, Work, ...), payment cards and PayPal accounts as you like, or let BrowserCraft offer to save them when you send a form. Everything is encrypted for your Windows account (`vault.dat`).
- In web forms a small **key button** appears in address, card, PayPal and password fields. It opens BrowserCraft's own menu - the page never sees what you saved - and fills in only what you pick. Cards are filled after Windows Hello; the security code (CVC) is never saved. When a shop also offers PayPal, the menu has **Pay with PayPal instead**; on PayPal's sign-in page it fills your PayPal e-mail.
- **Strong passwords**: in a sign-up form the key button offers a generated password (upper and lower case, digits, symbols). BrowserCraft fills it into both password fields, saves it for the site and puts it into the browser's own password store at the next start. Settings → Passwords has a generator too (`Ctrl+Shift+G` copies one).
- **Sync and share with Dropbox or Google Drive** (Settings → Passwords, off by default): one file, `suppa-vault.json`, in `Dropbox\Apps\BrowserCraft` or in `My Drive\BrowserCraft` on Google Drive (BrowserCraft finds the folder of the Dropbox or Google Drive for desktop app itself), encrypted with your passphrase. Every PC with the same passphrase, your phone with AndroidCraft (pick that file once there), and anyone you share the folder with get the same passwords, addresses, cards and saved tabs (bookmarks, with their folders and order); changes are merged per entry and deletions are passed on, so a site saved or removed on one PC is saved or removed on the others. The file's format is described in [docs/sync-file.md](docs/sync-file.md). Any other synced folder (OneDrive, a USB stick) can be chosen instead.

### Media
- **Player button** next to the download button (≡ → Look and toolbar → Show player button) while a tab plays: album cover (Spotify, Tidal, SoundCloud, YouTube Music...) or a small live preview of the video (YouTube and most video sites), play / pause, previous / next, mute, and a **volume slider for that tab only** - Windows' volume stays as it is. Click the title to go to the tab. `Ctrl+Shift+M` opens it.
- Tabs that play show **animated bars** (accent colour in the background; a crossed-out speaker when muted). Click them, or right-click the tab, for **mute and a volume slider** for that tab right in the popup; `Ctrl+M` mutes. A playing tab never falls asleep, also for 3 minutes after its last sound (a pause between songs).
- **Save video / Save as MP3**: right-click a video or audio (or anywhere on a YouTube, Vimeo, SoundCloud... page), the player popup, or ≡ → This page. Plain video files download directly; streaming sites and MP3s use the free tools yt-dlp and FFmpeg, which BrowserCraft downloads once after asking. Files go to your Downloads folder. (Only save what you are allowed to.)
- **Keep awake**: right-click a tab → *Keep awake* (or ≡ → This page): it is never frozen or unloaded in the background (a small sun shows on the tab).
- **Live streams** show a *LIVE* badge instead of a seek bar and can't be saved; the video preview runs at the video's own frame rate (up to 30 fps).
- **PDF files** open in the tab. Windows uses the engine's own PDF viewer; Linux has a viewer built on [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) with zoom, page number, text selection, Save and Print (the PDF.js files are included, nothing is downloaded).
- **Flash content** (old `.swf` games and animations) plays with [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0), an open-source Flash emulator - Adobe's Flash Player was discontinued in 2020. Ruffle is loaded only on pages that have Flash content (Settings → Start and search → Play Flash content, on by default).

### Extensions
- Open an extension on the Chrome Web Store and click **Add to BrowserCraft** (BrowserCraft downloads and installs it itself).
- Extension buttons appear right of the address bar: click = the extension's popup under the button, right-click = options / hide / remove.
- ≡ → *Extensions* lists them all (enable/disable, options, show in toolbar, remove) and can load an unpacked folder.

### Look and layout (Settings)
- **Language**: English, Русский, Deutsch, Español or 中文 - menus, Settings, the bar and BrowserCraft's pages. *Automatic* (the default) uses the Windows display language, or English if BrowserCraft doesn't have it. Translations are in `scripts\lang.json`.
- **Theme**: **System** (light or dark like Windows - the default), darker (black), dark, light, lighter (white); **tint**: any colour over the whole interface, 0-60 % (e.g. dark with 20 % red). Accent colour: rainbow per tab, 8 presets, any colour, or **the Windows accent colour** (the default); text on accent: auto / black / white.
- **Interface scale** 75–150 % (pages keep their own zoom), **corner roundness** 0–20 px, **corner style** round or **squircle** (smooth superellipse corners everywhere, menus included).
- **Tab corners**: choose which of the four corners of a tab are rounded (or Auto).
- **Icon style**: Line, Bold, Sharp, Filled or Duotone (toolbar, saved tabs, window buttons).
- **Settings → Custom colours**: every colour of the interface, per theme.
- **Layout**: each row (tabs, address bar, saved tabs) at the **top, bottom, left or right**, or all at once; rows on the left/right share a column with vertical tabs (drag its edge to resize). Rows at the same edge follow the chosen **order**. With no row at the top the window buttons float over the top-right corner of the page.
- Drag the thin line under a row to resize it; ≡ → *Lock bar sizes* prevents accidents.
- The window has no Windows title bar - the tab row *is* the title bar (drag to move, double-click to maximize).

### Passwords, backup and import
- Passwords and form data are saved and filled in (can be turned off).
- **Password manager**: Settings → Passwords lists every saved password with search, Show, Copy, Open and Delete (deleting takes effect when BrowserCraft restarts; the engine keeps its store locked while it runs). **Export** writes them all to a `.csv` file that other browsers can import. Show, Copy and Export first ask Windows who you are (**Windows Hello** PIN, fingerprint or face, or your Windows password); one check is good for a minute.
- **Backup**: one `.zip` with settings, bar sizes, saved tabs, open tabs, scripts, extensions, saved passwords, form data and website logins. **Restore** applies it on the next start. (Passwords are encrypted by Windows for your account, so they restore on the same Windows account.)
- **Import bookmarks** from Chrome, Edge, Brave, Vivaldi, Opera or Firefox (found automatically) or from an exported bookmarks `.html` file.
- **Import passwords** from a Firefox, Chrome, Edge or Brave password export (`.csv`): Settings → Passwords → Import, or ≡ → Backup and import → Import passwords from a file. In Brave: brave://password-manager/settings → Export passwords. In Firefox: about:logins → ⋯ → Export passwords. The passwords are encrypted for your Windows account straight away and go into BrowserCraft's password store when it restarts; BrowserCraft then offers to delete the export file (it holds the passwords as plain text).

### Translate, safety and notifications
- **Translate page** (≡): BrowserCraft collects the page's text, gets the translation from Google Translate itself and puts it in place of the words - nothing reloads, the layout, links and your login stay, and it works on sites that block outside scripts (GitHub, YouTube). Text that appears later is translated too; press **Translate page** again to switch back. Into the interface language.
- **Translate a selection**: right-click selected text → *Translate* opens it in Google Translate.
- **Sites without HTTPS**: an `http://` address is tried as `https://` first; if the site has no secure version, BrowserCraft asks before opening it (*Continue* / *Close*). Addresses in your local network (router, NAS) are not warned about. Settings → Privacy.
- **Notifications**: websites can ask to show notifications (as Windows or desktop notifications), and BrowserCraft tells you when a download finishes while it is in the background. Settings → Privacy turns them off.
- **Font and text size** for the bar, menus, Settings and BrowserCraft's pages: Settings → Appearance → Text (any font installed on your PC).
- **Web only** on Google (Settings → Start and search): a button next to Google's search box (in your accent colour, with an explanation on hover) switches to plain web results, without AI Overview and without ads. BrowserCraft remembers it: while it is on, every Google search shows web results only, until you turn it off. The idea of the button comes from [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked) by [momenbasel](https://github.com/momenbasel); BrowserCraft has its own code for it.
- **Reader mode** (`F9`, ≡ → Reader mode): the article of the page as clean text in your theme, without menus, ads and sidebars, with its reading time; serif or sans-serif font and A− / A+ (also Settings → Start and search → Reader mode). `Esc` or `F9` goes back. Translate page works on it too. The article is found by [Readability](https://github.com/mozilla/readability) by [Mozilla](https://github.com/mozilla), the same as Firefox's Reader View.
- **Site permissions**: when a site wants your camera, microphone, location or notifications, or opens a pop-up by itself (not after a click), BrowserCraft asks - **Allow** or **Block**, remembered for that site. **Settings → Privacy → Site permissions** lists every site with Ask / Allow / Block for each, lets you add a site, remove one or forget them all. Incognito tabs keep their answers until BrowserCraft closes.

### History and downloads
- **History** (`Ctrl+H`, ≡ → History): every page opened in a normal tab, grouped by day, with search; delete single pages, the last hour or everything. The first start copies the history the engine already had. Incognito tabs are never recorded.
- **Start page shortcuts**: the BrowserCraft start page shows your 8 most-visited sites of the last 90 days with the icons their tabs showed (a coloured letter for a site without one); × removes one. The start page uses your theme and accent colour and shows the BrowserCraft version. Saved tabs and the History page show the same site icons, so imported bookmarks get theirs once you visit the site.
- **Downloads**: no more Edge download box. When a download starts, a popup opens with its progress, and the download button next to the address bar fills with the accent colour clockwise as it downloads (turn the button off in ≡ -> Show download button). Click = open / pause / resume, right-click = Show in folder, Cancel, Download again, Remove. The **Downloads page** (`Ctrl+J`) lists every download with search, Open, Show in folder, Pause / Resume and Cancel.
- The downloads popup has **pause / resume and stop buttons** on every running download (Linux: stop).

### Updates
- Once a day BrowserCraft asks GitHub for the newest version (only the version number; turn it off in Settings → Update and files). ≡ → **Check for updates** asks right away.
- Installed with the setup: **Update now** downloads the new `BrowserCraftSetup.exe` and runs it silently; BrowserCraft closes, updates and opens again with your tabs. A portable copy opens the download page instead.
- After an update, **What's new** shows that version's release notes from GitHub (also in Settings → Update and files).
- **Linux**: BrowserCraft checks GitHub the same way and updates itself with one click (the program and its `scripts` folder; your filter rules and user scripts stay).

### Everything else
- Themed menus everywhere (≡, tabs, saved tabs, page right-click) and themed dialogs. Right-click a page → **Inspect element** opens the developer tools on that element.
- Make BrowserCraft your **default browser** (Settings or the prompt on first start).
- Remembers window size and position, full screen (`F11`), print, DevTools, task manager.
- Your own user scripts: `scripts\userscripts\*.js` (with `// @match` patterns).
- **Help and feedback** (≡): keyboard shortcuts, what's new, **Want a new feature? Write me** and **Report a bug** (open a ready GitHub form), About. **Buy me a coffee** at the end of the ≡ menu (Settings → Appearance → Menu hides it).
- Tooltips (a tab's full name, button names) in BrowserCraft's own colours and font.

---

## Keyboard shortcuts

The same keys as Chrome, Edge and Firefox. `F1` (≡ → Help and feedback → Keyboard shortcuts) shows them all in BrowserCraft.

| Keys | Action |
|---|---|
| `Ctrl+T` / `Ctrl+N` | New tab |
| `Ctrl+Shift+N` | New incognito tab |
| `Ctrl+W`, `Ctrl+F4` / `Ctrl+Shift+W` | Close tab / close the window |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+Tab`, `Ctrl+PgDn` / `Ctrl+Shift+Tab`, `Ctrl+PgUp` | Next / previous tab |
| `Ctrl+Shift+PgUp` / `Ctrl+Shift+PgDn` | Move the tab left / right |
| `Ctrl+1` … `Ctrl+9` | Go to tab 1…8 / last tab |
| `Ctrl+M` | Mute / unmute the tab |
| `Ctrl+L`, `Alt+D`, `F6`, `Ctrl+E`, `Ctrl+K` | Address bar (`Ctrl+Enter` turns `name` into `www.name.com`) |
| `F5`, `Ctrl+R` / `Ctrl+F5`, `Ctrl+Shift+R` | Reload / reload without cache |
| `Alt+Left` / `Alt+Right` / `Alt+Home` | Back / forward / home |
| `Ctrl+D` / `Ctrl+Shift+B` | Save the page to the saved tabs bar / show or hide that bar |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset |
| `Alt+S`, `Ctrl+,` | Settings |
| `Alt+F`, `Alt+E`, `F10` | Open the ≡ menu |
| `F11` | Full screen |
| `Ctrl+H` / `Ctrl+J` / `Shift+Esc` | History / downloads / task manager |
| `Ctrl+Shift+A` / `F9` | Search open tabs, closed tabs and history / Reader mode |
| `Ctrl+Shift+M` / `Ctrl+Shift+G` | Player / copy a new strong password |
| `Ctrl+O` / `Ctrl+U` | Open a file / page source |
| `Ctrl+Shift+Delete` | Clear browsing data |
| `Ctrl+P`, `Ctrl+F`, `F12`, `Ctrl+Shift+I` | Print, find, developer tools |
| `F1` | List of shortcuts |

`Ctrl+D`, `Ctrl+E`, `Ctrl+K`, `Ctrl+M` and `Ctrl+U` go to the page first, like in Chrome: an editor that uses them itself (a link with `Ctrl+K`, underline with `Ctrl+U`) keeps them.

---

## Install

**Requirements:** Windows 10 or 11 (64-bit) with the Microsoft Edge WebView2 Runtime (already included in up-to-date Windows 10/11).

**Setup (recommended):** download **`BrowserCraftSetup.exe`** from the [Releases](../../releases) page and run it.
- Installs for your Windows account only, no administrator rights needed, in `%LOCALAPPDATA%\Programs\BrowserCraft`.
- Adds Start-menu and desktop shortcuts and an entry in **Windows Settings → Apps**, where you can uninstall it.
- If the WebView2 Runtime is missing, it offers to download and install it from Microsoft.
- BrowserCraft updates itself (Settings → Update and files), or run a newer `BrowserCraftSetup.exe`: your tabs, settings, own filter rules and user scripts are kept.
- The setup window follows your BrowserCraft theme, accent colour and corner roundness.
- Silent use: `BrowserCraftSetup.exe /S` installs, `BrowserCraftSetup.exe --uninstall /S` removes (your data is kept).

**Portable:** get the `.zip` from the [Releases](../../releases) page, unpack it anywhere and run `BrowserCraft.exe`.

**Build it yourself:** double-click **`build.bat`**. It installs anything missing (Rust, the Microsoft C++ Build Tools, the WebView2 runtime), then builds `dist\BrowserCraft.exe` (with the `scripts` folder next to it) and `dist\BrowserCraftSetup.exe`.

### Tests

Every push runs [Tests](.github/workflows/tests.yml) on GitHub: unit tests on Windows and Linux, the program's self-test on real Windows (its interface and a page load in WebView2, and a page that hangs comes back after Reload) and on Linux, the setup updating a Suppa Browser installation and uninstalling (`tests/windows/setup-test.ps1`), and the interface pages in Chromium (`tests/pages/run.js`). Run the page tests yourself with `npm install playwright && npx playwright install chromium && node tests/pages/run.js`; `BrowserCraft.exe --self-test result.txt` (Linux: `browsercraft --self-test result.txt`) checks a build.

### Linux

BrowserCraft for Linux is the same browser on **GTK + WebKitGTK** (the engine of GNOME Web) instead of WebView2. It uses the same `scripts` folder, so the bar, menus, Settings, themes, layouts, saved tabs, tab groups, ad blocker, cookie-popup handling, incognito tabs, crash recovery and the Update button work the same way.

**Requirements:** a 64-bit Linux desktop with WebKitGTK 4.1 (preinstalled on most GNOME desktops; otherwise `sudo apt install libwebkit2gtk-4.1-0`, `sudo dnf install webkit2gtk4.1` or `sudo pacman -S webkit2gtk-4.1`).

**Download:** get `BrowserCraft-<version>-linux-x64.tar.gz` from the [Releases](../../releases) page, unpack it and run:

```sh
sh install.sh
```

It installs for your user only (no root): the program in `~/.local/share/browsercraft`, a `browsercraft` command in `~/.local/bin` and a menu entry with the icon. `sh install.sh --uninstall` removes it; your settings and tabs stay in `~/.local/share/BrowserCraft`.

**Build it yourself:** `sh linux/build.sh` installs what is missing (Rust, the WebKitGTK development files), then builds `dist/linux/` with `browsercraft`, `scripts/` and `install.sh`.

Not in the Linux version (yet): Chrome extensions (WebKitGTK has no extension support), Dropbox / Google Drive sync, backup and bookmark import, the setup program (`install.sh` installs it; after that BrowserCraft updates itself), freezing background tabs (they are unloaded after the set time instead) and the interface tint. It has history, downloads with progress and a stop button, the player with a volume for each tab, Save video / MP3, PDF files in the tab, Flash, Translate, **passwords, addresses and cards** (saved when you sign in, filled with the key button; encrypted, with the key in your desktop keyring - GNOME Keyring / KWallet - or in a file only you can read), the HTTPS warning, desktop notifications, all five languages, font and text size, and updates from GitHub. On Wayland desktops BrowserCraft runs through XWayland so its menus can be placed exactly.

---

## Customise without recompiling

Everything in `scripts\` next to `BrowserCraft.exe` can be edited:

| File | What it controls |
|---|---|
| `ui.html`, `ui.css`, `ui.js` | the toolbar: tabs, window buttons, address bar, saved tabs, colours |
| `menu.html` | all menus, dialogs and the player popup |
| `settings.html` | the Settings tab (groups as tabs on the left: Appearance, Corners, Layout, Custom colours, Start and search, Tabs and memory, Privacy, Passwords, Extensions, Backup and import, Update and files) |
| `lang.json`, `i18n.js` | the interface translations (Russian, German, Spanish, Chinese) |
| `cookies.js` | which cookie buttons are clicked |
| `youtube.js` | the only ad blocker on YouTube: ad-data remover, ad skipper and feed ad-slot hider (runs on youtube.com while the ad blocker is on there) |
| `forms.js` | the key button in forms: addresses, cards, PayPal, passwords |
| `media.js` | what the player shows and each tab's own volume |
| `text.js` | the interface font and text size |
| `webonly.js` | the Web only button on Google |
| `flash.js` | Flash content through Ruffle |
| `pdf.html`, `pdfjs\` | the PDF viewer on Linux (PDF.js by Mozilla) |
| `reader.js`, `readability\` | Reader mode (Readability by Mozilla finds the article) |
| `webstore.js` | the Chrome Web Store "Add to BrowserCraft" helper |
| `newtab.html` | the optional BrowserCraft start page (search and most-used sites) |
| `history.html`, `downloads.html` | the History and Downloads pages |
| `userscripts\*.js` | your own scripts for web pages |
| `filters\*.txt` | your own ad-block rules |

When a file changes, the **≡** button becomes **Update ≡** - click Update and BrowserCraft restarts with your changes (tabs come back). If you change the Rust code in the project folder, Update rebuilds `BrowserCraft.exe` first.

---

## Code layout

| File | What it does |
|---|---|
| `src/main.rs` | Entry point and module list |
| `src/app.rs` | Shared state, tabs, groups, command IDs |
| `src/window.rs` | Main window, message loop, commands, layout of the frame, update/restart, crash recovery |
| `src/ui.rs` | Hosts the HTML toolbar, bar/page layout (each row top/bottom/left/right), scale, theme colours and tint |
| `src/pixel_shift.rs` | Pixel shift (shared with Linux): the one-pixel-per-step path over a small square, tested |
| `src/winbtn.rs` | Window buttons floating over the page when no row is at the top |
| `src/tabs.rs` / `src/groups.rs` | Tabs (open, close, sort, detach) / tab groups |
| `src/webview.rs` | WebView2 setup, page events, request interception, page context menus |
| `src/adblock.rs` | Filter lists, network blocking, cosmetic CSS, scriptlets |
| `src/extensions.rs` / `src/extpopup.rs` | Chrome extensions / extension popup window |
| `src/popup.rs` | Themed menus and dialogs |
| `src/saved.rs` | Saved tabs bar, folders, star button |
| `src/settings.rs` / `src/settings_page.rs` | settings.ini, session / the Settings tab |
| `src/backup.rs` / `src/import.rs` | Backup & restore / bookmark import |
| `src/passwords.rs` / `src/auth.rs` | Password manager: list, show, copy, delete, import and export (`.csv`), using the engine's own encrypted store / Windows Hello or account password check |
| `src/history.rs` / `src/downloads.rs` / `src/pages.rs` | History and start page shortcuts / downloads list and popup / the History and Downloads pages |
| `src/updater.rs` | Updates from GitHub releases, What's new |
| `src/sqlite.rs` | Windows' own SQLite, for the engine's password and history files |
| `src/sleeper.rs` | Sleeping and unloading background tabs (except tabs kept awake) |
| `src/vault.rs` / `src/sync.rs` | Addresses, cards, PayPal, generated passwords and filling forms (`scripts/forms.js`) / Dropbox / Google Drive sync and sharing (shared with AndroidCraft; saved tabs through `src/bookmark_sync.rs`) |
| `src/i18n.rs` | Interface language for menus and dialogs (`scripts/i18n.js` translates the pages; both use `scripts/lang.json`) |
| `src/media.rs` / `src/savemedia.rs` | Player button and popup, per-tab volume (`scripts/media.js`) / Save video and Save as MP3 |
| `src/translate.rs` / `src/translate_core.rs` | Translate a selection / translate a page in place (shared with Linux: collects the text, asks Google, puts the words back) |
| `src/permissions.rs` | Site permissions: camera, microphone, location, notifications and pop-ups per site (`permissions.json`), shared with Linux |
| `src/reader.rs` / `src/tabsearch.rs` | Reader mode (`scripts/reader.js`) / tab search (`Ctrl+Shift+A`), shared with Linux |
| `src/notify.rs` / `src/tooltip.rs` | Windows notifications / tooltips in BrowserCraft's own colours |
| `src/scripts.rs` | The scripts folder, change detection, rebuild |
| `src/default_browser.rs`, `src/shortcuts.rs`, `src/menu.rs`, `src/util.rs` | Default browser, shortcuts, ≡ menu, helpers |
| `build.rs` | Embeds the manifest and draws the icon from `assets/icon.svg`: white on a see-through background for a dark Windows theme, black for a light one (BrowserCraft switches with Windows) |
| `installer/` | `BrowserCraftSetup.exe`: install, update and uninstall, in a window drawn in BrowserCraft's style |
| `.github/workflows/release.yml` | Builds `BrowserCraftSetup.exe`, the zip and the tar.gz on GitHub and publishes the release |
| `linux/` | BrowserCraft for Linux (GTK + WebKitGTK): same scripts, shared `src/settings.rs`, `src/history.rs`, `src/i18n.rs` and `src/translate_core.rs`; its own window, tabs, menus, downloads, player, updates and ad-block host code; `linux/build.sh`, `linux/install.sh` |

---

## Known limits

- The Linux version has fewer features than the Windows one (see [Linux](#linux)).
- Most Chrome extensions work; a few that need Chrome-only APIs may not load.
- Passwords are imported from the other browser's `.csv` export, not read from its files directly (Chrome and Edge lock them for themselves).

## Credits

BrowserCraft is made by [Un1que0ff](https://github.com/Un1que0ff). It builds on, uses or got ideas from these projects - thank you to their authors:

- [adblock-rust](https://github.com/brave/adblock-rust) – the ad-block engine – [Brave](https://github.com/brave) (MPL-2.0)
- [EasyList, EasyPrivacy](https://easylist.to/) ([easylist](https://github.com/easylist/easylist)), [uBlock Origin filters](https://github.com/uBlockOrigin/uAssets) ([Raymond Hill](https://github.com/gorhill) and contributors), [Fanboy's lists](https://www.fanboy.co.nz/) – the filter lists
- [uBlock Origin](https://github.com/gorhill/uBlock) – [Raymond Hill](https://github.com/gorhill) and contributors (GPL-3.0, downloaded from its newest release, not bundled) – the scriptlets and redirect files the uBlock lists use (not on YouTube, where only `youtube.js` runs)
- [ReVanced](https://github.com/ReVanced) – the idea of taking the ads out of YouTube's player data before the player reads it (BrowserCraft has its own code for it, in `youtube.js`)
- [uBlock Origin filters](https://github.com/uBlockOrigin/uAssets) – [Raymond Hill](https://github.com/gorhill) and the uBlock filter maintainers (GPL-3.0) – the ideas in `youtube.js` against YouTube's ad-blocker wall: asking for videos the channel-page way, the other ways to try, dropping the abnormality report, cutting the wait (from their YouTube quick fixes; BrowserCraft has its own code, nothing copied)
- [ClearURLs Rules](https://github.com/ClearURLs/Rules) – [Kevin Röbert](https://github.com/KevinRoebert) and contributors (LGPL-3.0, downloaded, not bundled) – ClearURLs rules, the Clean links feature
- Optional filter lists: [AdGuard filters](https://github.com/AdguardTeam/AdguardFilters) ([AdGuard](https://adguard.com/)), [Peter Lowe's list](https://pgl.yoyo.org/adservers/), [Malicious URL Blocklist](https://gitlab.com/malware-filter/urlhaus-filter) ([curbengh](https://gitlab.com/curbengh), data from [URLhaus](https://urlhaus.abuse.ch/)), [EasyList Germany, EasyList Spanish, EasyList China](https://easylist.to/), [RU AdList](https://easylist-downloads.adblockplus.org/advblock+cssfixes.txt) – the extra lists you can turn on
- [Spotify Ad Skipper](https://github.com/devycx/spotify-ad-skipper) by [devycx](https://github.com/devycx) (after [simonwep](https://github.com/simonwep)'s original) and [Spotify Ad Shield](https://github.com/YASMANTH-VEMALA/spotify-ad-blocker) by Yasmanth Vemula (MIT) – which parts of Spotify's web player show an ad
- [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (the engine on Windows), [webview2-com](https://github.com/wravery/webview2-rs) – [Bill Avery](https://github.com/wravery), [windows-rs](https://github.com/microsoft/windows-rs) – [Microsoft](https://github.com/microsoft)
- [WebKitGTK](https://webkitgtk.org/) (the engine on Linux), [gtk-rs](https://github.com/gtk-rs/gtk3-rs), [webkit2gtk-rs](https://github.com/tauri-apps/webkit2gtk-rs) – [gtk-rs](https://gtk-rs.org/), [Tauri](https://github.com/tauri-apps)
- [serde_json](https://github.com/serde-rs/json) – [David Tolnay](https://github.com/dtolnay), [base64](https://github.com/marshallpierce/rust-base64) – [Marshall Pierce](https://github.com/marshallpierce), [png](https://github.com/image-rs/image-png) – [image-rs](https://github.com/image-rs)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) – [yt-dlp](https://github.com/yt-dlp), [FFmpeg](https://ffmpeg.org/) ([FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds)) – Save video / Save as MP3 (downloaded when you first use it)
- [aes-gcm](https://github.com/RustCrypto/AEADs) – [RustCrypto](https://github.com/RustCrypto) (MIT / Apache-2.0), [libsecret](https://gitlab.gnome.org/GNOME/libsecret) `secret-tool` – [GNOME](https://www.gnome.org/) – passwords on Linux
- [Playwright](https://github.com/microsoft/playwright) – [Microsoft](https://github.com/microsoft) (Apache-2.0) – the automated page tests
- [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) – the PDF viewer on Linux
- [Readability](https://github.com/mozilla/readability) – [Mozilla](https://github.com/mozilla) (Apache-2.0) – Reader mode
- [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0) – Ruffle contributors – Flash content
- [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked) by [momenbasel](https://github.com/momenbasel) – the idea behind the *Web only* button on Google (BrowserCraft has its own code for it)
- [Google Translate](https://translate.google.com/) – used by Translate

## License

[MIT](LICENSE)
