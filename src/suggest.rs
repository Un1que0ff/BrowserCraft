// Address bar suggestions while you type, shared by Windows and Linux:
//  * autofill: "git" -> "github.com", from the sites you visit most;
//  * a list under the address bar (BrowserCraft's menu window in its theme,
//    shown without taking the keyboard): open tabs ("Switch to tab"), pages
//    from your history, and search suggestions from your search engine
//    (Settings -> Start and search -> Search suggestions; they send what you
//    type to the search engine while you type).
// The bar (scripts/ui.js) sends what you type and the arrow keys / Enter;
// ui.rs passes them here.
use std::cell::RefCell;
use std::sync::Mutex;

use crate::app;
use crate::i18n::tr;
use crate::popup::{self, Item};

#[derive(Clone)]
enum Target {
    Tab(u32),
    Url(String),
    Search(String),
}

#[derive(Clone)]
struct Row {
    target: Target,
    label: String,
    /// The text the address bar shows when this row is chosen with the arrow keys.
    fill: String,
    side: String,
    icon: String,
    glyph: &'static str,
}

#[derive(Default)]
struct State {
    seq: u64,
    typed: String,
    rows: Vec<Row>,
    sel: Option<usize>,
    anchor: Option<popup::Point>,
    width: f64,
}

thread_local! {
    static S: RefCell<State> = RefCell::new(State::default());
}

/// Search suggestions fetched in the background: (sequence number, words).
static FETCHED: Mutex<Vec<(u64, Vec<String>)>> = Mutex::new(Vec::new());
/// The newest typing: a request waits a moment and is only sent if no newer one came.
static LATEST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The search engine's suggestion address for `q` (all four answer ["q", [...]]).
fn suggest_url(search_base: &str, q: &str) -> String {
    let q = crate::util::url_encode(q);
    if search_base.contains("duckduckgo.com") {
        format!("https://duckduckgo.com/ac/?type=list&q={q}")
    } else if search_base.contains("bing.com") {
        format!("https://api.bing.com/osjson.aspx?query={q}")
    } else if search_base.contains("search.brave.com") {
        format!("https://search.brave.com/api/suggest?q={q}")
    } else {
        format!("https://suggestqueries.google.com/complete/search?client=firefox&ie=utf-8&oe=utf-8&q={q}")
    }
}

/// The words of a suggestion answer (["q", ["a", "b"]]), at most `n`.
fn parse_suggestions(json: &str, n: usize) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(json)
        .ok()
        .and_then(|v| v.get(1).and_then(|a| a.as_array()).cloned())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).filter(|s| !s.trim().is_empty()).take(n).collect())
        .unwrap_or_default()
}

/// The part of an address people type: no scheme, no "www.".
fn bare(url: &str) -> &str {
    let u = url.split_once("://").map(|x| x.1).unwrap_or(url);
    u.strip_prefix("www.").unwrap_or(u)
}

/// Autofill: the address you most likely mean by `typed` (it starts the same),
/// from the sites you visit most, e.g. "git" -> "github.com".
fn autofill(typed: &str, sites: &[(String, u32)]) -> Option<String> {
    let t = typed.to_lowercase();
    if t.len() < 2 || t.contains(' ') || t.contains("://") {
        return None;
    }
    sites
        .iter()
        .filter(|(host, _)| host.starts_with(&t) && host.len() > t.len())
        .max_by_key(|(_, n)| *n)
        .map(|(h, _)| typed.to_string() + &h[t.len()..])
}

/// How well a history page matches the typed words (None: a word is missing).
fn score(words: &[String], url: &str, title: &str) -> Option<u32> {
    let u = bare(url).to_lowercase();
    let t = title.to_lowercase();
    let mut total = 0;
    for w in words {
        total += if u.starts_with(w.as_str()) {
            6
        } else if t.starts_with(w.as_str()) || t.contains(&format!(" {w}")) {
            4
        } else if u.contains(&format!(".{w}")) || u.contains(&format!("/{w}")) {
            3
        } else if t.contains(w.as_str()) || u.contains(w.as_str()) {
            1
        } else {
            return None;
        };
    }
    Some(total)
}

