// Google Translate:
//  * right-click selected text -> "Translate": opens Google Translate with it;
//  * ≡ -> Translate page: the page is translated where it is, keeping its look,
//    links and your login - no reload (translate_core.rs). Again: the original.
// Into the interface language (Settings -> Appearance -> Language).
use windows::core::HSTRING;

use webview2_com::Microsoft::Web::WebView2::Win32::*;

use crate::{app, tabs, util};

/// Google's code for the interface language.
fn target() -> &'static str {
    match crate::i18n::lang() {
        "ru" => "ru",
        "de" => "de",
        "es" => "es",
        "zh" => "zh-CN",
        _ => "en",
    }
}

/// Right-click -> Translate: the selected text in Google Translate (new tab).
pub fn selection(text: &str) {
    let text: String = text.trim().chars().take(4500).collect();
    if text.is_empty() {
        return;
    }
    let url = format!("https://translate.google.com/?sl=auto&tl={}&op=translate&text={}", target(), util::url_encode(&text));
    tabs::new_tab(Some(url), true);
}

/// ≡ -> Translate page (again: back to the original).
pub fn page() {
    let r = app::with(|s| s.active_tab().and_then(|t| Some((t.webview.clone()?, t.url.clone())))).flatten();
    let Some((wv, url)) = r else { return };
    if !util::is_web_url(&url) {
        return;
    }
    let js = crate::translate_core::PAGE_JS.replace("__TL__", target());
    unsafe {
        let _ = wv.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
    }
}

/// `suppa-translate:{...}` from a page: its texts go to Google (background).
pub fn on_message(id: u32, json: &str) {
    crate::translate_core::request(id, json, get, wake);
}

fn get(url: &str) -> Result<String, String> {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    unsafe {
        // The download uses COM (this is a background thread); harmless when already on.
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    }
    let tmp = util::data_dir().join(format!("translate-{}-{n}.json", std::process::id()));
    let r = util::download(url, &tmp).and_then(|_| std::fs::read_to_string(&tmp).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&tmp);
    r
}

fn wake() {
    util::post(app::hwnd(), crate::app::WM_APP_COMMAND, crate::app::CMD_TRANSLATE_DONE as usize, 0);
}

/// CMD_TRANSLATE_DONE: translations go into their pages.
pub fn on_done() {
    for (id, batch, list) in crate::translate_core::take_done() {
        if crate::translate_core::should_warn(&list) {
            crate::popup::message(crate::translate_core::FAILED);
        }
        let wv = app::with(|s| s.tab(id).and_then(|t| t.webview.clone())).flatten();
        if let Some(wv) = wv {
            let js = crate::translate_core::apply_js(batch, &list);
            unsafe {
                let _ = wv.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
            }
        }
    }
}
