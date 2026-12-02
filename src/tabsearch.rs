// Tab search (Ctrl+Shift+A, ≡ -> Search tabs and history): one box that finds
// open tabs, recently closed tabs and pages from the history, as you type.
// BrowserCraft does the searching and ranking here; the popup (scripts/menu.html,
// card kind "tabsearch") only draws the results it gets and sends what you
// type ({q}). Each result has a number, and picking it comes back here.
// Shared by the Windows and Linux versions.
use std::cell::RefCell;

use crate::app;
use crate::i18n::tr;
use crate::popup::{self, Item};

/// How many history pages are searched (newest first, one per address).
const HISTORY: usize = 2000;

enum Target {
    Tab(u32),
    Closed(usize, String),
    Url(String),
}

/// One thing that can be found: an open tab, a closed tab or a history page.
struct Entry {
    group: usize, // 0 open tabs, 1 recently closed, 2 history
    title: String,
    url: String,
    icon: String,
    time: i64,
    current: bool,
    incognito: bool,
    target: Target,
}

thread_local! {
    /// What the open tab search looks through (gathered when it opens).
    static ENTRIES: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}

const GROUPS: [&str; 3] = ["tabs", "closed", "hist"];

fn gather() -> Vec<Entry> {
    let mut out = Vec::new();
    let (tabs, closed) = app::with(|s| {
        let active = s.active_tab().map(|t| t.id);
        let tabs: Vec<(u32, String, String, String, bool, bool)> =
            s.tabs.iter().map(|t| (t.id, t.title.clone(), t.url.clone(), t.favicon.clone(), t.incognito, Some(t.id) == active)).collect();
        let closed: Vec<(usize, String)> = s.closed.iter().enumerate().rev().map(|(i, (u, _))| (i, u.clone())).collect();
        (tabs, closed)
    })
    .unwrap_or_default();
    let mut open_urls = std::collections::HashSet::new();
    for (id, title, url, icon, incognito, current) in tabs {
        open_urls.insert(url.clone());
        let icon = if icon.is_empty() { crate::history::icon_for(&url).unwrap_or_default() } else { icon };
        out.push(Entry { group: 0, title, url, icon, time: 0, current, incognito, target: Target::Tab(id) });
    }
    for (i, url) in closed.into_iter().take(25) {
        if url.is_empty() {
            continue;
        }
        let icon = crate::history::icon_for(&url).unwrap_or_default();
        out.push(Entry { group: 1, title: history_title(&url), url: url.clone(), icon, time: 0, current: false, incognito: false, target: Target::Closed(i, url) });
    }
    let mut seen = std::collections::HashSet::new();
    let page = crate::history::list_json("", 0, HISTORY * 3);
    for v in page["items"].as_array().cloned().unwrap_or_default() {
        let url = v["url"].as_str().unwrap_or("").to_string();
        if url.is_empty() || open_urls.contains(&url) || !seen.insert(url.clone()) {
            continue;
        }
        let (title, icon) = (v["title"].as_str().unwrap_or("").to_string(), v["icon"].as_str().unwrap_or("").to_string());
        out.push(Entry { group: 2, title, url: url.clone(), icon, time: v["t"].as_i64().unwrap_or(0), current: false, incognito: false, target: Target::Url(url) });
        if seen.len() >= HISTORY {
            break;
        }
    }
    out
}

/// How well `e` matches the typed words (None: not every word is in it).
/// A word at the start of the title or of a word in it counts most, then in
/// the site's name, then anywhere in the address.
fn score(e: &Entry, words: &[String]) -> Option<u32> {
    let title = e.title.to_lowercase();
    let url = e.url.to_lowercase();
    let host = url.split("://").nth(1).unwrap_or(&url).split(['/', '?', '#']).next().unwrap_or("").trim_start_matches("www.").to_string();
    let mut total = 0;
    for w in words {
        total += if title.starts_with(w.as_str()) || title.contains(&format!(" {w}")) {
            4
        } else if host.starts_with(w.as_str()) || host.contains(&format!(".{w}")) {
            3
        } else if title.contains(w.as_str()) || host.contains(w.as_str()) {
            2
        } else if url.contains(w.as_str()) {
            1
        } else {
            return None;
        };
    }
    Some(total)
}

