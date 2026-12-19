// The main window: GTK window with the bar and the page area, commands,
// keyboard shortcuts, downloads, session, Update/restart.
use std::cell::Cell;
use std::path::PathBuf;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use crate::wk::*;
use webkit2gtk::{WebContext, WebsiteDataManager};

use crate::app::{self, *};
use crate::popup;
use crate::{adblock, scripts, settings, tabs, ui, util};

/// What this process was started with.
pub struct Launch {
    pub urls: Vec<String>,
    /// Extra window (a tab dragged out, or reopened): its own session file.
    pub secondary: bool,
    pub incognito: bool,
    /// `--session <id>`: the extra window reopened from windows/<id>.txt.
    pub session_id: String,
    /// `--geometry x,y,w,h`: where the extra window goes.
    pub geometry: Option<(i32, i32, i32, i32)>,
    /// `--restart`: started by an update; the tabs always come back.
    pub restarted: bool,
}

// ---- Web contexts (profile) ---------------------------------------------------------------

/// Serves browsercraft://ui/..., browsercraft://settings/, browsercraft://history/, browsercraft://downloads/
/// and browsercraft://newtab/ from the scripts folder (their scripts and lang.json too).
fn register_scheme(ctx: &WebContext, incognito: bool) {
    ctx.register_uri_scheme("browsercraft", |req| {
        let uri = req.uri().map(|u| u.to_string()).unwrap_or_default();
        let rest = uri.strip_prefix("browsercraft://").unwrap_or("");
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        let path = path.split(['?', '#']).next().unwrap_or("");
        let file = match host {
            "ui" => if path.is_empty() { "ui.html".to_string() } else { path.to_string() },
            // A page's own files (i18n.js, text.js, lang.json): from the scripts folder.
            h if !path.is_empty() && crate::pages::file_for(h).is_some() => path.to_string(),
            h => crate::pages::file_for(h).map(str::to_string).unwrap_or_default(),
        };
        // A PDF being shown (browsercraft://pdf/file/<id>).
        let pdf = if host == "pdf" { crate::pdf::file(path).map(|b| ("application/pdf", b)) } else { None };
        let served = pdf.or_else(|| scripts::serve(&file)).map(|(mime, bytes)| {
            if file != "newtab.html" {
                return (mime, bytes);
            }
            (mime, crate::pages::newtab_html(&String::from_utf8_lossy(&bytes)).into_bytes())
        });
        match served {
            Some((mime, bytes)) => {
                let len = bytes.len() as i64;
                let stream = gtk::gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(bytes));
                // Module scripts (the PDF viewer's PDF.js) are loaded with a CORS
                // check, so BrowserCraft's pages allow their own origin.
                let resp = webkit2gtk::URISchemeResponse::new(&stream, len);
                resp.set_content_type(mime);
                let headers = soup::MessageHeaders::new(soup::MessageHeadersType::Response);
                headers.append("Access-Control-Allow-Origin", &format!("browsercraft://{host}"));
                resp.set_http_headers(headers);
                req.finish_with_response(&resp);
            }
            None => {
                let mut e = glib::Error::new(gtk::gio::IOErrorEnum::NotFound, "not found");
                req.finish_error(&mut e);
            }
        }
    });
    if let Some(sm) = ctx.security_manager() {
        // Web pages cannot load BrowserCraft's own pages.
        sm.register_uri_scheme_as_local("browsercraft");
        sm.register_uri_scheme_as_secure("browsercraft");
        // BrowserCraft's pages load their own files (lang.json) with fetch().
        sm.register_uri_scheme_as_cors_enabled("browsercraft");
    }
    ctx.connect_download_started(move |_, dl| crate::downloads::on_started(dl, incognito));
}

fn main_context() -> WebContext {
    let data = util::sub_dir("web");
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(std::env::temp_dir)
        .join("BrowserCraft");
    let dm = WebsiteDataManager::builder()
        .base_data_directory(data.to_string_lossy().as_ref())
        .base_cache_directory(cache.to_string_lossy().as_ref())
        .build();
    dm.set_itp_enabled(true); // Intelligent Tracking Prevention
    if let Some(cm) = dm.cookie_manager() {
        let file = data.join("cookies.sqlite");
        cm.set_persistent_storage(&file.to_string_lossy(), webkit2gtk::CookiePersistentStorage::Sqlite);
    }
    let ctx = WebContext::with_website_data_manager(&dm);
    ctx.set_cache_model(webkit2gtk::CacheModel::WebBrowser);
    register_scheme(&ctx, false);
    ctx
}

/// Context of the private (incognito) tabs: nothing is written to disk.
pub fn private_context() -> WebContext {
    if let Some(Some(c)) = app::with(|s| s.private_ctx.clone()) {
        return c;
    }
    let dm = WebsiteDataManager::new_ephemeral();
    let ctx = WebContext::with_website_data_manager(&dm);
    register_scheme(&ctx, true);
    app::with(|s| s.private_ctx = Some(ctx.clone()));
    ctx
}

pub fn engine_version() -> String {
    format!("WebKitGTK {}.{}.{}", unsafe { webkit2gtk::ffi::webkit_get_major_version() }, unsafe { webkit2gtk::ffi::webkit_get_minor_version() }, unsafe { webkit2gtk::ffi::webkit_get_micro_version() })
}

// ---- Window -----------------------------------------------------------------------------

fn lock_file() -> PathBuf {
    util::data_dir().join("running.lock")
}

