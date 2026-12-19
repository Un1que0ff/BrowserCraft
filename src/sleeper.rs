// Saves CPU and RAM by putting background tabs to sleep.
//
//  1. Hidden tabs immediately get Visible=false + low memory target
//     (Chromium throttles timers and trims memory).
//  2. After `sleep_minutes` idle they are suspended (0% CPU).
//  3. After `discard_minutes` idle they are unloaded completely (renderer
//     process freed). Clicking the tab reloads it.
// Tabs playing music or a video (also muted, also between two songs: for 3
// minutes after their last sound), and tabs set to "Keep awake" (tab menu,
// ≡ -> This page), are never put to sleep.
use std::time::{Duration, Instant};

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::TrySuspendCompletedHandler;
use windows::core::{BOOL, Interface};

use crate::app;
use crate::ui;

enum Action {
    Suspend(u32, ICoreWebView2),
    Discard(u32, ICoreWebView2Controller, ICoreWebView2),
}

/// Wakes a frozen (suspended) page. WebView2 should do it itself when the page
/// is shown, but a sleep that finishes just after the tab was shown leaves the
/// page frozen on screen: loading forever, and Reload doesn't help.
pub fn wake(wv: &ICoreWebView2) {
    unsafe {
        if let Ok(w3) = wv.cast::<ICoreWebView2_3>() {
            let mut sus = BOOL(0);
            if w3.IsSuspended(&mut sus).is_ok() && sus.as_bool() {
                let _ = w3.Resume();
            }
        }
    }
}

/// A page that no longer answers (its page process hangs): the tab's page
/// view is closed and made again at the same address, with a new page process,
/// like closing the tab and opening it again.
pub fn renew(id: u32) {
    let r = app::with(|s| {
        let active = s.active_tab().map(|t| t.id) == Some(id);
        let t = s.tab_mut(id)?;
        let c = t.controller.take()?;
        t.webview = None;
        t.suspended = false;
        t.loading = false;
        t.doc_script_id = None;
        t.early_script_id = None;
        t.cookie_script_id = None;
        let url = t.url.clone();
        crate::selftest::recovered();
        ui::update_tab_by_id(s, id);
        Some((c, active, url))
    })
    .flatten();
    let Some((c, active, url)) = r else { return };
    crate::util::log(&format!("page did not answer, its view is made again: {url}"));
    unsafe {
        let _ = c.Close();
    }
    if active {
        crate::webview::create(id);
    }
}

fn playing_audio(wv: &ICoreWebView2) -> bool {
    unsafe {
        let Ok(w8) = wv.cast::<ICoreWebView2_8>() else { return false };
        let mut b = BOOL(0);
        let _ = w8.IsDocumentPlayingAudio(&mut b);
        b.as_bool()
    }
}

/// Called every 30 s by a timer. `force` = sleep all background tabs now.
pub fn tick(force: bool) {
    let now = Instant::now();
    // The tab on screen is never frozen (see `wake`).
    if let Some(Some(wv)) = app::with(|s| if s.minimized { None } else { s.active_tab().and_then(|t| t.webview.clone()) }) {
        wake(&wv);
    }
    let actions = app::with(|s| {
        let sleep = Duration::from_secs(s.settings.sleep_minutes * 60);
        let discard = Duration::from_secs(s.settings.discard_minutes * 60);
        let mut out = Vec::new();
        for (i, t) in s.tabs.iter().enumerate() {
            if (i == s.active && !s.minimized) || t.awake || t.playing() {
                continue;
            }
            let (Some(c), Some(wv)) = (&t.controller, &t.webview) else { continue };
            let idle = now.saturating_duration_since(t.last_active);
            if i != s.active && s.settings.discard_minutes > 0 && idle >= discard {
                out.push(Action::Discard(t.id, c.clone(), wv.clone()));
            } else if !t.suspended && (force || idle >= sleep) && i != s.active {
                out.push(Action::Suspend(t.id, wv.clone()));
            }
        }
        out
    })
    .unwrap_or_default();

    for a in actions {
        match a {
            Action::Suspend(id, wv) => {
                if playing_audio(&wv) {
                    continue;
                }
                let Ok(w3) = wv.cast::<ICoreWebView2_3>() else { continue };
                let w = wv.clone();
                unsafe {
                    let _ = w3.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(move |res, ok| {
                        if res.is_ok() && ok {
                            // Shown again meanwhile: awake at once (it would stay frozen on screen).
                            let shown = app::with(|s| !s.minimized && s.active_tab().map(|t| t.id) == Some(id)).unwrap_or(false);
                            if shown {
                                wake(&w);
                                return Ok(());
                            }
                            app::with(|s| {
                                if let Some(t) = s.tab_mut(id) {
                                    t.suspended = true;
                                }
                                ui::update_tab_by_id(s, id);
                            });
                        }
                        Ok(())
                    })));
                }
            }
            Action::Discard(id, c, wv) => {
                if playing_audio(&wv) {
                    continue;
                }
                app::with(|s| {
                    if let Some(t) = s.tab_mut(id) {
                        t.controller = None;
                        t.webview = None;
                        t.suspended = false;
                        t.loading = false;
                        t.doc_script_id = None;
                        t.early_script_id = None;
                    }
                    ui::update_tab_by_id(s, id);
                });
                unsafe {
                    let _ = c.Close();
                }
            }
        }
    }
}
