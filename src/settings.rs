// settings.ini and session.txt in %LOCALAPPDATA%\BrowserCraft.
use crate::util::data_dir;

pub const SEARCH_ENGINES: [(&str, &str); 4] = [
    ("Google", "https://www.google.com/search"),
    ("DuckDuckGo", "https://duckduckgo.com/"),
    ("Bing", "https://www.bing.com/search"),
    ("Brave Search", "https://search.brave.com/search"),
];

pub struct Settings {
    pub search: usize,
    pub adblock: bool,
    /// Background tabs are frozen (no CPU) after this many minutes.
    pub sleep_minutes: u64,
    /// Background tabs are fully unloaded (frees RAM) after this many minutes. 0 = never.
    pub discard_minutes: u64,
    pub restore_session: bool,
    pub dark: bool,
    /// Page for new tabs and the Home button.
    pub home: String,
    /// "cycle" = a different accent colour per tab, or "#rrggbb".
    pub accent: String,
    /// Click "Accept all" on cookie banners automatically (scripts\cookies.js).
    pub auto_cookies: bool,
    /// What the cookie-banner clicker answers: "necessary" (reject all / only
    /// necessary) or "all" (accept all). auto_cookies = false turns it off.
    pub cookie_mode: String,
    /// Look for a new BrowserCraft on GitHub once a day.
    pub auto_update: bool,
    /// Offer to save passwords and fill them in.
    pub save_passwords: bool,
    /// Fill in addresses / names in forms.
    pub autofill: bool,
    /// Saved-tabs bar under the address bar.
    pub show_saved: bool,
    /// Download button next to the address bar.
    pub dl_button: bool,
    /// "Buy me a coffee" at the end of the ≡ menu (Settings -> Appearance).
    pub show_donate: bool,
    /// Websites may show Windows notifications; BrowserCraft's own (download finished...) too.
    pub notifications: bool,
    /// Warn before opening a site without HTTPS.
    pub http_warning: bool,
    /// Settings -> Privacy -> Clean links (tracking parameters out of addresses, cleanurl.rs).
    pub clean_links: bool,
    /// Address bar: search suggestions from the search engine while typing.
    pub search_suggestions: bool,
    /// "Web only" on Google is on (every Google search shows plain web results; webonly.rs).
    pub google_web_only: bool,
    /// Settings -> Start and search -> Play Flash content (Ruffle, scripts/flash.js).
    pub flash: bool,
    /// Ad blocker filter lists that are on (ids from filter_lists.rs).
    pub adblock_lists: Vec<String>,
    /// YouTube: mute and skip ads that get through (scripts/youtube.js).
    pub yt_skip: bool,
    /// YouTube: hide Shorts.
    pub yt_shorts: bool,
    /// Spotify web player: block its ads (filter_lists.rs, scripts/spotify.js).
    pub spotify_ads: bool,
    /// Reader mode (scripts/reader.js): "serif" or "sans", and the text size in px.
    pub reader_font: String,
    pub reader_size: i32,
    /// Interface font ("" = Segoe UI) and text size in percent.
    pub ui_font: String,
    pub text_size: i32,
    /// Player button next to the download button (shown while something plays).
    pub player_button: bool,
    /// BrowserCraft's own form filling: addresses, cards, PayPal, saved and generated
    /// passwords (a key button in the field, scripts\forms.js).
    pub fill_forms: bool,
    /// Offer to save addresses and cards typed into forms.
    pub offer_save: bool,
    /// Folder for downloads (and saved videos / MP3s); empty = Windows' Downloads.
    pub download_dir: String,
    /// Sync passwords, addresses and cards through a Dropbox folder.
    pub sync_on: bool,
    /// Folder used for syncing; empty = the Dropbox folder found on this PC.
    pub sync_folder: String,
    /// Ask on start to make BrowserCraft the default browser.
    pub ask_default: bool,
    /// Heights (CSS px) of the tabs row, address-bar row and saved-tabs row.
    pub row_tabs: i32,
    pub row_nav: i32,
    pub row_saved: i32,
    /// Rows can't be resized by dragging.
    pub lock_sizes: bool,
    /// Corner roundness in px (0 = square). Tabs use it as is; buttons, menus
    /// etc. follow it (see --radius in ui.css / menu.html / settings.html).
    pub radius: i32,
    /// Interface scale in percent (tabs, address bar, menus; not web pages).
    pub ui_scale: i32,
    /// Text/icon colour on accent backgrounds: "auto", "black" or "white".
    pub on_accent: String,
    /// Layout: where the bar is: "top", "bottom", "left" or "right".
    /// (Older setting; each row now has its own place, see tabs_pos etc.)
    pub bar_pos: String,
    /// Layout: where each row is ("top", "bottom", "left" or "right").
    pub tabs_pos: String,
    pub nav_pos: String,
    pub saved_pos: String,
    /// Theme: "dark", "darker", "oled", "light" or "lighter" (dark = dark, darker or oled).
    pub theme: String,
    /// Light or dark follows Windows (Settings -> Personalization -> Colors).
    /// On for new installs; picking a theme yourself turns it off.
    pub theme_system: bool,
    /// Interface language: "auto" (Windows' language, else English), "en",
    /// "ru", "de", "es" or "zh" (see i18n.rs, scripts\lang.json).
    pub language: String,
    /// Tint over the whole interface: "#rrggbb" and how strong in percent (0 = off).
    pub tint: String,
    pub tint_amount: i32,
    /// Which tab corners are rounded: "auto" (the ones away from the page) or
    /// four 0/1 flags in the order top-left, top-right, bottom-right, bottom-left.
    pub tab_corners: String,
    /// Corner shape of the whole interface: "round" or "squircle".
    pub corner_shape: String,
    /// Icon style: "line", "bold", "sharp", "filled" or "duotone".
    pub icon_pack: String,
    /// Layout: width of the bar when it is on the left/right (CSS px).
    pub side_width: i32,
    /// Layout: order of the bar rows ("tabs", "nav", "saved").
    pub row_order: Vec<String>,
    /// Pro settings -> Colors: custom colours per theme, (name, "#rrggbb").
    /// Names are the CSS colour variables, see COLOR_NAMES.
    pub colors_dark: Vec<(String, String)>,
    pub colors_light: Vec<(String, String)>,
    /// Window position/size when not maximized (left, top, right, bottom) + maximized.
    pub window: Option<(i32, i32, i32, i32)>,
    pub maximized: bool,
    /// Sites where the ad blocker is turned off.
    pub allow: Vec<String>,
    /// Extensions we unpacked ourselves: (extension id, folder).
    pub ext_folders: Vec<(String, String)>,
    /// Extensions not shown as buttons next to the address bar.
    pub ext_hidden: Vec<String>,
    /// Look -> Pixel shift (pixel_shift.rs): text and icons move a pixel at a
    /// time against OLED burn-in; seconds between steps, how far (px), and
    /// whether web pages move too.
    pub pixel_shift: bool,
    pub shift_interval: u32,
    pub shift_px: i32,
    pub shift_pages: bool,
    /// Look -> Tab style: "filled", "outline" or "underline".
    pub tab_style: String,
    /// Look -> Animations (tabs sliding, fades). Off also when Windows asks for less motion.
    pub animations: bool,
    /// Look -> Glow and shadows (soft accent glow, shadows under menus and tabs).
    pub effects: bool,
    /// Look -> Tab width: the widest a tab gets (CSS px), see TAB_WIDTH.
    pub tab_width: i32,
}

