# BrowserCraft

<a href="https://www.buymeacoffee.com/Un1que0ff"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-violet.png" alt="Buy me a coffee" height="50"></a>

[English](README.md) · [Русский](README.ru.md) · **Deutsch** · [Español](README.es.md) · [中文](README.zh.md)

*Hieß früher **Suppa Browser**: in Version 0.15 in BrowserCraft umbenannt. Beim Update bleibt alles erhalten – Einstellungen, Tabs, Passwörter, gespeicherte Tabs und Erweiterungen ziehen von selbst mit um.*

**Ein kleiner, schneller, privater Webbrowser für Windows (und jetzt auch Linux) – eine einzige `.exe` mit 3 MB, mit eingebautem Werbeblocker, Chrome-Erweiterungen, Tab-Gruppen und einer frei anpassbaren Oberfläche.**

Geschrieben in Rust auf Basis von Microsoft **WebView2**, der Chromium-Engine, die schon in Windows 10/11 steckt – Seiten sehen also genau aus wie in Chrome/Edge, während BrowserCraft selbst sehr klein bleibt.

![BrowserCraft – dunkles Design](docs/screenshots/main-dark.png)

---

## Das Wichtigste

- **Winzig** – eine `BrowserCraft.exe` mit etwa **3 MB**. Keine DLLs, keine Hintergrunddienste. Das kleine optionale Setup nutzen oder einfach die exe starten.
- **Schnell** – Fenster und Symbolleiste sind nach etwa **0,2 s** bereit, der Werbeblocker nach **25 ms**.
- **Sparsam mit CPU und RAM** – Hintergrund-Tabs schlafen ein und werden automatisch entladen; im Leerlauf etwa **0,1 % eines CPU-Kerns**.
- **Privat** – kein Konto, keine Telemetrie, keine Analyse. BrowserCraft selbst sendet nie etwas über dich irgendwohin (Details unten).
- **Werbe- und Trackerblocker eingebaut** – Braves Ad-Block-Engine mit EasyList, EasyPrivacy, uBlock-Filtern und Schnellkorrekturen, Cookie-Banner-Listen und deinen eigenen Regeln.
- **Keine YouTube-Werbeblocker-Sperre** – der Player fragt Videos so an, wie YouTube sie auf einer Kanalseite abspielt, wo es keine Werbung gibt; also schickt YouTube keine und bemerkt nichts: keine Meldung „Werbeblocker verstoßen gegen die Nutzungsbedingungen von YouTube“, und der Werbeblocker bleibt an. Kommt die Sperre doch (sie kann schon mit der Seite kommen), lädt BrowserCraft das Video neu und räumt auf, was von der Sperre übrig ist.
- **YouTube-Werbung übersprungen** – Werbung, die durchkommt, wird stummgeschaltet, ans Ende gespult und ihre **Überspringen**-Schaltfläche für dich gedrückt (mit einem echten Klick, den YouTube akzeptiert); Werbeplätze im Feed und neben Videos werden ausgeblendet.
- **Cookie-Hinweise erledigt** – standardmäßig **nur notwendige Cookies** („Alle ablehnen“) oder „Alle akzeptieren“, wenn du willst (Einstellungen → Datenschutz; abschaltbar).
- **Adressen, Karten und PayPal** – speichere mehrere Adressen, Zahlungskarten und PayPal-Konten (in den Einstellungen oder aus einem abgesendeten Formular) und fülle sie mit einem Klick aus; Karten erst nach Windows Hello, Sicherheitscodes werden nie gespeichert.
- **Sichere Passwörter** – Registrierungsformulare bekommen ein erzeugtes Passwort wie `A%$3G&8^ga12Kq`, das BrowserCraft ausfüllt und für die Seite speichert.
- **Mit Dropbox oder Google Drive synchronisieren und teilen** (optional) – Passwörter, Adressen, Karten und gespeicherte Tabs (Lesezeichen) in einer mit deiner Passphrase verschlüsselten Datei, über die Dropbox- oder Google-Drive-App; jeder PC, dein Handy mit AndroidCraft und jede Person mit derselben Datei und Passphrase bekommt sie.
- **Player und Lautstärke pro Tab** – eine Player-Schaltfläche neben den Downloads zeigt, was läuft (Albumcover von Spotify / Tidal, kleine Videovorschau von YouTube), mit Wiedergabe / Pause, Weiter und einem Lautstärkeregler für jeden Tab, unabhängig von der Windows-Lautstärke. Tabs zeigen einen Lautsprecher, ein Klick schaltet stumm.
- **Video / MP3 speichern** – Rechtsklick auf ein Video (oder eine YouTube-Seite) und speichern, oder nur den Ton als MP3.
- **Tab wach halten** – ausgewählte Tabs schlafen im Hintergrund nie ein.
- **Chrome-Erweiterungen** – Installation aus dem Chrome Web Store mit **Add to BrowserCraft**, mit Schaltflächen und Popups neben der Adressleiste.
- **Tab-Gruppen** – einen Tab auf einen anderen ziehen und halten: sie bilden eine farbige, einklappbare Gruppe.
- **Leiste mit gespeicherten Tabs** mit Ordnern und Drag & Drop, ein ☆ speichert eine Seite mit einem Klick.
- **Deine Anordnung** – Tabs, Adressleiste und gespeicherte Tabs jeweils, wo du willst: oben, unten oder als Spalte links/rechts (z. B. Adressleiste oben, Tabs und gespeicherte Tabs links).
- **Deine Sprache** – Englisch, Russisch, Deutsch, Spanisch oder Chinesisch (standardmäßig die Windows-Sprache; Einstellungen → Darstellung → Sprache).
- **Dein Aussehen** – Designs OLED (reines Schwarz) / dunkler / dunkel / hell / heller, eine Tönung über die ganze Oberfläche, jede Akzentfarbe (oder der Windows-Akzent), jede Oberflächenfarbe, runde oder Squircle-Ecken, welche Tab-Ecken rund sind, fünf Symbolstile, Oberflächengröße, gefüllte / umrissene / unterstrichene Tabs und ihre Breite, Leuchten und Schatten, Animationen an oder aus.
- **Inkognito-Tabs**, Tabs sortieren, Tab in ein neues Fenster ziehen, Wiederherstellung nach Absturz, Sicherung & Wiederherstellung, Lesezeichenimport.
- **Passwortmanager** – gespeicherte Passwörter ansehen, suchen, kopieren und löschen (vorher wird Windows Hello oder dein Windows-Passwort abgefragt); Import aus Firefox, Chrome, Edge oder Brave und Export als `.csv`.
- **Verlauf, Downloads und Verknüpfungen** – eine durchsuchbare Verlaufsseite, eine Download-Schaltfläche neben der Adressleiste, die sich beim Herunterladen mit deiner Akzentfarbe füllt, und deine meistbesuchten Seiten mit ihren Symbolen auf einer Startseite in deinem Design.
- **Seitensymbole passend zum Design** – in Tabs, gespeicherten Tabs, im Verlauf und auf der Startseite; weiße Symbole werden im hellen Design dunkel, schwarze im dunklen hell.
- **Aktualisiert sich selbst** – prüft einmal am Tag GitHub; mit dem Setup installiert, aktualisiert es sich mit einem Klick und zeigt, was neu ist.
- **Übersetzen** – Rechtsklick auf markierten Text → *Übersetzen*, oder ≡ → **Seite übersetzen**: Die Wörter ändern sich direkt auf der Seite, nichts wird neu geladen und die Seite behält ihr Aussehen (auch GitHub und YouTube); nochmal drücken zeigt das Original.
- **Sicherer und aufgeräumter** – eine Warnung vor Seiten ohne HTTPS (BrowserCraft versucht zuerst die sichere Adresse), Benachrichtigungen von Websites und für fertige Downloads, eigene Schriftart und Textgröße der Oberfläche.
- **Auch für Linux** – derselbe Browser auf GTK + WebKitGTK mit Verlauf, Downloads, Player, Video speichern, Übersetzen und Selbst-Update ([Linux](#linux)).
- **PDF und Flash** – PDFs öffnen sich direkt im Tab (Windows: der Betrachter der Engine; Linux: [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0)), und alte Flash-Spiele und -Animationen laufen wieder mit [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0).
- **Website-Berechtigungen** – Kamera, Mikrofon, Standort, Benachrichtigungen und Pop-ups werden pro Website erfragt und gemerkt (Erlauben / Blockieren); Einstellungen → Datenschutz → Website-Berechtigungen zeigt und ändert sie. Videoanrufe (Meet, Discord, Zoom) funktionieren jetzt auch unter Linux. Pop-ups, die eine Seite von selbst öffnet, werden blockiert, bis du sie für diese Website erlaubst.
- **Lesemodus und Tab-Suche** – `F9` macht aus einem Artikel sauberen Text in deinem Design und deiner Schrift (auch mit Seite übersetzen); `Strg+Umschalt+A` findet beim Tippen jeden offenen oder kürzlich geschlossenen Tab und jede Seite aus dem Verlauf.
- **Anpassbar** – die ganze Oberfläche ist einfaches HTML/CSS/JS in einem Ordner neben der exe; bearbeiten und **Update** drücken.

---

## Screenshots

| | |
|---|---|
| ![Dunkles Design](docs/screenshots/main-dark.png) | ![Helles Design](docs/screenshots/main-light.png) |
| **Dunkles Design** (blauer Akzent) – Tab-Gruppe „Reading“, Leiste gespeicherter Tabs, Download-Schaltfläche neben der Adressleiste | **Helles Design** (Indigo-Akzent) – Website-Symbole passen sich dem Design an |
| ![Menü](docs/screenshots/menu.png) | ![Player](docs/screenshots/player.png) |
| **Das ≡-Menü** (oranger Akzent) – ein Symbol für jeden Eintrag, Seite übersetzen, Nach Updates suchen, Hilfe und Feedback | **Player** (blauer Akzent) – Live-Vorschau des Videos, Suchleiste, Video / MP3 speichern und eine Lautstärke nur für diesen Tab |
| ![Downloads](docs/screenshots/downloads.png) | ![Einstellungen](docs/screenshots/settings.png) |
| **Downloads** (grüner Akzent) – das Popup mit Stopp-Schaltfläche für einen laufenden Download und die Downloads-Seite | **Einstellungen** (gelber Akzent) – Symbole für jede Seite; Aussehen mit Schriftart und Textgröße |
| ![Warnung: unsichere Seite](docs/screenshots/https-warning.png) | ![Seitenleiste](docs/screenshots/side-tabs.png) |
| **Seiten ohne HTTPS** (roter Akzent) – BrowserCraft versucht zuerst die sichere Adresse und fragt, bevor eine unsichere Seite geöffnet wird | **Leiste links** (Limetten-Akzent) – senkrechte Tabs, Adresse und gespeicherte Tabs in einer Spalte |
| ![Ordner gespeicherter Tabs](docs/screenshots/saved-folder.png) | ![Passwortmanager](docs/screenshots/passwords.png) |
| **Gespeicherte Tabs** (pinker Akzent) – Ordner öffnen sich als Menü; per Ziehen sortieren | **Passwortmanager** (roter Akzent, Demo-Einträge) – suchen, anzeigen, kopieren, löschen; `.csv` importieren und exportieren |
| ![Verlauf](docs/screenshots/history.png) | ![Startseite und Downloads](docs/screenshots/downloads-start.png) |
| **Verlauf** (`Strg+H`, lila Akzent) – nach Tagen geordnet, mit Website-Symbolen und Suche | **Startseite** (Petrol-Akzent) – deine meistbesuchten Seiten mit ihren Symbolen und ein Download, der die Download-Schaltfläche füllt |
| ![Tabs links, rote Tönung](docs/screenshots/layout-tint.png) | ![Eigene Farben](docs/screenshots/settings-colors.png) |
| **Deine Anordnung und dein Aussehen** (Rosé-Akzent) – Tabs links, Adressleiste oben, dunkles Design mit 20 % roter Tönung | **Eigene Farben** (Cyan-Akzent) – jede Farbe der Oberfläche ändern, getrennt für helles und dunkles Design |

*Die Bilder von Menü, Player, Downloads, Einstellungen und HTTPS-Warnung stammen aus BrowserCraft 0.14 (die Linux-Version zeigt dieselbe Oberfläche), mit lokalen Demo-Seiten.*

---

## Geschwindigkeit und Speicher

Gemessen unter Windows 10 (WebView2 157), BrowserCraft 0.4, eine Webseite offen, 60 s nach dem Start:

| | |
|---|---|
| Programmgröße | **3,0 MB** (`BrowserCraft.exe`, alles enthalten) |
| Fenster + Symbolleiste bereit | **~0,19 s** nach dem Start |
| Werbeblocker bereit | **25 ms** nach dem Start (zwischengespeicherte Filter-Engine, 1–2 ms im UI-Thread) |
| CPU im Leerlauf | **63 ms CPU-Zeit pro Minute** für alle BrowserCraft-Prozesse zusammen (≈ **0,1 %** eines Kerns) |
| Speicher von `BrowserCraft.exe` selbst | **13 MB** |
| Ganzer Browser (alle Engine-Prozesse, 1 Seite) | **~270 MB** privater Speicher, 8 Prozesse |

Warum er leicht bleibt:

- **Schlafende Tabs** – Tabs, die du 5 Minuten nicht angesehen hast, werden eingefroren (0 % CPU); nach 30 Minuten werden sie entladen und geben ihren Speicher frei. Ein Klick auf den Tab lädt ihn wieder. Tabs mit Ton und wach gehaltene Tabs schlafen nie. (Die Zeiten lassen sich in den Einstellungen ändern.)
- **Verzögertes Wiederherstellen** – Tabs der letzten Sitzung laden erst, wenn du sie anklickst.
- **Schneller Start** – beim Start erledigt der Oberflächen-Thread nur, was die erste Seite braucht: die Regeln von „Saubere Links“ und die Filter-Engine des Werbeblockers werden in Hintergrund-Threads geladen, die Engine startet zuerst und das Menüfenster entsteht erst nach der ersten Seite. BrowserCraft 0.17.8 startet etwa 25 % schneller als 0.17.7 (gemessen unter Linux mit eingeschaltetem Werbeblocker: Symbolleiste nach 264 ms statt 349 ms bereit, erste Seite nach 279 ms statt 394 ms geladen).
- **Schneller Werbeblocker** – eine Anfrage wird in etwa 2,5 µs geprüft (Braves adblock-rust-Engine, mit voller Optimierung gebaut, ~30 % schneller als vor 0.17.8); unter Linux wendet WebKit die Netzwerkregeln selbst an.
- **Gemeinsame Prozesse** – Tabs derselben Seite teilen sich einen Renderprozess; Symbolleiste und Menüs teilen sich einen anderen.
- **Nichts läuft im Hintergrund** – Dateiänderungen werden über Benachrichtigungen des Systems (Windows; inotify unter Linux) statt durch Abfragen erkannt; ein minimiertes Fenster zeichnet nichts.
- **Schnelles Zeichnen** – Seiten werden von 4 Raster-Threads und auf der Grafikkarte gezeichnet; große Downloads nutzen mehrere Verbindungen.

Der meiste Speicher gehört der Chromium-Engine selbst (Seitendarstellung, GPU-Prozess, Netzwerk). BrowserCraft kommt mit etwa 13 MB dazu.

---

## Datenschutz

**BrowserCraft sammelt keine Daten.** Im Code von BrowserCraft gibt es kein Konto, keine Telemetrie, keine Analyse, keine Absturzberichte und kein „Nach-Hause-Telefonieren“. Alles bleibt auf deinem PC in `%LOCALAPPDATA%\BrowserCraft`.

Die einzigen Verbindungen, die BrowserCraft selbst aufbaut:

| Wann | Wohin | Wozu |
|---|---|---|
| Beim ersten Start, dann alle 4 Tage | easylist.to, ublockorigin.github.io, secure.fanboy.co.nz, raw.githubusercontent.com (und die Listen, die du einschaltest: filters.adtidy.org, pgl.yoyo.org, malware-filter.gitlab.io, easylist-downloads.adblockplus.org) | die Werbefilterlisten herunterladen |
| Beim ersten Start, dann alle 4 Tage; die Dateien nur bei einer neuen Version von uBlock Origin | api.github.com (oder data.jsdelivr.com), raw.githubusercontent.com | die neueste Versionsnummer von uBlock Origin lesen und seine Scriptlets und Umleitungsdateien herunterladen, die die uBlock-Listen nutzen (zum Beispiel gegen YouTubes Werbeblocker-Sperre) |
| Nur wenn du **Add to BrowserCraft** klickst | clients2.google.com | diese Erweiterung aus dem Chrome Web Store herunterladen |
| Einmal am Tag (abschaltbar unter Einstellungen → Updates und Dateien) und wenn du **Nach Updates suchen** klickst | api.github.com, github.com | die neueste Versionsnummer und ihre Versionshinweise lesen; das Update herunterladen, wenn du **Jetzt aktualisieren** klickst |
| Was du in die Adressleiste tippst | die gewählte Suchmaschine (Google, DuckDuckGo, Bing, Brave) | deine Suche |
| Nur mit **Suchvorschläge beim Tippen** an (Einstellungen → Start und Suche, standardmäßig an), während du in die Adressleiste tippst | der Vorschlagsdienst deiner Suchmaschine (suggestqueries.google.com, duckduckgo.com, api.bing.com, search.brave.com) | das bisher Getippte, um Suchen vorzuschlagen (Tabs und Verlauf werden nur auf deinem Computer vorgeschlagen) |
| Beim ersten Start, dann alle 4 Tage, mit **Saubere Links** an | raw.githubusercontent.com | die ClearURLs-Regeln laden (welche Adressteile Tracking sind) |
| Nur wenn du **Übersetzen** oder **Seite übersetzen** verwendest | translate.googleapis.com, translate.google.com | der markierte Text oder der Text der Seite wird zum Übersetzen an Google Übersetzer gesendet |
| Nur auf einer Seite mit Flash-Inhalten, wenn **Flash-Inhalte abspielen** an ist | cdn.jsdelivr.net | Ruffle laden (den Flash-Emulator, eine feste Version, per Hash geprüft) |
| Nur beim ersten Mal **Video / MP3 speichern** (du wirst vorher gefragt), danach höchstens einmal pro Woche beim Speichern eine Update-Prüfung von yt-dlp | github.com | yt-dlp und FFmpeg in BrowserCrafts Datenordner (`tools\`) herunterladen |

**Dropbox- / Google-Drive-Synchronisation** (aus, bis du sie einschaltest) baut selbst keine Verbindung auf: BrowserCraft schreibt eine Datei in deinen Dropbox- oder Google-Drive-Ordner, und die Dropbox- oder Google-Drive-App synchronisiert sie. Die Datei ist mit deiner Passphrase verschlüsselt (PBKDF2-SHA256 + AES-256-GCM), Dropbox und Google können sie also nicht lesen.

Zusätzlicher Datenschutz: Werbung und Tracker werden blockiert, Tracking-Anfragen über `<a ping>` sind abgeschaltet, Edge-Extras (Shopping, Übersetzer, SmartScreen) sind deaktiviert, Inkognito-Tabs behalten nach dem Schließen nichts.

*Webseiten werden von Microsofts WebView2-Laufzeit (Teil von Windows) angezeigt. Wie jede Windows-Komponente folgt sie den Diagnosedaten-Einstellungen von Windows selbst (Einstellungen → Datenschutz → Diagnose und Feedback) – das ist eine Sache zwischen Windows und Microsoft, nicht BrowserCraft.*

---

## Funktionen

### Tabs
- **Neu / schließen / wieder öffnen**: `Strg+T` (oder `Strg+N`), `Strg+W` oder Mittelklick, `Strg+Umschalt+T` öffnet den zuletzt geschlossenen Tab an seiner alten Stelle wieder.
- **Sortieren**: einen Tab nach links/rechts ziehen – die anderen weichen aus. Weiche Animationen; Tabs werden erst schmaler, wenn die Zeile voll ist.
- **Tab-Gruppen**: einen Tab ziehen und **über der Mitte eines anderen Tabs halten** → sie werden eine Gruppe (oder der Tab kommt in die Gruppe des anderen). Jede Gruppe hat ein farbiges Etikett: Klick klappt ein/aus, Rechtsklick zum Umbenennen, Farbe ändern, Gruppe auflösen oder schließen. Tabs einer Gruppe sind in ihrer Farbe getönt. Rechtsklick auf einen Tab → *Zu neuer Gruppe hinzufügen / Aus Gruppe entfernen / Gruppe auflösen*. Gruppen werden mit der Sitzung gespeichert.
- **Neues Fenster**: einen Tab aus dem Fenster ziehen und loslassen – er öffnet sich in einem neuen Fenster (gleiche Anmeldungen und Erweiterungen).
- **Alle Fenster kommen zurück**: Jedes Fenster (in eigene Fenster gezogene Tabs, auch auf anderen Monitoren) merkt sich seine Tabs, seinen Platz und seine Größe. Das Schließen des Hauptfensters schließt BrowserCraft mit allen Fenstern, und beim nächsten Start (oder nach einem Update) öffnet sich jedes wieder an seinem Platz. Ein einzeln geschlossenes Zusatzfenster wird vergessen.
- **Inkognito**: `Strg+Umschalt+N` – ein eigenes privates Profil; nichts wird gespeichert.
- **Tab-Suche**: `Strg+Umschalt+A` (≡ → Tabs und Verlauf durchsuchen) – tippe ein paar Buchstaben, um offene Tabs, kürzlich geschlossene Tabs und Seiten aus dem Verlauf zu finden; Pfeiltasten und Enter (oder ein Klick) wechseln zum Tab oder öffnen die Seite. Ohne Tippen ist der vorige Tab gewählt, so wechselt `Strg+Umschalt+A`, `Enter` hin und her.
- **Vorschläge in der Adressleiste**: Beim Tippen wird `git` zu `github.com` ergänzt (aus den Websites, die du am häufigsten besuchst; einfach weitertippen, um es zu ersetzen), und eine Liste unter der Adressleiste im Design von BrowserCraft zeigt offene Tabs (*Zum Tab wechseln*), Seiten aus dem Verlauf und Suchen deiner Suchmaschine. ↑/↓ wählen, Enter öffnet, Esc schließt. Das Suchfeld der Startseite schlägt genauso vor (und eine dort getippte Adresse öffnet die Website). Suchvorschläge lassen sich ausschalten: Einstellungen → Start und Suche.
- **Wiederherstellung nach Absturz**: offene Tabs und Gruppen werden 2 Sekunden nach jeder Änderung gespeichert und kommen nach einem Absturz immer zurück. Hält die WebView2-Engine selbst an (gesehen, nachdem der PC stundenlang unbenutzt war: das ganze Fenster wurde schwarz), startet BrowserCraft von selbst mit denselben Tabs neu.
- **Hängende Seiten erholen sich selbst**: Hört der Prozess einer Seite auf zu antworten (sie lädt endlos, Neu laden hilft nicht), bekommt sie automatisch einen neuen; Neu laden, Zurück und Vorwärts tun dasselbe, wenn die Seite 3 Sekunden nicht antwortet – den Tab zu schließen und neu zu öffnen ist nicht nötig. Ein im Hintergrund schlafender Tab wacht immer auf, wenn du zu ihm wechselst.
- **Pixelverschiebung gegen OLED-Einbrennen** (Einstellungen → Aussehen → Bildschirmschutz, funktioniert mit jedem Design): Text und Symbole, die sich nie bewegen, nutzen auf einem OLED-Bildschirm die Pixel darunter langsam ab. Mit Pixelverschiebung bewegen sie sich pixelweise in einem kleinen Quadrat (alle 30 Sekunden bis 1 Stunde, Standard 1 Minute; 1–4 px, Standard 2), zu wenig, um es zu bemerken, wie bei OLED-Monitoren und -Fernsehern. Webseiten können sich mitbewegen.

### Gespeicherte Tabs (Lesezeichen)
- ☆ am Ende der Adressleiste speichert die aktuelle Seite (★ = gespeichert, erneuter Klick entfernt sie), oder Rechtsklick auf einen Tab → *Speichern*.
- Zum Sortieren ziehen. Einen Eintrag auf die Mitte eines anderen fallen lassen → ein Ordner mit beiden. Auf einen Ordner fallen lassen → hinein verschieben. Einen Link aus einem offenen Ordner auf die Leiste ziehen, um ihn herauszunehmen.
- Rechtsklick für *In neuem Tab / inkognito öffnen, Umbenennen, Löschen, Neuer Ordner*.
- Mit eingeschalteter **Dropbox- / Google-Drive-Synchronisation** (Einstellungen → Passwörter) sind sie auf jedem PC gleich, in derselben verschlüsselten Datei wie die Passwörter.

### Werbeblocker und Cookie-Hinweise
- Netzwerkblockierung, kosmetisches Ausblenden und Anti-Werbe-Scriptlets (Braves `adblock-rust`-Engine).
- ≡ → *Werbeblocker*: sehen, wie viele Anfragen blockiert wurden, Werbung auf einer Seite erlauben, Listen aktualisieren, und welche uBlock-Origin-Scriptlets geladen sind (die uBlock-Listen nutzen sie auf anderen Seiten).
- Eigene Regeln: `scripts\filters\*.txt` (uBlock- / AdBlock-Syntax).
- **Saubere Links** (Einstellungen → Datenschutz, standardmäßig an): Tracking-Teile werden vor dem Öffnen einer Seite aus Adressen entfernt (`utm_…`, `fbclid`, `gclid`, bei Google `ei` / `ved` / `sca_esv`…), und Tracking-Weiterleitungen wie `google.com/url?q=…` führen direkt zum Ziel, sodass die Adressleiste saubere Adressen zeigt. Mit den Regeln von [ClearURLs](https://github.com/ClearURLs/Rules).
- Cookie-Banner werden automatisch beantwortet (viele Sprachen): standardmäßig **nur notwendige** Cookies („Alle ablehnen“ / „Nur notwendige“ oder das × des Banners, wenn es keine solche Schaltfläche hat) oder **alle akzeptieren** – Einstellungen → Datenschutz. Dort auch abschaltbar.
- YouTube: Die Sperre „Werbeblocker verstoßen gegen die Nutzungsbedingungen von YouTube“ zeigt YouTube, wenn sein Player merkt, dass etwas fehlt. Darum blockieren die Filterlisten (und deine eigenen Regeln) auf YouTube nichts, verbergen nichts und führen keine Scriptlets aus; dort läuft nur BrowserCrafts eigenes Skript (`youtube.js`). Es fragt jedes Video so an, wie YouTube es auf einer Kanalseite abspielt (ohne Werbung); antwortet YouTube trotzdem mit der Sperre (sie kann schon mit der Seite kommen), wird das Video neu geladen: zuerst so, wie es ist, dann auf die anderen Wege, jeder einmal pro Video, und was von der Sperre über dem Player übrig ist, verschwindet. Außerdem verwirft es die „Auffälligkeits“-Meldung des Players (die die Sperre zeigt), kürzt die 17-Sekunden-Wartezeit, die YouTube Werbeblocker-Nutzern vor Videos einbaut, nimmt Werbung, die doch kommt, aus den Player-Daten, überspringt in den Videostream eingebaute Werbung und blendet die Werbeplätze im Feed aus.
- YouTube: Videowerbung, die trotzdem kommt, wird stummgeschaltet, ans Ende gespult und die **Überspringen**-Schaltfläche mit einem echten (vertrauenswürdigen) Mausklick gedrückt, du musst sie also nie selbst drücken.
- **Mehr Filterlisten**: Einstellungen → Datenschutz → *Filterlisten* schaltet weitere Listen nach Gruppen ein: Werbung und Tracker (uBlock Privacy und Unbreak, AdGuard Base und Tracking Protection, Peter Lowes Liste), Störendes (Fanboy Annoyance und Social, AdGuard Annoyances), Sicherheit (uBlock Badware und Resource abuse, Malicious URL Blocklist) und regionale Listen (Deutsch, Russisch, Spanisch, Chinesisch). YouTube: *YouTube-Werbung überspringen, die durchkommt* und *YouTube Shorts ausblenden*.
- **Spotify** (Webplayer, standardmäßig an): Werbeanfragen werden blockiert, Werbung, die trotzdem läuft, wird stummgeschaltet und übersprungen, Werbebanner und „Upgrade“-Kästen werden ausgeblendet (Einstellungen → Datenschutz → *Spotify-Werbung blockieren*). Das verstößt gegen die Nutzungsbedingungen von Spotify; die Apps sind nicht betroffen.

### Adressen, Zahlungen und Passwörter
- **Einstellungen → Adressen und Zahlungen**: beliebig viele Adressen (Zuhause, Arbeit, ...), Zahlungskarten und PayPal-Konten hinzufügen oder BrowserCraft beim Absenden eines Formulars das Speichern anbieten lassen. Alles ist für dein Windows-Konto verschlüsselt (`vault.dat`).
- In Webformularen erscheint in Adress-, Karten-, PayPal- und Passwortfeldern eine kleine **Schlüssel-Schaltfläche**. Sie öffnet BrowserCrafts eigenes Menü – die Seite sieht nie, was du gespeichert hast – und füllt nur das aus, was du wählst. Karten werden nach Windows Hello ausgefüllt; der Sicherheitscode (CVC) wird nie gespeichert. Bietet ein Shop auch PayPal an, hat das Menü **Stattdessen mit PayPal zahlen**; auf der Anmeldeseite von PayPal wird deine PayPal-E-Mail ausgefüllt.
- **Sichere Passwörter**: in einem Registrierungsformular bietet die Schlüssel-Schaltfläche ein erzeugtes Passwort an (Groß- und Kleinbuchstaben, Ziffern, Sonderzeichen). BrowserCraft füllt es in beide Passwortfelder ein, speichert es für die Seite und legt es beim nächsten Start in den eigenen Passwortspeicher des Browsers. Einstellungen → Passwörter hat auch einen Generator (`Strg+Umschalt+G` kopiert eines).
- **Mit Dropbox oder Google Drive synchronisieren und teilen** (Einstellungen → Passwörter, standardmäßig aus): eine Datei, `suppa-vault.json`, in `Dropbox\Apps\BrowserCraft` oder in `Meine Ablage\BrowserCraft` auf Google Drive (BrowserCraft findet den Ordner der Dropbox- oder Google-Drive-für-Desktop-App selbst), verschlüsselt mit deiner Passphrase. Jeder PC mit derselben Passphrase, dein Handy mit AndroidCraft (dort diese Datei einmal auswählen) und alle, mit denen du den Ordner teilst, bekommen dieselben Passwörter, Adressen, Karten und gespeicherten Tabs (Lesezeichen, mit Ordnern und Reihenfolge); Änderungen werden pro Eintrag zusammengeführt, Löschungen weitergegeben, eine auf einem PC gespeicherte oder entfernte Seite ist es also auch auf den anderen. Das Format der Datei steht in [docs/sync-file.md](docs/sync-file.md). Stattdessen kann jeder andere synchronisierte Ordner (OneDrive, ein USB-Stick) gewählt werden.

### Medien
- **Player-Schaltfläche** neben der Download-Schaltfläche (≡ → Aussehen und Symbolleiste → Player-Schaltfläche anzeigen), solange ein Tab spielt: Albumcover (Spotify, Tidal, SoundCloud, YouTube Music...) oder eine kleine Live-Vorschau des Videos (YouTube und die meisten Videoseiten), Wiedergabe / Pause, Zurück / Weiter, Stumm und ein **Lautstärkeregler nur für diesen Tab** – die Windows-Lautstärke bleibt, wie sie ist. Ein Klick auf den Titel wechselt zum Tab. `Strg+Umschalt+M` öffnet ihn.
- Spielende Tabs zeigen **animierte Balken** (im Hintergrund in der Akzentfarbe; ein durchgestrichener Lautsprecher, wenn stumm). Ein Klick darauf oder ein Rechtsklick auf den Tab zeigt **Stumm und einen Lautstärkeregler** für diesen Tab direkt im Popup; `Strg+M` schaltet stumm. Ein spielender Tab schläft nie ein, auch 3 Minuten nach seinem letzten Ton nicht (Pause zwischen Liedern).
- **Video / MP3 speichern**: Rechtsklick auf ein Video oder Audio (oder irgendwo auf einer Seite von YouTube, Vimeo, SoundCloud...), das Player-Popup oder ≡ → Diese Seite. Einfache Videodateien werden direkt heruntergeladen; Streaming-Seiten und MP3s nutzen die kostenlosen Programme yt-dlp und FFmpeg, die BrowserCraft einmal nach Rückfrage herunterlädt. Die Dateien landen in deinem Download-Ordner. (Speichere nur, was du darfst.)
- **Wach halten**: Rechtsklick auf einen Tab → *Wach halten* (oder ≡ → Diese Seite): er wird im Hintergrund nie eingefroren oder entladen (auf dem Tab ist eine kleine Sonne zu sehen).
- **Livestreams** zeigen ein *LIVE*-Zeichen statt der Suchleiste und lassen sich nicht speichern; die Videovorschau läuft mit der Bildrate des Videos (bis 30 fps).
- **PDF-Dateien** öffnen sich im Tab. Windows nutzt den eigenen PDF-Betrachter der Engine; Linux hat einen Betrachter auf Basis von [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) mit Zoom, Seitenzahl, Textauswahl, Speichern und Drucken (die PDF.js-Dateien sind dabei, nichts wird heruntergeladen).
- **Flash-Inhalte** (alte `.swf`-Spiele und -Animationen) laufen mit [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0), einem quelloffenen Flash-Emulator – Adobes Flash Player wurde 2020 eingestellt. Ruffle wird nur auf Seiten mit Flash-Inhalten geladen (Einstellungen → Start und Suche → Flash-Inhalte abspielen, standardmäßig an).

### Erweiterungen
- Eine Erweiterung im Chrome Web Store öffnen und **Add to BrowserCraft** klicken (BrowserCraft lädt und installiert sie selbst).
- Erweiterungs-Schaltflächen erscheinen rechts der Adressleiste: Klick = Popup der Erweiterung unter der Schaltfläche, Rechtsklick = Optionen / ausblenden / entfernen.
- ≡ → *Erweiterungen* listet alle auf (aktivieren/deaktivieren, Optionen, in der Symbolleiste zeigen, entfernen) und kann einen entpackten Ordner laden.

### Aussehen und Anordnung (Einstellungen)
- **Sprache**: English, Русский, Deutsch, Español oder 中文 – Menüs, Einstellungen, die Leiste und BrowserCrafts Seiten. *Automatisch* (Standard) nimmt die Anzeigesprache von Windows oder Englisch, wenn BrowserCraft sie nicht hat. Die Übersetzungen stehen in `scripts\lang.json`.
- **Design**: **System** (hell oder dunkel wie Windows – Standard), dunkler (schwarz), dunkel, hell, heller (weiß); **Tönung**: jede Farbe über der ganzen Oberfläche, 0–60 % (z. B. dunkel mit 20 % Rot). Akzentfarbe: Regenbogen pro Tab, 8 Vorgaben, jede Farbe oder **die Windows-Akzentfarbe** (Standard); Text auf Akzent: auto / schwarz / weiß.
- **Oberflächengröße** 75–150 % (Seiten behalten ihren eigenen Zoom), **Eckenrundung** 0–20 px, **Eckenstil** rund oder **Squircle** (weiche Superellipsen-Ecken überall, auch in Menüs).
- **Tab-Ecken**: welche der vier Ecken eines Tabs rund sind (oder Auto).
- **Symbolstil**: Linie, Fett, Scharf, Gefüllt oder Zweifarbig (Symbolleiste, gespeicherte Tabs, Fensterschaltflächen).
- **Einstellungen → Eigene Farben**: jede Farbe der Oberfläche, pro Design.
- **Anordnung**: jede Zeile (Tabs, Adressleiste, gespeicherte Tabs) **oben, unten, links oder rechts**, oder alle auf einmal; Zeilen links/rechts teilen sich eine Spalte mit senkrechten Tabs (ihren Rand ziehen, um die Breite zu ändern). Zeilen am selben Rand folgen der gewählten **Reihenfolge**. Ist oben keine Zeile, schweben die Fensterschaltflächen über der oberen rechten Ecke der Seite.
- Die dünne Linie unter einer Zeile ziehen, um ihre Höhe zu ändern; ≡ → *Leistengrößen sperren* verhindert Versehen.
- Das Fenster hat keine Windows-Titelleiste – die Tab-Zeile *ist* die Titelleiste (ziehen zum Verschieben, Doppelklick zum Maximieren).

### Passwörter, Sicherung und Import
- Passwörter und Formulardaten werden gespeichert und ausgefüllt (abschaltbar).
- **Passwortmanager**: Einstellungen → Passwörter listet jedes gespeicherte Passwort mit Suche, Anzeigen, Kopieren, Öffnen und Löschen (Löschen wirkt beim Neustart von BrowserCraft; die Engine sperrt ihren Speicher, solange sie läuft). **Export** schreibt alle in eine `.csv`-Datei, die andere Browser importieren können. Anzeigen, Kopieren und Export fragen Windows zuerst, wer du bist (**Windows Hello** – PIN, Fingerabdruck oder Gesicht – oder dein Windows-Passwort); eine Prüfung gilt eine Minute.
- **Sicherung**: eine `.zip` mit Einstellungen, Leistengrößen, gespeicherten und offenen Tabs, Skripten, Erweiterungen, gespeicherten Passwörtern, Formulardaten und Website-Anmeldungen. **Wiederherstellen** wendet sie beim nächsten Start an. (Passwörter sind von Windows für dein Konto verschlüsselt, sie lassen sich also auf demselben Windows-Konto wiederherstellen.)
- **Lesezeichen importieren** aus Chrome, Edge, Brave, Vivaldi, Opera oder Firefox (werden automatisch gefunden) oder aus einer exportierten Lesezeichen-`.html`-Datei.
- **Passwörter importieren** aus einem Passwort-Export von Firefox, Chrome, Edge oder Brave (`.csv`): Einstellungen → Passwörter → Importieren oder ≡ → Sicherung und Import → Passwörter aus einer Datei importieren. In Brave: brave://password-manager/settings → Export passwords. In Firefox: about:logins → ⋯ → Zugangsdaten exportieren. Die Passwörter werden sofort für dein Windows-Konto verschlüsselt und kommen beim Neustart in BrowserCrafts Passwortspeicher; danach bietet BrowserCraft an, die Exportdatei zu löschen (sie enthält die Passwörter im Klartext).

### Übersetzen, Sicherheit und Benachrichtigungen
- **Seite übersetzen** (≡): BrowserCraft sammelt den Text der Seite, holt die Übersetzung selbst bei Google Übersetzer und setzt sie an die Stelle der Wörter – nichts wird neu geladen, Layout, Links und deine Anmeldung bleiben, und es funktioniert auch auf Seiten, die fremde Skripte sperren (GitHub, YouTube). Später erscheinender Text wird ebenfalls übersetzt; nochmal **Seite übersetzen** schaltet zurück. In die Sprache der Oberfläche.
- **Markierten Text übersetzen**: Rechtsklick auf markierten Text → *Übersetzen* öffnet ihn in Google Übersetzer.
- **Seiten ohne HTTPS**: Eine `http://`-Adresse wird zuerst als `https://` versucht; hat die Seite keine sichere Version, fragt BrowserCraft vor dem Öffnen (*Weiter* / *Schließen*). Adressen im eigenen Netzwerk (Router, NAS) werden nicht gemeldet. Einstellungen → Datenschutz.
- **Benachrichtigungen**: Websites können anfragen, Benachrichtigungen zu zeigen (als Windows- bzw. Desktop-Benachrichtigungen), und BrowserCraft meldet fertige Downloads, wenn es im Hintergrund ist. Abschalten unter Einstellungen → Datenschutz.
- **Schriftart und Textgröße** von Leiste, Menüs, Einstellungen und BrowserCrafts Seiten: Einstellungen → Aussehen → Text (jede auf dem PC installierte Schrift).
- **Nur Web** bei Google (Einstellungen → Start und Suche): eine Schaltfläche neben Googles Suchfeld (in deiner Akzentfarbe, mit Erklärung beim Darüberfahren) schaltet auf reine Web-Ergebnisse um, ohne AI Overview und ohne Werbung. BrowserCraft merkt es sich: solange es an ist, zeigt jede Google-Suche nur Web-Ergebnisse, bis du es ausschaltest. Die Idee der Schaltfläche stammt aus [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked) von [momenbasel](https://github.com/momenbasel); BrowserCraft hat dafür eigenen Code.
- **Lesemodus** (`F9`, ≡ → Lesemodus): der Artikel der Seite als sauberer Text in deinem Design, ohne Menüs, Werbung und Seitenleisten, mit Lesezeit; Serifen- oder serifenlose Schrift und A− / A+ (auch Einstellungen → Start und Suche → Lesemodus). `Esc` oder `F9` führt zurück. Seite übersetzen funktioniert auch hier. Den Artikel findet [Readability](https://github.com/mozilla/readability) von [Mozilla](https://github.com/mozilla), wie in der Leseansicht von Firefox.
- **Website-Berechtigungen**: Wenn eine Website Kamera, Mikrofon, Standort oder Benachrichtigungen möchte oder von selbst (nicht nach einem Klick) ein Pop-up öffnet, fragt BrowserCraft – **Erlauben** oder **Blockieren**, für diese Website gemerkt. **Einstellungen → Datenschutz → Website-Berechtigungen** listet jede Website mit Fragen / Erlauben / Blockieren für jede Berechtigung; du kannst eine Website hinzufügen, entfernen oder alle vergessen. Inkognito-Tabs behalten ihre Antworten, bis BrowserCraft geschlossen wird.

### Verlauf und Downloads
- **Verlauf** (`Strg+H`, ≡ → Verlauf): jede in einem normalen Tab geöffnete Seite, nach Tagen gruppiert, mit Suche; einzelne Seiten, die letzte Stunde oder alles löschen. Beim ersten Start wird der Verlauf übernommen, den die Engine schon hatte. Inkognito-Tabs werden nie aufgezeichnet.
- **Verknüpfungen auf der Startseite**: die BrowserCraft-Startseite zeigt deine 8 meistbesuchten Seiten der letzten 90 Tage mit den Symbolen ihrer Tabs (ein farbiger Buchstabe für eine Seite ohne Symbol); × entfernt eine. Die Startseite nutzt dein Design und deine Akzentfarbe und zeigt die BrowserCraft-Version. Gespeicherte Tabs und der Verlauf zeigen dieselben Symbole, importierte Lesezeichen bekommen ihres also, sobald du die Seite besuchst.
- **Downloads**: kein Download-Fenster von Edge mehr. Beginnt ein Download, öffnet sich ein Popup mit dem Fortschritt, und die Download-Schaltfläche neben der Adressleiste füllt sich im Uhrzeigersinn mit der Akzentfarbe (abschaltbar unter ≡ → Download-Schaltfläche anzeigen). Klick = öffnen / pausieren / fortsetzen, Rechtsklick = Im Ordner zeigen, Abbrechen, Erneut herunterladen, Entfernen. Die **Download-Seite** (`Strg+J`) listet jeden Download mit Suche, Öffnen, Im Ordner zeigen, Pause / Fortsetzen und Abbrechen.
- Das Download-Popup hat für jeden laufenden Download **Pause / Fortsetzen und Stopp** (Linux: Stopp).

### Updates
- Einmal am Tag fragt BrowserCraft GitHub nach der neuesten Version (nur die Versionsnummer; abschaltbar unter Einstellungen → Updates und Dateien). ≡ → **Nach Updates suchen** fragt sofort.
- Mit dem Setup installiert: **Jetzt aktualisieren** lädt die neue `BrowserCraftSetup.exe` herunter und führt sie still aus; BrowserCraft schließt sich, aktualisiert sich und öffnet sich wieder mit deinen Tabs. Eine portable Kopie öffnet stattdessen die Download-Seite.
- Nach einem Update zeigt **Neuigkeiten** die Versionshinweise dieser Version von GitHub (auch unter Einstellungen → Updates und Dateien).
- **Linux**: BrowserCraft fragt GitHub genauso und aktualisiert sich mit einem Klick (das Programm und sein Ordner `scripts`; eigene Filterregeln und Benutzerskripte bleiben).

### Alles andere
- Menüs im Browser-Design überall (≡, Tabs, gespeicherte Tabs, Rechtsklick auf Seiten) und passende Dialoge. Rechtsklick auf eine Seite → **Element untersuchen** öffnet die Entwicklertools an diesem Element.
- BrowserCraft zum **Standardbrowser** machen (Einstellungen oder die Frage beim ersten Start).
- Merkt sich Fenstergröße und -position, Vollbild (`F11`), Drucken, Entwicklertools, Task-Manager.
- Eigene Benutzerskripte: `scripts\userscripts\*.js` (mit `// @match`-Mustern).
- **Hilfe und Feedback** (≡): Tastenkürzel, Neuigkeiten, **Neue Funktion gewünscht? Schreib mir** und **Fehler melden** (öffnen ein fertiges GitHub-Formular), Über BrowserCraft. **Buy me a coffee** am Ende des ≡-Menüs (ausblendbar unter Einstellungen → Aussehen → Menü).
- Tooltips (voller Name eines Tabs, Namen der Schaltflächen) in BrowserCrafts eigenen Farben und Schrift.

---

## Tastenkürzel

Dieselben Tasten wie in Chrome, Edge und Firefox. `F1` (≡ → Hilfe und Feedback → Tastenkürzel) zeigt alle in BrowserCraft.

| Tasten | Aktion |
|---|---|
| `Strg+T` / `Strg+N` | Neuer Tab |
| `Strg+Umschalt+N` | Neuer Inkognito-Tab |
| `Strg+W`, `Strg+F4` / `Strg+Umschalt+W` | Tab schließen / Fenster schließen |
| `Strg+Umschalt+T` | Geschlossenen Tab wieder öffnen |
| `Strg+Tab`, `Strg+Bild↓` / `Strg+Umschalt+Tab`, `Strg+Bild↑` | Nächster / vorheriger Tab |
| `Strg+Umschalt+Bild↑` / `Strg+Umschalt+Bild↓` | Tab nach links / rechts verschieben |
| `Strg+1` … `Strg+9` | Zu Tab 1…8 / zum letzten Tab |
| `Strg+M` | Tab stumm / laut schalten |
| `Strg+L`, `Alt+D`, `F6`, `Strg+E`, `Strg+K` | Adressleiste (`Strg+Enter` macht aus `name` → `www.name.com`) |
| `F5`, `Strg+R` / `Strg+F5`, `Strg+Umschalt+R` | Neu laden / ohne Cache neu laden |
| `Alt+Links` / `Alt+Rechts` / `Alt+Pos1` | Zurück / vor / Startseite |
| `Strg+D` / `Strg+Umschalt+B` | Seite in der Leiste speichern / Leiste ein- oder ausblenden |
| `Strg++` / `Strg+-` / `Strg+0` | Vergrößern / verkleinern / zurücksetzen |
| `Alt+S`, `Strg+,` | Einstellungen |
| `Alt+F`, `Alt+E`, `F10` | ≡-Menü öffnen |
| `F11` | Vollbild |
| `Strg+H` / `Strg+J` / `Umschalt+Esc` | Verlauf / Downloads / Task-Manager |
| `Strg+Umschalt+A` / `F9` | Offene und geschlossene Tabs und Verlauf durchsuchen / Lesemodus |
| `Strg+Umschalt+M` / `Strg+Umschalt+G` | Player / neues sicheres Passwort kopieren |
| `Strg+O` / `Strg+U` | Datei öffnen / Seitenquelltext |
| `Strg+Umschalt+Entf` | Browserdaten löschen |
| `Strg+P`, `Strg+F`, `F12`, `Strg+Umschalt+I` | Drucken, Suchen, Entwicklertools |
| `F1` | Liste der Tastenkürzel |

`Strg+D`, `Strg+E`, `Strg+K`, `Strg+M` und `Strg+U` gehen zuerst an die Seite, wie in Chrome: ein Editor, der sie selbst nutzt (Link mit `Strg+K`, Unterstreichen mit `Strg+U`), behält sie.

---

## Installation

**Voraussetzungen:** Windows 10 oder 11 (64 Bit) mit der Microsoft Edge WebView2 Runtime (in aktuellem Windows 10/11 schon enthalten).

**Setup (empfohlen):** lade **`BrowserCraftSetup.exe`** von der Seite [Releases](../../releases) herunter und starte es.
- Installiert nur für dein Windows-Konto, ohne Administratorrechte, nach `%LOCALAPPDATA%\Programs\BrowserCraft`.
- Legt Verknüpfungen im Startmenü und auf dem Desktop an und einen Eintrag in **Windows-Einstellungen → Apps**, wo du es deinstallieren kannst.
- Fehlt die WebView2 Runtime, bietet es an, sie von Microsoft herunterzuladen und zu installieren.
- BrowserCraft aktualisiert sich selbst (Einstellungen → Updates und Dateien), oder starte eine neuere `BrowserCraftSetup.exe`: deine Tabs, Einstellungen, eigenen Filterregeln und Benutzerskripte bleiben erhalten.
- Das Setup-Fenster folgt deinem BrowserCraft-Design, deiner Akzentfarbe und Eckenrundung.
- Still: `BrowserCraftSetup.exe /S` installiert, `BrowserCraftSetup.exe --uninstall /S` entfernt (deine Daten bleiben).

**Portabel:** hol dir die `.zip` von der Seite [Releases](../../releases), entpacke sie irgendwohin und starte `BrowserCraft.exe`.

**Selbst bauen:** doppelklicke **`build.bat`**. Es installiert alles Fehlende (Rust, die Microsoft C++ Build Tools, die WebView2-Laufzeit) und baut dann `dist\BrowserCraft.exe` (mit dem Ordner `scripts` daneben) und `dist\BrowserCraftSetup.exe`.


### Tests

Jeder Push startet auf GitHub [Tests](.github/workflows/tests.yml): Unit-Tests unter Windows und Linux, den Selbsttest des Programms auf echtem Windows (Oberfläche und eine Seite laden in WebView2, und eine hängende Seite kommt nach Neu laden zurück) und unter Linux, das Setup beim Aktualisieren einer Suppa-Browser-Installation und beim Deinstallieren (`tests/windows/setup-test.ps1`) sowie die Oberflächenseiten in Chromium (`tests/pages/run.js`).

### Linux

BrowserCraft für Linux ist derselbe Browser auf **GTK + WebKitGTK** (die Engine von GNOME Web) statt WebView2. Er nutzt denselben Ordner `scripts`, daher funktionieren Leiste, Menüs, Einstellungen, Designs, Anordnungen, gespeicherte Tabs, Tab-Gruppen, Werbeblocker, Cookie-Hinweise, Inkognito-Tabs, Wiederherstellung nach Absturz und die Update-Schaltfläche genauso.

**Voraussetzungen:** ein 64-Bit-Linux-Desktop mit WebKitGTK 4.1 (auf den meisten GNOME-Desktops vorinstalliert; sonst `sudo apt install libwebkit2gtk-4.1-0`, `sudo dnf install webkit2gtk4.1` oder `sudo pacman -S webkit2gtk-4.1`).

**Download:** hol dir `BrowserCraft-<version>-linux-x64.tar.gz` von der Seite [Releases](../../releases), entpacke es und führe aus:

```sh
sh install.sh
```

Es installiert nur für deinen Benutzer (ohne root): das Programm nach `~/.local/share/browsercraft`, einen Befehl `browsercraft` nach `~/.local/bin` und einen Menüeintrag mit Symbol. `sh install.sh --uninstall` entfernt es; deine Einstellungen und Tabs bleiben in `~/.local/share/BrowserCraft`.

**Selbst bauen:** `sh linux/build.sh` installiert, was fehlt (Rust, die WebKitGTK-Entwicklungsdateien), und baut dann `dist/linux/` mit `browsercraft`, `scripts/` und `install.sh`.

(Noch) nicht in der Linux-Version: Chrome-Erweiterungen (WebKitGTK unterstützt keine Erweiterungen), Sync über Dropbox / Google Drive, Sicherung und Lesezeichenimport, das Setup-Programm (`install.sh` installiert es, danach aktualisiert sich BrowserCraft selbst), das Einfrieren von Hintergrund-Tabs (sie werden stattdessen nach der eingestellten Zeit entladen) und die Tönung der Oberfläche. Sie hat Verlauf, Downloads mit Fortschritt und Stopp-Schaltfläche, den Player mit eigener Lautstärke je Tab, Video / MP3 speichern, PDF im Tab, Flash, Übersetzen, **Passwörter, Adressen und Karten** (beim Anmelden gespeichert, mit der Schlüssel-Schaltfläche ausgefüllt; verschlüsselt, der Schlüssel im Schlüsselbund des Desktops – GNOME Keyring / KWallet – oder in einer Datei, die nur du lesen kannst), die HTTPS-Warnung, Benachrichtigungen, alle fünf Sprachen, Schriftart und Textgröße sowie Updates von GitHub. Auf Wayland-Desktops läuft BrowserCraft über XWayland, damit seine Menüs genau platziert werden können.

---

## Anpassen ohne Neukompilieren

Alles in `scripts\` neben `BrowserCraft.exe` lässt sich bearbeiten:

| Datei | Was sie steuert |
|---|---|
| `ui.html`, `ui.css`, `ui.js` | die Symbolleiste: Tabs, Fensterschaltflächen, Adressleiste, gespeicherte Tabs, Farben |
| `menu.html` | alle Menüs, Dialoge und das Player-Popup |
| `settings.html` | den Einstellungs-Tab (Bereiche links) |
| `lang.json`, `i18n.js` | die Übersetzungen der Oberfläche (Russisch, Deutsch, Spanisch, Chinesisch) |
| `cookies.js` | welche Cookie-Schaltflächen geklickt werden |
| `youtube.js` | der einzige Werbeblocker auf YouTube: Entfernen der Werbedaten, Werbeüberspringer und Ausblenden der Werbeplätze im Feed (läuft auf youtube.com, solange dort der Werbeblocker an ist) |
| `forms.js` | die Schlüssel-Schaltfläche in Formularen: Adressen, Karten, PayPal, Passwörter |
| `media.js` | Daten für den Player und die Lautstärke pro Tab |
| `text.js` | Schriftart und Textgröße der Oberfläche |
| `webonly.js` | die Schaltfläche „Nur Web“ bei Google |
| `flash.js` | Flash-Inhalte über Ruffle |
| `pdf.html`, `pdfjs\` | der PDF-Betrachter unter Linux (PDF.js von Mozilla) |
| `reader.js`, `readability\` | der Lesemodus (Readability von Mozilla findet den Artikel) |
| `webstore.js` | den „Add to BrowserCraft“-Helfer im Chrome Web Store |
| `newtab.html` | die optionale BrowserCraft-Startseite (Suche und meistbesuchte Seiten) |
| `history.html`, `downloads.html` | die Verlaufs- und Download-Seiten |
| `userscripts\*.js` | deine eigenen Skripte für Webseiten |
| `filters\*.txt` | deine eigenen Werbeblocker-Regeln |

Ändert sich eine Datei, wird die Schaltfläche **≡** zu **Update ≡** – Update klicken, und BrowserCraft startet mit deinen Änderungen neu (die Tabs kommen zurück). Änderst du den Rust-Code im Projektordner, baut Update zuerst `BrowserCraft.exe` neu.

---

## Aufbau des Codes

| Datei | Was sie tut |
|---|---|
| `src/main.rs` | Einstiegspunkt und Modulliste |
| `src/app.rs` | Gemeinsamer Zustand, Tabs, Gruppen, Befehls-IDs |
| `src/window.rs` | Hauptfenster, Nachrichtenschleife, Befehle, Rahmen, Update/Neustart, Wiederherstellung nach Absturz |
| `src/ui.rs` | HTML-Symbolleiste, Anordnung von Leiste und Seite (jede Zeile oben/unten/links/rechts), Größe, Designfarben und Tönung, Fenstersymbol |
| `src/pixel_shift.rs` | Pixelverschiebung (mit Linux geteilt): der Weg Pixel für Pixel über ein kleines Quadrat, getestet |
| `src/winbtn.rs` | Fensterschaltflächen über der Seite, wenn oben keine Zeile ist |
| `src/tabs.rs` / `src/groups.rs` | Tabs (öffnen, schließen, sortieren, abtrennen) / Tab-Gruppen |
| `src/webview.rs` | WebView2-Einrichtung, Seitenereignisse, Abfangen von Anfragen, Kontextmenüs der Seiten |
| `src/adblock.rs` | Filterlisten, Netzwerkblockierung, kosmetisches CSS, Scriptlets |
| `src/extensions.rs` / `src/extpopup.rs` | Chrome-Erweiterungen / Popup-Fenster der Erweiterungen |
| `src/popup.rs` | Menüs und Dialoge im Browser-Design |
| `src/saved.rs` | Leiste mit gespeicherten Tabs, Ordner, Stern |
| `src/settings.rs` / `src/settings_page.rs` | settings.ini, Sitzung / der Einstellungs-Tab |
| `src/backup.rs` / `src/import.rs` | Sicherung & Wiederherstellung / Lesezeichenimport |
| `src/passwords.rs` / `src/auth.rs` | Passwortmanager: auflisten, anzeigen, kopieren, löschen, Import und Export (`.csv`) über den verschlüsselten Speicher der Engine / Prüfung per Windows Hello oder Kontopasswort |
| `src/history.rs` / `src/downloads.rs` / `src/pages.rs` | Verlauf und Startseiten-Verknüpfungen / Download-Liste und -Popup / die Verlaufs- und Download-Seiten |
| `src/updater.rs` | Updates aus GitHub-Releases, Neuigkeiten |
| `src/sqlite.rs` | Das SQLite von Windows selbst, für die Passwort- und Verlaufsdateien der Engine |
| `src/sleeper.rs` | Schlafenlegen und Entladen von Hintergrund-Tabs (außer wach gehaltenen) |
| `src/vault.rs` / `src/sync.rs` | Adressen, Karten, PayPal, erzeugte Passwörter und Formularausfüllen (`scripts/forms.js`) / Synchronisieren und Teilen über Dropbox oder Google Drive (gespeicherte Tabs über `src/bookmark_sync.rs`) |
| `src/i18n.rs` | Sprache der Oberfläche für Menüs und Dialoge (`scripts/i18n.js` übersetzt die Seiten; beide nutzen `scripts/lang.json`) |
| `src/media.rs` / `src/savemedia.rs` | Player-Schaltfläche und -Popup, Lautstärke pro Tab (`scripts/media.js`) / Video und MP3 speichern |
| `src/scripts.rs` | Der Ordner scripts, Erkennen von Änderungen, Neubau |
| `src/default_browser.rs`, `src/shortcuts.rs`, `src/menu.rs`, `src/util.rs` | Standardbrowser, Tastenkürzel, ≡-Menü, Hilfsfunktionen |
| `build.rs` | Bettet das Manifest ein und zeichnet das Symbol aus `assets/icon.svg`: weiß auf durchsichtigem Hintergrund für ein dunkles Windows-Design, schwarz für ein helles (BrowserCraft wechselt mit Windows) |
| `installer/` | `BrowserCraftSetup.exe`: installieren, aktualisieren und deinstallieren, in einem Fenster im BrowserCraft-Stil |
| `linux/` | BrowserCraft für Linux (GTK + WebKitGTK): dieselben Skripte, derselbe Einstellungscode (`src/settings.rs`), eigenes Fenster, Tabs, Menüs und Werbeblocker-Code; `linux/build.sh`, `linux/install.sh` |
| `.github/workflows/release.yml` | Baut `BrowserCraftSetup.exe`, zip und tar.gz auf GitHub und veröffentlicht das Release |

---

## Bekannte Grenzen

- Die Linux-Version hat weniger Funktionen als die Windows-Version (siehe [Linux](#linux)).
- Die meisten Chrome-Erweiterungen funktionieren; einige, die nur in Chrome vorhandene Schnittstellen brauchen, laden eventuell nicht.
- Passwörter werden aus dem `.csv`-Export des anderen Browsers importiert, nicht direkt aus seinen Dateien gelesen (Chrome und Edge sperren sie für sich).

## Danksagungen

BrowserCraft stammt von [Un1que0ff](https://github.com/Un1que0ff). Es baut auf diesen Projekten auf, nutzt sie oder hat Ideen von ihnen – danke an ihre Autoren:

- [adblock-rust](https://github.com/brave/adblock-rust) – die Werbeblocker-Engine – [Brave](https://github.com/brave) (MPL-2.0)
- [EasyList, EasyPrivacy](https://easylist.to/) ([easylist](https://github.com/easylist/easylist)), [uBlock Origin filters](https://github.com/uBlockOrigin/uAssets) ([Raymond Hill](https://github.com/gorhill) und Mitwirkende), [Fanboy's lists](https://www.fanboy.co.nz/) – die Filterlisten
- [uBlock Origin](https://github.com/gorhill/uBlock) – [Raymond Hill](https://github.com/gorhill) und Mitwirkende (GPL-3.0, aus der neuesten Version heruntergeladen, nicht mitgeliefert) – die Scriptlets und Umleitungsdateien, die die uBlock-Listen nutzen (nicht auf YouTube, dort läuft nur `youtube.js`)
- [ReVanced](https://github.com/ReVanced) – die Idee, die Werbung aus YouTubes Player-Daten zu nehmen, bevor der Player sie liest (BrowserCraft hat eigenen Code dafür, in `youtube.js`)
- [uBlock-Origin-Filter](https://github.com/uBlockOrigin/uAssets) – [Raymond Hill](https://github.com/gorhill) und die Betreuer der uBlock-Filter (GPL-3.0) – die Ideen in `youtube.js` gegen YouTubes Werbeblocker-Sperre: Videos wie auf einer Kanalseite anfragen, die anderen Wege, die Auffälligkeits-Meldung verwerfen, die Wartezeit kürzen (aus ihren YouTube-Quick-Fixes; BrowserCraft hat eigenen Code, nichts kopiert)
- [ClearURLs Rules](https://github.com/ClearURLs/Rules) – [Kevin Röbert](https://github.com/KevinRoebert) and contributors (LGPL-3.0, downloaded, not bundled) – die ClearURLs-Regeln, die Funktion „Saubere Links“
- Optional filter lists: [AdGuard filters](https://github.com/AdguardTeam/AdguardFilters) ([AdGuard](https://adguard.com/)), [Peter Lowe's list](https://pgl.yoyo.org/adservers/), [Malicious URL Blocklist](https://gitlab.com/malware-filter/urlhaus-filter) ([curbengh](https://gitlab.com/curbengh), data from [URLhaus](https://urlhaus.abuse.ch/)), [EasyList Germany, EasyList Spanish, EasyList China](https://easylist.to/), [RU AdList](https://easylist-downloads.adblockplus.org/advblock+cssfixes.txt) – die zusätzlichen Listen, die du einschalten kannst
- [Spotify Ad Skipper](https://github.com/devycx/spotify-ad-skipper) by [devycx](https://github.com/devycx) (after [simonwep](https://github.com/simonwep)'s original) and [Spotify Ad Shield](https://github.com/YASMANTH-VEMALA/spotify-ad-blocker) by Yasmanth Vemula (MIT) – welche Teile des Spotify-Webplayers Werbung zeigen
- [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (die Engine unter Windows), [webview2-com](https://github.com/wravery/webview2-rs) – [Bill Avery](https://github.com/wravery), [windows-rs](https://github.com/microsoft/windows-rs) – [Microsoft](https://github.com/microsoft)
- [WebKitGTK](https://webkitgtk.org/) (die Engine unter Linux), [gtk-rs](https://github.com/gtk-rs/gtk3-rs), [webkit2gtk-rs](https://github.com/tauri-apps/webkit2gtk-rs) – [gtk-rs](https://gtk-rs.org/), [Tauri](https://github.com/tauri-apps)
- [serde_json](https://github.com/serde-rs/json) – [David Tolnay](https://github.com/dtolnay), [base64](https://github.com/marshallpierce/rust-base64) – [Marshall Pierce](https://github.com/marshallpierce), [png](https://github.com/image-rs/image-png) – [image-rs](https://github.com/image-rs)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) – [yt-dlp](https://github.com/yt-dlp), [FFmpeg](https://ffmpeg.org/) ([FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds)) – Video / MP3 speichern (beim ersten Mal heruntergeladen)
- [aes-gcm](https://github.com/RustCrypto/AEADs) – [RustCrypto](https://github.com/RustCrypto) (MIT / Apache-2.0), [libsecret](https://gitlab.gnome.org/GNOME/libsecret) `secret-tool` – [GNOME](https://www.gnome.org/) – Passwörter unter Linux
- [Playwright](https://github.com/microsoft/playwright) – [Microsoft](https://github.com/microsoft) (Apache-2.0) – die automatischen Seitentests
- [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) – der PDF-Betrachter unter Linux
- [Readability](https://github.com/mozilla/readability) – [Mozilla](https://github.com/mozilla) (Apache-2.0) – Lesemodus
- [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0) – Ruffle-Mitwirkende – Flash-Inhalte
- [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked) by [momenbasel](https://github.com/momenbasel) – die Idee hinter der Schaltfläche *Nur Web* bei Google (BrowserCraft hat eigenen Code dafür)
- [Google Translate](https://translate.google.com/) – genutzt von Übersetzen

## Lizenz

[MIT](LICENSE)
