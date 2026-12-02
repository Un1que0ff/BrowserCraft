// Player button and per-tab sound, like on Windows.
//  * scripts/media.js runs in every page: it tells BrowserCraft what the page plays
//    (title, artist, cover, position) and gives each tab its own volume.
//  * The player button next to the download button opens a popup with a card
//    per tab that plays: cover or a live video preview, play / pause, previous /
//    next, seek, mute and a volume slider for that tab only.
use std::cell::{Cell, RefCell};

use gtk::glib;
use crate::wk::*;
use webkit2gtk::WebView;

use crate::app::{self, Tab};
use crate::popup::{self, Item, POINT};
use crate::{tabs, ui};

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
    /// Video previews (tab id -> JPEG data URL) while the popup is open.
    static FRAMES: RefCell<Vec<(u32, String)>> = const { RefCell::new(Vec::new()) };
    /// Tabs whose frame is being taken right now.
    static BUSY: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static TIMER: RefCell<Option<glib::SourceId>> = const { RefCell::new(None) };
}

fn has_media(t: &Tab) -> bool {
    t.view.is_some()
        && (t.audible || t.media.as_ref().is_some_and(|m| m["title"].as_str().is_some_and(|x| !x.is_empty()) || m["has"].as_bool().unwrap_or(false)))
}

/// `suppa-media:` message from a page.
pub fn on_page(id: u32, json: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
    app::with(|s| {
        if let Some(t) = s.tab_mut(id) {
            if v["playing"].as_bool().unwrap_or(false) || t.media.as_ref().is_some_and(|m| m["playing"].as_bool().unwrap_or(false)) {
                t.last_sound = Some(std::time::Instant::now());
            }
            t.media = if v["has"].as_bool().unwrap_or(false) { Some(v) } else { None };
        }
    });
    changed();
}

/// The engine says a tab started / stopped playing sound or was muted.
pub fn on_audio(id: u32, view: &WebView) {
    let (playing, muted) = (view.is_playing_audio(), view.is_muted());
    app::with(|s| {
        if let Some(t) = s.tab_mut(id) {
            if playing || t.audible {
                t.last_sound = Some(std::time::Instant::now());
            }
            t.audible = playing;
            t.muted = muted;
        }
    });
    ui::request_sync();
    changed();
}

/// A page (re)loaded: its own volume again, and old media info is gone.
pub fn on_load_started(id: u32) {
    let had = app::with(|s| s.tab_mut(id).and_then(|t| t.media.take()).is_some()).unwrap_or(false);
    if had {
        changed();
    }
}

pub fn on_loaded(id: u32, view: &WebView) {
    let vol = app::with(|s| s.tab(id).map(|t| t.volume)).flatten().unwrap_or(100);
    if vol != 100 {
        tabs::run_js(view, &format!("window.__suppaVol && window.__suppaVol({})", vol as f64 / 100.0));
    }
}

/// Player button + open popup follow the tabs.
pub fn changed() {
    sync_bar();
    if OPEN.with(|o| o.get()) && popup::open_key() == "player" {
        popup::refresh(items());
    }
}

pub fn sync_bar() {
    let r = app::with(|s| {
        let any = s.tabs.iter().any(has_media);
        let playing = s.tabs.iter().any(|t| t.audible || t.media.as_ref().is_some_and(|m| m["playing"].as_bool().unwrap_or(false)));
        (s.settings.player_button && any, playing)
    });
    if let Some((show, playing)) = r {
        ui::post(serde_json::json!({ "type": "player", "show": show, "playing": playing }).to_string());
    }
}

fn site_of(url: &str) -> String {
    let h = crate::util::host_of(url);
    h.strip_prefix("www.").unwrap_or(&h).to_string()
}