pub fn valid_tab_style(v: &str) -> String {
    match v.trim() {
        "outline" => "outline",
        "underline" => "underline",
        _ => "filled",
    }
    .to_string()
}

pub const DEFAULT_HOME: &str = "https://www.google.com/";
/// (min, default, max) heights in CSS px.
pub const ROW_TABS: (i32, i32, i32) = (28, 40, 72);
pub const ROW_NAV: (i32, i32, i32) = (34, 46, 80);
pub const ROW_SAVED: (i32, i32, i32) = (22, 30, 56);
/// Corner roundness (min, default, max) in px.
pub const RADIUS: (i32, i32, i32) = (0, 10, 20);
/// Text size of the interface (min, default, max) in percent.
pub const TEXT_SIZE: (i32, i32, i32) = (80, 100, 150);
/// Reader mode text size in px: (smallest, default, largest).
pub const READER_SIZE: (i32, i32, i32) = (14, 20, 32);
/// Interface scale (min, default, max) in percent.
pub const UI_SCALE: (i32, i32, i32) = (75, 100, 150);

/// Colours that can be changed in Pro settings (CSS variable names).
pub const COLOR_NAMES: [&str; 11] =
    ["bg", "panel", "field", "btn", "btn-hover", "tab", "tab-fg", "fg", "muted", "border", "incognito"];

/// Widest a tab gets (min, default, max) in CSS px.
pub const TAB_WIDTH: (i32, i32, i32) = (120, 220, 360);

/// Width of the side bar (min, default, max) in CSS px.
pub const SIDE_W: (i32, i32, i32) = (180, 260, 480);

pub fn valid_bar_pos(v: &str) -> String {
    match v.trim() {
        "bottom" => "bottom",
        "left" => "left",
        "right" => "right",
        _ => "top",
    }
    .to_string()
}

/// Tint strength (min, default, max) in percent.
pub const TINT: (i32, i32, i32) = (0, 0, 60);

pub fn valid_theme(v: &str) -> String {
    match v.trim() {
        "darker" => "darker",
        "oled" => "oled",
        "light" => "light",
        "lighter" => "lighter",
        _ => "dark",
    }
    .to_string()
}

pub fn valid_tint(v: &str) -> String {
    let v = v.trim();
    if valid_hex(v) { v.to_ascii_lowercase() } else { "#ff0000".to_string() }
}

/// "auto" or four 0/1 flags (top-left, top-right, bottom-right, bottom-left).
pub fn valid_tab_corners(v: &str) -> String {
    let v = v.trim();
    if v.len() == 4 && v.chars().all(|c| c == '0' || c == '1') { v.to_string() } else { "auto".to_string() }
}

pub fn valid_icon_pack(v: &str) -> String {
    match v.trim() {
        p @ ("bold" | "sharp" | "filled" | "duotone") => p,
        _ => "line",
    }
    .to_string()
}

pub fn valid_corner_shape(v: &str) -> String {
    if v.trim() == "squircle" { "squircle" } else { "round" }.to_string()
}

pub fn default_order() -> Vec<String> {
    vec!["tabs".into(), "nav".into(), "saved".into()]
}

/// "nav,tabs,saved" -> list; anything that isn't the three rows once each -> default.
pub fn valid_order(v: &str) -> Vec<String> {
    let list: Vec<String> = v.split(',').map(|x| x.trim().to_string()).collect();
    let ok = list.len() == 3 && ["tabs", "nav", "saved"].iter().all(|k| list.iter().filter(|x| x == k).count() == 1);
    if ok { list } else { default_order() }
}

pub fn valid_on_accent(v: &str) -> String {
    match v.trim() {
        "black" => "black",
        "white" => "white",
        _ => "auto",
    }
    .to_string()
}

