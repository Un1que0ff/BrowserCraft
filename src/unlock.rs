// Settings -> Start and search -> Unlock Google search results (off by default):
// Windows glue for unlock_core.rs and scripts/unlocked.js.
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::{HSTRING, Interface};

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

/// `suppa-unlock:{...}`: the Lumen notices of that page are read in the
/// background, with the tab's own lumendatabase.org cookies and User-Agent
/// (Lumen's pass of its bot check, once you passed it in a tab).
pub fn on_notices(id: u32, url: &str, json: &str) {
    if !app::with(|s| s.settings.google_unlocked).unwrap_or(false) {
        return;
    }
    let notices = crate::unlock_core::notices_of(url, json);
    if notices.is_empty() {
        return;
    }
    let Some(wv) = app::with(|s| s.tab(id).and_then(|t| t.webview.clone())).flatten() else { return };
    let user_agent = unsafe {
        wv.Settings()
            .ok()
            .and_then(|st| st.cast::<ICoreWebView2Settings2>().ok())
            .map(|st2| {
                let mut p = windows::core::PWSTR::null();
                let _ = st2.UserAgent(&mut p);
                util::take_pwstr(p)
            })
            .unwrap_or_default()
    };
    let user_agent = crate::unlock_core::clean_user_agent(&user_agent);
    let go = move |cookie: String| {
        let with = crate::unlock_core::Fetch { cookie, user_agent };
        crate::unlock_core::request(id, notices, with, get, wake);
    };
    let Some(cm) = (unsafe { wv.cast::<ICoreWebView2_2>().ok().and_then(|w| w.CookieManager().ok()) }) else {
        go(String::new());
        return;
    };
    // The callback may never come (the tab closed): `go` is shared so it runs at most once.
    let go = std::rc::Rc::new(std::cell::RefCell::new(Some(go)));
    let go2 = go.clone();
    let handler = webview2_com::GetCookiesCompletedHandler::create(Box::new(move |_, list| {
        let mut pairs = Vec::new();
        if let Some(list) = list {
            unsafe {
                let mut n = 0u32;
                let _ = list.Count(&mut n);
                for i in 0..n {
                    if let Ok(c) = list.GetValueAtIndex(i) {
                        let mut name = windows::core::PWSTR::null();
                        let mut value = windows::core::PWSTR::null();
                        let _ = c.Name(&mut name);
                        let _ = c.Value(&mut value);
                        pairs.push((util::take_pwstr(name), util::take_pwstr(value)));
                    }
                }
            }
        }
        if let Some(f) = go2.borrow_mut().take() {
            f(crate::unlock_core::cookie_header(&pairs));
        }
        Ok(())
    }));
    let asked = unsafe { cm.GetCookies(&HSTRING::from(crate::unlock_core::LUMEN), &handler) };
    if asked.is_err() {
        if let Some(f) = go.borrow_mut().take() {
            f(String::new());
        }
    }
}

fn get(url: &str, with: &crate::unlock_core::Fetch) -> Result<String, String> {
    let headers = if with.cookie.is_empty() { String::new() } else { format!("Cookie: {}\r\n", with.cookie) };
    util::get_text(url, &with.user_agent, &headers)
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