fn local_rows(typed: &str) -> (Vec<Row>, Option<String>) {
    let words: Vec<String> = typed.to_lowercase().split_whitespace().map(str::to_string).collect();
    let mut rows = Vec::new();
    if words.is_empty() {
        return (rows, None);
    }
    // Open tabs (not the one you are in).
    let tabs = app::with(|s| {
        let active = s.active_tab().map(|t| t.id);
        s.tabs.iter().filter(|t| Some(t.id) != active && !t.url.is_empty()).map(|t| (t.id, t.title.clone(), t.url.clone(), t.favicon.clone())).collect::<Vec<_>>()
    })
    .unwrap_or_default();
    let mut tab_rows: Vec<(u32, Row)> = tabs
        .into_iter()
        .filter_map(|(id, title, url, icon)| {
            let sc = score(&words, &url, &title)?;
            let icon = if icon.is_empty() { crate::history::icon_for(&url).unwrap_or_default() } else { icon };
            let label = if title.is_empty() { url.clone() } else { title };
            Some((sc, Row { target: Target::Tab(id), label, fill: url, side: tr("Switch to tab"), icon, glyph: "grid" }))
        })
        .collect();
    tab_rows.sort_by(|a, b| b.0.cmp(&a.0));
    let open: Vec<String> = tab_rows.iter().map(|(_, r)| r.fill.clone()).collect();
    rows.extend(tab_rows.into_iter().take(2).map(|x| x.1));

    // History: the best matches, each address once, often-visited first among equals.
    let page = crate::history::list_json(&words[0], 0, 400);
    let mut seen = std::collections::HashMap::<String, (u32, u32, String, String)>::new();
    let mut sites = std::collections::HashMap::<String, u32>::new();
    for v in page["items"].as_array().cloned().unwrap_or_default() {
        let url = v["url"].as_str().unwrap_or("").to_string();
        let title = v["title"].as_str().unwrap_or("").to_string();
        if url.is_empty() {
            continue;
        }
        // Every visit counts for autofill, also of pages open in a tab now.
        let host = bare(&url).split(['/', '?', '#']).next().unwrap_or("").to_lowercase();
        *sites.entry(host).or_default() += 1;
        if open.contains(&url) {
            continue;
        }
        let Some(sc) = score(&words, &url, &title) else { continue };
        let e = seen.entry(url.clone()).or_insert((sc, 0, title, v["icon"].as_str().unwrap_or("").to_string()));
        e.1 += 1;
    }
    let mut hist: Vec<(String, (u32, u32, String, String))> = seen.into_iter().collect();
    hist.sort_by(|a, b| (b.1 .0, b.1 .1).cmp(&(a.1 .0, a.1 .1)).then(a.0.cmp(&b.0)));
    for (url, (_, _, title, icon)) in hist.into_iter().take(5) {
        let label = if title.is_empty() { url.clone() } else { title };
        rows.push(Row { target: Target::Url(url.clone()), label, side: bare(&url).split(['/', '?', '#']).next().unwrap_or("").to_string(), fill: url, icon, glyph: "history" });
    }
    let sites: Vec<(String, u32)> = sites.into_iter().collect();
    (rows, autofill(typed, &sites))
}

fn search_row(q: &str) -> Row {
    Row { target: Target::Search(q.to_string()), label: q.to_string(), fill: q.to_string(), side: String::new(), icon: String::new(), glyph: "search" }
}