fn valid_hex(v: &str) -> bool {
    v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Settings {
    /// Theme name that matches `dark` (keeps "darker"/"lighter" when they fit).
    pub fn theme_name(&self) -> &str {
        let t = self.theme.as_str();
        match (self.dark, t) {
            (true, "darker") | (true, "oled") | (false, "light") | (false, "lighter") => t,
            (true, _) => "dark",
            (false, _) => "light",
        }
    }
    /// Switches between light and dark, keeping the strength ("darker" <-> "lighter").
    pub fn set_dark(&mut self, dark: bool) {
        // OLED stays OLED while dark (e.g. "System" and Windows is dark again).
        if dark && self.theme_name() == "oled" {
            self.dark = true;
            return;
        }
        let extra = matches!(self.theme_name(), "darker" | "lighter");
        self.theme = match (dark, extra) {
            (true, true) => "darker",
            (true, false) => "dark",
            (false, true) => "lighter",
            (false, false) => "light",
        }
        .to_string();
        self.dark = dark;
    }
    pub fn set_theme(&mut self, theme: &str) {
        self.theme = valid_theme(theme);
        self.dark = matches!(self.theme.as_str(), "dark" | "darker" | "oled");
    }
    /// Puts every row at one place (the older "bar position").
    pub fn set_bar_pos(&mut self, v: &str) {
        self.bar_pos = valid_bar_pos(v);
        self.tabs_pos = self.bar_pos.clone();
        self.nav_pos = self.bar_pos.clone();
        self.saved_pos = self.bar_pos.clone();
    }
    /// Sets the place of one row; bar_pos follows the address bar (for Linux).
    pub fn set_row_pos(&mut self, row: &str, v: &str) {
        let v = valid_bar_pos(v);
        match row {
            "tabs" => self.tabs_pos = v,
            "nav" => self.nav_pos = v,
            "saved" => self.saved_pos = v,
            _ => return,
        }
        self.bar_pos = self.nav_pos.clone();
    }
    /// Place of a row: "tabs", "nav" or "saved".
    pub fn row_pos(&self, row: &str) -> &str {
        match row {
            "tabs" => &self.tabs_pos,
            "nav" => &self.nav_pos,
            _ => &self.saved_pos,
        }
    }
    /// Custom colours of the current theme.
    pub fn colors(&self) -> &Vec<(String, String)> {
        if self.dark { &self.colors_dark } else { &self.colors_light }
    }
    /// Sets (or with None removes) a custom colour of the current theme.
    pub fn set_color(&mut self, name: &str, hex: Option<&str>) {
        if !COLOR_NAMES.contains(&name) {
            return;
        }
        let list = if self.dark { &mut self.colors_dark } else { &mut self.colors_light };
        list.retain(|(n, _)| n != name);
        if let Some(h) = hex.filter(|h| valid_hex(h)) {
            list.push((name.to_string(), h.to_ascii_lowercase()));
        }
    }
    pub fn reset_colors(&mut self) {
        if self.dark { self.colors_dark.clear() } else { self.colors_light.clear() }
    }
    /// Look settings that both Settings pages show: pixel shift, tab style,
    /// animations, glow and shadows.
    pub fn look_json(&self) -> Vec<(&'static str, serde_json::Value)> {
        vec![
            ("pixel_shift", self.pixel_shift.into()),
            ("shift_interval", self.shift_interval.into()),
            ("shift_px", self.shift_px.into()),
            ("shift_pages", self.shift_pages.into()),
            ("tab_style", self.tab_style.clone().into()),
            ("animations", self.animations.into()),
            ("effects", self.effects.into()),
            ("tab_width", self.tab_width.into()),
        ]
    }
    /// Changes one of the look_json settings. None = not one of them, else
    /// Some(pixel shift changed: its timer must start again).
    pub fn set_look(&mut self, key: &str, b: bool, n: u64, text: &str) -> Option<bool> {
        match key {
            "pixel_shift" => self.pixel_shift = b,
            "shift_interval" => self.shift_interval = crate::pixel_shift::valid_interval(n.min(u32::MAX as u64) as u32),
            "shift_px" => self.shift_px = crate::pixel_shift::valid_distance(n.min(16) as i32),
            "shift_pages" => self.shift_pages = b,
            "tab_style" => self.tab_style = valid_tab_style(text),
            "animations" => self.animations = b,
            "effects" => self.effects = b,
            "tab_width" => self.tab_width = clamp_row(n.min(10_000) as i32, TAB_WIDTH),
            _ => return None,
        }
        Some(key.starts_with("shift") || key == "pixel_shift")
    }
    /// Every interface colour, ("bg", "#101010") ...: the theme (dark, darker,
    /// oled, light, lighter), mixed with the tint colour, then the custom colours
    /// on top. The bar, menus and the Settings page all paint with these.
    pub fn palette(&self) -> Vec<(&'static str, String)> {
        let theme = self.theme_name();
        let base = PALETTES.iter().find(|(n, _)| *n == theme).map(|(_, p)| *p).unwrap_or(PALETTES[0].1);
        let tint = u32::from_str_radix(self.tint.trim_start_matches('#'), 16).unwrap_or(0xff0000);
        let amount = self.tint_amount.clamp(0, 100) as f64 / 100.0;
        let mix = |c: u32, a: f64| -> String {
            let ch = |shift: u32| {
                let x = ((c >> shift) & 255) as f64;
                let t = ((tint >> shift) & 255) as f64;
                (x + (t - x) * a).round() as u32
            };
            format!("#{:02x}{:02x}{:02x}", ch(16), ch(8), ch(0))
        };
        let custom = self.colors();
        let get = |n: &str| custom.iter().find(|(k, _)| k == n).map(|(_, h)| h.clone());
        COLOR_NAMES
            .iter()
            .zip(base)
            .map(|(&name, c)| {
                // Text keeps its own colour (only backgrounds, buttons and lines are tinted).
                // OLED keeps its black too: a tinted black lights the pixels again.
                let a = if matches!(name, "fg" | "muted" | "tab-fg") || (theme == "oled" && matches!(name, "bg" | "panel")) {
                    0.0
                } else {
                    amount
                };
                // Tabs follow a custom button / secondary text colour unless set themselves.
                let own = get(name).or_else(|| match name {
                    "tab" => get("btn"),
                    "tab-fg" => get("muted"),
                    _ => None,
                });
                (name, own.unwrap_or_else(|| mix(c, a)))
            })
            .collect()
    }
}

/// Colours of each theme, in the order of COLOR_NAMES.
const PALETTES: [(&str, [u32; 11]); 5] = [
    //            bg        panel     field     btn       btn-hover tab       tab-fg    fg        muted     border    incognito
    ("dark", [0x161616, 0x1f1f1f, 0x272727, 0x2e2e2e, 0x3b3b3b, 0x2e2e2e, 0x8e8e8e, 0xececec, 0x8e8e8e, 0x383838, 0x5b4a86]),
    ("darker", [0x000000, 0x0c0c0c, 0x161616, 0x1c1c1c, 0x2a2a2a, 0x1c1c1c, 0x8a8a8a, 0xf2f2f2, 0x8a8a8a, 0x262626, 0x463a6e]),
    // OLED: black wherever there is room (those pixels are off: no light, no wear),
    // thin dark lines instead of filled boxes, and text a little below full white
    // (static white text is what wears an OLED screen the most).
    ("oled", [0x000000, 0x000000, 0x000000, 0x0d0d0d, 0x1c1c1c, 0x0d0d0d, 0x7c7c7c, 0xd4d4d4, 0x7c7c7c, 0x232323, 0x2e2547]),
    ("light", [0xf2f2f2, 0xffffff, 0xffffff, 0xe5e5e5, 0xd8d8d8, 0xe5e5e5, 0x6b6b6b, 0x1c1c1c, 0x6b6b6b, 0xd0d0d0, 0x6f5aa8]),
    ("lighter", [0xf8f8f8, 0xffffff, 0xf6f6f6, 0xf0f0f0, 0xe6e6e6, 0xececec, 0x707070, 0x111111, 0x707070, 0xe2e2e2, 0x7c66c2]),
];

/// Accent "cycle": the selected tab's colour changes with its place, like the
/// tabs in Aviatema Tools. (dark theme, light theme)
pub const CYCLE_ACCENTS: [(&str, &str); 7] = [
    ("#b07cff", "#7048e8"), // violet
    ("#4cd37b", "#2f9e44"), // green
    ("#3cd6e0", "#0c8599"), // cyan
    ("#ffd43b", "#f08c00"), // yellow
    ("#ff8a8a", "#ec6a6a"), // red
    ("#5b9dff", "#2f6fed"), // blue
    ("#ff9a3c", "#e8590c"), // orange
];

/// The accent the bar shows: `chosen` is the accent setting already resolved
/// ("cycle" or a colour); with "cycle" it depends on the active tab's place.
pub fn shown_accent(chosen: &str, active: usize, dark: bool) -> String {
    if chosen == "cycle" {
        let (d, l) = CYCLE_ACCENTS[active % CYCLE_ACCENTS.len()];
        return (if dark { d } else { l }).to_string();
    }
    chosen.to_string()
}

/// The accent of BrowserCraft's pages and menus ("cycle" shows its first colour there).
pub fn page_accent(chosen: &str) -> String {
    if chosen == "cycle" { CYCLE_ACCENTS[0].0.to_string() } else { chosen.to_string() }
}

/// Text that reads on the colour `hex` (Settings -> Text on accent: "auto",
/// "black" or "white"). "auto" picks by the colour's brightness.
pub fn ink_for(hex: &str, mode: &str) -> &'static str {
    match mode {
        "black" => return "#1c1c1c",
        "white" => return "#ffffff",
        _ => {}
    }
    let n = u32::from_str_radix(hex.trim_start_matches('#').get(..6).unwrap_or(""), 16).unwrap_or(0xb07cff);
    let (r, g, b) = ((n >> 16) as f64, ((n >> 8) & 255) as f64, (n & 255) as f64);
    if 0.299 * r + 0.587 * g + 0.114 * b > 160.0 { "#1c1c1c" } else { "#ffffff" }
}