fn items() -> Vec<Item> {
    let frames = FRAMES.with(|f| f.borrow().clone());
    let cards = app::with(|s| {
        let mut list: Vec<&Tab> = s.tabs.iter().filter(|t| has_media(t)).collect();
        list.sort_by_key(|t| !(t.audible || t.media.as_ref().is_some_and(|m| m["playing"].as_bool().unwrap_or(false))));
        list.iter()
            .take(4)
            .map(|t| {
                let m = t.media.clone().unwrap_or(serde_json::json!({}));
                let title = m["title"].as_str().filter(|x| !x.is_empty()).map(str::to_string).unwrap_or_else(|| ui::tab_title(t));
                let frame = frames.iter().find(|(id, _)| *id == t.id).map(|(_, f)| f.clone()).unwrap_or_default();
                serde_json::json!({
                    "kind": "player", "tab": t.id, "title": title,
                    "artist": m["artist"], "album": m["album"], "art": m["art"],
                    "playing": m["playing"].as_bool().unwrap_or(t.audible),
                    "pos": m["pos"], "dur": m["dur"], "at": m["at"],
                    "video": m["video"].as_bool().unwrap_or(false), "frame": frame,
                    "next": m["next"], "prev": m["prev"], "live": m["live"].as_bool().unwrap_or(false),
                    "vol": t.volume, "muted": t.muted, "site": site_of(&t.url), "fav": t.favicon,
                })
            })
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    if cards.is_empty() {
        return vec![Item::new(0, crate::i18n::tr("Nothing is playing")).enabled(false)];
    }
    cards.into_iter().map(Item::card).collect()
}

fn stop_timer() {
    if let Some(t) = TIMER.with(|t| t.borrow_mut().take()) {
        t.remove();
    }
}

fn start_timer() {
    stop_timer();
    let id = glib::timeout_add_local_once(std::time::Duration::from_millis(frame_ms() as u64), || {
        TIMER.with(|t| *t.borrow_mut() = None);
        tick();
    });
    TIMER.with(|t| *t.borrow_mut() = Some(id));
}

/// The player button (or Ctrl+Shift+M).
pub fn show_popup() {
    OPEN.with(|o| o.set(true));
    grab_frames();
    start_timer();
    popup::show_cards(
        "player",
        items(),
        ui::menu_anchor(),
        true,
        |pick| {
            OPEN.with(|o| o.set(false));
            FRAMES.with(|f| f.borrow_mut().clear());
            stop_timer();
            if let Some(id) = pick.filter(|&p| p > 0) {
                if let Some(i) = app::with(|s| s.tab_index(id as u32)).flatten() {
                    tabs::activate(i);
                }
            }
        },
        |data| {
            let id = data["tab"].as_u64().unwrap_or(0) as u32;
            match data["action"].as_str().unwrap_or("") {
                "volume" => set_volume(id, data["value"].as_f64().unwrap_or(100.0).round().clamp(0.0, 100.0) as u8),
                "mute" => toggle_mute(id),
                a @ ("toggle" | "next" | "prev" | "back10" | "fwd10") => control(id, a),
                "seek" => seek(id, data["value"].as_f64().unwrap_or(0.0)),
                "save_video" => crate::savemedia::save_tab(Some(id), false),
                "save_mp3" => crate::savemedia::save_tab(Some(id), true),
                _ => {}
            }
        },
    );
}

/// New video previews while the popup is open.
fn tick() {
    if !OPEN.with(|o| o.get()) || popup::open_key() != "player" {
        OPEN.with(|o| o.set(false));
        return;
    }
    grab_frames();
    start_timer();
}

/// Time between preview frames: the video's own frame rate, at most 30 fps
/// (25 when it isn't known yet).
fn frame_ms() -> u32 {
    let fps = app::with(|s| {
        s.tabs
            .iter()
            .filter_map(|t| t.media.as_ref())
            .filter(|m| m["video"].as_bool().unwrap_or(false) && m["playing"].as_bool().unwrap_or(false))
            .filter_map(|m| m["fps"].as_f64())
            .fold(0.0f64, f64::max)
    })
    .unwrap_or(0.0);
    let fps = if fps >= 1.0 { fps.min(30.0) } else { 25.0 };
    (1000.0 / fps).round() as u32
}

fn grab_frames() {
    let list = app::with(|s| {
        s.tabs
            .iter()
            .filter(|t| has_media(t) && t.media.as_ref().is_some_and(|m| m["video"].as_bool().unwrap_or(false)))
            .filter_map(|t| Some((t.id, t.view.clone()?)))
            .take(4)
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for (id, view) in list {
        if BUSY.with(|b| b.borrow().contains(&id)) {
            continue;
        }
        BUSY.with(|b| b.borrow_mut().push(id));
        view.evaluate_javascript(
            "window.__suppaMedia ? window.__suppaMedia('frame') : ''",
            None,
            None,
            None::<&gtk::gio::Cancellable>,
            move |r| {
                BUSY.with(|b| b.borrow_mut().retain(|x| *x != id));
                let url = r.ok().map(|v| v.to_str().to_string()).unwrap_or_default();
                if !url.starts_with("data:image/") {
                    return;
                }
                let changed = FRAMES.with(|f| {
                    let mut f = f.borrow_mut();
                    let same = f.iter().any(|(i, u)| *i == id && *u == url);
                    f.retain(|(i, _)| *i != id);
                    f.push((id, url.clone()));
                    !same
                });
                if changed && OPEN.with(|o| o.get()) && popup::open_key() == "player" {
                    popup::send(serde_json::json!({ "type": "frame", "tab": id, "src": url }).to_string());
                }
            },
        );
    }
}

fn view_of(id: u32) -> Option<WebView> {
    app::with(|s| s.tab(id).and_then(|t| t.view.clone())).flatten()
}

pub fn seek(id: u32, secs: f64) {
    if let Some(v) = view_of(id) {
        tabs::run_js(&v, &format!("window.__suppaMedia && window.__suppaMedia('seek', {})", secs.max(0.0)));
    }
}

pub fn control(id: u32, action: &str) {
    if let Some(v) = view_of(id) {
        tabs::run_js(&v, &format!("window.__suppaMedia && window.__suppaMedia({})", serde_json::Value::from(action)));
    }
}

/// This tab's own volume, 0..=100.
pub fn set_volume(id: u32, vol: u8) {
    let v = app::with(|s| {
        let t = s.tab_mut(id)?;
        t.volume = vol;
        t.view.clone()
    })
    .flatten();
    if let Some(v) = v {
        tabs::run_js(&v, &format!("window.__suppaVol && window.__suppaVol({})", vol as f64 / 100.0));
    }
    ui::request_sync();
    changed();
}

pub fn toggle_mute(id: u32) {
    if let Some(v) = view_of(id) {
        v.set_is_muted(!v.is_muted());
        on_audio(id, &v);
    }
}

pub fn toggle_mute_active() {
    if let Some(id) = app::with(|s| s.active_tab().map(|t| t.id)).flatten() {
        toggle_mute(id);
    }
}

/// A volume row for popups (tab menu, the speaker on a tab).
pub fn volume_card(index: usize) -> Option<Item> {
    app::with(|s| {
        let t = s.tabs.get(index)?;
        Some(Item::card(serde_json::json!({
            "kind": "volume", "tab": t.id, "vol": t.volume, "muted": t.muted, "title": ui::tab_title(t),
        })))
    })
    .flatten()
}

pub fn volume_act(data: &serde_json::Value) {
    let id = data["tab"].as_u64().unwrap_or(0) as u32;
    match data["action"].as_str().unwrap_or("") {
        "volume" => set_volume(id, data["value"].as_f64().unwrap_or(100.0).round().clamp(0.0, 100.0) as u8),
        "mute" => toggle_mute(id),
        _ => {}
    }
}

/// The speaker on a tab: a small popup with its mute button and volume slider.
pub fn volume_popup(index: usize, anchor: POINT) {
    let Some(card) = volume_card(index) else { return };
    popup::show_cards("volume", vec![card], anchor, false, |_| {}, volume_act);
}
