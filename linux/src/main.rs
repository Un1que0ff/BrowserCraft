// BrowserCraft for Linux - the same browser as the Windows version, on GTK and
// WebKitGTK instead of Win32 and WebView2. The interface (scripts/ folder:
// bar, menus, settings page, cookie clicker) and the settings code are shared
// with the Windows version.
//
//   main.rs          entry point, command line, single instance
//   app.rs           shared state, tabs, command IDs
//   window.rs        main window, commands, shortcuts, downloads, session, Update
//   ui.rs            the bar (scripts/ui.html)
//   tabs.rs          tabs and their WebKit views
//   popup.rs, menu.rs  themed menus and dialogs (scripts/menu.html)
//   saved.rs         saved tabs bar        groups.rs   tab groups
//   settings_page.rs the Settings tab      adblock.rs  ad & tracker blocking
//   scripts.rs       the scripts folder, Update / rebuild
//   downloads.rs     downloads list, popup and page   pages.rs  History / Downloads / start page
//   media.rs         player popup, per-tab volume      savemedia.rs  Save video / MP3 (yt-dlp)
//   translate.rs     Google Translate                  notify.rs  desktop notifications
//   updater.rs       updates from GitHub releases      tooltip.rs  themed tooltips
//   ../src/settings.rs, history.rs, i18n.rs  shared with Windows
mod adblock;
mod app;
// Saved-tabs sync with the vault file: Windows only for now, its tests run here too.
#[cfg(test)]
#[path = "../../src/bookmark_sync.rs"]
mod bookmark_sync;
#[path = "../../src/cleanurl.rs"]
mod cleanurl;
mod downloads;
mod fileicon;
#[path = "../../src/filter_lists.rs"]
mod filter_lists;
mod groups;
#[path = "../../src/history.rs"]
mod history;
#[path = "../../src/i18n.rs"]
mod i18n;
mod icon;
mod media;
mod menu;
mod notify;
mod pages;
mod pdf;
#[path = "../../src/permissions.rs"]
mod permissions;
#[path = "../../src/pixel_shift.rs"]
mod pixel_shift;
mod popup;
#[path = "../../src/reader.rs"]
mod reader;
mod saved;
mod savemedia;
mod sqlite;
mod tooltip;
mod translate;
#[path = "../../src/ubo_resources.rs"]
mod ubo_resources;
#[path = "../../src/translate_core.rs"]
mod translate_core;
#[path = "../../src/webonly.rs"]
mod webonly;
mod updater;
mod vault;
#[path = "../../src/settings.rs"]
#[allow(dead_code)] // shared with Windows: some parts are Windows-only
mod settings;
mod settings_page;
mod scripts;
#[path = "../../src/selftest.rs"]
mod selftest;
mod tabs;
#[path = "../../src/suggest.rs"]
mod suggest;
#[path = "../../src/tabsearch.rs"]
mod tabsearch;
mod ui;
mod util;
mod window;

use gtk::prelude::*;

/// The WebKitGTK method traits (the crate has no prelude). Imported without
/// names: GTK has traits called SettingsExt / PrintOperationExt too.
mod wk {
    pub use javascriptcore::ValueExt as _;
    pub use webkit2gtk::{
        BackForwardListExt as _, BackForwardListItemExt as _, ContextMenuExt as _, CookieManagerExt as _, DownloadExt as _, HitTestResultExt as _,
        NotificationExt as _, PermissionRequestExt as _, URIResponseExt as _, URISchemeResponseExt as _, NavigationPolicyDecisionExt as _, PolicyDecisionExt as _,
        PrintOperationExt as _, ResponsePolicyDecisionExt as _, SecurityManagerExt as _, SettingsExt as _,
        URIRequestExt as _, URISchemeRequestExt as _, UserContentManagerExt as _, WebContextExt as _,
        WebInspectorExt as _, WebViewExt as _, WebsiteDataManagerExt as _, WebsiteDataManagerExtManual as _,
    };
}

const APP_ID: &str = "io.github.un1que0ff.BrowserCraft";