pub fn clamp_row(v: i32, r: (i32, i32, i32)) -> i32 {
    v.clamp(r.0, r.2)
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            home: DEFAULT_HOME.to_string(),
            // The Windows accent colour until you pick another.
            accent: "windows".to_string(),
            auto_cookies: true,
            cookie_mode: "necessary".to_string(),
            auto_update: true,
            save_passwords: true,
            autofill: true,
            show_saved: true,
            dl_button: true,
            player_button: true,
            show_donate: true,
            notifications: true,
            http_warning: true,
            google_web_only: false,
            search_suggestions: true,
            clean_links: true,
            flash: true,
            adblock_lists: crate::filter_lists::default_ids(),
            yt_skip: true,
            yt_shorts: false,
            spotify_ads: true,
            reader_font: "serif".to_string(),
            reader_size: READER_SIZE.1,
            ui_font: String::new(),
            text_size: 100,
            pixel_shift: false,
            shift_interval: crate::pixel_shift::DEFAULT_INTERVAL,
            shift_px: crate::pixel_shift::DISTANCE.1,
            shift_pages: true,
            tab_style: "filled".to_string(),
            animations: true,
            effects: true,
            tab_width: TAB_WIDTH.1,
            fill_forms: true,
            offer_save: true,
            download_dir: String::new(),
            sync_on: false,
            sync_folder: String::new(),
            ask_default: true,
            row_tabs: ROW_TABS.1,
            row_nav: ROW_NAV.1,
            row_saved: ROW_SAVED.1,
            lock_sizes: false,
            radius: RADIUS.1,
            ui_scale: UI_SCALE.1,
            on_accent: "auto".to_string(),
            bar_pos: "top".to_string(),
            tabs_pos: "top".to_string(),
            nav_pos: "top".to_string(),
            saved_pos: "top".to_string(),
            theme: "dark".to_string(),
            theme_system: true,
            language: "auto".to_string(),
            tint: "#ff0000".to_string(),
            tint_amount: TINT.1,
            tab_corners: "auto".to_string(),
            corner_shape: "round".to_string(),
            icon_pack: "line".to_string(),
            side_width: SIDE_W.1,
            row_order: default_order(),
            colors_dark: Vec::new(),
            colors_light: Vec::new(),
            window: None,
            maximized: false,
            search: 0,
            adblock: true,
            sleep_minutes: 5,
            discard_minutes: 30,
            restore_session: true,
            dark: true,
            allow: Vec::new(),
            ext_folders: Vec::new(),
            ext_hidden: Vec::new(),
        }
    }
}

