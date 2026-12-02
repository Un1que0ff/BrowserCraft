// Settings -> Start and search -> Unlock Google search results (off by default):
// Linux glue for ../src/unlock_core.rs and scripts/unlocked.js.
use webkit2gtk::WebView;

use crate::{app, tabs};

/// `suppa-unlock-hello` from a Google result page: go, if the setting is on.
pub fn on_hello(view: &WebView, url: &str) {
    let on = app::with(|s| s.settings.google_unlocked).unwrap_or(false);
    if on && crate::unlock_core::is_google(url) {
        tabs::run_js(view, "window.__bcUnlock && window.__bcUnlock()");
    }
}

/// `suppa-unlock:{...}`: the Lumen notices of that page are read in the background.
pub fn on_notices(id: u32, url: &str, json: &str) {
    if app::with(|s| s.settings.google_unlocked).unwrap_or(false) {
        crate::unlock_core::request(id, url, json, get, wake);
    }
}

fn get(url: &str) -> Result<String, String> {
    let out = std::process::Command::new("curl").args(["-fsSL", "--max-time", "20"]).arg(url).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("{url}: {}", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn wake() {
    gtk::glib::MainContext::default().invoke(on_done);
}

fn on_done() {
    for (id, sites) in crate::unlock_core::take_done() {
        let view = app::with(|s| s.tab(id).and_then(|t| t.view.clone())).flatten();
        if let Some(v) = view {
            tabs::run_js(&v, &crate::unlock_core::show_js(&sites));
        }
    }
}