/// You typed in the address bar. `anchor` / `width`: under the bar, its width
/// in CSS px. Returns the autofill text for the bar (or None).
pub fn on_type(typed: &str, seq: u64, anchor: popup::Point, width: f64, get: fn(&str) -> Result<String, String>, wake: fn()) -> Option<String> {
    let typed_t = typed.trim().to_string();
    if typed_t.is_empty() {
        hide();
        return None;
    }
    let (mut rows, fill) = local_rows(&typed_t);
    // The first row: search for what you typed (or go to it, if it is an address).
    let first = if typed_t.contains("://") || (typed_t.contains('.') && !typed_t.contains(' ')) {
        Row { target: Target::Url(typed_t.clone()), label: typed_t.clone(), fill: typed_t.clone(), side: String::new(), icon: String::new(), glyph: "globe" }
    } else {
        search_row(&typed_t)
    };
    rows.insert(0, first);
    S.with(|s| {
        let mut s = s.borrow_mut();
        s.seq = seq;
        s.typed = typed_t.clone();
        s.rows = rows;
        s.sel = None;
        s.anchor = Some(anchor);
        s.width = width;
    });
    show();
    // Search suggestions from the search engine (in the background).
    let (on, base) = app::with(|s| (s.settings.search_suggestions, s.settings.search_base().to_string())).unwrap_or((false, String::new()));
    if on && !typed_t.contains("://") {
        let url = suggest_url(&base, &typed_t);
        LATEST.store(seq, std::sync::atomic::Ordering::SeqCst);
        std::thread::spawn(move || {
            // Typing fast: only the last word goes out.
            std::thread::sleep(std::time::Duration::from_millis(120));
            if LATEST.load(std::sync::atomic::Ordering::SeqCst) != seq {
                return;
            }
            if let Ok(json) = get(&url) {
                FETCHED.lock().unwrap_or_else(|e| e.into_inner()).push((seq, parse_suggestions(&json, 5)));
                wake();
            }
        });
    }
    fill
}

/// UI thread: search suggestions arrived (only the newest typing counts).
pub fn on_fetched() {
    let list = std::mem::take(&mut *FETCHED.lock().unwrap_or_else(|e| e.into_inner()));
    let Some((seq, words)) = list.into_iter().last() else { return };
    let ok = S.with(|s| {
        let mut s = s.borrow_mut();
        if s.seq != seq || s.rows.is_empty() {
            return false;
        }
        let typed = s.typed.to_lowercase();
        for w in words {
            if w.to_lowercase() == typed || s.rows.iter().any(|r| matches!(&r.target, Target::Search(q) if q.eq_ignore_ascii_case(&w))) {
                continue;
            }
            s.rows.push(search_row(&w));
        }
        true
    });
    if ok && popup::open_key() == popup::PASSIVE {
        show();
    }
}

fn show() {
    let (rows, sel, anchor, width) = S.with(|s| {
        let s = s.borrow();
        (s.rows.clone(), s.sel, s.anchor, s.width)
    });
    let Some(anchor) = anchor else { return };
    let mut items: Vec<Item> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let it = Item::new(i as i64 + 1, r.label.clone()).key(&r.side);
            if r.icon.is_empty() { it.glyph(r.glyph) } else { it.icon(&r.icon) }
        })
        .collect();
    // The list as wide as the address bar; `sel`: the row chosen with the arrow keys.
    if let Some(first) = items.first_mut() {
        first.extra = serde_json::json!({ "minw": width, "suggest": true, "sel": sel.map(|i| i as i64).unwrap_or(-1) });
    }
    popup::show(popup::PASSIVE, items, anchor, false, |pick| {
        if let Some(n) = pick.filter(|n| *n >= 1) {
            let row = S.with(|s| s.borrow().rows.get(n as usize - 1).cloned());
            if let Some(r) = row {
                app::later(move || go(r.target));
            }
        }
    });
}

/// Arrow key in the address bar: the next / previous row. Returns the text the
/// bar shows for it (what you typed when back above the first row).
pub fn on_move(d: i32) -> Option<String> {
    let r = S.with(|s| {
        let mut s = s.borrow_mut();
        if s.rows.is_empty() {
            return None;
        }
        let n = s.rows.len() as i32;
        let next = match s.sel {
            None if d > 0 => Some(0),
            None => Some(n - 1),
            Some(i) => {
                let j = i as i32 + d;
                if j < 0 || j >= n { None } else { Some(j) }
            }
        };
        s.sel = next.map(|j| j as usize);
        Some(s.sel.map(|i| s.rows[i].fill.clone()).unwrap_or_else(|| s.typed.clone()))
    });
    if r.is_some() {
        popup::send(serde_json::json!({ "type": "select_row", "i": S.with(|s| s.borrow().sel.map(|i| i as i64).unwrap_or(-1)) }).to_string());
    }
    r
}