impl Settings {
    pub fn search_base(&self) -> &'static str {
        SEARCH_ENGINES[self.search.min(SEARCH_ENGINES.len() - 1)].1
    }
    pub fn is_allowed(&self, host: &str) -> bool {
        let host = host.strip_prefix("www.").unwrap_or(host);
        self.allow.iter().any(|a| host == a || host.ends_with(&format!(".{a}")))
    }
    pub fn toggle_allow(&mut self, host: &str) {
        let host = host.strip_prefix("www.").unwrap_or(host).to_string();
        if host.is_empty() {
            return;
        }
        if let Some(i) = self.allow.iter().position(|a| *a == host) {
            self.allow.remove(i);
        } else {
            self.allow.push(host);
        }
    }
    pub fn ext_folder(&self, id: &str) -> Option<String> {
        self.ext_folders.iter().find(|(i, _)| i == id).map(|(_, f)| f.clone())
    }
}

/// "cycle", "windows" (Windows accent colour) or a "#rrggbb" colour; anything
/// else becomes "cycle".
pub fn valid_accent(v: &str) -> String {
    let v = v.trim();
    if v == "windows" {
        return v.to_string();
    }
    let ok = v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit());
    if ok { v.to_ascii_lowercase() } else { "cycle".to_string() }
}

