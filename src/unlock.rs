// Settings -> Start and search -> Unlock Google search results (off by default):
// Windows glue for unlock_core.rs and scripts/unlocked.js.
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::HSTRING;

use crate::{app, util};

fn exec(wv: &ICoreWebView2, js: &str) {
    unsafe {
        let _ = wv.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
    }
}

/// `suppa-unlock-hello` from a Google result page: go, if the setting is on.
pub fn on_hello(wv: &ICoreWebView2, url: &str) {
    let on = app::with(|s| s.settings.google_unlocked).unwrap_or(false);
    if on && crate::unlock_core::is_google(url) {
        exec(wv, "window.__bcUnlock && window.__bcUnlock()");
    }
}

/// `suppa-unlock:{...}`: the Lumen notices of that page are read in the background.
pub fn on_notices(id: u32, url: &str, json: &str) {
    if app::with(|s| s.settings.google_unlocked).unwrap_or(false) {
        crate::unlock_core::request(id, url, json, get, wake);
    }
}

fn get(url: &str) -> Result<String, String> {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    }
    let tmp = util::data_dir().join(format!("lumen-{}-{n}.html", std::process::id()));
    let r = util::download(url, &tmp).and_then(|_| std::fs::read(&tmp).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&tmp);
    r.map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn wake() {
    util::post(app::hwnd(), crate::app::WM_APP_COMMAND, crate::app::CMD_UNLOCK_DONE as usize, 0);
}

/// CMD_UNLOCK_DONE: the sites go into their pages.
pub fn on_done() {
    for (id, found) in crate::unlock_core::take_done() {
        let wv = app::with(|s| s.tab(id).and_then(|t| t.webview.clone())).flatten();
        if let Some(wv) = wv {
            exec(&wv, &crate::unlock_core::show_js(&found));
        }
    }
}