/// Builds the window and opens the first tabs.
pub fn build(app_: &gtk::Application, launch: Launch) {
    let mut settings = settings::load();
    // Theme "System": the desktop's light / dark.
    if settings.theme_system {
        settings.set_dark(ui::system_dark());
    }
    let crashed = !launch.secondary && lock_file().exists();
    if !launch.secondary {
        let _ = std::fs::write(lock_file(), std::process::id().to_string());
    }
    let ctx = main_context();

    let window = gtk::ApplicationWindow::new(app_);
    window.set_title("BrowserCraft");
    window.set_icon_name(Some("browsercraft"));
    // No system title bar: the bar is the title bar. An empty, hidden title bar
    // widget keeps GTK's own resize borders and shadow around the window.
    let titlebar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    titlebar.set_no_show_all(true);
    window.set_titlebar(Some(&titlebar));
    // An extra window reopened from the last time: its tabs, place and size.
    let reopened = if launch.secondary && !launch.session_id.is_empty() { settings::load_window_session(&launch.session_id) } else { None };
    match (settings.window, launch.geometry) {
        (_, Some((x, y, w, h))) if launch.secondary => {
            window.set_default_size(w, h);
            window.move_(x, y);
        }
        (Some((l, t, r, b)), _) if !launch.secondary => {
            window.set_default_size(r - l, b - t);
            window.move_(l, t);
        }
        _ => window.set_default_size(1280, 820),
    }
    if (settings.maximized && !launch.secondary) || reopened.as_ref().is_some_and(|w| w.maximized) {
        window.maximize();
    }

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.style_context().add_class("suppa-root");
    let bar = ui::create(&ctx);
    let pages = gtk::Stack::new();
    pages.set_transition_type(gtk::StackTransitionType::None);
    pages.set_hexpand(true);
    pages.set_vexpand(true);
    root.pack_start(&bar, false, false, 0);
    root.pack_start(&pages, true, true, 0);
    window.add(&root);

    let dark = settings.dark;
    app::init(State {
        window: window.clone().upcast(),
        root,
        bar,
        bar_ready: false,
        pages,
        ctx,
        private_ctx: None,
        tabs: Vec::new(),
        active: 0,
        next_id: 1,
        closed: Vec::new(),
        building: false,
        update_available: false,
        groups: Vec::new(),
        next_group: 1,
        secondary: launch.secondary,
        session_id: if launch.secondary && launch.session_id.is_empty() { settings::new_window_id() } else { launch.session_id.clone() },
        settings,
        fullscreen: false,
        maximized: false,
        accent: "#b07cff".into(),
    });
    apply_theme(dark, "");
    connect_window(&window);

    adblock::start(false);
    // Clean links: the ClearURLs rules (downloaded every 4 days).
    crate::cleanurl::start(util::sub_dir("filters"), util::download);

    // First tabs: links from the command line, else the last session.
    let restore = app::with(|s| s.settings.restore_session).unwrap_or(true) || crashed || launch.restarted;
    if launch.incognito {
        for u in &launch.urls {
            tabs::new_incognito_url(u.clone());
        }
        if launch.urls.is_empty() {
            tabs::new_incognito();
        }
    } else {
        if let Some(w) = &reopened {
            if !w.urls.is_empty() {
                tabs::restore(w.urls.clone(), w.active);
                crate::groups::restore(&w.meta);
            }
        }
        if !launch.secondary && restore {
            let (urls, active) = settings::load_session();
            if !urls.is_empty() {
                tabs::restore(urls, active);
                crate::groups::restore(&settings::load_session_meta());
                if crashed {
                    util::log("BrowserCraft did not close normally last time - tabs restored");
                }
            }
        }
        for u in &launch.urls {
            tabs::new_tab(Some(u.clone()), true);
        }
    }
    if app::with(|s| s.tabs.is_empty()).unwrap_or(true) {
        tabs::new_tab(None, true);
    }
    window.show_all();
    ui::layout();
    popup::preload();
    start_timers();
    // Asked to quit (the main window closed, or signing out): close, keeping
    // an extra window for next time.
    glib::unix_signal_add_local(15, || {
        on_terminate();
        glib::ControlFlow::Break
    });
    if launch.secondary {
        save_window(true);
    } else {
        // The extra windows of last time (where they were), or forgotten if
        // tabs are not restored.
        reopen_windows(restore);
    }
}

fn connect_window(window: &gtk::ApplicationWindow) {
    window.connect_delete_event(|_, _| {
        close_window(false);
        glib::Propagation::Stop
    });
    window.connect_window_state_event(|_, ev| {
        let st = ev.new_window_state();
        app::with(|s| {
            s.maximized = st.contains(gdk::WindowState::MAXIMIZED);
        });
        ui::request_sync();
        glib::Propagation::Proceed
    });
    window.connect_key_press_event(|_, ev| {
        match shortcut(ev) {
            Some(cmd) => {
                command(cmd);
                glib::Propagation::Stop
            }
            None => glib::Propagation::Proceed,
        }
    });
    window.connect_focus_in_event(|_, _| {
        crate::saved::reload_if_changed();
        ui::follow_system_theme();
        glib::Propagation::Proceed
    });
    window.connect_focus_out_event(|_, _| {
        crate::tooltip::hide();
        glib::Propagation::Proceed
    });
}