/// Windows uses the light theme (Linux: shared file, follows nothing here).
fn system_light() -> bool {
    #[cfg(windows)]
    {
        crate::ui::windows_light()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn load() -> Settings {
    let mut s = Settings::default();
    let Ok(text) = std::fs::read_to_string(data_dir().join("settings.ini")) else {
        // First start: light or dark as in Windows.
        s.set_dark(!system_light());
        return s;
    };
    // Older settings files chose their theme themselves.
    s.theme_system = false;
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let v = v.trim();
        match k.trim() {
            "search" => s.search = v.parse().unwrap_or(0).min(SEARCH_ENGINES.len() - 1),
            "adblock" => s.adblock = v != "0",
            "sleep_minutes" => s.sleep_minutes = v.parse().unwrap_or(5).max(1),
            "discard_minutes" => s.discard_minutes = v.parse().unwrap_or(30),
            "restore_session" => s.restore_session = v != "0",
            "theme" => s.set_theme(v),
            "theme_system" => s.theme_system = v != "0",
            "language" => s.language = if v.is_empty() { "auto".to_string() } else { v.to_string() },
            "tint" => s.tint = valid_tint(v),
            "tint_amount" => s.tint_amount = clamp_row(v.parse().unwrap_or(TINT.1), TINT),
            "tab_corners" => s.tab_corners = valid_tab_corners(v),
            "corner_shape" => s.corner_shape = valid_corner_shape(v),
            "icon_pack" => s.icon_pack = valid_icon_pack(v),
            "home" => s.home = if v.is_empty() { DEFAULT_HOME.to_string() } else { legacy_url(v) },
            "accent" => s.accent = valid_accent(v),
            "cookies" => s.auto_cookies = v != "0",
            "cookie_mode" => s.cookie_mode = if v == "all" { "all" } else { "necessary" }.to_string(),
            "auto_update" => s.auto_update = v != "0",
            "passwords" => s.save_passwords = v != "0",
            "autofill" => s.autofill = v != "0",
            "saved_bar" => s.show_saved = v != "0",
            "dl_button" => s.dl_button = v != "0",
            "player_button" => s.player_button = v != "0",
            "show_donate" => s.show_donate = v != "0",
            "notifications" => s.notifications = v != "0",
            "http_warning" => s.http_warning = v != "0",
            "google_web_only" => s.google_web_only = v == "1",
            "search_suggestions" => s.search_suggestions = v != "0",
            "clean_links" => s.clean_links = v != "0",
            "flash" => s.flash = v != "0",
            "adblock_lists" => s.adblock_lists = v.split(',').map(str::trim).filter(|x| !x.is_empty()).map(str::to_string).collect(),
            "yt_skip" => s.yt_skip = v != "0",
            "yt_shorts" => s.yt_shorts = v == "1",
            "spotify_ads" => s.spotify_ads = v != "0",
            "reader_font" => s.reader_font = if v == "sans" { "sans" } else { "serif" }.to_string(),
            "reader_size" => s.reader_size = clamp_row(v.parse().unwrap_or(READER_SIZE.1), READER_SIZE),
            "ui_font" => s.ui_font = v.to_string(),
            "text_size" => s.text_size = clamp_row(v.parse().unwrap_or(100), TEXT_SIZE),
            "pixel_shift" => s.pixel_shift = v != "0",
            "shift_interval" => s.shift_interval = crate::pixel_shift::valid_interval(v.parse().unwrap_or(crate::pixel_shift::DEFAULT_INTERVAL)),
            "shift_px" => s.shift_px = crate::pixel_shift::valid_distance(v.parse().unwrap_or(crate::pixel_shift::DISTANCE.1)),
            "shift_pages" => s.shift_pages = v != "0",
            "tab_style" => s.tab_style = valid_tab_style(v),
            "animations" => s.animations = v != "0",
            "effects" => s.effects = v != "0",
            "tab_width" => s.tab_width = clamp_row(v.parse().unwrap_or(TAB_WIDTH.1), TAB_WIDTH),
            "fill_forms" => s.fill_forms = v != "0",
            "offer_save" => s.offer_save = v != "0",
            "sync_on" => s.sync_on = v != "0",
            "sync_folder" => s.sync_folder = v.to_string(),
            "download_dir" => s.download_dir = v.to_string(),
            "ask_default" => s.ask_default = v != "0",
            "row_tabs" => s.row_tabs = clamp_row(v.parse().unwrap_or(ROW_TABS.1), ROW_TABS),
            "row_nav" => s.row_nav = clamp_row(v.parse().unwrap_or(ROW_NAV.1), ROW_NAV),
            "row_saved" => s.row_saved = clamp_row(v.parse().unwrap_or(ROW_SAVED.1), ROW_SAVED),
            "lock_sizes" => s.lock_sizes = v != "0",
            "radius" => s.radius = clamp_row(v.parse().unwrap_or(RADIUS.1), RADIUS),
            "ui_scale" => s.ui_scale = clamp_row(v.parse().unwrap_or(UI_SCALE.1), UI_SCALE),
            "on_accent" => s.on_accent = valid_on_accent(v),
            "bar_bottom" => {
                if v == "1" {
                    s.set_bar_pos("bottom"); // older settings files
                }
            }
            // Older files have only bar_pos: every row goes there.
            "bar_pos" => s.set_bar_pos(v),
            "tabs_pos" => s.tabs_pos = valid_bar_pos(v),
            "nav_pos" => s.nav_pos = valid_bar_pos(v),
            "saved_pos" => s.saved_pos = valid_bar_pos(v),
            "side_width" => s.side_width = clamp_row(v.parse().unwrap_or(SIDE_W.1), SIDE_W),
            "row_order" => s.row_order = valid_order(v),
            // color_dark=bg:#101010
            k @ ("color_dark" | "color_light") => {
                if let Some((name, hex)) = v.split_once(':') {
                    if COLOR_NAMES.contains(&name) && valid_hex(hex) {
                        let list = if k == "color_dark" { &mut s.colors_dark } else { &mut s.colors_light };
                        list.retain(|(n, _)| n != name);
                        list.push((name.to_string(), hex.to_ascii_lowercase()));
                    }
                }
            }
            "maximized" => s.maximized = v != "0",
            "window" => {
                let n: Vec<i32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if n.len() == 4 && n[2] - n[0] >= 200 && n[3] - n[1] >= 150 {
                    s.window = Some((n[0], n[1], n[2], n[3]));
                }
            }
            "allow" => {
                s.allow = v.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
            }
            "ext_hidden" => {
                if !v.is_empty() {
                    s.ext_hidden.push(v.to_string());
                }
            }
            "ext" => {
                if let Some((id, folder)) = v.split_once('|') {
                    s.ext_folders.push((id.to_string(), folder.to_string()));
                }
            }
            _ => {}
        }
    }
    if s.theme_system {
        s.set_dark(!system_light());
    }
    s
}

pub fn save(s: &Settings) {
    let mut out = String::new();
    out.push_str("# BrowserCraft settings\n");
    out.push_str(&format!("search={}\n", s.search));
    out.push_str(&format!("adblock={}\n", s.adblock as u8));
    out.push_str(&format!("sleep_minutes={}\n", s.sleep_minutes));
    out.push_str(&format!("discard_minutes={}\n", s.discard_minutes));
    out.push_str(&format!("restore_session={}\n", s.restore_session as u8));
    out.push_str(&format!("theme={}\ntheme_system={}\nlanguage={}\n", s.theme_name(), s.theme_system as u8, s.language));
    out.push_str(&format!("tint={}\ntint_amount={}\n", s.tint, s.tint_amount));
    out.push_str(&format!("tab_corners={}\ncorner_shape={}\nicon_pack={}\n", s.tab_corners, s.corner_shape, s.icon_pack));
    out.push_str(&format!("home={}\n", s.home));
    out.push_str(&format!("accent={}\n", s.accent));
    out.push_str(&format!("cookies={}\ncookie_mode={}\n", s.auto_cookies as u8, s.cookie_mode));
    out.push_str(&format!("auto_update={}\n", s.auto_update as u8));
    out.push_str(&format!("passwords={}\n", s.save_passwords as u8));
    out.push_str(&format!("autofill={}\n", s.autofill as u8));
    out.push_str(&format!("saved_bar={}\n", s.show_saved as u8));
    out.push_str(&format!("dl_button={}\n", s.dl_button as u8));
    out.push_str(&format!("player_button={}\nfill_forms={}\noffer_save={}\n", s.player_button as u8, s.fill_forms as u8, s.offer_save as u8));
    out.push_str(&format!("show_donate={}\nnotifications={}\nhttp_warning={}\n", s.show_donate as u8, s.notifications as u8, s.http_warning as u8));
    out.push_str(&format!("flash={}\n", s.flash as u8));
    out.push_str(&format!("reader_font={}\nreader_size={}\n", s.reader_font, s.reader_size));
    out.push_str(&format!("google_web_only={}\nsearch_suggestions={}\nclean_links={}\n", s.google_web_only as u8, s.search_suggestions as u8, s.clean_links as u8));
    out.push_str(&format!("adblock_lists={}\n", s.adblock_lists.join(",")));
    out.push_str(&format!("yt_skip={}\nyt_shorts={}\nspotify_ads={}\n", s.yt_skip as u8, s.yt_shorts as u8, s.spotify_ads as u8));
    out.push_str(&format!("ui_font={}\ntext_size={}\n", s.ui_font, s.text_size));
    out.push_str(&format!(
        "pixel_shift={}\nshift_interval={}\nshift_px={}\nshift_pages={}\n",
        s.pixel_shift as u8, s.shift_interval, s.shift_px, s.shift_pages as u8
    ));
    out.push_str(&format!("tab_style={}\nanimations={}\neffects={}\ntab_width={}\n", s.tab_style, s.animations as u8, s.effects as u8, s.tab_width));
    out.push_str(&format!("sync_on={}\nsync_folder={}\n", s.sync_on as u8, s.sync_folder));
    out.push_str(&format!("download_dir={}\n", s.download_dir));
    out.push_str(&format!("ask_default={}\n", s.ask_default as u8));
    out.push_str(&format!("row_tabs={}\nrow_nav={}\nrow_saved={}\n", s.row_tabs, s.row_nav, s.row_saved));
    out.push_str(&format!("lock_sizes={}\n", s.lock_sizes as u8));
    out.push_str(&format!("radius={}\n", s.radius));
    out.push_str(&format!("ui_scale={}\n", s.ui_scale));
    out.push_str(&format!("on_accent={}\n", s.on_accent));
    out.push_str(&format!("bar_pos={}\nside_width={}\nrow_order={}\n", s.bar_pos, s.side_width, s.row_order.join(",")));
    out.push_str(&format!("tabs_pos={}\nnav_pos={}\nsaved_pos={}\n", s.tabs_pos, s.nav_pos, s.saved_pos));
    for (n, h) in &s.colors_dark {
        out.push_str(&format!("color_dark={n}:{h}\n"));
    }
    for (n, h) in &s.colors_light {
        out.push_str(&format!("color_light={n}:{h}\n"));
    }
    if let Some((l, t, r, b)) = s.window {
        out.push_str(&format!("window={l},{t},{r},{b}\n"));
    }
    out.push_str(&format!("maximized={}\n", s.maximized as u8));
    out.push_str(&format!("allow={}\n", s.allow.join(",")));
    for (id, folder) in &s.ext_folders {
        out.push_str(&format!("ext={id}|{folder}\n"));
    }
    for id in &s.ext_hidden {
        out.push_str(&format!("ext_hidden={id}\n"));
    }
    let _ = std::fs::write(data_dir().join("settings.ini"), out);
}

/// Returns (urls, active index).
/// Addresses of BrowserCraft's own pages from when it was called Suppa Browser
/// (before 0.15): https://suppa.settings/ -> https://browsercraft.settings/ (Windows),
/// suppa://settings/ -> browsercraft://settings/ (Linux). Anything else stays.
pub fn legacy_url(url: &str) -> String {
    for page in ["settings", "newtab", "history", "downloads", "ui"] {
        for (old, new) in [(format!("https://suppa.{page}/"), format!("https://browsercraft.{page}/")), (format!("suppa://{page}/"), format!("browsercraft://{page}/"))] {
            if let Some(rest) = url.strip_prefix(&old) {
                return format!("{new}{rest}");
            }
            if url == old.trim_end_matches('/') {
                return new;
            }
        }
    }
    url.to_string()
}

pub fn load_session() -> (Vec<String>, usize) {
    let Ok(text) = std::fs::read_to_string(data_dir().join("session.txt")) else {
        return (Vec::new(), 0);
    };
    let mut lines = text.lines();
    let active = lines.next().and_then(|l| l.trim().parse().ok()).unwrap_or(0);
    // Lines starting with '#' carry extra info (tab groups), see load_session_meta.
    let urls: Vec<String> = lines.map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with('#')).map(legacy_url).collect();
    let active = active.min(urls.len().saturating_sub(1));
    (urls, active)
}

