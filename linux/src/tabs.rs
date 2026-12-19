// Tabs: open / close / switch / move / navigate, and the WebKit view of each tab.
use std::time::Instant;

use gtk::prelude::*;
use crate::wk::*;
use webkit2gtk::{
    LoadEvent, NavigationPolicyDecision, PolicyDecisionType, ResponsePolicyDecision, UserContentManager, WebView};

use crate::app::{self, Tab};
use crate::{adblock, settings, ui, util};

pub const SETTINGS_URL: &str = "browsercraft://settings/";
pub const NEWTAB_URL: &str = "browsercraft://newtab/";

pub fn is_newtab(url: &str) -> bool {
    url.is_empty() || url.starts_with(NEWTAB_URL) || url == "about:blank"
}

/// URL BrowserCraft shows for a tab: Windows-style names of BrowserCraft's own pages are
/// mapped to the browsercraft:// pages.
fn fix_url(url: &str) -> String {
    let url = &settings::legacy_url(url);
    let base = app::with(|s| s.settings.search_base()).unwrap_or(settings::SEARCH_ENGINES[0].1);
    let u = util::normalize_input(url, base);
    if u.is_empty() { NEWTAB_URL.to_string() } else { u }
}

// ---- WebKit views -------------------------------------------------------------------

/// Scripts every page gets: the chrome.webview bridge (for BrowserCraft's own pages),
/// cookie-banner clicker, ad-block helper and your user scripts.
pub fn add_scripts(ucm: &UserContentManager, incognito: bool) {
    use webkit2gtk::{UserContentInjectedFrames, UserScript, UserScriptInjectionTime};
    ucm.remove_all_scripts();
    let add = |code: &str, all_frames: bool, start: bool| {
        let frames = if all_frames { UserContentInjectedFrames::AllFrames } else { UserContentInjectedFrames::TopFrame };
        let when = if start { UserScriptInjectionTime::Start } else { UserScriptInjectionTime::End };
        ucm.add_script(&UserScript::new(code, frames, when, &[], &[]));
    };
    add(ui::BRIDGE_JS, false, true);
    let (cookies, block) = app::with(|s| (s.settings.auto_cookies, s.settings.adblock)).unwrap_or((true, true));
    if block {
        add(adblock::COLLECTOR_SCRIPT, false, true);
    }
    // YouTube's ad-block script (uBlock's scriptlets), before YouTube's own code.
    let early = adblock::early_script();
    if !early.is_empty() {
        add(&early, true, true);
    }
    // SAFETY: this key only ever holds a bool.
    unsafe {
        use gtk::glib::prelude::ObjectExt;
        ucm.set_data(EARLY, !early.is_empty());
    }
    if cookies {
        let mode = app::with(|s| s.settings.cookie_mode.clone()).unwrap_or_default();
        add(&format!("window.__suppaCookieMode = {};\n{}", serde_json::Value::from(mode), crate::scripts::cookie_script()), true, false);
    }
    // Addresses, cards and passwords in forms (scripts/forms.js): the key button,
    // and on Linux the sign-in password goes to BrowserCraft to be saved.
    let (fill, save_pw) = app::with(|s| (s.settings.fill_forms, s.settings.save_passwords)).unwrap_or((true, true));
    if fill || save_pw {
        add(&format!("window.__bcLoginPw = {save_pw};\n{}", crate::scripts::read_text("forms.js")), true, false);
    }
    // Player info and each tab's own volume (every frame: embedded players too).
    add(&crate::scripts::read_text("media.js"), true, true);
    // Flash content through Ruffle (scripts/flash.js): only on pages with Flash, when on.
    let flash = app::with(|s| s.settings.flash).unwrap_or(true);
    add(&format!("window.__bcFlashOn = {flash};\n{}", crate::scripts::read_text("flash.js")), true, false);
    // "Web only" on Google: acts on Google's result pages only.
    add(&crate::scripts::read_text("webonly.js"), false, true);
    let _ = incognito; // private tabs run your user scripts too, like on Windows
    for code in crate::scripts::user_scripts() {
        add(&code, false, false);
    }
}

/// A content manager that has YouTube's ad-block script (adblock::early_script).
const EARLY: &str = "bc-early-script";

fn has_early_script(ucm: &UserContentManager) -> bool {
    use gtk::glib::prelude::ObjectExt;
    // SAFETY: this key only ever holds a bool.
    unsafe { ucm.data::<bool>(EARLY).map(|p| *p.as_ref()).unwrap_or(false) }
}

/// Tabs showing a YouTube page without YouTube's ad-block script.
pub fn views_without_early_script() -> Vec<WebView> {
    let views = app::with(|s| s.tabs.iter().filter_map(|t| t.view.clone()).collect::<Vec<_>>()).unwrap_or_default();
    views
        .into_iter()
        .filter(|v| {
            let host = util::host_of(&v.uri().map(|u| u.to_string()).unwrap_or_default());
            adblock::is_early_host(&host) && !v.user_content_manager().is_some_and(|u| has_early_script(&u))
        })
        .collect()
}

/// Settings -> Accept cookie popups changed: re-applied to every open tab.
pub fn apply_scripts_setting() {
    let views = app::with(|s| s.tabs.iter().filter_map(|t| t.view.clone().map(|v| (v, t.incognito))).collect::<Vec<_>>())
        .unwrap_or_default();
    for (v, inc) in views {
        if let Some(ucm) = v.user_content_manager() {
            add_scripts(&ucm, inc);
        }
    }
}