/// Dark/light: GTK widgets (scrollbars, form controls) and the window background.
pub fn apply_theme(dark: bool, bg: &str) {
    if let Some(st) = gtk::Settings::default() {
        st.set_gtk_application_prefer_dark_theme(dark);
    }
    let bg = if bg.starts_with('#') { bg.to_string() } else { if dark { "#161616" } else { "#f2f2f2" }.to_string() };
    thread_local! {
        static CSS: gtk::CssProvider = gtk::CssProvider::new();
    }
    CSS.with(|css| {
        let _ = css.load_from_data(format!(".suppa-root, window {{ background: {bg}; }}").as_bytes());
        if let Some(screen) = gdk::Screen::default() {
            gtk::StyleContext::add_provider_for_screen(&screen, css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
    });
    if let Ok(c) = bg.parse::<gdk::RGBA>() {
        let views = app::with(|s| {
            let mut v: Vec<webkit2gtk::WebView> = s.tabs.iter().filter_map(|t| t.view.clone()).collect();
            v.push(s.bar.clone());
            v
        })
        .unwrap_or_default();
        for v in views {
            v.set_background_color(&c);
        }
    }
}

/// Moving / resizing the window from the bar (it has no system title bar).
pub fn begin_drag(edge: &str) {
    let Some(w) = app::with(|s| s.window.clone()) else { return };
    let p = popup::cursor_pos();
    let t = gtk::current_event_time();
    match edge {
        "top" => w.begin_resize_drag(gdk::WindowEdge::North, 1, p.x, p.y, t),
        "topleft" => w.begin_resize_drag(gdk::WindowEdge::NorthWest, 1, p.x, p.y, t),
        "topright" => w.begin_resize_drag(gdk::WindowEdge::NorthEast, 1, p.x, p.y, t),
        _ => w.begin_move_drag(1, p.x, p.y, t),
    }
}

pub fn set_fullscreen(on: bool) {
    let Some(w) = app::with(|s| {
        s.fullscreen = on;
        s.window.clone()
    }) else {
        return;
    };
    if on { w.fullscreen() } else { w.unfullscreen() }
    ui::layout();
}

/// Saves everything and closes this window (the program ends with it).
/// An extra window keeps its tabs and place for next time when BrowserCraft
/// closes as a whole (`keep`: the main window closed, an update, signing
/// out), and is forgotten when you close just it. The main window closing
/// closes the extra windows too (they come back with it next time).
pub fn close_window(keep: bool) {
    popup::close();
    crate::tooltip::hide();
    match app::with(|s| (s.secondary, s.session_id.clone())) {
        Some((true, id)) => {
            if keep {
                save_window(false);
            } else {
                settings::remove_window_session(&id);
            }
        }
        _ => {
            close_other_windows();
            save_session_now();
        }
    }
    crate::history::save();
    let r = app::with(|s| {
        if !s.secondary {
            let (x, y) = s.window.position();
            let (w, h) = s.window.size();
            s.settings.maximized = s.maximized;
            if !s.maximized && !s.fullscreen {
                s.settings.window = Some((x, y, x + w, y + h));
            }
            settings::save(&s.settings);
        }
        (s.window.clone(), s.secondary)
    });
    let Some((w, secondary)) = r else { return };
    if !secondary {
        let _ = std::fs::remove_file(lock_file());
    }
    // Tabs first, so their web processes end cleanly.
    app::with(|s| {
        for t in s.tabs.iter_mut() {
            t.view = None;
        }
    });
    unsafe { w.destroy() };
    if let Some(a) = gtk::gio::Application::default() {
        a.quit();
    }
}

// ---- Session ----------------------------------------------------------------------------

thread_local! {
    static SESSION_PENDING: Cell<bool> = const { Cell::new(false) };
}

/// Saves the open tabs shortly after they change (so a crash loses nothing).
pub fn save_session_soon() {
    if !SESSION_PENDING.with(|p| p.replace(true)) {
        glib::timeout_add_local_once(std::time::Duration::from_millis(800), || {
            SESSION_PENDING.with(|p| p.set(false));
            save_session_now();
        });
    }
}

fn save_session_now() {
    // An extra window: into its own file (windows/<id>.txt).
    if app::with(|s| s.secondary).unwrap_or(false) {
        save_window(true);
        return;
    }
    app::with(|s| {
        if s.secondary {
            return;
        }
        let mut urls = Vec::new();
        let mut meta = crate::groups::session_meta_groups(s);
        let mut active = 0;
        for (i, t) in s.tabs.iter().enumerate() {
            if t.incognito {
                continue;
            }
            if i == s.active {
                active = urls.len();
            }
            if t.group != 0 {
                meta.push(format!("#tabgroup\t{}\t{}", urls.len(), t.group));
            }
            urls.push(if t.url.is_empty() { s.settings.home.clone() } else { t.url.clone() });
        }
        settings::save_session(&urls, active, &meta);
    });
}

// ---- Timers -------------------------------------------------------------------------------

fn start_timers() {
    watch_files();
    // Unused background tabs are unloaded (Settings -> Unload after).
    glib::timeout_add_seconds_local(60, || {
        tabs::unload_idle();
        glib::ControlFlow::Continue
    });
}

// The Update button lights up when the scripts folder or the Rust code changes.
// The system tells about changes (inotify, through gio), so nothing runs while
// nothing changes; the files are compared 400 ms after the last change.
thread_local! {
    static WATCH: std::cell::RefCell<Vec<gtk::gio::FileMonitor>> = const { std::cell::RefCell::new(Vec::new()) };
    static WATCH_SIG: Cell<u64> = const { Cell::new(0) };
    static WATCH_SEQ: Cell<u64> = const { Cell::new(0) };
}

fn watch_files() {
    WATCH_SIG.with(|s| s.set(scripts::signature()));
    rewatch();
}

/// A monitor for each folder (again after a change: folders may be new).
fn rewatch() {
    use gtk::gio;
    use gtk::gio::prelude::*;
    let mut list = Vec::new();
    for d in scripts::watched_dirs() {
        if let Ok(m) = gio::File::for_path(&d).monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE) {
            m.connect_changed(|_, _, _, _| files_changed());
            list.push(m);
        }
    }
    let old = WATCH.with(|w| w.replace(list));
    for m in old {
        m.cancel();
    }
}

fn files_changed() {
    let seq = WATCH_SEQ.with(|s| {
        s.set(s.get() + 1);
        s.get()
    });
    glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
        if WATCH_SEQ.with(|s| s.get()) != seq {
            return; // more changes came: the last one checks
        }
        let now = scripts::signature();
        if WATCH_SIG.with(|s| s.replace(now)) != now {
            ui::set_update_available(true);
        }
        rewatch();
    });
}