/// Extra '#' lines of session.txt (tab groups).
pub fn load_session_meta() -> Vec<String> {
    std::fs::read_to_string(data_dir().join("session.txt"))
        .map(|t| t.lines().skip(1).filter(|l| l.starts_with('#')).map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn save_session(urls: &[String], active: usize, meta: &[String]) {
    let mut out = format!("{active}\n");
    for u in urls {
        out.push_str(u);
        out.push('\n');
    }
    for m in meta {
        out.push_str(m);
        out.push('\n');
    }
    let _ = std::fs::write(data_dir().join("session.txt"), out);
}

/// An extra window's own session (windows/<id>.txt in the data folder): where
/// it was, its tabs and tab groups. The main window's is session.txt.
/// `pid` is the process while the window is open, 0 once it closed with
/// BrowserCraft (to be reopened next time).
pub struct WindowSession {
    pub id: String,
    /// x, y, width, height of the window when not maximized.
    pub rect: (i32, i32, i32, i32),
    pub maximized: bool,
    pub pid: u32,
    pub urls: Vec<String>,
    pub active: usize,
    pub meta: Vec<String>,
}

fn windows_dir() -> std::path::PathBuf {
    data_dir().join("windows")
}

/// A window id as used in file names: 1-32 hex digits.
pub fn valid_window_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.chars().all(|c| c.is_ascii_hexdigit())
}

/// A new, unique window id.
pub fn new_window_id() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("{:x}{:05x}", t as u64, std::process::id() & 0xfffff)
}

fn window_text(w: &WindowSession) -> String {
    let (x, y, cx, cy) = w.rect;
    let mut out = format!("#bcwindow {x},{y},{cx},{cy},{},{}\n{}\n", w.maximized as u8, w.pid, w.active);
    for u in &w.urls {
        out.push_str(u);
        out.push('\n');
    }
    for m in &w.meta {
        out.push_str(m);
        out.push('\n');
    }
    out
}

fn parse_window(id: &str, text: &str) -> Option<WindowSession> {
    let mut lines = text.lines();
    let head = lines.next()?.strip_prefix("#bcwindow ")?;
    let n: Vec<i64> = head.split(',').map(|x| x.trim().parse().unwrap_or(0)).collect();
    if n.len() < 6 {
        return None;
    }
    let active = lines.next().and_then(|l| l.trim().parse().ok()).unwrap_or(0);
    let mut urls = Vec::new();
    let mut meta = Vec::new();
    for l in lines.map(str::trim).filter(|l| !l.is_empty()) {
        if l.starts_with('#') { meta.push(l.to_string()) } else { urls.push(legacy_url(l)) }
    }
    let active = active.min(urls.len().saturating_sub(1));
    let rect = (n[0] as i32, n[1] as i32, (n[2] as i32).max(200), (n[3] as i32).max(150));
    Some(WindowSession { id: id.to_string(), rect, maximized: n[4] != 0, pid: n[5].max(0) as u32, urls, active, meta })
}