/// Enter in the address bar: true when a chosen row was opened (else the bar
/// navigates to its text as before).
pub fn on_enter(text: &str) -> bool {
    let row = S.with(|s| {
        let s = s.borrow();
        s.sel.and_then(|i| s.rows.get(i).cloned()).filter(|r| r.fill == text.trim())
    });
    hide();
    match row {
        Some(r) => {
            go(r.target);
            true
        }
        None => false,
    }
}

/// The list closes (Esc, the bar lost the keyboard, a page opened).
pub fn hide() {
    let had = S.with(|s| {
        let mut s = s.borrow_mut();
        s.seq += 1;
        s.sel = None;
        !std::mem::take(&mut s.rows).is_empty()
    });
    if had && popup::open_key() == popup::PASSIVE {
        popup::close();
    }
}

fn go(t: Target) {
    match t {
        Target::Tab(id) => {
            if let Some(i) = app::with(|s| s.tab_index(id)).flatten() {
                crate::tabs::activate(i);
            }
        }
        Target::Url(u) | Target::Search(u) => crate::tabs::navigate_active(&u),
    }
}

/// The start page's search box (newtab.html) uses the same suggestions:
/// {cmd: "suggest" | "suggest_move" | "suggest_hide" | "go", ...}. `anchor`:
/// under the box on the screen. `reply` answers the page. True when handled.
pub fn on_page_message(
    v: &serde_json::Value,
    anchor: popup::Point,
    reply: &dyn Fn(serde_json::Value),
    get: fn(&str) -> Result<String, String>,
    wake: fn(),
) -> bool {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let n = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
    match s("cmd").as_str() {
        "suggest" => {
            let seq = n("seq") as u64;
            let fill = on_type(&s("text"), seq, anchor, n("w"), get, wake);
            let deleting = v.get("noFill").and_then(|x| x.as_bool()).unwrap_or(false);
            if let Some(text) = fill.filter(|_| !deleting) {
                reply(serde_json::json!({ "type": "autofill", "text": text, "seq": seq }));
            }
        }
        "suggest_move" => {
            if let Some(text) = on_move(n("d") as i32) {
                reply(serde_json::json!({ "type": "addr_text", "text": text }));
            }
        }
        "suggest_hide" => hide(),
        // Enter: a chosen row, else the text (an address opens, anything else is searched).
        "go" => {
            let text = s("text");
            if !on_enter(&text) && !text.trim().is_empty() {
                let t = text.clone();
                app::later(move || crate::tabs::navigate_active(&t));
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestion_answers() {
        assert_eq!(parse_suggestions(r#"["rust",["rust lang","rust book","",42]]"#, 5), ["rust lang", "rust book"]);
        assert!(parse_suggestions("<html>", 5).is_empty());
        assert!(suggest_url("https://duckduckgo.com/", "a b").starts_with("https://duckduckgo.com/ac/?type=list&q=a"));
        assert!(suggest_url("https://www.google.com/search", "x").starts_with("https://suggestqueries.google.com/"));
    }

    #[test]
    fn autofill_and_ranking() {
        let sites = vec![("github.com".to_string(), 30), ("gitlab.com".to_string(), 3), ("google.com".to_string(), 50)];
        assert_eq!(autofill("git", &sites).as_deref(), Some("github.com"));
        assert_eq!(autofill("Git", &sites).as_deref(), Some("Github.com")); // what you typed stays as typed
        assert_eq!(autofill("g", &sites), None); // too short to guess
        assert_eq!(autofill("rust lang", &sites), None);
        let w = |q: &str| q.split_whitespace().map(str::to_string).collect::<Vec<_>>();
        assert!(score(&w("git"), "https://github.com/x", "Code") > score(&w("git"), "https://news.test/git-tips", "Tips"));
        assert_eq!(score(&w("rust python"), "https://rust-lang.org/", "Rust"), None);
    }
}
