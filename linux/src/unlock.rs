// Settings -> Start and search -> Unlock Google search results (off by default):
// Linux glue for ../src/unlock_core.rs and scripts/unlocked.js.
use webkit2gtk::{CookieManagerExt, SettingsExt, WebContextExt, WebView, WebViewExt};

use crate::{app, tabs};

/// `suppa-unlock-hello` from a Google result page: go, if the setting is on.
pub fn on_hello(view: &WebView, url: &str) {
    let on = app::with(|s| s.settings.google_unlocked).unwrap_or(false);
    if on && crate::unlock_core::is_google(url) {
        let js = app::with(|s| crate::unlock_core::start_js(&s.accent, &s.settings)).unwrap_or_default();
        tabs::run_js(view, &js);
    }
}

/// `suppa-unlock:{...}`: the Lumen notices of that page are read in the
/// background, with the tab's own lumendatabase.org cookies and User-Agent
/// (Lumen's pass of its bot check, once you passed it in a tab).
pub fn on_notices(id: u32, url: &str, json: &str) {
    if !app::with(|s| s.settings.google_unlocked).unwrap_or(false) {
        return;
    }
    let notices = crate::unlock_core::notices_of(url, json);
    let languages = crate::unlock_core::language_headers(&crate::unlock_core::languages_of(json));
    if notices.is_empty() {
        return;
    }
    let Some(view) = app::with(|s| s.tab(id).and_then(|t| t.view.clone())).flatten() else { return };
    let user_agent = view.settings().and_then(|st| st.user_agent()).map(|u| u.to_string()).unwrap_or_default();
    let user_agent = crate::unlock_core::clean_user_agent(&user_agent);
    let go = move |cookie: String| {
        let with = crate::unlock_core::Fetch { cookie, user_agent, languages };
        crate::unlock_core::request(id, notices, with, get, wake);
    };
    match view.context().and_then(|c| c.cookie_manager()) {
        Some(cm) => cm.cookies(crate::unlock_core::LUMEN, None::<&gtk::gio::Cancellable>, move |r| {
            let pairs: Vec<(String, String)> = r
                .unwrap_or_default()
                .into_iter()
                .map(|mut c| (c.name().map(|x| x.to_string()).unwrap_or_default(), c.value().map(|x| x.to_string()).unwrap_or_default()))
                .collect();
            go(crate::unlock_core::cookie_header(&pairs));
        }),
        None => go(String::new()),
    }
}

fn get(url: &str, with: &crate::unlock_core::Fetch) -> Result<String, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args(["-fsSL", "--max-time", "20"]);
    if !with.user_agent.is_empty() {
        cmd.arg("-A").arg(&with.user_agent);
    }
    if let Some(l) = with.languages.first() {
        cmd.arg("-H").arg(format!("Accept-Language: {l}"));
    }
    if !with.cookie.is_empty() {
        // From a file, not the command line (other programs can read that).
        let path = crate::util::data_dir().join(format!("lumen-cookie-{}.txt", std::process::id()));
        std::fs::write(&path, format!("Cookie: {}\n", with.cookie)).map_err(|e| e.to_string())?;
        cmd.arg("-H").arg(format!("@{}", path.display()));
        let out = cmd.arg(url).output();
        let _ = std::fs::remove_file(&path);
        return finish(url, out);
    }
    finish(url, cmd.arg(url).output())
}

fn finish(url: &str, out: std::io::Result<std::process::Output>) -> Result<String, String> {
    let out = out.map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("{url}: {}", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn wake() {
    gtk::glib::MainContext::default().invoke(on_done);
}

fn on_done() {
    for (id, found) in crate::unlock_core::take_done() {
        let view = app::with(|s| s.tab(id).and_then(|t| t.view.clone())).flatten();
        if let Some(v) = view {
            tabs::run_js(&v, &crate::unlock_core::show_js(&found));
        }
    }
}

/// A tab's title changed: if it is a Lumen notice you just got to by passing
/// Lumen's bot check, that tab reads the waiting Google tab's notices itself
/// (the browser with your pass); `on_lumen_pages` gets them.
pub fn on_title(id: u32, url: &str, title: &str) {
    if crate::unlock_core::passed_check(id, url, title).is_none() {
        return;
    }
    let Some(js) = crate::unlock_core::read_in_tab_js(id) else { return };
    if let Some(v) = app::with(|s| s.tab(id).and_then(|t| t.view.clone())).flatten() {
        tabs::run_js(&v, &js);
    }
}

/// `suppa-lumen:{pages}` from that Lumen tab: it closes, and the Google tab
/// comes back with the removed sites.
pub fn on_lumen_pages(id: u32, url: &str, json: &str) {
    let Some((google, found)) = crate::unlock_core::on_lumen_pages(id, url, json) else { return };
    app::later(move || {
        if let Some(i) = app::with(|s| s.tab_index(id)).flatten() {
            tabs::close_tab(i);
        }
        if let Some(gi) = app::with(|s| s.tab_index(google)).flatten() {
            tabs::activate(gi);
            if let Some(v) = app::with(|s| s.tab(google).and_then(|t| t.view.clone())).flatten() {
                tabs::run_js(&v, "['bc-unlocked','bc-lumen'].forEach(function(i){var e=document.getElementById(i);if(e)e.remove();})");
                tabs::run_js(&v, &crate::unlock_core::show_js(&found));
            }
        }
    });
}