/// Saves an extra window; one without tabs to keep is forgotten instead.
pub fn save_window_session(w: &WindowSession) {
    if !valid_window_id(&w.id) {
        return;
    }
    if w.urls.is_empty() {
        remove_window_session(&w.id);
        return;
    }
    let dir = windows_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(format!("{}.txt", w.id));
    let tmp = dir.join(format!("{}.tmp", w.id));
    if std::fs::write(&tmp, window_text(w)).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

pub fn load_window_session(id: &str) -> Option<WindowSession> {
    if !valid_window_id(id) {
        return None;
    }
    parse_window(id, &std::fs::read_to_string(windows_dir().join(format!("{id}.txt"))).ok()?)
}

/// Every saved extra window.
pub fn window_sessions() -> Vec<WindowSession> {
    let Ok(rd) = std::fs::read_dir(windows_dir()) else { return Vec::new() };
    let mut out: Vec<WindowSession> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let id = name.strip_suffix(".txt")?.to_string();
            load_window_session(&id)
        })
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// The window was closed by itself (not with BrowserCraft): not reopened.
pub fn remove_window_session(id: &str) {
    if valid_window_id(id) {
        let _ = std::fs::remove_file(windows_dir().join(format!("{id}.txt")));
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;

    #[test]
    fn window_file_round_trip() {
        let w = WindowSession {
            id: "abc123".into(),
            rect: (2560, -20, 1280, 1400),
            maximized: true,
            pid: 0,
            urls: vec!["https://a.test/".into(), "https://b.test/x".into()],
            active: 1,
            meta: vec!["#group\t1\tWork\t#ff0000\t0".into(), "#tabgroup\t0\t1".into()],
        };
        let back = parse_window("abc123", &window_text(&w)).unwrap();
        assert_eq!(back.rect, (2560, -20, 1280, 1400)); // a monitor left of / above the main one
        assert!(back.maximized);
        assert_eq!(back.urls, w.urls);
        assert_eq!(back.active, 1);
        assert_eq!(back.meta, w.meta);
        assert!(parse_window("x", "1\nhttps://a.test/").is_none()); // not a window file
        assert!(valid_window_id("19c3f2a0b1"));
        assert!(!valid_window_id("../x") && !valid_window_id(""));
        assert!(valid_window_id(&new_window_id()));
    }
}

#[cfg(test)]
mod legacy_tests {
    #[test]
    fn old_page_addresses() {
        use super::legacy_url;
        assert_eq!(legacy_url("https://suppa.newtab/"), "https://browsercraft.newtab/");
        assert_eq!(legacy_url("https://suppa.settings/#privacy"), "https://browsercraft.settings/#privacy");
        assert_eq!(legacy_url("suppa://history/"), "browsercraft://history/");
        assert_eq!(legacy_url("suppa://settings"), "browsercraft://settings/");
        assert_eq!(legacy_url("https://suppa.example.com/"), "https://suppa.example.com/");
        assert_eq!(legacy_url("https://github.com/"), "https://github.com/");
    }
}

#[cfg(test)]
mod accent_tests {
    use super::*;

    #[test]
    fn accent_colors() {
        assert_eq!(ink_for("#ffd43b", "auto"), "#1c1c1c");
        assert_eq!(ink_for("#2f6fed", "auto"), "#ffffff");
        assert_eq!(ink_for("#ffd43b", "white"), "#ffffff");
        assert_eq!(ink_for("bogus", "auto"), "#ffffff");
        assert_eq!(shown_accent("cycle", 1, true), "#4cd37b");
        assert_eq!(shown_accent("cycle", 8, false), "#2f9e44");
        assert_eq!(shown_accent("#123456", 3, true), "#123456");
        assert_eq!(page_accent("cycle"), "#b07cff");
    }
}

#[cfg(test)]
mod look_tests {
    use super::*;

    fn color(s: &Settings, name: &str) -> String {
        s.palette().into_iter().find(|(n, _)| *n == name).map(|(_, h)| h).unwrap()
    }

    #[test]
    fn oled_theme() {
        let mut s = Settings::default();
        s.set_theme("oled");
        assert!(s.dark);
        assert_eq!(s.theme_name(), "oled");
        // Black stays black, even with a tint (a tinted black lights the pixels).
        s.tint_amount = 40;
        assert_eq!(color(&s, "bg"), "#000000");
        assert_eq!(color(&s, "panel"), "#000000");
        assert_ne!(color(&s, "btn"), "#0d0d0d"); // buttons still take the tint
        // "System" going dark again keeps OLED; light then dark gives the plain dark themes.
        s.set_dark(true);
        assert_eq!(s.theme_name(), "oled");
        s.set_dark(false);
        assert_eq!(s.theme_name(), "light");
        assert_eq!(valid_theme("OLED"), "dark"); // only the exact name
        assert_eq!(valid_theme("oled"), "oled");
    }

    #[test]
    fn every_theme_has_a_palette() {
        let mut s = Settings::default();
        for t in ["dark", "darker", "oled", "light", "lighter"] {
            s.set_theme(t);
            assert_eq!(s.theme_name(), t);
            let p = s.palette();
            assert_eq!(p.len(), COLOR_NAMES.len());
            assert!(p.iter().all(|(_, h)| h.len() == 7 && h.starts_with('#')));
        }
        // A custom colour wins over the theme.
        s.set_theme("oled");
        s.set_color("bg", Some("#101010"));
        assert_eq!(color(&s, "bg"), "#101010");
    }

    #[test]
    fn look_settings() {
        let mut s = Settings::default();
        assert!(!s.pixel_shift && s.animations && s.effects && s.tab_style == "filled");
        assert_eq!(s.set_look("pixel_shift", true, 0, ""), Some(true));
        assert!(s.pixel_shift);
        assert_eq!(s.set_look("shift_interval", false, 7, ""), Some(true));
        assert_eq!(s.shift_interval, 30);
        assert_eq!(s.set_look("shift_px", false, 99, ""), Some(true));
        assert_eq!(s.shift_px, 4);
        assert_eq!(s.set_look("tab_style", false, 0, "underline"), Some(false));
        assert_eq!(s.tab_style, "underline");
        assert_eq!(s.set_look("tab_style", false, 0, "<script>"), Some(false));
        assert_eq!(s.tab_style, "filled");
        assert_eq!(s.set_look("tab_width", false, 5000, ""), Some(false));
        assert_eq!(s.tab_width, TAB_WIDTH.2);
        assert_eq!(s.set_look("adblock", true, 0, ""), None);
        assert_eq!(s.look_json().len(), 8);
    }
}
