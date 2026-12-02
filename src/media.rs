// Media player button and per-tab sound.
//
//  * scripts\media.js runs in every page: it tells BrowserCraft what the page plays
//    (title, artist, album cover from the page's media session - YouTube,
//    Spotify, Tidal, SoundCloud... set it), and gives each tab its own volume
//    (media elements and Web Audio), independent of the Windows volume.
//  * The player button next to the download button (≡ -> Look and toolbar ->
//    Show player button) opens a popup with a card per tab that plays: cover or
//    a small video preview, play / pause, previous / next, mute and a volume
//    slider for that tab only, and a click on the title goes to the tab.
//  * Tab menu -> Volume / Mute tab do the same from the tab row.
use std::cell::Cell;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::ExecuteScriptCompletedHandler;
use windows::core::{BOOL, HSTRING, Interface};

use crate::app::{self, *};
use crate::popup::{self, Item};
use crate::ui;

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
    /// Video previews (tab id -> small JPEG data URL), refreshed while the popup is open.
    static FRAMES: std::cell::RefCell<Vec<(u32, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn exec(wv: &ICoreWebView2, js: &str) {
    unsafe {
        // A frozen background tab is woken first, or the command would wait.
        if let Ok(w3) = wv.cast::<ICoreWebView2_3>() {
            let mut sus = BOOL(0);
            if w3.IsSuspended(&mut sus).is_ok() && sus.as_bool() {
                let _ = w3.Resume();
            }
        }
        let _ = wv.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
    }
}

/// Tabs that have something to show in the player.
fn has_media(t: &Tab) -> bool {
    t.webview.is_some()
        && (t.audible || t.media.as_ref().is_some_and(|m| m["title"].as_str().is_some_and(|x| !x.is_empty()) || m["has"].as_bool().unwrap_or(false)))
}

/// `suppa-media:` message from a page (scripts\media.js).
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
pub fn on_audio(id: u32, wv: &ICoreWebView2) {
    let (mut playing, mut muted) = (BOOL(0), BOOL(0));
    unsafe {
        if let Ok(w8) = wv.cast::<ICoreWebView2_8>() {
            let _ = w8.IsDocumentPlayingAudio(&mut playing);
            let _ = w8.IsMuted(&mut muted);
        }
    }
    app::with(|s| {
        if let Some(t) = s.tab_mut(id) {
            // Started or stopped playing: either way it just had sound.
            if playing.as_bool() || t.audible {
                t.last_sound = Some(std::time::Instant::now());
            }
            t.audible = playing.as_bool();
            t.muted = muted.as_bool();
        }
        ui::update_tab_by_id(s, id);
    });
    changed();
}

/// A page (re)loaded: its own volume again, and old media info is gone.
pub fn on_navigated(id: u32, wv: &ICoreWebView2) {
    let vol = app::with(|s| s.tab(id).map(|t| t.volume)).flatten().unwrap_or(100);
    if vol != 100 {
        exec(wv, &format!("window.__suppaVol && window.__suppaVol({})", vol as f64 / 100.0));
    }
}

pub fn on_navigation_starting(id: u32) {
    let had = app::with(|s| s.tab_mut(id).and_then(|t| t.media.take()).is_some()).unwrap_or(false);
    if had {
        changed();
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
        // Playing first.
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

/// The player button (or Ctrl+Shift+M).
pub fn show_popup() {
    OPEN.with(|o| o.set(true));
    grab_frames();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetTimer(Some(app::hwnd()), TIMER_MEDIA, frame_ms(), None);
    }
    popup::show_cards(
        "player",
        items(),
        ui::menu_anchor(),
        true,
        |pick| {
            OPEN.with(|o| o.set(false));
            FRAMES.with(|f| f.borrow_mut().clear());
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(Some(app::hwnd()), TIMER_MEDIA);
            }
            // A click on the title: go to that tab.
            if let Some(id) = pick.filter(|&p| p > 0) {
                if let Some(i) = app::with(|s| s.tab_index(id as u32)).flatten() {
                    crate::tabs::activate(i);
                }
            }
        },
        |data| {
            let id = data["tab"].as_u64().unwrap_or(0) as u32;
            let action = data["action"].as_str().unwrap_or("");
            match action {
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

/// TIMER_MEDIA: new video previews while the popup is open.
pub fn tick() {
    if !OPEN.with(|o| o.get()) || popup::open_key() != "player" {
        OPEN.with(|o| o.set(false));
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(Some(app::hwnd()), TIMER_MEDIA);
        }
        return;
    }
    grab_frames();
    // follow the video's frame rate
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetTimer(Some(app::hwnd()), TIMER_MEDIA, frame_ms(), None);
    }
}

/// Time between preview frames: the playing video's frame rate, at most 30 fps
/// (25 when it isn't known yet), less for slower videos.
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

thread_local! {
    /// Tabs whose frame is being taken right now (no pile-up when a page is slow).
    static BUSY: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn grab_frames() {
    let list = app::with(|s| {
        s.tabs
            .iter()
            .filter(|t| has_media(t) && t.media.as_ref().is_some_and(|m| m["video"].as_bool().unwrap_or(false)))
            .filter_map(|t| Some((t.id, t.webview.clone()?)))
            .take(4)
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for (id, wv) in list {
        if BUSY.with(|b| b.borrow().contains(&id)) {
            continue;
        }
        BUSY.with(|b| b.borrow_mut().push(id));
        unsafe {
            let _ = wv.ExecuteScript(
                &HSTRING::from("window.__suppaMedia ? window.__suppaMedia('frame') : ''"),
                &ExecuteScriptCompletedHandler::create(Box::new(move |res, json| {
                    BUSY.with(|b| b.borrow_mut().retain(|x| *x != id));
                    if res.is_ok() {
                        let url = serde_json::from_str::<String>(&json).unwrap_or_default();
                        if url.starts_with("data:image/") {
                            let changed = FRAMES.with(|f| {
                                let mut f = f.borrow_mut();
                                let same = f.iter().any(|(i, u)| *i == id && *u == url);
                                f.retain(|(i, _)| *i != id);
                                f.push((id, url.clone()));
                                !same
                            });
                            // Only the picture changes (not the whole player).
                            if changed && OPEN.with(|o| o.get()) && popup::open_key() == "player" {
                                popup::send(serde_json::json!({ "type": "frame", "tab": id, "src": url }).to_string());
                            }
                        }
                    }
                    Ok(())
                })),
            );
        }
    }
}

/// The player's position slider: jump to `secs` in the video / song.
pub fn seek(id: u32, secs: f64) {
    let wv = app::with(|s| s.tab(id).and_then(|t| t.webview.clone())).flatten();
    if let Some(wv) = wv {
        exec(&wv, &format!("window.__suppaMedia && window.__suppaMedia('seek', {})", secs.max(0.0)));
    }
}

pub fn control(id: u32, action: &str) {
    let wv = app::with(|s| s.tab(id).and_then(|t| t.webview.clone())).flatten();
    if let Some(wv) = wv {
        exec(&wv, &format!("window.__suppaMedia && window.__suppaMedia({})", serde_json::Value::from(action)));
    }
}

/// This tab's own volume, 0..=100 (the Windows volume stays as it is).
pub fn set_volume(id: u32, vol: u8) {
    let wv = app::with(|s| {
        let t = s.tab_mut(id)?;
        t.volume = vol;
        t.webview.clone()
    })
    .flatten();
    if let Some(wv) = wv {
        exec(&wv, &format!("window.__suppaVol && window.__suppaVol({})", vol as f64 / 100.0));
    }
    app::with(|s| ui::update_tab_by_id(s, id));
    changed();
}

pub fn toggle_mute(id: u32) {
    let wv = app::with(|s| s.tab(id).and_then(|t| t.webview.clone())).flatten();
    let Some(wv) = wv else { return };
    unsafe {
        if let Ok(w8) = wv.cast::<ICoreWebView2_8>() {
            let mut m = BOOL(0);
            let _ = w8.IsMuted(&mut m);
            let _ = w8.SetIsMuted(!m.as_bool());
        }
    }
    // IsMutedChanged follows and updates the tab.
}

pub fn toggle_mute_active() {
    if let Some(id) = app::with(|s| s.active_tab().map(|t| t.id)).flatten() {
        toggle_mute(id);
    }
}

/// A volume row for popups (tab menu, the speaker on a tab): {kind: "volume"}.
pub fn volume_card(index: usize) -> Option<Item> {
    app::with(|s| {
        let t = s.tabs.get(index)?;
        Some(Item::card(serde_json::json!({
            "kind": "volume", "tab": t.id, "vol": t.volume, "muted": t.muted, "title": ui::tab_title(t),
        })))
    })
    .flatten()
}

/// Mute / volume from a volume row.
pub fn volume_act(data: &serde_json::Value) {
    let id = data["tab"].as_u64().unwrap_or(0) as u32;
    match data["action"].as_str().unwrap_or("") {
        "volume" => set_volume(id, data["value"].as_f64().unwrap_or(100.0).round().clamp(0.0, 100.0) as u8),
        "mute" => toggle_mute(id),
        _ => {}
    }
}

/// The speaker on a tab: a small popup with its mute button and volume slider.
pub fn volume_popup(index: usize, anchor: windows::Win32::Foundation::POINT) {
    let Some(card) = volume_card(index) else { return };
    popup::show_cards("volume", vec![card], anchor, false, |_| {}, volume_act);
}