// ---- Keyboard shortcuts ----------------------------------------------------------------

fn shortcut(ev: &gdk::EventKey) -> Option<u16> {
    use gdk::keys::constants as k;
    let m = ev.state();
    let ctrl = m.contains(gdk::ModifierType::CONTROL_MASK);
    let shift = m.contains(gdk::ModifierType::SHIFT_MASK);
    let alt = m.contains(gdk::ModifierType::MOD1_MASK);
    let key = ev.keyval().to_lower();
    let fullscreen = app::with(|s| s.fullscreen).unwrap_or(false);
    let digit = |kv: &gdk::keys::Key| -> Option<u16> {
        let c = kv.to_unicode()?;
        c.to_digit(10).filter(|d| (1..=9).contains(d)).map(|d| d as u16)
    };
    let is = |a: &gdk::keys::Key| key == *a;
    Some(match (ctrl, shift, alt) {
        (true, false, false) if is(&k::t) || is(&k::n) => CMD_NEW_TAB,
        (true, true, false) if is(&k::t) || is(&k::T) => CMD_REOPEN_TAB,
        (true, true, false) if is(&k::n) || is(&k::N) => CMD_NEW_INCOGNITO,
        (false, false, true) if is(&k::s) => CMD_SETTINGS,
        (true, false, false) if is(&k::w) || is(&k::F4) => CMD_CLOSE_TAB,
        (true, false, false) if is(&k::Tab) || is(&k::Page_Down) => CMD_NEXT_TAB,
        (true, true, false) if is(&k::Tab) || is(&k::ISO_Left_Tab) => CMD_PREV_TAB,
        (true, false, false) if is(&k::Page_Up) => CMD_PREV_TAB,
        (true, false, false) if digit(&key).is_some() => CMD_TAB_BASE + digit(&key)? - 1,
        (true, false, false) if is(&k::l) => CMD_FOCUS_ADDRESS,
        (false, false, true) if is(&k::d) => CMD_FOCUS_ADDRESS,
        (false, false, false) if is(&k::F6) => CMD_FOCUS_ADDRESS,
        (false, false, false) if is(&k::F11) => CMD_FULLSCREEN,
        (false, false, false) if is(&k::F12) => CMD_DEVTOOLS,
        (true, true, false) if is(&k::i) || is(&k::I) => CMD_DEVTOOLS,
        (true, false, false) if is(&k::j) => CMD_DOWNLOADS,
        (true, false, false) if is(&k::h) => CMD_HISTORY,
        (true, true, false) if is(&k::m) || is(&k::M) => CMD_PLAYER,
        (true, true, false) if is(&k::b) || is(&k::B) => CMD_TOGGLE_SAVED_BAR,
        (true, true, false) if is(&k::Page_Up) => CMD_MOVE_TAB_LEFT,
        (true, true, false) if is(&k::Page_Down) => CMD_MOVE_TAB_RIGHT,
        (true, true, false) if is(&k::w) || is(&k::W) => CMD_CLOSE_ALL,
        (true, true, false) if is(&k::Delete) => CMD_CLEAR_DATA,
        (true, false, false) if is(&k::comma) => CMD_SETTINGS,
        (false, false, false) if is(&k::F1) => CMD_SHORTCUTS,
        (false, false, false) if is(&k::F9) => CMD_READER,
        (true, true, false) if is(&k::a) || is(&k::A) => CMD_TAB_SEARCH,
        (false, false, false) if is(&k::F10) => CMD_MENU,
        (false, false, true) if is(&k::f) || is(&k::e) => CMD_MENU,
        (true, false, false) if is(&k::p) => CMD_PRINT,
        (false, false, false) if is(&k::Escape) && fullscreen => CMD_ESCAPE,
        (false, false, true) if is(&k::Home) => CMD_HOME,
        (false, false, false) if is(&k::F5) => CMD_RELOAD,
        (true, false, false) if is(&k::r) => CMD_RELOAD,
        (true, true, false) if is(&k::r) || is(&k::R) => CMD_HARD_RELOAD,
        (true, false, false) if is(&k::F5) => CMD_HARD_RELOAD,
        (false, false, true) if is(&k::Left) => CMD_BACK,
        (false, false, true) if is(&k::Right) => CMD_FORWARD,
        (true, _, false) if is(&k::plus) || is(&k::equal) || is(&k::KP_Add) => CMD_ZOOM_IN,
        (true, false, false) if is(&k::minus) || is(&k::KP_Subtract) => CMD_ZOOM_OUT,
        (true, false, false) if is(&k::_0) || is(&k::KP_0) => CMD_ZOOM_RESET,
        _ => return None,
    })
}