fn main() {
    util::mark_start();
    // Window positions (menus, restored windows) need X11; on Wayland desktops
    // this runs through XWayland. Set BROWSERCRAFT_WAYLAND=1 to use Wayland directly.
    if std::env::var_os("GDK_BACKEND").is_none() && std::env::var_os("BROWSERCRAFT_WAYLAND").is_none() {
        unsafe { std::env::set_var("GDK_BACKEND", "x11") };
    }
    // Our own options; everything else (links, files) goes to GTK.
    let mut secondary = false;
    let mut incognito = false;
    let mut session_id = String::new();
    let mut geometry: Option<(i32, i32, i32, i32)> = None;
    let mut restarted = false;
    let mut rest = vec![std::env::args().next().unwrap_or_else(|| "browsercraft".into())];
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--window" => secondary = true,
            "--incognito" => incognito = true,
            // An extra window reopened from the last time: its file and its place.
            "--session" => session_id = args.next().filter(|i| settings::valid_window_id(i)).unwrap_or_default(),
            "--geometry" => {
                let n: Vec<i32> = args.next().map(|g| g.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
                if n.len() == 4 {
                    geometry = Some((n[0], n[1], n[2], n[3]));
                }
            }
            // Automated test: the built-in start page, then close (see selftest.rs).
            "--self-test" => {
                let _ = args.next();
                selftest::from_args();
                // The hung-page part: open it in the tab, press Reload 2.5 s later.
                selftest::set_hooks(
                    |url| {
                        let url = url.to_string();
                        app::later(move || tabs::navigate_active(&url));
                    },
                    || {
                        gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(2500), || {
                            crate::window::command(app::CMD_RELOAD);
                        });
                    },
                );
                secondary = true; // its own process, no session
                rest.push(tabs::NEWTAB_URL.to_string());
            }
            "--restart" => {
                restarted = true;
                if let Some(pid) = args.next() {
                    window::wait_for_previous(&pid);
                }
            }
            "--install-desktop" => {
                window::install_desktop_entry();
                return;
            }
            "--version" => {
                println!("BrowserCraft {} ({})", env!("CARGO_PKG_VERSION"), std::env::consts::ARCH);
                return;
            }
            _ => rest.push(a),
        }
    }
    gtk::glib::set_prgname(Some("browsercraft"));
    gtk::glib::set_application_name("BrowserCraft");

    // One BrowserCraft: links opened from other programs become tabs in the running
    // window. Windows made by dragging a tab out are separate processes.
    let mut flags = gtk::gio::ApplicationFlags::HANDLES_OPEN;
    if secondary || incognito {
        flags |= gtk::gio::ApplicationFlags::NON_UNIQUE;
    }
    let app_ = gtk::Application::new(Some(APP_ID), flags);
    let launch_urls = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let started = std::rc::Rc::new(std::cell::Cell::new(false));
    let session_id2 = session_id.clone();
    {
        let started = started.clone();
        let urls = launch_urls.clone();
        app_.connect_activate(move |a| {
            if started.replace(true) {
                if let Some(w) = app::with(|s| s.window.clone()) {
                    w.present();
                }
                return;
            }
            scripts::ensure_defaults();
            if !secondary {
                window::migrate_old_install();
                pdf::clean();
            }
            updater::note_version();
            notify::register(a);
            window::build(a, window::Launch { urls: urls.borrow_mut().drain(..).collect(), secondary, incognito, session_id: session_id.clone(), geometry, restarted });
        });
    }
    {
        let started = started.clone();
        app_.connect_open(move |a, files, _| {
            let list: Vec<String> = files.iter().map(|f| f.uri().to_string()).collect();
            if started.replace(true) {
                for u in list {
                    tabs::new_tab(Some(u), true);
                }
                if let Some(w) = app::with(|s| s.window.clone()) {
                    w.present();
                }
                return;
            }
            scripts::ensure_defaults();
            if !secondary {
                window::migrate_old_install();
            }
            updater::note_version();
            notify::register(a);
            window::build(a, window::Launch { urls: list, secondary, incognito, session_id: session_id2.clone(), geometry, restarted });
        });
    }
    app_.run_with_args(&rest);
}