fn web_settings() -> webkit2gtk::Settings {
    let st = webkit2gtk::Settings::new();
    st.set_enable_developer_extras(true);
    // Pop-ups a page opens by itself are checked in connect_create (site permissions).
    st.set_javascript_can_open_windows_automatically(true);
    // Camera and microphone (video calls), asked per site.
    st.set_enable_media_stream(true);
    st.set_enable_webrtc(true);
    st.set_enable_mediasource(true);
    st.set_enable_smooth_scrolling(true);
    st.set_enable_back_forward_navigation_gestures(true);
    st.set_hardware_acceleration_policy(webkit2gtk::HardwareAccelerationPolicy::OnDemand);
    // Development: BROWSERCRAFT_CONSOLE=1 prints the pages' console messages.
    if std::env::var_os("BROWSERCRAFT_CONSOLE").is_some() {
        st.set_enable_write_console_messages_to_stdout(true);
    }
    st
}

/// Makes the WebKit view of tab `id` (not yet shown). `related`: a page that
/// opened this one (window.open), so they can talk to each other.
fn make_view(id: u32, incognito: bool, related: Option<&WebView>) -> Option<WebView> {
    let ctx = if incognito { crate::window::private_context() } else { app::with(|s| s.ctx.clone())? };
    let ucm = UserContentManager::new();
    ucm.register_script_message_handler("suppa");
    add_scripts(&ucm, incognito);
    adblock::attach(&ucm, true);
    let mut b = WebView::builder().user_content_manager(&ucm).settings(&web_settings());
    b = match related {
        Some(r) => b.related_view(r),
        None => b.web_context(&ctx),
    };
    let view = b.build();
    let bg = app::with(|s| crate::ui::palette_color(&s.settings, "bg")).unwrap_or_else(|| "#161616".to_string());
    if let Ok(c) = bg.parse::<gtk::gdk::RGBA>() {
        view.set_background_color(&c);
    }
    connect(&view, id, &ucm);
    Some(view)
}

