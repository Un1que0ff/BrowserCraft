// Tab search (Ctrl+Shift+A, ≡ -> Search tabs and history): one box that finds
// open tabs, recently closed tabs and pages from the history, as you type.
// The list is drawn by the popup (scripts/menu.html, card kind "tabsearch");
// each result has a number, and picking it comes back here. Shared by the
// Windows and Linux versions.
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

pub fn show() {
    let mut targets: Vec<Target> = Vec::new();
    let (tabs, closed) = app::with(|s| {
        let active = s.active_tab().map(|t| t.id);
        let tabs: Vec<(u32, String, String, String, bool, bool)> =
            s.tabs.iter().map(|t| (t.id, t.title.clone(), t.url.clone(), t.favicon.clone(), t.incognito, Some(t.id) == active)).collect();
        let closed: Vec<(usize, String)> = s.closed.iter().enumerate().rev().map(|(i, (u, _))| (i, u.clone())).collect();
        (tabs, closed)
    })
    .unwrap_or_default();

    let mut open_urls = std::collections::HashSet::new();
    let mut tab_list = Vec::new();
    for (id, title, url, icon, incognito, active) in tabs {
        open_urls.insert(url.clone());
        targets.push(Target::Tab(id));
        let icon = if icon.is_empty() { crate::history::icon_for(&url).unwrap_or_default() } else { icon };
        tab_list.push(serde_json::json!({ "n": targets.len(), "t": title, "u": url, "i": icon, "inc": incognito, "cur": active }));
    }
    let mut closed_list = Vec::new();
    for (i, url) in closed.into_iter().take(25) {
        if url.is_empty() {
            continue;
        }
        let title = history_title(&url);
        targets.push(Target::Closed(i, url.clone()));
        closed_list.push(serde_json::json!({ "n": targets.len(), "t": title, "u": url, "i": crate::history::icon_for(&url).unwrap_or_default() }));
    }
    let mut hist_list = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let page = crate::history::list_json("", 0, HISTORY * 3);
    for v in page["items"].as_array().cloned().unwrap_or_default() {
        let url = v["url"].as_str().unwrap_or("").to_string();
        if url.is_empty() || open_urls.contains(&url) || !seen.insert(url.clone()) {
            continue;
        }
        targets.push(Target::Url(url.clone()));
        hist_list.push(serde_json::json!({ "n": targets.len(), "t": v["title"], "u": url, "i": v["icon"], "time": v["t"] }));
        if hist_list.len() >= HISTORY {
            break;
        }
    }

    let data = serde_json::json!({
        "kind": "tabsearch",
        "tabs": tab_list, "closed": closed_list, "hist": hist_list,
        "text": {
            "placeholder": tr("Search open tabs, closed tabs and history"),
            "tabs": tr("Open tabs"),
            "closed": tr("Recently closed"),
            "hist": tr("History"),
            "none": tr("Nothing found"),
            "current": tr("This tab"),
            "newtab": tr("New Tab"),
            "incognito": tr("Incognito"),
        },
    });
    popup::show("dialog-tabsearch", vec![Item::card(data)], Default::default(), false, move |pick| {
        let Some(n) = pick.filter(|n| *n >= 1).map(|n| n as usize - 1) else { return };
        let Some(t) = targets.into_iter().nth(n) else { return };
        app::later(move || go(t));
    });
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