// ---- Commands ----------------------------------------------------------------------------

pub fn command(cmd: u16) {
    let view = tabs::active_view();
    match cmd {
        CMD_NEW_TAB => {
            tabs::new_tab(None, true);
        }
        CMD_NEW_INCOGNITO => tabs::new_incognito(),
        CMD_CLOSE_TAB => tabs::close_active(),
        CMD_REOPEN_TAB => tabs::reopen_closed(),
        CMD_NEXT_TAB => tabs::select_relative(1),
        CMD_PREV_TAB => tabs::select_relative(-1),
        c if (CMD_TAB_BASE..CMD_TAB_BASE + 9).contains(&c) => {
            let n = app::with(|s| s.tabs.len()).unwrap_or(0);
            // Ctrl+9 = last tab, like other browsers.
            let i = if c == CMD_TAB_BASE + 8 { n.saturating_sub(1) } else { (c - CMD_TAB_BASE) as usize };
            if i < n {
                tabs::activate(i);
            }
        }
        CMD_BACK => {
            if let Some(v) = view {
                v.go_back();
            }
        }
        CMD_FORWARD => {
            if let Some(v) = view {
                v.go_forward();
            }
        }
        // A page process that doesn't answer is started again (the tab then
        // loads again by itself: tabs.rs, web-process-terminated).
        CMD_RELOAD => {
            if let Some(v) = view {
                if v.is_web_process_responsive() {
                    v.reload();
                } else {
                    v.terminate_web_process();
                }
            }
        }
        CMD_HARD_RELOAD => {
            if let Some(v) = view {
                if v.is_web_process_responsive() {
                    v.reload_bypass_cache();
                } else {
                    v.terminate_web_process();
                }
            }
        }
        CMD_HOME => {
            let home = app::with(|s| s.settings.home.clone()).unwrap_or_default();
            tabs::navigate_active(&home);
        }
        CMD_FOCUS_ADDRESS => ui::focus_address(),
        CMD_FULLSCREEN => {
            let on = !app::with(|s| s.fullscreen).unwrap_or(false);
            set_fullscreen(on);
        }
        CMD_ESCAPE => set_fullscreen(false),
        CMD_MINIMIZE => {
            if let Some(w) = app::with(|s| s.window.clone()) {
                w.iconify();
            }
        }
        CMD_MAXIMIZE => {
            if let Some((w, max)) = app::with(|s| (s.window.clone(), s.maximized)) {
                if max { w.unmaximize() } else { w.maximize() }
            }
        }
        CMD_CLOSE_WINDOW => close_window(false),
        CMD_MENU => crate::menu::show_main(),
        CMD_ADBLOCK_MENU => crate::menu::show_adblock(),
        CMD_SETTINGS => {
            // An open Settings tab is reused.
            let open = app::with(|s| s.tabs.iter().position(|t| t.url.starts_with(tabs::SETTINGS_URL))).flatten();
            match open {
                Some(i) => tabs::activate(i),
                None => {
                    tabs::new_tab(Some(tabs::SETTINGS_URL.to_string()), true);
                }
            }
        }
        CMD_TOGGLE_THEME => {
            app::with(|s| {
                s.settings.dark = !s.settings.dark;
                settings::save(&s.settings);
            });
            ui::push_theme();
            crate::settings_page::broadcast();
        }
        CMD_LOCK_SIZES => {
            app::with(|s| {
                s.settings.lock_sizes = !s.settings.lock_sizes;
                settings::save(&s.settings);
            });
            ui::push_theme();
        }
        CMD_TOGGLE_ADBLOCK => {
            app::with(|s| {
                s.settings.adblock = !s.settings.adblock;
                settings::save(&s.settings);
            });
            adblock::reattach_all();
            tabs::apply_scripts_setting();
            if let Some(v) = view {
                v.reload();
            }
            ui::request_sync();
        }
        CMD_TOGGLE_SITE => {
            app::with(|s| {
                if let Some(host) = s.active_tab().map(|t| util::host_of(&t.url)) {
                    s.settings.toggle_allow(&host);
                    settings::save(&s.settings);
                }
            });
            adblock::reattach_all();
            tabs::apply_scripts_setting();
            if let Some(v) = view {
                v.reload();
            }
            ui::request_sync();
        }
        CMD_UPDATE_LISTS => {
            adblock::start(true);
            popup::message("Updating filter lists\n\nThe newest lists are downloaded in the background and used as soon as they are ready.");
        }
        CMD_DEVTOOLS => {
            if let Some(i) = view.and_then(|v| v.inspector()) {
                i.show();
            }
        }
        CMD_ZOOM_IN | CMD_ZOOM_OUT | CMD_ZOOM_RESET => {
            if let Some(v) = view {
                let z = match cmd {
                    CMD_ZOOM_IN => (v.zoom_level() + 0.1).min(5.0),
                    CMD_ZOOM_OUT => (v.zoom_level() - 0.1).max(0.3),
                    _ => 1.0,
                };
                v.set_zoom_level(z);
            }
        }
        CMD_PRINT => {
            if let Some(v) = view {
                let op = webkit2gtk::PrintOperation::new(&v);
                let w = app::with(|s| s.window.clone());
                op.run_dialog(w.as_ref());
            }
        }
        CMD_DOWNLOADS => crate::downloads::open_page(),
        CMD_DL_POPUP => crate::downloads::show_popup(),
        CMD_DL_FOLDER => crate::downloads::choose_folder(false),
        CMD_DL_FOLDER_RESET => crate::downloads::choose_folder(true),
        CMD_HISTORY => tabs::open_internal(crate::pages::HISTORY_URL),
        CMD_PLAYER => crate::media::show_popup(),
        CMD_MUTE_TAB => crate::media::toggle_mute_active(),
        CMD_KEEP_AWAKE => {
            app::with(|s| {
                let a = s.active;
                if let Some(t) = s.tabs.get_mut(a) {
                    t.awake = !t.awake;
                }
            });
            ui::request_sync();
        }
        CMD_SAVE_VIDEO => crate::savemedia::save_tab(None, false),
        CMD_SAVE_MP3 => crate::savemedia::save_tab(None, true),
        CMD_TRANSLATE_PAGE => crate::translate::page(),
        CMD_READER => tabs::reader(),
        CMD_TAB_SEARCH => crate::tabsearch::show(),
        CMD_CHECK_UPDATE => crate::updater::check(true),
        CMD_INSTALL_UPDATE => crate::updater::install(),
        CMD_WHATS_NEW => crate::updater::whats_new(),
        CMD_SHORTCUTS => crate::menu::show_shortcuts(),
        CMD_FEATURE => feedback(false),
        CMD_BUG => feedback(true),
        CMD_DONATE => {
            tabs::new_tab(Some("https://www.buymeacoffee.com/Un1que0ff".into()), true);
        }
        CMD_STAR => crate::saved::toggle_active(),
        CMD_TOGGLE_SAVED_BAR => {
            let on = !app::with(|s| s.settings.show_saved).unwrap_or(true);
            crate::settings_page::set_saved_bar(on);
        }
        CMD_TOGGLE_PLAYER_BTN => {
            app::with(|s| {
                s.settings.player_button = !s.settings.player_button;
                settings::save(&s.settings);
            });
            crate::media::sync_bar();
            crate::settings_page::broadcast();
        }
        CMD_MOVE_TAB_LEFT | CMD_MOVE_TAB_RIGHT => {
            if let Some((a, n)) = app::with(|s| (s.active, s.tabs.len())) {
                let to = if cmd == CMD_MOVE_TAB_LEFT { a.checked_sub(1) } else { (a + 1 < n).then_some(a + 1) };
                if let Some(to) = to {
                    tabs::move_tab(a, to);
                }
            }
        }
        CMD_CLOSE_ALL => close_window(false),
        CMD_VIEW_SOURCE => {
            if let Some(url) = app::with(|s| s.active_tab().map(|t| t.url.clone())).flatten() {
                if util::is_web_url(&url) {
                    tabs::new_tab(Some(format!("view-source:{url}")), true);
                }
            }
        }
        CMD_SLEEP_NOW => tabs::unload_all_background(),
        CMD_CLEAR_DATA => clear_data(),
        CMD_OPEN_LOG => util::open_path(&util::data_dir().join("browsercraft.log")),
        CMD_OPEN_SCRIPTS => util::open_path(scripts::dir()),
        CMD_OPEN_DATA_DIR => util::open_path(&util::data_dir()),
        CMD_ABOUT => about(),
        CMD_UPDATE => do_update(),
        CMD_MAKE_DEFAULT => make_default(),
        CMD_SAVED_RENAME => crate::saved::run_pending_rename(),
        CMD_DUPLICATE_TAB => {
            if let Some(i) = app::with(|s| s.active) {
                tabs::duplicate_index(i);
            }
        }
        CMD_CLOSE_OTHER_TABS => {
            if let Some(i) = app::with(|s| s.active) {
                tabs::close_others_except(i);
            }
        }
        _ => {}
    }
}