fn connect(view: &WebView, id: u32, ucm: &UserContentManager) {
    view.connect_title_notify(move |v| {
        let title = v.title().map(|t| t.to_string()).unwrap_or_default();
        let r = app::with(|s| {
            let t = s.tab_mut(id)?;
            t.title = title.clone();
            (!t.incognito).then(|| t.url.clone())
        })
        .flatten();
        if let Some(url) = r {
            crate::history::set_title(&url, &title);
        }
        ui::request_sync();
    });
    // Sound: the speaker on the tab, the player button.
    view.connect_is_playing_audio_notify(move |v| crate::media::on_audio(id, v));
    view.connect_is_muted_notify(move |v| crate::media::on_audio(id, v));
    // Websites' notifications -> desktop notifications.
    view.connect_show_notification(move |_, n| {
        let title = n.title().map(|t| t.to_string()).unwrap_or_default();
        let body = n.body().map(|t| t.to_string()).unwrap_or_default();
        crate::notify::show(&title, &body, crate::notify::Click::Tab(id));
        true
    });
    view.connect_permission_request(move |v, req| on_permission(id, v, req));
    view.connect_context_menu(move |v, menu, _ev, hit| {
        context_menu(id, v, menu, hit);
        false
    });
    // https:// tried for an http:// address and it failed: ask (Continue / Close).
    view.connect_load_failed(move |_, _ev, uri, err| {
        let cancelled = err.matches(webkit2gtk::NetworkError::Cancelled) || err.matches(webkit2gtk::PolicyError::FrameLoadInterruptedByPolicyChange);
        if !cancelled {
            https_failed(id, uri);
        }
        false
    });
    view.connect_load_failed_with_tls_errors(move |_, uri, _, _| {
        https_failed(id, uri);
        false
    });
    view.connect_uri_notify(move |v| {
        let uri = v.uri().map(|u| u.to_string()).unwrap_or_default();
        app::with(|s| {
            if let Some(t) = s.tab_mut(id) {
                t.url = uri;
            }
        });
        ui::request_sync();
        crate::window::save_session_soon();
    });
    view.connect_load_changed(move |v, ev| {
        let uri = v.uri().map(|u| u.to_string()).unwrap_or_default();
        match ev {
            LoadEvent::Started => {
                app::with(|s| {
                    if let Some(t) = s.tab_mut(id) {
                        t.loading = true;
                        t.favicon.clear();
                    }
                });
                crate::media::on_load_started(id);
                // "Allow ads on this site": no blocking rules for that page.
                if let Some(ucm) = v.user_content_manager() {
                    let on = app::with(|s| s.settings.adblock && !s.settings.is_allowed(&util::host_of(&uri))).unwrap_or(true);
                    adblock::attach(&ucm, on);
                }
            }
            LoadEvent::Committed => {
                // History (normal tabs only).
                let r = app::with(|s| s.tab(id).filter(|t| !t.incognito).map(|t| t.title.clone())).flatten();
                if let Some(title) = r {
                    crate::history::record(&uri, &title);
                }
                // Site-specific hiding rules and anti-ad scriptlets.
                let on = app::with(|s| s.settings.adblock && !s.settings.is_allowed(&util::host_of(&uri))).unwrap_or(false);
                // (YouTube's is a user script of the tab already: tabs::add_scripts)
                let early = adblock::is_early_host(&util::host_of(&uri)) && v.user_content_manager().is_some_and(|u| has_early_script(&u));
                if on && !early {
                    let js = adblock::document_script(&uri);
                    if !js.is_empty() {
                        run_js(v, &js);
                    }
                }
            }
            LoadEvent::Finished => {
                // Automated test (--self-test): a page loaded in the engine.
                if crate::selftest::page_loaded(true, &uri) {
                    app::later(|| crate::window::close_window(false));
                }
                crate::popup::page_loaded();
                app::with(|s| {
                    if let Some(t) = s.tab_mut(id) {
                        t.loading = false;
                        // The https:// try worked.
                        if t.https_try.is_some() && uri.starts_with("https://") {
                            t.https_try = None;
                        }
                    }
                });
                crate::media::on_loaded(id, v);
                // Favicon URL for the tab (the bar loads it itself).
                if util::is_web_url(&uri) {
                    run_js(v, "window.webkit.messageHandlers.suppa.postMessage(JSON.stringify({t:'suppa-icon',u:(function(){var l=document.querySelector('link[rel~=\"icon\"]');return l&&l.href?l.href:location.origin+'/favicon.ico';})()}));");
                }
                crate::window::save_session_soon();
            }
            _ => {}
        }
        ui::request_sync();
    });
    view.connect_create(move |v, action| {
        // target=_blank / window.open: a new tab next to this one.
        if !action.is_user_gesture() {
            let target = action.clone().request().and_then(|r| r.uri()).map(|u| u.to_string()).unwrap_or_default();
            if !popup_allowed(id, v, &target) {
                return None;
            }
        }
        let inc = app::with(|s| s.tabs.iter().find(|t| t.id == id).map(|t| t.incognito)).flatten().unwrap_or(false);
        let new_id = app::with(|s| {
            let nid = s.next_id;
            s.next_id += 1;
            nid
        })?;
        let nv = make_view(new_id, inc, Some(v))?;
        let w: gtk::Widget = nv.clone().upcast();
        nv.connect_ready_to_show(move |_| {
            if let Some(i) = app::with(|s| s.tab_index(new_id)).flatten() {
                activate(i);
            }
        });
        app::with(|s| {
            let at = s.tab_index(id).map(|i| i + 1).unwrap_or(s.tabs.len());
            let mut t = Tab::new(new_id, String::new());
            t.incognito = inc;
            t.view = Some(nv.clone());
            s.tabs.insert(at.min(s.tabs.len()), t);
            if at <= s.active {
                s.active += 1;
            }
            s.pages.add_named(&nv, &new_id.to_string());
            crate::groups::inherit(s, at);
        });
        nv.show();
        ui::request_sync();
        Some(w)
    });
    view.connect_decide_policy(move |v, decision, kind| {
        match kind {
            PolicyDecisionType::NavigationAction => {
                // An http:// address: https:// is tried first, else a warning.
                if let Some(nav) = decision.downcast_ref::<NavigationPolicyDecision>() {
                    // Clean links: the page (not a frame in it) opens without its tracking parameters.
                    // Not Back/Forward or Reload (re-opening those would break the
                    // history), and not a posted form (its data would be lost).
                    let main_frame = nav
                        .navigation_action()
                        .map(|mut a| {
                            let get = a.request().and_then(|r| r.http_method()).is_none_or(|m| m.eq_ignore_ascii_case("GET"));
                            a.frame_name().is_none()
                                && get
                                && !matches!(a.navigation_type(), webkit2gtk::NavigationType::BackForward | webkit2gtk::NavigationType::Reload | webkit2gtk::NavigationType::FormResubmitted)
                        })
                        .unwrap_or(false);
                    if let Some(uri) = nav.navigation_action().and_then(|a| a.request()).and_then(|r| r.uri()) {
                        if let Some(clean) = main_frame.then(|| crate::cleanurl::for_navigation(uri.as_str())).flatten() {
                            decision.ignore();
                            let v = v.clone();
                            app::later(move || v.load_uri(&clean));
                            return true;
                        }
                        if insecure_check(id, v, uri.as_str()) {
                            decision.ignore();
                            return true;
                        }
                    }
                }
                false
            }
            PolicyDecisionType::NewWindowAction => {
                // Ctrl/middle click on a link: background tab.
                if let Some(nav) = decision.downcast_ref::<NavigationPolicyDecision>() {
                    if let Some(action) = nav.navigation_action() {
                        let bg = action.mouse_button() == 2 || action.modifiers() & 4 != 0; // GDK_CONTROL_MASK
                        if bg {
                            if let Some(req) = action.request() {
                                if let Some(u) = req.uri() {
                                    new_tab(Some(u.to_string()), false);
                                    decision.ignore();
                                    return true;
                                }
                            }
                        }
                    }
                }
                false
            }
            PolicyDecisionType::Response => {
                // Files the engine cannot show are downloaded; PDFs are shown by
                // BrowserCraft's viewer (pdf.rs) instead.
                if let Some(r) = decision.downcast_ref::<ResponsePolicyDecision>() {
                    let mime = r.response().and_then(|x| x.mime_type()).map(|m| m.to_ascii_lowercase()).unwrap_or_default();
                    let uri = r.request().and_then(|x| x.uri()).map(|u| u.to_string()).unwrap_or_default();
                    let pdf = mime == "application/pdf" || mime == "application/x-pdf"
                        || (mime == "application/octet-stream" && uri.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase().ends_with(".pdf"));
                    if pdf && r.is_main_frame_main_resource() && !uri.is_empty() {
                        crate::pdf::want_view(&uri, id);
                        decision.download();
                        return true;
                    }
                    if !r.is_mime_type_supported() && r.is_main_frame_main_resource() {
                        decision.download();
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    });
    view.connect_close(move |_| {
        if let Some(i) = app::with(|s| s.tab_index(id)).flatten() {
            close_tab(i);
        }
    });
    view.connect_enter_fullscreen(|_| {
        crate::window::set_fullscreen(true);
        false
    });
    view.connect_leave_fullscreen(|_| {
        crate::window::set_fullscreen(false);
        false
    });
    view.connect_web_process_terminated(move |v, _| {
        util::log("a page process ended unexpectedly - reloading the tab");
        crate::selftest::recovered();
        v.reload();
    });
    // A page process that stops answering (the page loads forever, Reload
    // doesn't help): after 5 seconds it is ended, and the tab loads again
    // with a new one (above), like closing the tab and opening it again.
    view.connect_is_web_process_responsive_notify(|v| {
        if v.is_web_process_responsive() {
            return;
        }
        let weak = v.downgrade();
        gtk::glib::timeout_add_local_once(std::time::Duration::from_secs(5), move || {
            if let Some(v) = weak.upgrade() {
                if !v.is_web_process_responsive() {
                    util::log("a page process stopped answering - starting it again");
                    v.terminate_web_process();
                }
            }
        });
    });
    let weak = view.downgrade();
    ucm.connect_script_message_received(Some("suppa"), move |_, msg| {
        let Some(view) = weak.upgrade() else { return };
        let text = msg.js_value().map(|v| v.to_str().to_string()).unwrap_or_default();
        on_page_message(&view, id, &text);
    });
}

/// Runs JavaScript in a page (result ignored).
pub fn run_js(view: &WebView, js: &str) {
    view.evaluate_javascript(js, None, None, None::<&gtk::gio::Cancellable>, |_| {});
}

/// Messages from pages: BrowserCraft's settings page, favicons, ad-block class lists.
fn on_page_message(view: &WebView, id: u32, text: &str) {
    let uri = view.uri().map(|u| u.to_string()).unwrap_or_default();
    if uri.starts_with(SETTINGS_URL) {
        crate::settings_page::on_message(view, text);
        return;
    }
    if let Some(host) = crate::pages::host_of_page(&uri) {
        crate::pages::on_message(view, &host, text);
        return;
    }
    if let Some(json) = text.strip_prefix("suppa-media:") {
        crate::media::on_page(id, json);
        return;
    }
    if let Some(name) = text.strip_prefix("suppa-key:") {
        let cmd = match name {
            "star" => crate::app::CMD_STAR,
            "search" => crate::app::CMD_FOCUS_ADDRESS,
            "mute" => crate::app::CMD_MUTE_TAB,
            "source" => crate::app::CMD_VIEW_SOURCE,
            _ => return,
        };
        crate::app::post_command(cmd);
        return;
    }
    // Forms (scripts/forms.js): key button, sign-ins, sent addresses / cards.
    let incognito = app::with(|s| s.tab(id).map(|t| t.incognito)).flatten().unwrap_or(false);
    for (prefix, what) in [("suppa-fill:", 0), ("suppa-login-submit:", 1), ("suppa-form-save:", 2)] {
        if let Some(json) = text.strip_prefix(prefix) {
            let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
            let (view, uri) = (view.clone(), uri.clone());
            app::later(move || match what {
                0 => crate::vault::on_fill_request(&view, &uri, &v, incognito),
                1 => crate::vault::on_login_submit(&uri, &v, incognito),
                _ => crate::vault::on_form_saved(&v, incognito),
            });
            return;
        }
    }
    // "Web only" on Google (scripts/webonly.js): its colours and the remembered choice.
    if text == "suppa-webonly-hello" {
        if crate::webonly::is_google(&uri) {
            let js = app::with(|s| crate::webonly::start_js(&s.accent, &s.settings)).unwrap_or_default();
            run_js(view, &js);
        }
        return;
    }
    // The "Web only" button switched (remembered for every search).
    if let Some(v) = text.strip_prefix("suppa-webonly:") {
        app::with(|s| {
            if crate::webonly::set(&mut s.settings, v) {
                crate::settings::save(&s.settings);
            }
        });
        return;
    }
    if let Some(json) = text.strip_prefix("suppa-translate:") {
        crate::translate::on_message(id, json);
        return;
    }
    // Reader mode font / size changed (scripts/reader.js).
    if let Some(json) = text.strip_prefix("suppa-reader:") {
        app::with(|s| {
            if crate::reader::on_message(&mut s.settings, json) {
                crate::settings::save(&s.settings);
            }
        });
        return;
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else { return };
    match v.get("t").and_then(|t| t.as_str()) {
        Some("suppa-icon") => {
            let u = v.get("u").and_then(|u| u.as_str()).unwrap_or("").to_string();
            if u.starts_with("http") {
                let normal = app::with(|s| {
                    let t = s.tab_mut(id)?;
                    t.favicon = u.clone();
                    Some(!t.incognito)
                })
                .flatten()
                .unwrap_or(false);
                if normal {
                    crate::history::learn_icon(&uri, &u);
                }
                ui::request_sync();
            }
        }
        Some("suppa-cos") => {
            let on = app::with(|s| s.settings.adblock && !s.settings.is_allowed(&util::host_of(&uri))).unwrap_or(false);
            if on {
                let js = adblock::generic_hide_script(&uri, text);
                if !js.is_empty() {
                    run_js(view, &js);
                }
            }
        }
        _ => {}
    }
}

// ---- Tab operations ---------------------------------------------------------------------

/// Creates the view of tab `idx` if it was unloaded (or never loaded).
fn ensure_view(idx: usize) {
    let Some(Some((id, inc, url))) =
        app::with(|s| s.tabs.get(idx).filter(|t| t.view.is_none()).map(|t| (t.id, t.incognito, t.url.clone())))
    else {
        return;
    };
    let Some(view) = make_view(id, inc, None) else { return };
    app::with(|s| {
        if let Some(t) = s.tab_mut(id) {
            t.view = Some(view.clone());
        }
        s.pages.add_named(&view, &id.to_string());
    });
    view.show();
    view.load_uri(&fix_url(&url));
}

/// Opens a tab (url None = home page). `select`: switch to it.
pub fn new_tab(url: Option<String>, select: bool) -> Option<usize> {
    add_tab(url, select, false)
}

pub fn new_incognito_url(url: String) {
    add_tab(Some(url), true, true);
}

pub fn new_incognito() {
    add_tab(None, true, true);
}

fn add_tab(url: Option<String>, select: bool, incognito: bool) -> Option<usize> {
    // Ctrl+T / + button: the cursor goes to the address bar.
    let focus_address = select && url.is_none();
    let url = url.unwrap_or_else(|| app::with(|s| s.settings.home.clone()).unwrap_or_default());
    let idx = app::with(|s| {
        let id = s.next_id;
        s.next_id += 1;
        let mut t = Tab::new(id, url);
        t.incognito = incognito;
        t.focus_address = focus_address;
        // New tabs go after the current one's group / right after it.
        let at = if s.tabs.is_empty() { 0 } else { s.tabs.len() };
        s.tabs.insert(at, t);
        at
    })?;
    ensure_view(idx);
    if select {
        activate(idx);
    }
    ui::request_sync();
    crate::window::save_session_soon();
    Some(idx)
}

/// Adds tabs from the saved session without loading them (only the active one loads).
pub fn restore(urls: Vec<String>, active: usize) {
    app::with(|s| {
        for u in urls {
            let id = s.next_id;
            s.next_id += 1;
            s.tabs.push(Tab::new(id, u));
        }
    });
    activate(active);
}

pub fn activate(idx: usize) {
    let ok = app::with(|s| idx < s.tabs.len()).unwrap_or(false);
    if !ok {
        return;
    }
    ensure_view(idx);
    let r = app::with(|s| {
        s.active = idx;
        let t = &mut s.tabs[idx];
        t.last_active = Instant::now();
        let focus_addr = std::mem::take(&mut t.focus_address);
        // A selected tab is never inside a collapsed group.
        let g = t.group;
        if let Some(gr) = s.groups.iter_mut().find(|x| x.id == g) {
            gr.collapsed = false;
        }
        (s.pages.clone(), s.tabs[idx].id, s.tabs[idx].view.clone(), focus_addr)
    });
    let Some((pages, id, view, focus_addr)) = r else { return };
    pages.set_visible_child_name(&id.to_string());
    if focus_addr || view.as_ref().map(|v| is_newtab(&v.uri().map(|u| u.to_string()).unwrap_or_default())).unwrap_or(false) {
        ui::focus_address();
    } else if let Some(v) = view {
        v.grab_focus();
    }
    ui::request_sync();
    crate::window::save_session_soon();
}

pub fn close_tab(idx: usize) {
    let r = app::with(|s| {
        if idx >= s.tabs.len() {
            return None;
        }
        let t = s.tabs.remove(idx);
        if !t.incognito && !t.url.is_empty() {
            s.closed.push((t.url.clone(), idx));
            if s.closed.len() > 30 {
                s.closed.remove(0);
            }
        }
        if let Some(v) = &t.view {
            s.pages.remove(v);
        }
        crate::groups::cleanup(s);
        let empty = s.tabs.is_empty();
        if !empty {
            if s.active > idx || s.active >= s.tabs.len() {
                s.active = s.active.saturating_sub(1);
            }
            s.active = s.active.min(s.tabs.len() - 1);
        }
        if !s.tabs.iter().any(|t| t.incognito) {
            s.private_ctx = None; // forget everything of the private tabs
        }
        Some((empty, s.active, t.view))
    });
    let Some(Some((empty, active, view))) = r else { return };
    drop(view);
    if empty {
        crate::window::close_window(false);
        return;
    }
    activate(active);
}

pub fn close_active() {
    if let Some(i) = app::with(|s| s.active) {
        close_tab(i);
    }
}

pub fn close_others_except(idx: usize) {
    let keep = app::with(|s| s.tabs.get(idx).map(|t| t.id)).flatten();
    let Some(keep) = keep else { return };
    loop {
        let next = app::with(|s| s.tabs.iter().position(|t| t.id != keep)).flatten();
        match next {
            Some(i) => close_tab(i),
            None => break,
        }
    }
}

pub fn reopen_closed() {
    if let Some(Some((url, pos))) = app::with(|s| s.closed.pop()) {
        if let Some(i) = new_tab(Some(url), false) {
            let to = pos.min(app::with(|s| s.tabs.len().saturating_sub(1)).unwrap_or(0));
            move_tab(i, to);
            activate(to);
        }
    }
}

pub fn move_tab(from: usize, to: usize) {
    app::with(|s| {
        if from >= s.tabs.len() || to >= s.tabs.len() || from == to {
            return;
        }
        let active_id = s.tabs[s.active].id;
        let t = s.tabs.remove(from);
        s.tabs.insert(to, t);
        if let Some(i) = s.tab_index(active_id) {
            s.active = i;
        }
        crate::groups::after_move(s, to);
    });
    ui::request_sync();
    crate::window::save_session_soon();
}

/// Dragged a tab out of the window: it opens in a new BrowserCraft window.
pub fn detach(idx: usize) {
    let r = app::with(|s| (s.tabs.len() > 1).then(|| s.tabs.get(idx).map(|t| (t.url.clone(), t.incognito))).flatten());
    let Some(Some((url, inc))) = r else { return };
    let mut cmd = std::process::Command::new(crate::scripts::exe_path());
    cmd.arg("--window");
    if inc {
        cmd.arg("--incognito");
    }
    cmd.arg(url);
    if cmd.spawn().is_ok() {
        close_tab(idx);
    }
}

pub fn navigate_active(text: &str) {
    let url = fix_url(text);
    let r = app::with(|s| {
        let a = s.active;
        s.tabs.get_mut(a).map(|t| {
            t.url = url.clone();
            a
        })
    });
    let Some(Some(idx)) = r else { return };
    ensure_view(idx);
    if let Some(Some(v)) = app::with(|s| s.tabs.get(idx).and_then(|t| t.view.clone())) {
        v.load_uri(&url);
        v.grab_focus();
    }
}

/// Reader mode on the current page, or back to the page (≡ -> Reader mode, F9).
pub fn reader() {
    let text = crate::reader::texts();
    let r = app::with(|s| {
        let t = s.active_tab()?;
        let v = t.view.clone()?;
        util::is_web_url(&t.url).then(|| (v, crate::reader::script(&s.settings, &crate::ui::accent_for_bar(&s.settings), text)))
    })
    .flatten();
    if let Some((v, js)) = r {
        run_js(&v, &js);
    }
}

pub fn active_view() -> Option<WebView> {
    app::with(|s| s.active_tab().and_then(|t| t.view.clone())).flatten()
}

pub fn reload_index(idx: usize) {
    if let Some(Some(v)) = app::with(|s| s.tabs.get(idx).and_then(|t| t.view.clone())) {
        v.reload();
    }
}

pub fn duplicate_index(idx: usize) {
    let r = app::with(|s| s.tabs.get(idx).map(|t| (t.url.clone(), t.incognito))).flatten();
    if let Some((url, inc)) = r {
        if inc {
            new_incognito_url(url);
        } else if let Some(i) = new_tab(Some(url), true) {
            move_tab(i, idx + 1);
        }
    }
}

pub fn select_relative(d: i32) {
    let r = app::with(|s| {
        let n = s.tabs.len() as i32;
        (n > 0).then(|| ((s.active as i32 + d).rem_euclid(n)) as usize)
    });
    if let Some(Some(i)) = r {
        activate(i);
    }
}

/// Background tabs not used for a while are unloaded to free memory
/// (Settings -> Unload background tabs after). They load again when selected.
pub fn unload_idle() {
    let minutes = app::with(|s| s.settings.discard_minutes).unwrap_or(0);
    if minutes == 0 {
        return;
    }
    let views = app::with(|s| {
        let active = s.active;
        let mut out = Vec::new();
        for (i, t) in s.tabs.iter_mut().enumerate() {
            let idle = t.last_active.elapsed().as_secs() >= minutes * 60;
            if i != active && idle && !t.incognito && !t.loading && !t.awake && !t.playing() {
                if let Some(v) = t.view.take() {
                    out.push(v);
                }
            }
        }
        for v in &out {
            s.pages.remove(v);
        }
        out
    })
    .unwrap_or_default();
    if !views.is_empty() {
        util::log(&format!("unloaded {} background tab(s)", views.len()));
        ui::request_sync();
    }
}

/// All background tabs unloaded now (≡ -> Sleep background tabs now).
pub fn unload_all_background() {
    let views = app::with(|s| {
        let active = s.active;
        let mut out = Vec::new();
        for (i, t) in s.tabs.iter_mut().enumerate() {
            if i != active && !t.incognito && !t.playing() {
                if let Some(v) = t.view.take() {
                    out.push(v);
                }
            }
        }
        for v in &out {
            s.pages.remove(v);
        }
        out
    })
    .unwrap_or_default();
    drop(views);
    ui::request_sync();
}

/// Opens one of BrowserCraft's own pages (History, Downloads): an open one is reused.
pub fn open_internal(url: &str) {
    // The same page already open (any section of it): that tab is used.
    let page = url.split('#').next().unwrap_or(url);
    let open = app::with(|s| s.tabs.iter().position(|t| t.url.starts_with(page)).map(|i| (i, s.tabs[i].url.clone()))).flatten();
    match open {
        Some((i, now)) => {
            activate(i);
            // A section of the page was asked for (e.g. Settings -> Passwords): go there.
            if url.contains('#') && now != url {
                if let Some(v) = active_view() {
                    v.load_uri(url);
                }
            }
        }
        None => {
            new_tab(Some(url.to_string()), true);
        }
    }
}

// ---- sites without HTTPS ---------------------------------------------------------------

thread_local! {
    /// Sites allowed without HTTPS in this session ("Continue").
    static HTTP_OK: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The site asked about pop-ups right now (more pop-ups meanwhile are just blocked).
    static POPUP_ASKING: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The local network and this PC (routers, NAS, dev servers) are not warned about.
fn is_local(host: &str) -> bool {
    let h = host.trim_matches(['[', ']']);
    if h == "localhost" || h.ends_with(".local") || h.ends_with(".lan") || h.ends_with(".home") || !h.contains('.') {
        return true;
    }
    if let Ok(ip) = h.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v) => v.is_private() || v.is_loopback() || v.is_link_local(),
            std::net::IpAddr::V6(v) => v.is_loopback() || (v.segments()[0] & 0xfe00) == 0xfc00,
        };
    }
    false
}

/// A navigation to an http:// address: https:// is tried instead. True when
/// the navigation was replaced (the decision is then ignored).
fn insecure_check(id: u32, view: &WebView, uri: &str) -> bool {
    if !uri.starts_with("http://") || !app::with(|s| s.settings.http_warning).unwrap_or(true) {
        return false;
    }
    let host = util::host_of(uri);
    if is_local(&host) || HTTP_OK.with(|l| l.borrow().contains(&host)) {
        return false;
    }
    // Already tried https:// for this address (it sent us back to http://): ask.
    let tried = app::with(|s| s.tab(id).and_then(|t| t.https_try.clone())).flatten();
    if tried.is_some() {
        app::with(|s| s.tab_mut(id).map(|t| t.https_try = None));
        let orig = uri.to_string();
        app::later(move || insecure_warning(id, orig));
        return true;
    }
    app::with(|s| s.tab_mut(id).map(|t| t.https_try = Some(uri.to_string())));
    let secure = format!("https://{}", &uri["http://".len()..]);
    let v = view.clone();
    app::later(move || v.load_uri(&secure));
    true
}

/// The https:// try of an http:// address failed: warn now.
fn https_failed(id: u32, uri: &str) {
    if !uri.starts_with("https://") {
        return;
    }
    let orig = app::with(|s| {
        let t = s.tab_mut(id)?;
        let o = t.https_try.clone()?;
        (o["http://".len()..] == uri["https://".len()..]).then(|| t.https_try.take()).flatten()
    })
    .flatten();
    if let Some(orig) = orig {
        app::later(move || insecure_warning(id, orig));
    }
}

/// The site has no working HTTPS: Continue (allowed for this session) or Close.
fn insecure_warning(id: u32, url: String) {
    let host = util::host_of(&url);
    let text = crate::i18n::trf(
        "{} does not use a secure connection (HTTPS). What you send or see there can be read or changed by others on the network. Don't enter passwords or card details there.",
        &[&host],
    );
    crate::popup::confirm("This site is not secure", &text, "Continue", "Close", move |go| {
        let Some((view, idx)) = app::with(|s| {
            let i = s.tab_index(id)?;
            Some((s.tabs.get(i)?.view.clone()?, i))
        })
        .flatten() else {
            return;
        };
        if go {
            HTTP_OK.with(|l| l.borrow_mut().push(host.clone()));
            view.load_uri(&url);
        } else if !view.can_go_back() {
            // Nothing else in this tab: close it.
            close_tab(idx);
        }
    });
}

// ---- site permissions (camera, microphone, location, notifications) --------------------

fn tab_incognito(id: u32) -> bool {
    app::with(|s| s.tab(id).map(|t| t.incognito)).flatten().unwrap_or(false)
}

fn on_permission(id: u32, view: &WebView, req: &webkit2gtk::PermissionRequest) -> bool {
    use webkit2gtk::UserMediaPermissionRequestExt;
    let url = view.uri().map(|u| u.to_string()).unwrap_or_default();
    let site = crate::permissions::site_of(&url);
    let incognito = tab_incognito(id);
    let kinds: Vec<&str> = if let Some(m) = req.downcast_ref::<webkit2gtk::UserMediaPermissionRequest>() {
        let mut k = Vec::new();
        if m.is_for_video_device() {
            k.push("camera");
        }
        if m.is_for_audio_device() {
            k.push("microphone");
        }
        if k.is_empty() {
            return false; // screen sharing: the engine's own handling
        }
        k
    } else if req.downcast_ref::<webkit2gtk::GeolocationPermissionRequest>().is_some() {
        vec!["location"]
    } else if req.downcast_ref::<webkit2gtk::NotificationPermissionRequest>().is_some() {
        if !crate::notify::enabled() {
            req.deny();
            return true;
        }
        vec!["notifications"]
    } else if req.downcast_ref::<webkit2gtk::DeviceInfoPermissionRequest>().is_some() {
        // The names of cameras and microphones: given to sites allowed to use one.
        let ok = ["camera", "microphone"].iter().any(|k| crate::permissions::get(&site, k, incognito) == Some(true));
        if ok { req.allow() } else { req.deny() }
        return true;
    } else {
        return false; // the engine's default
    };
    if !util::is_web_url(&url) || site.is_empty() {
        req.deny();
        return true;
    }
    match crate::permissions::get_all(&site, &kinds, incognito) {
        Some(true) => req.allow(),
        Some(false) => req.deny(),
        None => {
            let req = req.clone();
            let text = crate::i18n::trf(crate::permissions::ask_text(&kinds), &[&site]);
            let kinds: Vec<String> = kinds.iter().map(|k| k.to_string()).collect();
            crate::popup::ask_permission(crate::permissions::ask_title(&kinds.iter().map(String::as_str).collect::<Vec<_>>()), &text, move |a| {
                if let Some(a) = a {
                    for k in &kinds {
                        crate::permissions::set(&site, k, Some(a), incognito);
                    }
                }
                if a == Some(true) { req.allow() } else { req.deny() }
            });
        }
    }
    true
}

/// A page opened a pop-up window by itself (not after a click): allowed for
/// sites given "Pop-ups"; else blocked, and the first time the site is asked.
fn popup_allowed(id: u32, opener: &WebView, target: &str) -> bool {
    let url = opener.uri().map(|u| u.to_string()).unwrap_or_default();
    let site = crate::permissions::site_of(&url);
    let incognito = tab_incognito(id);
    match crate::permissions::get(&site, "popups", incognito) {
        Some(a) => a,
        None => {
            if site.is_empty() {
                return false;
            }
            if POPUP_ASKING.with(|a| a.borrow().as_deref() == Some(site.as_str())) {
                return false; // already asking this site
            }
            POPUP_ASKING.with(|a| *a.borrow_mut() = Some(site.clone()));
            let text = crate::i18n::trf(crate::permissions::ask_text(&["popups"]), &[&site]);
            let target = target.to_string();
            crate::popup::ask_permission(crate::permissions::ask_title(&["popups"]), &text, move |a| {
                POPUP_ASKING.with(|x| *x.borrow_mut() = None);
                if let Some(a) = a {
                    crate::permissions::set(&site, "popups", Some(a), incognito);
                }
                if a == Some(true) && util::is_web_url(&target) {
                    if incognito {
                        new_incognito_url(target);
                    } else {
                        new_tab(Some(target), true);
                    }
                }
            });
            false
        }
    }
}

// ---- right-click menu of pages -------------------------------------------------------

fn context_menu(id: u32, view: &WebView, menu: &webkit2gtk::ContextMenu, hit: &webkit2gtk::HitTestResult) {
    use gtk::gio;
    use crate::i18n::tr;
    let add = |name: &str, label: &str, f: Box<dyn Fn()>| {
        let a = gio::SimpleAction::new(name, None);
        a.connect_activate(move |_, _| f());
        menu.append(&webkit2gtk::ContextMenuItem::from_gaction(&a, label, None));
    };
    let mut sep = true;
    let mut separator = || {
        if sep {
            menu.append(&webkit2gtk::ContextMenuItem::new_separator());
            sep = false;
        }
    };
    if hit.context_is_selection() {
        separator();
        let v = view.clone();
        add(
            "suppa-translate",
            &tr("Translate selection"),
            Box::new(move || {
                v.evaluate_javascript("String(window.getSelection())", None, None, None::<&gtk::gio::Cancellable>, |r| {
                    let text = r.ok().map(|x| x.to_str().to_string()).unwrap_or_default();
                    crate::translate::selection(&text);
                });
            }),
        );
    }
    let page = view.uri().map(|u| u.to_string()).unwrap_or_default();
    let src = if hit.context_is_media() { hit.media_uri().map(|u| u.to_string()).unwrap_or_default() } else { String::new() };
    if hit.context_is_media() || crate::savemedia::is_video_page(&page) {
        separator();
        for audio in [false, true] {
            let (page, src) = (page.clone(), src.clone());
            add(
                if audio { "suppa-save-mp3" } else { "suppa-save-video" },
                &tr(if audio { "Save as MP3" } else { "Save video" }),
                Box::new(move || {
                    let (page, src) = (page.clone(), src.clone());
                    app::later(move || crate::savemedia::save(page, src, audio));
                }),
            );
        }
    }
    let _ = id;
}

/// Middle-click on Back / Forward: the previous / next page of this tab opens
/// in a new tab right next to it, in the background (like Chrome).
pub fn open_history_entry(dir: i32) {
    let r = app::with(|s| s.active_tab().and_then(|t| Some((t.view.clone()?, t.incognito, s.active)))).flatten();
    let Some((view, inc, at)) = r else { return };
    let Some(list) = view.back_forward_list() else { return };
    let item = if dir < 0 { list.back_item() } else { list.forward_item() };
    let Some(url) = item.and_then(|i| i.uri()).map(|u| u.to_string()).filter(|u| !u.is_empty() && u != "about:blank") else { return };
    if let Some(i) = add_tab(Some(url), false, inc) {
        move_tab(i, (at + 1).min(i));
    }
}
