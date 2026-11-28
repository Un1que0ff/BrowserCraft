// Google Translate:
//  * right-click selected text -> "Translate": opens Google Translate with it;
//  * ≡ -> Translate page: the page is translated where it is, keeping its look,
//    links and your login - no reload (../src/translate_core.rs).
// Into the interface language (Settings -> Appearance -> Language).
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

/// ≡ -> Translate page (again: back to the original). In place, no reload.
pub fn page() {
    let r = app::with(|s| s.active_tab().and_then(|t| Some((t.view.clone()?, t.url.clone())))).flatten();
    let Some((view, url)) = r else { return };
    if !util::is_web_url(&url) {
        return;
    }
    tabs::run_js(&view, &crate::translate_core::PAGE_JS.replace("__TL__", target()));
}

/// `suppa-translate:{...}` from a page: its texts go to Google (background).
pub fn on_message(id: u32, json: &str) {
    crate::translate_core::request(id, json, get, wake);
}

fn get(url: &str) -> Result<String, String> {
    let out = std::process::Command::new("curl").args(["-fsSL", "--max-time", "20"]).arg(url).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("Google Translate did not answer ({})", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn wake() {
    gtk::glib::MainContext::default().invoke(on_done);
}

fn on_done() {
    for (id, batch, list) in crate::translate_core::take_done() {
        if crate::translate_core::should_warn(&list) {
            crate::popup::message(crate::translate_core::FAILED);
        }
        let view = app::with(|s| s.tab(id).and_then(|t| t.view.clone())).flatten();
        if let Some(v) = view {
            tabs::run_js(&v, &crate::translate_core::apply_js(batch, &list));
        }
    }
}
