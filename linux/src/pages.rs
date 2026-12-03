// BrowserCraft's own pages besides Settings: History (browsercraft://history/ =
// scripts/history.html), Downloads (browsercraft://downloads/ = scripts/downloads.html)
// and the start page (browsercraft://newtab/: most-used shortcuts from the history).
use webkit2gtk::WebView;

use crate::{app, tabs};

pub const HISTORY_URL: &str = "browsercraft://history/";
pub const DOWNLOADS_URL: &str = "browsercraft://downloads/";

/// host -> page file in the scripts folder.
pub fn file_for(host: &str) -> Option<&'static str> {
    match host {
        "settings" => Some("settings.html"),
        "newtab" => Some("newtab.html"),
        "history" => Some("history.html"),
        "downloads" => Some("downloads.html"),
        "pdf" => Some("pdf.html"),
        _ => None,
    }
}

fn reply(view: &WebView, v: &serde_json::Value) {
    tabs::run_js(view, &format!("window.__suppaRecv && window.__suppaRecv({v})"));
}

/// A message from one of these pages (`host` = "history", "downloads", "newtab").
pub fn on_message(view: &WebView, host: &str, json: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let n = |k: &str| v.get(k).and_then(|x| x.as_i64()).unwrap_or(0);
    // The start page's search box: suggestions as in the address bar.
    if host == "newtab" {
        let f = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
        let at = page_to_screen(view, f("x"), f("y"));
        let w = view.clone();
        let answer = move |m: serde_json::Value| reply(&w, &m);
        if crate::suggest::on_page_message(&v, at, &answer, |u| crate::util::get_text(u, "", ""), crate::ui::suggest_wake) {
            return;
        }
    }
    match (host, s("cmd").as_str()) {
        // Theme and colours, the same message the Settings page gets.
        (_, "get") => crate::settings_page::send_state(view),
        ("history", "list") => reply(view, &crate::history::list_json(&s("q"), n("offset") as usize, 200)),
        ("history", "delete") => {
            let list: Vec<(i64, String)> = v["items"]
                .as_array()
                .map(|a| a.iter().map(|x| (x["t"].as_i64().unwrap_or(0), x["url"].as_str().unwrap_or("").to_string())).collect())
                .unwrap_or_default();
            crate::history::delete(&list);
            reply(view, &serde_json::json!({ "type": "hist_changed" }));
        }
        ("history", "clear") => {
            let since = n("since");
            let view = view.clone();
            let what = if since > 0 { "Delete the history of the last hour?" } else { "Delete all history?" };
            app::later(move || {
                crate::popup::confirm(what, "Pages you visited are removed from BrowserCraft's history and the start page shortcuts.", "Delete", "Cancel", move |yes| {
                    if yes {
                        crate::history::clear(since);
                        reply(&view, &serde_json::json!({ "type": "hist_changed" }));
                    }
                });
            });
        }
        ("downloads", "list") => reply(view, &crate::downloads::list_json()),
        ("downloads", "dl") => {
            let op = s("op");
            let id = n("id") as u64;
            app::later(move || crate::downloads::on_page(&op, id));
        }
        ("pdf", "pdf_save") => {
            let (id, name) = (s("id"), s("name"));
            app::later(move || crate::pdf::save(&id, &name));
        }
        ("newtab", "hide_site") => crate::history::hide_site(&s("host")),
        _ => {}
    }
}

/// Sends a message to every open tab showing browsercraft://`host`/.
pub fn broadcast(host: &str, v: &serde_json::Value) {
    let prefix = format!("browsercraft://{host}/");
    let views = app::with(|s| s.tabs.iter().filter(|t| t.url.starts_with(&prefix)).filter_map(|t| t.view.clone()).collect::<Vec<_>>())
        .unwrap_or_default();
    for w in &views {
        reply(w, v);
    }
}

/// The start page: search engine, version, colours and most-used sites filled in.
pub fn newtab_html(template: &str) -> String {
    let search = app::with(|s| s.settings.search_base().to_string()).unwrap_or_else(|| crate::settings::SEARCH_ENGINES[0].1.to_string());
    template
        .replace("{{SEARCH}}", &search)
        .replace("{{VERSION}}", env!("CARGO_PKG_VERSION"))
        .replace("{{THEME}}", &theme_css())
        .replace("{{SHORTCUTS}}", &crate::history::most_used(8).to_string().replace("</", "<\\/"))
}

/// The interface colours (theme, custom colours, accent) for the start page.
fn theme_css() -> String {
    app::with(|s| {
        let st = &s.settings;
        let c = st.colors();
        let get = |n: &str, d: &str| c.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).unwrap_or_else(|| d.to_string());
        let (bg, fg, field, border) = if st.dark {
            (get("bg", "#161616"), get("fg", "#ececec"), get("field", "#272727"), get("border", "#383838"))
        } else {
            (get("bg", "#f2f2f2"), get("fg", "#1c1c1c"), get("field", "#ffffff"), get("border", "#d0d0d0"))
        };
        let a = crate::ui::accent_for_bar(st);
        let ok = |v: &str| v.starts_with('#') && v.len() <= 9 && v[1..].chars().all(|ch| ch.is_ascii_hexdigit());
        if ![&bg, &fg, &field, &border, &a].iter().all(|v| ok(v)) {
            return String::new();
        }
        format!(
            ":root{{--theme:{theme}}}body{{background:{bg};color:{fg}}}h1 span{{color:{a}}}input{{background:{field};border-color:{border}}}input:focus{{border-color:{a}}}",
            theme = if st.dark { "dark" } else { "light" },
        )
    })
    .unwrap_or_default()
}

/// Is this one of BrowserCraft's own pages that may talk to it?
pub fn host_of_page(url: &str) -> Option<String> {
    let rest = url.strip_prefix("browsercraft://")?;
    let host = rest.split('/').next().unwrap_or("");
    file_for(host).map(|_| host.to_string())
}

/// A point in a page (CSS px) -> the screen.
fn page_to_screen(view: &WebView, x: f64, y: f64) -> crate::popup::POINT {
    use gtk::prelude::*;
    use webkit2gtk::WebViewExt;
    let Some(gw) = view.window() else { return Default::default() };
    let (_, ox, oy) = gw.origin();
    let a = view.allocation();
    let (ox, oy) = if view.has_window() { (ox, oy) } else { (ox + a.x(), oy + a.y()) };
    let z = view.zoom_level();
    crate::popup::POINT { x: ox + (x * z) as i32, y: oy + (y * z) as i32 }
}