/// ≡ -> Help and feedback -> feature request / bug report: a GitHub issue form.
fn feedback(bug: bool) {
    let ver = env!("CARGO_PKG_VERSION");
    let (title, labels, body) = if bug {
        let os = std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|t| t.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string())))
            .unwrap_or_else(|| "Linux".into());
        (
            "Bug: ",
            "bug",
            format!(
                "**What happened**\n\n\n**What I expected**\n\n\n**Steps to see it**\n1. \n2. \n\n**Screenshot** (if it helps)\n\n---\nBrowserCraft {ver} · {} · {os} ({})",
                engine_version(),
                std::env::consts::ARCH
            ),
        )
    } else {
        ("Feature: ", "enhancement", "**What I would like**\n\n\n**Why it would help**\n\n".to_string())
    };
    let url = format!(
        "https://github.com/Un1que0ff/BrowserCraft/issues/new?labels={labels}&title={}&body={}",
        util::url_encode(title),
        util::url_encode(&body)
    );
    tabs::new_tab(Some(url), true);
}

fn about() {
    let n = app::with(|s| s.tabs.len()).unwrap_or(0);
    popup::message(&format!(
        "About BrowserCraft\n\nVersion: {}\nPlatform: Linux ({})\nEngine: {}\nAd blocker: {}\nOpen tabs: {}\nData folder: {}\n\nMade by Un1que0ff\nhttps://github.com/Un1que0ff/BrowserCraft",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        engine_version(),
        if adblock::is_ready() { "active" } else { "loading" },
        n,
        util::data_dir().display()
    ));
}