/// The results for `query`: per group, best matches first (as they are without typing).
fn results(query: &str) -> serde_json::Value {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(str::to_string).collect();
    let typed = !words.is_empty();
    ENTRIES.with(|list| {
        let list = list.borrow();
        let mut groups = serde_json::Map::new();
        for (g, name) in GROUPS.iter().enumerate() {
            let max = match g {
                0 => usize::MAX,
                1 => if typed { usize::MAX } else { 10 },
                _ => if typed { 80 } else { 30 },
            };
            let mut found: Vec<(u32, usize)> =
                list.iter().enumerate().filter(|(_, e)| e.group == g).filter_map(|(n, e)| score(e, &words).map(|s| (s, n))).collect();
            if typed {
                found.sort_by(|a, b| b.0.cmp(&a.0)); // stable: equal scores keep their order
            }
            let rows: Vec<serde_json::Value> = found
                .into_iter()
                .take(max)
                .map(|(_, n)| {
                    let e = &list[n];
                    serde_json::json!({ "n": n + 1, "t": e.title, "u": e.url, "i": e.icon, "time": e.time, "cur": e.current, "inc": e.incognito })
                })
                .collect();
            groups.insert(name.to_string(), rows.into());
        }
        serde_json::Value::Object(groups)
    })
}

pub fn show() {
    let entries = gather();
    ENTRIES.with(|l| *l.borrow_mut() = entries);
    let mut data = results("");
    data["kind"] = "tabsearch".into();
    data["text"] = serde_json::json!({
        "placeholder": tr("Search open tabs, closed tabs and history"),
        "tabs": tr("Open tabs"),
        "closed": tr("Recently closed"),
        "hist": tr("History"),
        "none": tr("Nothing found"),
        "current": tr("This tab"),
        "newtab": tr("New Tab"),
        "incognito": tr("Incognito"),
    });
    popup::show_cards(
        "dialog-tabsearch",
        vec![Item::card(data)],
        Default::default(),
        false,
        move |pick| {
            let picked = pick.filter(|n| *n >= 1).map(|n| n as usize - 1);
            let target = ENTRIES.with(|l| {
                let mut l = l.borrow_mut();
                let t = picked.filter(|n| *n < l.len()).map(|n| l.swap_remove(n).target);
                l.clear();
                t
            });
            if let Some(t) = target {
                app::later(move || go(t));
            }
        },
        // Typing: {q} -> the matching results.
        |v| {
            let q = v.get("q").and_then(|q| q.as_str()).unwrap_or("");
            let mut r = results(q);
            r["type"] = "tsresults".into();
            r["q"] = q.into();
            popup::send(r.to_string());
        },
    );
}

fn go(t: Target) {
    match t {
        Target::Tab(id) => {
            if let Some(idx) = app::with(|s| s.tab_index(id)).flatten() {
                crate::tabs::activate(idx);
            }
        }
        Target::Closed(i, url) => {
            // Taken off the closed list, as Ctrl+Shift+T would.
            app::with(|s| {
                if s.closed.get(i).map(|(u, _)| u == &url).unwrap_or(false) {
                    s.closed.remove(i);
                }
            });
            crate::tabs::new_tab(Some(url), true);
        }
        Target::Url(url) => {
            crate::tabs::new_tab(Some(url), true);
        }
    }
}

/// A closed tab's title from the history (closed tabs keep only the address).
fn history_title(url: &str) -> String {
    let v = crate::history::list_json(url, 0, 20);
    v["items"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["url"].as_str() == Some(url)))
        .and_then(|x| x["title"].as_str())
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(title: &str, url: &str) -> Entry {
        Entry { group: 2, title: title.into(), url: url.into(), icon: String::new(), time: 0, current: false, incognito: false, target: Target::Url(url.into()) }
    }

    #[test]
    fn ranking() {
        let w = |q: &str| q.split_whitespace().map(str::to_string).collect::<Vec<_>>();
        let a = entry("Rust playground", "https://play.rust-lang.org/");
        let b = entry("Why I trust Rust", "https://blog.example/rusty");
        let c = entry("Docs", "https://example.com/rust/guide");
        assert!(score(&a, &w("rust")) > score(&c, &w("rust")));
        assert!(score(&a, &w("play")) > score(&b, &w("play")).or(Some(0)));
        assert_eq!(score(&a, &w("rust python")), None); // every word must be there
        assert_eq!(score(&c, &w("guide")), Some(1)); // only in the address
        assert_eq!(score(&b, &w("")), Some(0));
    }
}