fn clear_data() {
    popup::confirm(
        "Clear browsing data?",
        "Cookies, cache, site storage and logins of all websites are deleted. Your tabs, saved tabs and settings stay.",
        "Clear",
        "Cancel",
        |yes| {
            if !yes {
                return;
            }
            if let Some(Some(dm)) = app::with(|s| s.ctx.website_data_manager()) {
                dm.clear(webkit2gtk::WebsiteDataTypes::ALL, glib::TimeSpan(0), None::<&gtk::gio::Cancellable>, |_| {
                    util::log("browsing data cleared");
                });
            }
        },
    );
}

// ---- Update / restart -----------------------------------------------------------------------

/// Update button: save tabs, close, and start again so every file in the
/// scripts folder (and a rebuilt binary) is loaded fresh. If the Rust code
/// changed, it is rebuilt first (in the background; BrowserCraft keeps working).
fn do_update() {
    if app::with(|s| s.building).unwrap_or(false) {
        return;
    }
    if scripts::rust_changed() {
        app::with(|s| s.building = true);
        ui::post_update();
        std::thread::spawn(|| {
            let r = scripts::build_and_swap();
            glib::MainContext::default().invoke(move || {
                app::with(|s| s.building = false);
                ui::post_update();
                match r {
                    Ok(()) => restart(),
                    Err(e) => {
                        util::log(&format!("rebuild failed: {e}"));
                        popup::message(&format!(
                            "The new version could not be built\n\n{e}\n\nDetails: {}",
                            scripts::build_log().display()
                        ));
                    }
                }
            });
        });
    } else {
        restart();
    }
}

pub fn restart() {
    // The extra windows save and close first, so the new BrowserCraft reopens them.
    close_other_windows();
    save_session_now();
    let exe = scripts::exe_path();
    let pid = std::process::id().to_string();
    // The new process always reopens the tabs (--restart), without changing
    // the "restore tabs" setting.
    if std::process::Command::new(exe).args(["--restart", &pid]).spawn().is_ok() {
        close_window(true);
    }
}

/// `--restart <pid>`: wait until the previous BrowserCraft has ended.
pub fn wait_for_previous(pid: &str) {
    let p = PathBuf::from("/proc").join(pid);
    for _ in 0..100 {
        if !p.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

// ---- Default browser ----------------------------------------------------------------------

fn apps_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
        .unwrap_or_default();
    base.join("applications")
}

/// Writes the desktop entry (menu item) and the icon.
pub fn install_desktop_entry() {
    write_desktop_entry(&scripts::exe_path());
}

fn write_desktop_entry(exe: &std::path::Path) {
    let icon = util::data_dir().join("browsercraft.svg");
    let _ = std::fs::write(&icon, crate::icon::svg());
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=BrowserCraft\nGenericName=Web Browser\nComment=Tiny, fast, private web browser\n\
         Exec=\"{}\" %U\nIcon={}\nTerminal=false\nCategories=Network;WebBrowser;\n\
         MimeType=text/html;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;\nStartupWMClass=browsercraft\n\
         Actions=new-private;\n\n[Desktop Action new-private]\nName=New incognito window\nExec=\"{}\" --window --incognito\n",
        exe.display(),
        icon.display(),
        exe.display()
    );
    let dir = apps_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("browsercraft.desktop"), entry);
    let _ = std::process::Command::new("update-desktop-database").arg(&dir).status();
}

pub fn is_default_browser() -> bool {
    std::process::Command::new("xdg-settings")
        .args(["get", "default-web-browser"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "browsercraft.desktop")
        .unwrap_or(false)
}

fn make_default() {
    install_desktop_entry();
    let ok = std::process::Command::new("xdg-settings")
        .args(["set", "default-web-browser", "browsercraft.desktop"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    for mime in ["x-scheme-handler/http", "x-scheme-handler/https", "text/html"] {
        let _ = std::process::Command::new("xdg-mime").args(["default", "browsercraft.desktop", mime]).status();
    }
    popup::message(if ok {
        "BrowserCraft is your default browser\n\nLinks from other programs now open in BrowserCraft."
    } else {
        "BrowserCraft could not be made the default browser\n\nChoose BrowserCraft as the web browser in your desktop's settings (Default Applications)."
    });
    crate::settings_page::broadcast();
}

// ---- Suppa Browser (the name before 0.15) --------------------------------------------------

fn share_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
        .unwrap_or_default()
}

/// At start: BrowserCraft was called Suppa Browser before 0.15.
///  * Started from Suppa's old program folder (its updater put this version
///    there): the program and its scripts go to BrowserCraft's own folder, with
///    a menu entry and a `browsercraft` command; Suppa's entry and command go.
///  * Next start, from the new folder: the old program folder is removed.
///  * If Suppa was the default browser, BrowserCraft is now.
pub fn migrate_old_install() {
    let share = share_dir();
    let (old, new) = (share.join("suppa-browser"), share.join("browsercraft"));
    let here = scripts::exe_dir();
    let canon = |p: &std::path::Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let home_bin = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("bin")).unwrap_or_default();
    if old.is_dir() && canon(&here) == canon(&old) {
        let exe = new.join("browsercraft");
        let _ = std::fs::create_dir_all(&new);
        if std::fs::copy(scripts::exe_path(), &exe).is_ok() {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755));
            copy_tree(&old.join("scripts"), &new.join("scripts"));
            write_desktop_entry(&exe);
            let _ = std::fs::create_dir_all(&home_bin);
            let _ = std::fs::remove_file(home_bin.join("browsercraft"));
            let _ = std::os::unix::fs::symlink(&exe, home_bin.join("browsercraft"));
            let _ = std::fs::write(new.join(".from-suppa"), "");
            util::log("Suppa Browser's program folder copied to BrowserCraft's");
        }
    } else if old.is_dir() && canon(&here) == canon(&new) && new.join(".from-suppa").exists() {
        let _ = std::fs::remove_dir_all(&old);
        let _ = std::fs::remove_file(new.join(".from-suppa"));
    }
    // Suppa's menu entry and command (they point to the old folder).
    let apps = apps_dir();
    if apps.join("suppa.desktop").exists() {
        let was_default = std::process::Command::new("xdg-settings")
            .args(["get", "default-web-browser"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "suppa.desktop")
            .unwrap_or(false);
        let _ = std::fs::remove_file(apps.join("suppa.desktop"));
        if !apps.join("browsercraft.desktop").exists() {
            install_desktop_entry();
        }
        if was_default {
            let _ = std::process::Command::new("xdg-settings").args(["set", "default-web-browser", "browsercraft.desktop"]).status();
            for mime in ["x-scheme-handler/http", "x-scheme-handler/https", "text/html"] {
                let _ = std::process::Command::new("xdg-mime").args(["default", "browsercraft.desktop", mime]).status();
            }
        }
        let _ = std::process::Command::new("update-desktop-database").arg(&apps).status();
    }
    let old_cmd = home_bin.join("suppa");
    if std::fs::symlink_metadata(&old_cmd).is_ok_and(|m| m.file_type().is_symlink()) {
        let _ = std::fs::remove_file(old_cmd);
    }
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
    let Ok(rd) = std::fs::read_dir(from) else { return };
    let _ = std::fs::create_dir_all(to);
    for e in rd.flatten() {
        let (src, dest) = (e.path(), to.join(e.file_name()));
        if src.is_dir() {
            copy_tree(&src, &dest);
        } else if !dest.exists() {
            let _ = std::fs::copy(&src, &dest);
        }
    }
}

// ---- extra windows: saved, closed with BrowserCraft, reopened -----------------------------

/// Saves this extra window's tabs and place (windows/<id>.txt). `open`: it
/// keeps running (its process is noted, so it is not opened twice).
pub fn save_window(open: bool) {
    let r = app::with(|s| {
        let mut urls = Vec::new();
        let mut meta = crate::groups::session_meta_groups(s);
        let mut active = 0;
        for (i, t) in s.tabs.iter().enumerate() {
            if t.incognito || t.url.is_empty() {
                continue;
            }
            if i == s.active {
                active = urls.len();
            }
            if t.group != 0 {
                meta.push(format!("#tabgroup\t{}\t{}", urls.len(), t.group));
            }
            urls.push(t.url.clone());
        }
        let (x, y) = s.window.position();
        let (w, h) = s.window.size();
        settings::WindowSession {
            id: s.session_id.clone(),
            rect: (x, y, w, h),
            maximized: s.maximized,
            pid: if open { std::process::id() } else { 0 },
            urls,
            active,
            meta,
        }
    });
    if let Some(w) = r {
        settings::save_window_session(&w);
    }
}

/// The process `pid` is this program (an open extra window).
fn is_our_process(pid: u32) -> bool {
    let me = std::fs::read_link("/proc/self/exe").ok();
    let it = std::fs::read_link(format!("/proc/{pid}/exe")).ok();
    pid != 0 && pid != std::process::id() && me.is_some() && me == it
}

/// The main window closes: the extra windows save themselves and close too
/// (asked with SIGTERM; waited for, at most 5 s, so a restart finds their files).
fn close_other_windows() {
    let open: Vec<u32> = settings::window_sessions().into_iter().map(|w| w.pid).filter(|p| is_our_process(*p)).collect();
    for pid in &open {
        let _ = std::process::Command::new("kill").args(["-TERM", &pid.to_string()]).status();
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while open.iter().any(|p| is_our_process(*p)) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// An extra window asked to close with BrowserCraft (SIGTERM: the main window
/// closed, or you sign out): it saves itself for next time and closes.
pub fn on_terminate() {
    let secondary = app::with(|s| s.secondary).unwrap_or(false);
    close_window(secondary);
}

/// At start (main window): the extra windows of last time come back, each where
/// it was (also on another monitor), with its tabs. Ones still open are left alone.
pub fn reopen_windows(restore: bool) {
    for w in settings::window_sessions() {
        if is_our_process(w.pid) {
            continue; // still open
        }
        if !restore {
            settings::remove_window_session(&w.id);
            continue;
        }
        let (x, y, cx, cy) = w.rect;
        let r = std::process::Command::new(scripts::exe_path())
            .arg("--window")
            .arg("--session")
            .arg(&w.id)
            .arg("--geometry")
            .arg(format!("{x},{y},{cx},{cy}"))
            .spawn();
        if let Err(e) = r {
            util::log(&format!("could not reopen a window: {e}"));
        }
    }
}
