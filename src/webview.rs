// WebView2 environment and per-tab browser setup + event wiring.
use std::time::Instant;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState, VK_CONTROL, VK_MBUTTON, VK_MENU, VK_SHIFT};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR;
use windows::core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, w};

use crate::app::{self, *};
use crate::{adblock, extensions, newtab, popup, shortcuts, tabs, ui, util};

/// Extra Chromium switches: turn off Edge-only extras we don't need, and use
/// every CPU core / the GPU for drawing pages (Chromium already runs each site,
/// the GPU and the network in their own processes, spread over all cores):
///  * num-raster-threads=4: pages are drawn by 4 threads in parallel (Chromium's maximum)
///  * gpu-rasterization + zero-copy: drawing goes to the graphics card
///  * ParallelDownloading: big downloads use several connections at once
///
/// Less RAM / background work:
///  * process-per-site: all tabs of one site share one process (big RAM saving
///    with several tabs of the same site)
///  * no-pings: no <a ping> tracking requests
///  * Chromium background services BrowserCraft doesn't use are off (translate,
///    optimization hints, cast/media router, domain reliability reports)
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,msEdgeShoppingUI,msEdgeEnhanceImagesEnabled,msEdgeTranslate,\
Translate,OptimizationHints,OptimizationGuideModelDownloading,MediaRouter,DialMediaRouteProvider,InterestFeedContentSuggestions \
--enable-features=BackForwardCache,ParallelDownloading \
--num-raster-threads=4 --enable-gpu-rasterization --enable-zero-copy \
--process-per-site --no-pings --disable-domain-reliability";

pub fn create_environment(hwnd: HWND) {
    let options = CoreWebView2EnvironmentOptions::default();
    let options: ICoreWebView2EnvironmentOptions = options.into();
    unsafe {
        let _ = options.SetAdditionalBrowserArguments(&HSTRING::from(BROWSER_ARGS));
        // Chosen interface language: also the engine's own texts (page
        // right-click menu, form messages). "auto" leaves Windows' language.
        let setting = app::with(|s| s.settings.language.clone()).unwrap_or_default();
        if crate::i18n::LANGS.contains(&setting.as_str()) {
            let _ = options.SetLanguage(&HSTRING::from(setting));
        }
        if let Ok(o6) = options.cast::<ICoreWebView2EnvironmentOptions6>() {
            let _ = o6.SetAreBrowserExtensionsEnabled(true);
        }
    }
    let user_data = util::sub_dir("UserData");
    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |res, env| {
        match (res, env) {
            (Ok(()), Some(env)) => on_environment(env),
            (r, _) => {
                let msg = format!(
                    "Could not start the WebView2 engine ({:?}).\n\nInstall the Microsoft Edge WebView2 Runtime from\nhttps://go.microsoft.com/fwlink/p/?LinkId=2124703",
                    r.err()
                );
                util::message_box(hwnd, &msg, MB_ICONERROR);
            }
        }
        Ok(())
    }));
    unsafe {
        if let Err(e) = CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &HSTRING::from(user_data.as_os_str()),
            &options,
            &handler,
        ) {
            util::message_box(hwnd, &format!("WebView2 is not available: {e}"), MB_ICONERROR);
        }
    }
}

fn on_environment(env: ICoreWebView2Environment) {
    let mut ver = PWSTR::null();
    unsafe {
        let _ = env.BrowserVersionString(&mut ver);
    }
    let ver = util::take_pwstr(ver);
    let hwnd = app::with(|s| {
        s.env = Some(env.clone());
        s.browser_version = ver.split(' ').next().unwrap_or("").to_string();
        s.hwnd
    })
    .unwrap_or_default();
    watch_engine(&env);
    // Top bar (scripts\ui.html) first, then the page, then the menu popup
    // (it isn't needed before the page; a menu asked for earlier waits for it).
    ui::create(&env, hwnd);
    // Load the active tab (others stay lazy).
    if let Some(a) = app::with(|s| s.active) {
        tabs::activate(a);
    }
    crate::popup::create(&env);
}

/// When the engine itself (WebView2's main process) dies - seen after the PC
/// sat idle for hours - every view in the window goes with it: the bar and the
/// page stay black. BrowserCraft then saves the tabs and starts again.
fn watch_engine(env: &ICoreWebView2Environment) {
    let _ = ENGINE_STARTED.set(Instant::now());
    let Ok(env5) = env.cast::<ICoreWebView2Environment5>() else { return };
    let mut token = 0i64;
    unsafe {
        let _ = env5.add_BrowserProcessExited(
            &BrowserProcessExitedEventHandler::create(Box::new(move |_, args| {
                let mut kind = COREWEBVIEW2_BROWSER_PROCESS_EXIT_KIND::default();
                if let Some(a) = &args {
                    let _ = a.BrowserProcessExitKind(&mut kind);
                }
                if kind == COREWEBVIEW2_BROWSER_PROCESS_EXIT_KIND_FAILED {
                    engine_failed();
                }
                Ok(())
            })),
            &mut token,
        );
    }
}

/// When the engine was started (see `engine_failed`).
static ENGINE_STARTED: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// The engine died: start again with the same tabs (once; not when it dies
/// right after starting, which would only repeat).
fn engine_failed() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::SeqCst) {
        return;
    }
    if ENGINE_STARTED.get().is_none_or(|t| t.elapsed().as_secs() < 30) {
        util::log("engine (WebView2) stopped right after start - not restarting");
        return;
    }
    util::log("engine (WebView2) stopped - restarting with the same tabs");
    app::later(crate::window::restart_after_engine_died);
}

pub fn set_memory_low(c: &ICoreWebView2Controller, low: bool) {
    unsafe {
        if let Ok(wv) = c.CoreWebView2() {
            if let Ok(w19) = wv.cast::<ICoreWebView2_19>() {
                let _ = w19.SetMemoryUsageTargetLevel(if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                });
            }
        }
    }
}

/// Starts creating the WebView for tab `id` (async).
pub fn create(id: u32) {
    let r = app::with(|s| {
        let env = s.env.clone()?;
        let hwnd = s.hwnd;
        let t = s.tab_mut(id)?;
        if t.creating || t.controller.is_some() {
            return None;
        }
        t.creating = true;
        let inc = t.incognito;
        ui::update_tab_by_id(s, id);
        Some((env, hwnd, inc))
    })
    .flatten();
    let Some((env, hwnd, incognito)) = r else { return };
    // A new page view starts in the theme's background colour instead of white
    // (no white flash when opening or waking a tab). WebView2 reads this when the
    // view is created; setup() switches to white once the page's content loads.
    let bg = app::with(|s| s.ui.bg.0).unwrap_or(0x161616);
    let argb = format!("FF{:02X}{:02X}{:02X}", bg & 255, (bg >> 8) & 255, (bg >> 16) & 255);
    unsafe {
        std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", argb);
    }
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |res, ctrl| {
        match (res, ctrl) {
            (Ok(()), Some(c)) => setup(id, c),
            _ => {
                app::with(|s| {
                    if let Some(t) = s.tab_mut(id) {
                        t.creating = false;
                    }
                });
            }
        }
        Ok(())
    }));
    unsafe {
        // Incognito: an InPrivate profile (cookies, history, cache are thrown away).
        let started = if incognito {
            match env.cast::<ICoreWebView2Environment10>().and_then(|e10| {
                let opts = e10.CreateCoreWebView2ControllerOptions()?;
                opts.SetProfileName(w!("Incognito"))?;
                opts.SetIsInPrivateModeEnabled(true)?;
                e10.CreateCoreWebView2ControllerWithOptions(hwnd, &opts, &handler)
            }) {
                Ok(()) => Ok(()),
                Err(e) => {
                    util::log(&format!("incognito tab failed: {e}"));
                    Err(e)
                }
            }
        } else {
            env.CreateCoreWebView2Controller(hwnd, &handler)
        };
        if started.is_err() {
            app::with(|s| {
                if let Some(t) = s.tab_mut(id) {
                    t.creating = false;
                }
            });
        }
    }
}

pub fn get_str(f: impl FnOnce(&mut PWSTR) -> windows::core::Result<()>) -> String {
    let mut p = PWSTR::null();
    if f(&mut p).is_ok() { util::take_pwstr(p) } else { String::new() }
}

fn setup(id: u32, controller: ICoreWebView2Controller) {
    let Ok(wv) = (unsafe { controller.CoreWebView2() }) else { return };
    configure(&wv);
    // After restoring a backup: cookies (website logins) go back in now.
    if !app::with(|s| s.tab(id).map(|t| t.incognito).unwrap_or(false)).unwrap_or(false) {
        crate::backup::import_pending_cookies(&wv);
    }
    // Registered before the first Navigate, so it runs on the very first page too.
    if app::with(|s| s.settings.auto_cookies).unwrap_or(false) {
        add_cookie_script(id, &wv);
    }
    add_early_script(id, &wv);
    register_events(id, &controller, &wv);
    // Theme colour until the first page starts drawing, then the normal white base
    // (pages without a background of their own look as in any browser).
    unsafe {
        let bg = app::with(|s| s.ui.bg.0).unwrap_or(0x161616);
        if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
            let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: bg as u8, G: (bg >> 8) as u8, B: (bg >> 16) as u8 });
            let done = std::rc::Rc::new(std::cell::Cell::new(false));
            let mut token = 0i64;
            let _ = wv.add_ContentLoading(
                &ContentLoadingEventHandler::create(Box::new(move |_, _| {
                    if !done.replace(true) {
                        let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 255, G: 255, B: 255 });
                    }
                    Ok(())
                })),
                &mut token,
            );
        }
    }

    let r = app::with(|s| {
        let rect = ui::content_rect(s);
        let active = s.is_active(id);
        let minimized = s.minimized;
        let t = s.tab_mut(id)?;
        t.controller = Some(controller.clone());
        t.webview = Some(wv.clone());
        t.creating = false;
        t.last_active = Instant::now();
        let pending = t.pending_new_window.take();
        let url = t.url.clone();
        let focus_addr = std::mem::take(&mut t.focus_address);
        ui::update_tab_by_id(s, id);
        Some((rect, active && !minimized, pending, url, focus_addr))
    })
    .flatten();
    // A new page window can land anywhere in the stack: the bar goes back under
    // all pages, the floating window buttons above them.
    ui::restack();

    let Some((rect, visible, pending, url, focus_addr)) = r else {
        // Tab was closed while the WebView was being created.
        let _ = unsafe { controller.Close() };
        return;
    };
    unsafe {
        let _ = controller.SetBounds(rect);
        let _ = controller.SetIsVisible(visible);
        set_memory_low(&controller, !visible);
        match pending {
            Some((args, deferral)) => {
                let _ = args.SetNewWindow(&wv);
                let _ = args.SetHandled(true);
                let _ = deferral.Complete();
            }
            None => {
                let _ = wv.Navigate(&HSTRING::from(url.as_str()));
            }
        }
        if visible && focus_addr {
            ui::focus_address();
        } else if visible && !newtab::is_newtab(&url) {
            let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }
    extensions::on_webview_ready(&wv);
    crate::downloads::apply_folder(&wv);
}

fn add_cookie_script(id: u32, wv: &ICoreWebView2) {
    let mode = app::with(|s| s.settings.cookie_mode.clone()).unwrap_or_default();
    let js = format!("window.__suppaCookieMode = {};\n{}", serde_json::Value::from(mode), crate::scripts::cookie_script());
    unsafe {
        let _ = wv.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(js),
            &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |res, sid| {
                if res.is_ok() {
                    app::with(|s| {
                        if let Some(t) = s.tab_mut(id) {
                            t.cookie_script_id = Some(sid);
                        }
                    });
                }
                Ok(())
            })),
        );
    }
}

/// Changes each time YouTube's script is made again: a registration that
/// finishes after that is an old one and is taken out again.
static EARLY_GEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// YouTube's ad-block script (adblock::early_script), registered before the
/// tab's pages load so it always runs before YouTube's own code.
fn add_early_script(id: u32, wv: &ICoreWebView2) {
    let js = adblock::early_script();
    if js.is_empty() {
        return;
    }
    let made = EARLY_GEN.load(std::sync::atomic::Ordering::SeqCst);
    let w = wv.clone();
    unsafe {
        let _ = wv.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(js),
            &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |res, sid| {
                if res.is_err() {
                    return Ok(());
                }
                if made != EARLY_GEN.load(std::sync::atomic::Ordering::SeqCst) {
                    let _ = w.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(sid));
                    return Ok(());
                }
                app::with(|s| {
                    if let Some(t) = s.tab_mut(id) {
                        t.early_script_id = Some(sid);
                    }
                });
                Ok(())
            })),
        );
    }
}

/// Makes YouTube's script again in every open tab: the ad blocker was loaded,
/// or it was switched on / off, for YouTube too, or YouTube's options changed.
/// Before a reload of the tab, so the reload already has the new one.
pub fn apply_early_scripts() {
    EARLY_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let tabs = app::with(|s| {
        s.tabs
            .iter_mut()
            .filter_map(|t| {
                let wv = t.webview.clone()?;
                Some((t.id, wv, t.early_script_id.take()))
            })
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for (id, wv, old) in tabs {
        if let Some(old) = old {
            unsafe {
                let _ = wv.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(old));
            }
        }
        add_early_script(id, &wv);
    }
}

/// YouTube pages that started before the ad blocker was ready load again.
pub fn reload_missed() {
    let tabs = app::with(|s| {
        s.tabs
            .iter_mut()
            .filter_map(|t| if std::mem::take(&mut t.adblock_missed) { t.webview.clone() } else { None })
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for wv in tabs {
        unsafe {
            let _ = wv.Reload();
        }
    }
}

/// Turns the cookie-banner clicker on/off in every open tab (from Settings).
pub fn apply_cookie_setting() {
    let (on, tabs) = app::with(|s| {
        let tabs: Vec<(u32, ICoreWebView2, Option<String>)> =
            s.tabs.iter().filter_map(|t| Some((t.id, t.webview.clone()?, t.cookie_script_id.clone()))).collect();
        (s.settings.auto_cookies, tabs)
    })
    .unwrap_or((false, Vec::new()));
    for (id, wv, sid) in tabs {
        // Removed and added again, so a changed mode (necessary / all) applies too.
        if let Some(sid) = sid {
            unsafe {
                let _ = wv.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(sid));
            }
            app::with(|s| {
                if let Some(t) = s.tab_mut(id) {
                    t.cookie_script_id = None;
                }
            });
        }
        if on {
            add_cookie_script(id, &wv);
        }
    }
}

/// Password saving + form autofill, from the settings.
pub fn apply_autofill(wv: &ICoreWebView2) {
    let (pw, fill) = app::with(|s| (s.settings.save_passwords, s.settings.autofill)).unwrap_or((true, true));
    unsafe {
        if let Ok(s4) = wv.Settings().and_then(|st| st.cast::<ICoreWebView2Settings4>()) {
            let _ = s4.SetIsPasswordAutosaveEnabled(pw);
            let _ = s4.SetIsGeneralAutofillEnabled(fill);
        }
    }
}

fn configure(wv: &ICoreWebView2) {
    unsafe {
        if let Ok(st) = wv.Settings() {
            let _ = st.SetIsStatusBarEnabled(true);
            let _ = st.SetAreDevToolsEnabled(true);
            let _ = st.SetIsZoomControlEnabled(true);
            let _ = st.SetAreDefaultContextMenusEnabled(true);
            let _ = st.SetIsWebMessageEnabled(true);
        }
        apply_autofill(wv);
        // Route the page's requests (incl. iframes) through the ad blocker.
        // Not those of service workers: with them routed here too (one filter
        // per tab), a site's service worker could wait for its requests
        // forever - seen on Gmail: "No connection", the page never finishing
        // and Reload not helping, until every tab of the site was closed.
        let _ = wv.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        let _ = wv.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(adblock::COLLECTOR_SCRIPT),
            None::<&ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler>,
        );
        // Chrome Web Store: "Add to BrowserCraft" uses BrowserCraft's own installer (scripts\webstore.js).
        let _ = wv.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(crate::scripts::read_text("webstore.js")),
            None::<&ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler>,
        );
        // Media info + this tab's own volume (scripts\media.js), and BrowserCraft's
        // address / card / password filling (scripts\forms.js).
        let _ = wv.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(crate::scripts::read_text("media.js")),
            None::<&ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler>,
        );
        // Flash content through Ruffle (scripts\flash.js): loads Ruffle only on a page
        // with Flash content, when Settings -> Play Flash content is on.
        let flash = app::with(|s| s.settings.flash).unwrap_or(true);
        let _ = wv.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(format!("window.__bcFlashOn = {flash};\n{}", crate::scripts::read_text("flash.js"))),
            None::<&ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler>,
        );
        // "Web only" on Google (scripts\webonly.js): only acts on Google's result pages.
        let _ = wv.AddScriptToExecuteOnDocumentCreated(
            &HSTRING::from(crate::scripts::read_text("webonly.js")),
            None::<&ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler>,
        );
        if app::with(|s| s.settings.fill_forms).unwrap_or(true) {
            let _ = wv.AddScriptToExecuteOnDocumentCreated(
                &HSTRING::from(crate::scripts::read_text("forms.js")),
                None::<&ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler>,
            );
        }
        // Your own scripts from scripts\userscripts\*.js
        for script in crate::scripts::user_scripts() {
            let _ = wv.AddScriptToExecuteOnDocumentCreated(
                &HSTRING::from(script),
                None::<&ICoreWebView2AddScriptToExecuteOnDocumentCreatedCompletedHandler>,
            );
        }
    }
}

/// Keyboard shortcuts while a page (or the top bar) has focus.
pub fn accelerator_handler() -> ICoreWebView2AcceleratorKeyPressedEventHandler {
    AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        unsafe {
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
            let _ = args.KeyEventKind(&mut kind);
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN {
                return Ok(());
            }
            let mut vk = 0u32;
            let _ = args.VirtualKey(&mut vk);
            let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
            let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
            let alt = GetKeyState(VK_MENU.0 as i32) < 0;
            if let Some(cmd) = shortcuts::map(vk, ctrl, shift, alt) {
                let _ = args.SetHandled(true);
                util::post(app::hwnd(), WM_APP_COMMAND, cmd as usize, 0);
            }
        }
        Ok(())
    }))
}

fn adblock_active_for(s: &State, doc_url: &str) -> bool {
    s.settings.adblock && !s.settings.is_allowed(&util::host_of(doc_url))
}

fn register_events(id: u32, controller: &ICoreWebView2Controller, wv: &ICoreWebView2) {
    let mut token = 0i64;
    unsafe {
        // Navigation starting: loading state + per-site ad-block script.
        let _ = wv.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |sender, args| {
                let (Some(sender), Some(args)) = (sender, args) else { return Ok(()) };
                let uri = get_str(|p| args.Uri(p));
                // Clean links: the address without its tracking parameters instead.
                if let Some(clean) = new_page_load(&args).then(|| crate::cleanurl::for_navigation(&uri)).flatten() {
                    let _ = args.SetCancel(true);
                    let w = sender.clone();
                    app::later(move || {
                        let _ = w.Navigate(&HSTRING::from(clean));
                    });
                    return Ok(());
                }
                // A site without HTTPS: try https:// first (like Chrome); only if
                // that fails, a warning (Settings -> Privacy -> Warn about ...).
                if insecure_check(id, &sender, &args, &uri) {
                    return Ok(());
                }
                let r = app::with(|s| {
                    let enabled = adblock_active_for(s, &uri);
                    let t = s.tab_mut(id)?;
                    t.loading = true;
                    t.doc_url = uri.clone();
                    t.blocked = 0;
                    t.suspended = false;
                    let old = t.doc_script_id.take();
                    // YouTube: its script is in the tab already (adblock::early_script);
                    // a page that starts before the ad blocker is ready loads again.
                    let early = enabled && adblock::is_early_host(&util::host_of(&uri));
                    if early && !adblock::is_ready() {
                        t.adblock_missed = true;
                    }
                    let early = early && t.early_script_id.is_some();
                    ui::update_tab_by_id(s, id);
                    Some((enabled && !early, old))
                })
                .flatten();
                let Some((enabled, old)) = r else { return Ok(()) };
                crate::media::on_navigation_starting(id);
                if let Some(old) = old {
                    let _ = sender.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(old));
                }
                // Per-page script: ad-block cosmetics/scriptlets.
                let script = if enabled { adblock::document_script(&uri) } else { String::new() };
                {
                    if !script.trim().is_empty() {
                        let _ = sender.AddScriptToExecuteOnDocumentCreated(
                            &HSTRING::from(script),
                            &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |res, sid| {
                                if res.is_ok() {
                                    app::with(|s| {
                                        if let Some(t) = s.tab_mut(id) {
                                            t.doc_script_id = Some(sid);
                                        }
                                    });
                                }
                                Ok(())
                            })),
                        );
                    }
                }
                Ok(())
            })),
            &mut token,
        );

        let _ = wv.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(sender) = sender else { return Ok(()) };
                let url = get_str(|p| sender.Source(p));
                let record = app::with(|s| {
                    let mut rec = None;
                    if let Some(t) = s.tab_mut(id) {
                        if !t.incognito && t.recorded != url {
                            t.recorded = url.clone();
                            rec = Some(t.title.clone());
                        }
                        t.url = url.clone();
                    }
                    ui::update_tab_by_id(s, id);
                    rec.filter(|_| !s.secondary)
                })
                .flatten();
                if record.is_some() {
                    // The title still belongs to the previous page; it follows below.
                    crate::history::record(&url, "");
                }
                Ok(())
            })),
            &mut token,
        );

        let _ = wv.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(sender) = sender else { return Ok(()) };
                let title = get_str(|p| sender.DocumentTitle(p));
                let page = app::with(|s| {
                    let mut page = None;
                    if let Some(t) = s.tab_mut(id) {
                        t.title = title.clone();
                        if !t.incognito {
                            page = Some(t.url.clone());
                        }
                    }
                    ui::update_tab_by_id(s, id);
                    page.filter(|_| !s.secondary)
                })
                .flatten();
                if let Some(url) = page {
                    crate::history::set_title(&url, &title);
                }
                Ok(())
            })),
            &mut token,
        );

        let _ = wv.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |_, _| {
                app::with(|s| {
                    if s.is_active(id) {
                        ui::refresh_toolbar(s);
                    }
                });
                Ok(())
            })),
            &mut token,
        );

        let _ = wv.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |sender, args| {
                // The https:// try of an http:// address: done, or warn now.
                let mut ok = BOOL(0);
                let mut status = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                if let Some(a) = &args {
                    let _ = a.IsSuccess(&mut ok);
                    let _ = a.WebErrorStatus(&mut status);
                }
                // The cancelled http:// navigation ends too (cancelled): that's
                // not the https:// try's result.
                let cancelled = !ok.as_bool() && status == COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED;
                // Automated test (--self-test): a page loaded in the engine.
                if crate::selftest::active() && !cancelled {
                    let url = app::with(|s| s.tab(id).map(|t| t.url.clone())).flatten().unwrap_or_default();
                    if crate::selftest::page_loaded(ok.as_bool(), &url) {
                        util::post(app::hwnd(), WM_APP_COMMAND, CMD_CLOSE_WINDOW as usize, 0);
                    }
                }
                if let Some(orig) = if cancelled { None } else { app::with(|s| s.tab_mut(id).and_then(|t| t.https_try.take())).flatten() } {
                    if !ok.as_bool() {
                        app::later(move || insecure_warning(id, orig));
                    }
                }
                let page = app::with(|s| {
                    let mut page = None;
                    if let Some(t) = s.tab_mut(id) {
                        t.loading = false;
                        page = Some(t.doc_url.clone());
                    }
                    ui::update_tab_by_id(s, id);
                    page.filter(|u| adblock_active_for(s, u))
                })
                .flatten();
                // YouTube ad skipper, in case the per-page script came too late
                // for this page (the script runs only once per page).
                if let Some(w) = &sender {
                    crate::media::on_navigated(id, w);
                }
                if let (Some(sender), Some(page)) = (sender, page) {
                    if let Some(js) = adblock::youtube_late_script(&page) {
                        let _ = sender.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
                    }
                }
                Ok(())
            })),
            &mut token,
        );

        // Popups / target=_blank / Ctrl+click -> new tab.
        let _ = wv.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let uri = get_str(|p| args.Uri(p));
                // A pop-up the page opens by itself (not after a click): only
                // for sites allowed to (Settings -> Privacy -> Site permissions).
                let mut by_user = BOOL(1);
                let _ = args.IsUserInitiated(&mut by_user);
                if !by_user.as_bool() && !popup_allowed(id, &uri) {
                    let _ = args.SetHandled(true);
                    return Ok(());
                }
                let deferral = args.GetDeferral()?;
                let background = GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 || GetAsyncKeyState(VK_MBUTTON.0 as i32) < 0;
                let incognito = app::with(|s| s.tab(id).map(|t| t.incognito)).flatten().unwrap_or(false);
                tabs::new_tab_for_window(uri, args, deferral, background, incognito);
                Ok(())
            })),
            &mut token,
        );

        let _ = wv.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                util::post(app::hwnd(), WM_APP_CLOSE_TAB_ID, id as usize, 0);
                Ok(())
            })),
            &mut token,
        );

        let _ = wv.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(sender) = sender else { return Ok(()) };
                let mut full = BOOL(0);
                let _ = sender.ContainsFullScreenElement(&mut full);
                util::post(app::hwnd(), WM_APP_FULLSCREEN, full.as_bool() as usize, 0);
                Ok(())
            })),
            &mut token,
        );

        // Network ad/tracker blocking.
        let _ = wv.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                on_resource_requested(id, &args);
                Ok(())
            })),
            &mut token,
        );

        // Downloads: our own list and popup instead of the engine's box.
        if let Ok(w4) = wv.cast::<ICoreWebView2_4>() {
            let _ = w4.add_DownloadStarting(
                &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let incognito = app::with(|s| s.tab(id).map(|t| t.incognito)).flatten().unwrap_or(false);
                    crate::downloads::on_starting(&args, incognito);
                    Ok(())
                })),
                &mut token,
            );
        }

        // Tab icon.
        if let Ok(w15) = wv.cast::<ICoreWebView2_15>() {
            let _ = w15.add_FaviconChanged(
                &FaviconChangedEventHandler::create(Box::new(move |sender, _| {
                    let Some(sender) = sender else { return Ok(()) };
                    let Ok(w15) = sender.cast::<ICoreWebView2_15>() else { return Ok(()) };
                    let fav = get_str(|p| w15.FaviconUri(p));
                    let page = app::with(|s| {
                        let page = s.tab(id).filter(|t| !t.incognito).map(|t| t.url.clone());
                        if let Some(t) = s.tab_mut(id) {
                            t.favicon = fav.clone();
                        }
                        ui::update_tab_by_id(s, id);
                        page
                    })
                    .flatten();
                    // Saved tabs of this site get its icon (imported ones have none yet).
                    if let Some(page) = page {
                        crate::saved::learn_icon(&page, &fav);
                        crate::history::learn_icon(&page, &fav);
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

        // Messages from pages: the settings page, and generic cosmetic
        // filtering (class/id list from the collector script).
        let _ = wv.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
                let (Some(sender), Some(args)) = (sender, args) else { return Ok(()) };
                let url = get_str(|p| args.Source(p));
                if util::host_of(&url) == tabs::SETTINGS_HOST && url.starts_with("https://") {
                    let json = get_str(|p| args.WebMessageAsJson(p));
                    crate::settings_page::on_message(&sender, &json);
                    return Ok(());
                }
                let host = util::host_of(&url);
                if crate::pages::is_page(&host) && url.starts_with("https://") {
                    let json = get_str(|p| args.WebMessageAsJson(p));
                    crate::pages::on_message(&sender, &host, &json);
                    return Ok(());
                }
                let msg = get_str(|p| args.TryGetWebMessageAsString(p));
                if page_message(id, &sender, &url, &msg) {
                    return Ok(());
                }
                // "Add to BrowserCraft" on the Chrome Web Store (only trusted from that site).
                if let Some(rest) = msg.strip_prefix("suppa-ext-install:") {
                    if util::host_of(&url) == "chromewebstore.google.com" && url.starts_with("https://") {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(rest) {
                            let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
                            let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
                            let css = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
                            // CSS px -> screen, with display scaling and the page's zoom.
                            let anchor = crate::pages::page_to_screen(css("x"), css("y"));
                            extensions::ask_install(id, name, anchor);
                        }
                    }
                    return Ok(());
                }
                if !msg.contains("suppa-cos") {
                    return Ok(());
                }
                let enabled = app::with(|s| adblock_active_for(s, &url)).unwrap_or(false);
                if enabled {
                    let js = adblock::generic_hide_script(&url, &msg);
                    if !js.is_empty() {
                        let _ = sender.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
                    }
                }
                Ok(())
            })),
            &mut token,
        );

        // Right-click menu on pages: same items as Edge's, drawn by the themed popup.
        if let Ok(w11) = wv.cast::<ICoreWebView2_11>() {
            let _ = w11.add_ContextMenuRequested(
                &ContextMenuRequestedEventHandler::create(Box::new(move |sender, args| {
                    let Some(args) = args else { return Ok(()) };
                    let Ok(coll) = args.MenuItems() else { return Ok(()) };
                    let mut items = context_items(&coll);
                    // "Inspect element" is always there: Edge's own item (it selects the
                    // clicked element in the developer tools), or ours if Edge left it out.
                    let has_inspect = items.iter().any(|i| i.label == "Inspect element");
                    if !has_inspect {
                        if !items.is_empty() {
                            items.push(popup::Item::sep());
                        }
                        items.push(popup::Item::new(OUR_INSPECT, crate::i18n::tr("Inspect element")).key("F12"));
                    }
                    // Right-click on a video / audio, or anywhere on a video page
                    // (YouTube, Vimeo, ...): Save video / Save as MP3.
                    let (mut media_src, mut page_url, mut on_media) = (String::new(), String::new(), false);
                    if let Ok(tg) = args.ContextMenuTarget() {
                        let mut kind = COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND::default();
                        let _ = tg.Kind(&mut kind);
                        on_media = kind == COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND_VIDEO || kind == COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND_AUDIO;
                        let mut has = BOOL(0);
                        if on_media && tg.HasSourceUri(&mut has).is_ok() && has.as_bool() {
                            media_src = get_str(|p| tg.SourceUri(p));
                        }
                        page_url = get_str(|p| tg.PageUri(p));
                    }
                    // Selected text: Translate (Google Translate, new tab).
                    let mut selection = String::new();
                    if let Ok(tg) = args.ContextMenuTarget() {
                        let mut has = BOOL(0);
                        if tg.HasSelection(&mut has).is_ok() && has.as_bool() {
                            selection = get_str(|p| tg.SelectionText(p));
                        }
                    }
                    if !selection.trim().is_empty() {
                        let short: String = selection.trim().chars().take(24).collect();
                        let more = if selection.trim().chars().count() > 24 { "…" } else { "" };
                        let mut extra = vec![
                            popup::Item::new(OUR_TRANSLATE, format!("{} \"{short}{more}\"", crate::i18n::tr("Translate"))),
                            popup::Item::sep(),
                        ];
                        extra.append(&mut items);
                        items = extra;
                    }
                    if on_media || crate::savemedia::is_video_page(&page_url) {
                        let mut extra = vec![
                            popup::Item::new(OUR_SAVE_VIDEO, crate::i18n::tr("Save video")),
                            popup::Item::new(OUR_SAVE_MP3, crate::i18n::tr("Save as MP3")),
                            popup::Item::sep(),
                        ];
                        extra.append(&mut items);
                        items = extra;
                    }
                    let mut pt = windows::Win32::Foundation::POINT::default();
                    let _ = args.Location(&mut pt);
                    let deferral = args.GetDeferral()?;
                    args.SetHandled(true)?;
                    let anchor = menu_anchor(pt);
                    let wv_for_tools = sender.clone();
                    popup::show("page", items, anchor, false, move |pick| {
                        match pick {
                            Some(OUR_INSPECT) => {
                                if let Some(w) = &wv_for_tools {
                                    let _ = w.OpenDevToolsWindow();
                                }
                            }
                            Some(OUR_TRANSLATE) => {
                                let t = selection.clone();
                                app::later(move || crate::translate::selection(&t));
                            }
                            Some(c @ (OUR_SAVE_VIDEO | OUR_SAVE_MP3)) => {
                                let (page, src) = (page_url.clone(), media_src.clone());
                                app::later(move || crate::savemedia::save(page, src, c == OUR_SAVE_MP3));
                            }
                            Some(cmd) => {
                                let _ = args.SetSelectedCommandId(cmd as i32);
                            }
                            None => {}
                        }
                        let _ = deferral.Complete();
                    });
                    Ok(())
                })),
                &mut token,
            );
        }

        // Sound: speaker icon on the tab, the player button.
        if let Ok(w8) = wv.cast::<ICoreWebView2_8>() {
            let _ = w8.add_IsDocumentPlayingAudioChanged(
                &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(w) = sender {
                        crate::media::on_audio(id, &w);
                    }
                    Ok(())
                })),
                &mut token,
            );
            let _ = w8.add_IsMutedChanged(
                &IsMutedChangedEventHandler::create(Box::new(move |sender, _| {
                    if let Some(w) = sender {
                        crate::media::on_audio(id, &w);
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

        // Camera, microphone, location, notifications: asked per site and
        // remembered (permissions.rs; Settings -> Privacy -> Site permissions).
        let _ = wv.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                on_permission(id, args);
                Ok(())
            })),
            &mut token,
        );
        if let Ok(w24) = wv.cast::<ICoreWebView2_24>() {
            let _ = w24.add_NotificationReceived(
                &NotificationReceivedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let _ = args.SetHandled(true);
                    if !crate::notify::enabled() {
                        return Ok(());
                    }
                    let Ok(n) = args.Notification() else { return Ok(()) };
                    let title = get_str(|p| n.Title(p));
                    let body = get_str(|p| n.Body(p));
                    let from = util::host_of(&get_str(|p| args.SenderOrigin(p)));
                    let _ = n.ReportShown();
                    let title = if title.is_empty() { from.clone() } else { title };
                    let body = if from.is_empty() { body } else { format!("{body}\n{from}") };
                    app::later(move || crate::notify::show(&title, &body, crate::notify::Click::Tab(id)));
                    Ok(())
                })),
                &mut token,
            );
        }

        // Frames (e.g. a shop's card fields in a payment iframe): their messages
        // for form filling.
        if let Ok(w4) = wv.cast::<ICoreWebView2_4>() {
            let _ = w4.add_FrameCreated(
                &FrameCreatedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let Ok(frame) = args.Frame() else { return Ok(()) };
                    let Ok(f2) = frame.cast::<ICoreWebView2Frame2>() else { return Ok(()) };
                    let mut tok = 0i64;
                    let f2c = f2.clone();
                    let _ = f2.add_WebMessageReceived(
                        &FrameWebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                            let Some(args) = args else { return Ok(()) };
                            let url = get_str(|p| args.Source(p));
                            let msg = get_str(|p| args.TryGetWebMessageAsString(p));
                            form_message(id, crate::vault::Target::Frame(f2c.clone()), &url, &msg);
                            Ok(())
                        })),
                        &mut tok,
                    );
                    Ok(())
                })),
                &mut token,
            );
        }

        // Crashed page -> reload it. A page that stopped answering (its page
        // process hangs: it loads forever, Reload doesn't help) -> its view is
        // made again with a new page process (like closing and reopening the tab).
        let _ = wv.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |sender, args| {
                let (Some(sender), Some(args)) = (sender, args) else { return Ok(()) };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                let _ = args.ProcessFailedKind(&mut kind);
                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                    let _ = sender.Reload();
                } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE {
                    app::later(move || crate::sleeper::renew(id));
                } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                    engine_failed();
                }
                Ok(())
            })),
            &mut token,
        );

        // Keyboard shortcuts while the page has focus.
        let _ = controller.add_AcceleratorKeyPressed(&accelerator_handler(), &mut token);
    }
}

/// Our own "Inspect element" item (when Edge's menu has none).
const OUR_INSPECT: i64 = 900_000_001;
const OUR_SAVE_VIDEO: i64 = 900_000_002;
const OUR_SAVE_MP3: i64 = 900_000_003;
const OUR_TRANSLATE: i64 = 900_000_004;

/// Edge's context-menu items -> themed popup items (same command ids).
fn context_items(coll: &ICoreWebView2ContextMenuItemCollection) -> Vec<popup::Item> {
    let mut out = Vec::new();
    unsafe {
        let mut n = 0u32;
        let _ = coll.Count(&mut n);
        for i in 0..n {
            let Ok(it) = coll.GetValueAtIndex(i) else { continue };
            let mut kind = COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND::default();
            let _ = it.Kind(&mut kind);
            if kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR {
                if out.last().map(|x: &popup::Item| !x.sep).unwrap_or(false) {
                    out.push(popup::Item::sep());
                }
                continue;
            }
            // "&Copy" -> "Copy" ("&&" stays "&").
            let label = get_str(|p| it.Label(p)).replace("&&", "\u{1}").replace('&', "").replace('\u{1}', "&");
            // Edge calls it "Inspect"; it opens the developer tools on the clicked element.
            let label = if get_str(|p| it.Name(p)) == "inspectElement" || label == "Inspect" { "Inspect element".to_string() } else { label };
            let mut id = 0i32;
            let _ = it.CommandId(&mut id);
            let (mut en, mut ch) = (BOOL(0), BOOL(0));
            let _ = it.IsEnabled(&mut en);
            let _ = it.IsChecked(&mut ch);
            let key = get_str(|p| it.ShortcutKeyDescription(p));
            if kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SUBMENU {
                let children = it.Children().map(|c| context_items(&c)).unwrap_or_default();
                out.push(popup::Item::sub(label, children).enabled(en.as_bool()));
            } else {
                out.push(popup::Item::new(id as i64, label).key(&key).enabled(en.as_bool()).checked(ch.as_bool()));
            }
        }
    }
    while out.last().map(|x| x.sep).unwrap_or(false) {
        out.pop();
    }
    out
}

/// Point inside the page (WebView pixels) -> screen pixels.
/// Where a page's right-click menu opens: at the mouse pointer when it is over
/// the page (a right-click). The click position the page reports is not in
/// screen pixels with Windows display scaling or a zoomed page, which put the
/// menu far left of the pointer. From the keyboard (Menu key, pointer elsewhere):
/// the page's position.
fn menu_anchor(pt: windows::Win32::Foundation::POINT) -> windows::Win32::Foundation::POINT {
    let mut cur = windows::Win32::Foundation::POINT::default();
    let over_page = unsafe { windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut cur).is_ok() }
        && app::with(|s| {
            let rc = ui::content_rect(s);
            let mut tl = windows::Win32::Foundation::POINT { x: rc.left, y: rc.top };
            let mut br = windows::Win32::Foundation::POINT { x: rc.right, y: rc.bottom };
            unsafe {
                let _ = windows::Win32::Graphics::Gdi::ClientToScreen(s.hwnd, &mut tl);
                let _ = windows::Win32::Graphics::Gdi::ClientToScreen(s.hwnd, &mut br);
            }
            cur.x >= tl.x && cur.x < br.x && cur.y >= tl.y && cur.y < br.y
        })
        .unwrap_or(false);
    if over_page { cur } else { page_to_screen(pt) }
}

fn page_to_screen(pt: windows::Win32::Foundation::POINT) -> windows::Win32::Foundation::POINT {
    let r = app::with(|s| (ui::content_rect(s), s.hwnd));
    let Some((rc, hwnd)) = r else { return pt };
    let mut p = windows::Win32::Foundation::POINT { x: rc.left + pt.x, y: rc.top + pt.y };
    unsafe {
        let _ = windows::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut p);
    }
    p
}

fn on_resource_requested(id: u32, args: &ICoreWebView2WebResourceRequestedEventArgs) {
    // Every request of every page comes here (and waits for it): kept short.
    unsafe {
        let Ok(req) = args.Request() else { return };
        let uri = get_str(|p| req.Uri(p));
        let host = util::host_of(&uri);
        // BrowserCraft's own pages: Settings, History, Downloads, new tab.
        if host == tabs::SETTINGS_HOST || host == newtab::HOST || crate::pages::file_for(&host).is_some() {
            serve_own_page(args, &uri, &host);
            return;
        }
        let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
        let _ = args.ResourceContext(&mut ctx);
        // Checked right where the tab's state is (no copies per request).
        let verdict = app::with(|s| {
            let t = s.tab(id)?;
            if !adblock_active_for(s, &t.doc_url) {
                return None;
            }
            // Never block the page the user navigated to.
            if ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT && uri == t.doc_url {
                return None;
            }
            Some(adblock::check(&uri, &t.doc_url, ctx))
        })
        .flatten();
        let Some(verdict) = verdict else { return };
        if matches!(verdict, adblock::Verdict::Allow) {
            return;
        }
        let Some(Some(env)) = app::with(|s| s.env.clone()) else { return };
        let response = match verdict {
            adblock::Verdict::Allow => return,
            adblock::Verdict::Block => env.CreateWebResourceResponse(None, 403, w!("Blocked"), w!("")),
            adblock::Verdict::Redirect(mime, body) => {
                let stream = SHCreateMemStream(Some(&body));
                env.CreateWebResourceResponse(
                    stream.as_ref(),
                    200,
                    w!("OK"),
                    &HSTRING::from(format!("Content-Type: {mime}\r\nAccess-Control-Allow-Origin: *")),
                )
            }
        };
        if let Ok(resp) = response {
            let _ = args.SetResponse(&resp);
            app::with(|s| {
                // Counted only (shown in the ≡ menu); no bar redraw per request.
                if let Some(t) = s.tab_mut(id) {
                    t.blocked += 1;
                }
            });
        }
    }
}

/// Settings (scripts\settings.html and the files next to it), History and
/// Downloads (history.html, downloads.html) and the new-tab page.
fn serve_own_page(args: &ICoreWebView2WebResourceRequestedEventArgs, uri: &str, host: &str) {
    let Some(Some((env, search))) = app::with(|s| s.env.clone().map(|e| (e, s.settings.search_base()))) else { return };
    let (status, mime, body, cache) = if host == newtab::HOST {
        (200, "text/html; charset=utf-8", newtab::html(search).into_bytes(), false)
    } else {
        let path = uri.split_once("://").and_then(|(_, r)| r.split_once('/')).map(|(_, p)| p).unwrap_or("");
        let path = path.split(['?', '#']).next().unwrap_or("");
        let index = crate::pages::file_for(host).unwrap_or("settings.html");
        let file = if path.is_empty() { index } else { path };
        match crate::scripts::serve(&format!("https://x/{file}")) {
            Some((m, b)) => (200, m, b, true),
            None => (404, "text/plain", b"not found".to_vec(), true),
        }
    };
    let headers = if cache { format!("Content-Type: {mime}\r\nCache-Control: no-store") } else { format!("Content-Type: {mime}") };
    unsafe {
        let stream = SHCreateMemStream(Some(&body));
        if let Ok(resp) = env.CreateWebResourceResponse(stream.as_ref(), status, w!("OK"), &HSTRING::from(headers)) {
            let _ = args.SetResponse(&resp);
        }
    }
}

/// Messages of BrowserCraft's own page scripts (media.js, forms.js, youtube.js).
/// Returns true when the message was one of them.
fn page_message(id: u32, sender: &ICoreWebView2, url: &str, msg: &str) -> bool {
    if let Some(json) = msg.strip_prefix("suppa-translate:") {
        crate::translate::on_message(id, json);
        return true;
    }
    // Reader mode font / size changed (scripts\reader.js).
    if let Some(json) = msg.strip_prefix("suppa-reader:") {
        app::with(|s| {
            if crate::reader::on_message(&mut s.settings, json) {
                crate::settings::save(&s.settings);
            }
        });
        return true;
    }
    // "Web only" on Google (scripts\webonly.js): its colours and the remembered choice.
    if msg == "suppa-webonly-hello" {
        if crate::webonly::is_google(url) {
            let js = app::with(|s| crate::webonly::start_js(&s.ui.accent, &s.settings)).unwrap_or_default();
            unsafe {
                let _ = sender.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
            }
        }
        return true;
    }
    // The "Web only" button switched (remembered for every search).
    if let Some(v) = msg.strip_prefix("suppa-webonly:") {
        app::with(|s| {
            if crate::webonly::set(&mut s.settings, v) {
                crate::settings::save(&s.settings);
            }
        });
        return true;
    }
    if let Some(name) = msg.strip_prefix("suppa-key:") {
        // Only the tab you are looking at.
        if app::with(|s| s.is_active(id)).unwrap_or(false) {
            if let Some(cmd) = shortcuts::page_key(name) {
                util::post(app::hwnd(), WM_APP_COMMAND, cmd as usize, 0);
            }
        }
        return true;
    }
    if let Some(rest) = msg.strip_prefix("suppa-media:") {
        crate::media::on_page(id, rest);
        return true;
    }
    if let Some(rest) = msg.strip_prefix("suppa-yt-skip:") {
        // Only from YouTube, with the ad blocker on there.
        let ok = adblock::is_youtube(&util::host_of(url)) && app::with(|s| adblock_active_for(s, url)).unwrap_or(false);
        if ok {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(rest) {
                trusted_click(id, sender, v["x"].as_f64().unwrap_or(-1.0), v["y"].as_f64().unwrap_or(-1.0));
            }
        }
        return true;
    }
    form_message(id, crate::vault::Target::Page(sender.clone()), url, msg)
}

fn form_message(id: u32, target: crate::vault::Target, url: &str, msg: &str) -> bool {
    let incognito = app::with(|s| s.tab(id).map(|t| t.incognito)).flatten().unwrap_or(false);
    let json = |rest: &str| serde_json::from_str::<serde_json::Value>(rest).unwrap_or(serde_json::Value::Null);
    if let Some(rest) = msg.strip_prefix("suppa-fill:") {
        // One menu at a time (a page cannot flood you with them).
        if crate::popup::is_open() || !throttle(id, 600) {
            return true;
        }
        let v = json(rest);
        // Shown after this event (a menu must not open inside a WebView event).
        let url = url.to_string();
        app::later(move || crate::vault::on_fill_request(target, &url, &v, incognito));
        return true;
    }
    if let Some(rest) = msg.strip_prefix("suppa-form-save:") {
        if crate::popup::is_open() || !throttle(id + 0x8000_0000, 10_000) {
            return true;
        }
        let v = json(rest);
        app::later(move || crate::vault::on_form_saved(&v, incognito));
        return true;
    }
    if let Some(rest) = msg.strip_prefix("suppa-login-submit:") {
        if !incognito {
            let v = json(rest);
            crate::vault::on_login_submit(url, v["user"].as_str().unwrap_or(""));
        }
        return true;
    }
    false
}

thread_local! {
    static LAST_FORM: std::cell::RefCell<Vec<(u32, Instant)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// true at most once per `ms` for this key.
fn throttle(key: u32, ms: u128) -> bool {
    LAST_FORM.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|(_, t)| t.elapsed().as_millis() < ms.max(10_000));
        if l.iter().any(|(k, t)| *k == key && t.elapsed().as_millis() < ms) {
            return false;
        }
        l.retain(|(k, _)| *k != key);
        l.push((key, Instant::now()));
        true
    })
}

thread_local! {
    static LAST_SKIP: std::cell::RefCell<Vec<(u32, Instant)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// YouTube's "Skip" button ignores clicks made by scripts, so BrowserCraft clicks it
/// like a real mouse would (DevTools protocol, x/y in the page's CSS pixels).
fn trusted_click(id: u32, wv: &ICoreWebView2, x: f64, y: f64) {
    if x < 0.0 || y < 0.0 {
        return;
    }
    let recent = LAST_SKIP.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|(_, t)| t.elapsed().as_millis() < 800);
        if l.iter().any(|(i, _)| *i == id) {
            return true;
        }
        l.push((id, Instant::now()));
        false
    });
    if recent {
        return;
    }
    for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
        let p = serde_json::json!({ "type": kind, "x": x, "y": y, "button": if kind == "mouseMoved" { "none" } else { "left" }, "clickCount": 1 });
        unsafe {
            let _ = wv.CallDevToolsProtocolMethod(
                w!("Input.dispatchMouseEvent"),
                &HSTRING::from(p.to_string()),
                None::<&ICoreWebView2CallDevToolsProtocolMethodCompletedHandler>,
            );
        }
    }
}

// ---- sites without HTTPS ---------------------------------------------------------------

thread_local! {
    /// Sites allowed without HTTPS in this session ("Continue").
    static HTTP_OK: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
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

/// NavigationStarting: an http:// address -> try https:// first. True when the
/// navigation was replaced.
/// A new page opened with GET: not Back/Forward or Reload (re-opening those
/// would break the history), and not a posted form (its data would be lost).
fn new_page_load(args: &ICoreWebView2NavigationStartingEventArgs) -> bool {
    unsafe {
        if let Ok(a3) = args.cast::<ICoreWebView2NavigationStartingEventArgs3>() {
            let mut kind = COREWEBVIEW2_NAVIGATION_KIND::default();
            if a3.NavigationKind(&mut kind).is_ok() && kind != COREWEBVIEW2_NAVIGATION_KIND_NEW_DOCUMENT {
                return false;
            }
        }
        // A posted form sends its data with a Content-Type header.
        let mut posted = BOOL(0);
        if let Ok(h) = args.RequestHeaders() {
            let _ = h.Contains(w!("Content-Type"), &mut posted);
        }
        !posted.as_bool()
    }
}

fn insecure_check(id: u32, wv: &ICoreWebView2, args: &ICoreWebView2NavigationStartingEventArgs, uri: &str) -> bool {
    if !uri.starts_with("http://") || !app::with(|s| s.settings.http_warning).unwrap_or(true) {
        return false;
    }
    let host = util::host_of(uri);
    if is_local(&host) || HTTP_OK.with(|l| l.borrow().contains(&host)) {
        return false;
    }
    // Already tried https:// for this address (it redirected back): warn.
    let tried = app::with(|s| s.tab(id).and_then(|t| t.https_try.clone())).flatten();
    unsafe {
        let _ = args.SetCancel(true);
    }
    if tried.is_some() {
        let orig = uri.to_string();
        app::with(|s| s.tab_mut(id).map(|t| t.https_try = None));
        app::later(move || insecure_warning(id, orig));
        return true;
    }
    let secure = format!("https://{}", &uri["http://".len()..]);
    app::with(|s| s.tab_mut(id).map(|t| t.https_try = Some(uri.to_string())));
    unsafe {
        let _ = wv.Navigate(&HSTRING::from(secure));
    }
    true
}

/// The site has no working HTTPS: Continue (allowed for this session) or Close.
fn insecure_warning(id: u32, url: String) {
    let host = util::host_of(&url);
    let text = crate::i18n::trf(
        "{} does not use a secure connection (HTTPS). What you send or see there can be read or changed by others on the network. Don't enter passwords or card details there.",
        &[&host],
    );
    popup::confirm_choice(&crate::i18n::tr("This site is not secure"), &text, &crate::i18n::tr("Continue"), &crate::i18n::tr("Close"), move |go| {
        let Some((wv, can_back, idx)) = app::with(|s| {
            let i = s.tab_index(id)?;
            let t = s.tabs.get(i)?;
            let wv = t.webview.clone()?;
            let mut b = BOOL(0);
            unsafe {
                let _ = wv.CanGoBack(&mut b);
            }
            Some((wv, b.as_bool(), i))
        })
        .flatten() else {
            return;
        };
        if go {
            HTTP_OK.with(|l| l.borrow_mut().push(host.clone()));
            unsafe {
                let _ = wv.Navigate(&HSTRING::from(url.as_str()));
            }
        } else if !can_back {
            // Nothing else in this tab: close it.
            tabs::close_tab(idx);
        }
    });
}

// ---- site permissions ------------------------------------------------------------------

struct PermAsk {
    site: String,
    kind: &'static str,
    incognito: bool,
    args: ICoreWebView2PermissionRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

thread_local! {
    /// Requests waiting for an answer; camera and microphone asked together come
    /// as two requests and get one question.
    /// The site asked about pop-ups right now (more pop-ups meanwhile are just blocked).
    static POPUP_ASKING: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    static PERM_QUEUE: std::cell::RefCell<Vec<PermAsk>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn tab_incognito(id: u32) -> bool {
    app::with(|s| s.tab(id).map(|t| t.incognito)).flatten().unwrap_or(false)
}

fn on_permission(id: u32, args: ICoreWebView2PermissionRequestedEventArgs) {
    unsafe {
        let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
        let _ = args.PermissionKind(&mut kind);
        let name = match kind {
            COREWEBVIEW2_PERMISSION_KIND_CAMERA => "camera",
            COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => "microphone",
            COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => "location",
            COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => "notifications",
            _ => return, // the engine's own question (clipboard, MIDI...)
        };
        if name == "notifications" && !crate::notify::enabled() {
            let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
            return;
        }
        // BrowserCraft keeps the answers, not the engine's profile.
        if let Ok(a3) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
            let _ = a3.SetSavesInProfile(false);
        }
        let uri = get_str(|p| args.Uri(p));
        let site = crate::permissions::site_of(&uri);
        let incognito = tab_incognito(id);
        if site.is_empty() {
            let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
            return;
        }
        match crate::permissions::get(&site, name, incognito) {
            Some(true) => {
                let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
            }
            Some(false) => {
                let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
            }
            None => {
                let Ok(deferral) = args.GetDeferral() else { return };
                let first = PERM_QUEUE.with(|q| {
                    let mut q = q.borrow_mut();
                    q.push(PermAsk { site, kind: name, incognito, args, deferral });
                    q.len() == 1
                });
                if first {
                    app::later(ask_next_permission);
                }
            }
        }
    }
}

/// Asks about the first site in the queue (all its waiting requests at once).
fn ask_next_permission() {
    let batch: Vec<PermAsk> = PERM_QUEUE.with(|q| {
        let mut q = q.borrow_mut();
        let Some(first) = q.first() else { return Vec::new() };
        let (site, inc) = (first.site.clone(), first.incognito);
        let (now, rest): (Vec<PermAsk>, Vec<PermAsk>) = q.drain(..).partition(|a| a.site == site && a.incognito == inc);
        *q = rest;
        now
    });
    let Some(first) = batch.first() else { return };
    let (site, incognito) = (first.site.clone(), first.incognito);
    let mut kinds: Vec<&'static str> = Vec::new();
    for a in &batch {
        if !kinds.contains(&a.kind) {
            kinds.push(a.kind);
        }
    }
    let finish = move |batch: Vec<PermAsk>, answer: Option<bool>| {
        for a in &batch {
            if let Some(ans) = answer {
                crate::permissions::set(&a.site, a.kind, Some(ans), a.incognito);
            }
            let state = if answer == Some(true) { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY };
            unsafe {
                let _ = a.args.SetState(state);
                let _ = a.deferral.Complete();
            }
        }
        if PERM_QUEUE.with(|q| !q.borrow().is_empty()) {
            app::later(ask_next_permission);
        }
    };
    // Answered meanwhile (another tab of the same site)?
    if let Some(a) = crate::permissions::get_all(&site, &kinds, incognito) {
        finish(batch, Some(a));
        return;
    }
    let text = crate::i18n::trf(crate::permissions::ask_text(&kinds), &[&site]);
    popup::ask_permission(crate::permissions::ask_title(&kinds), &text, move |a| finish(batch, a));
}

/// A page opened a pop-up by itself: allowed for sites given "Pop-ups"; else
/// blocked, and the first time the site is asked (Allow opens it in a new tab).
fn popup_allowed(id: u32, target: &str) -> bool {
    let page = app::with(|s| s.tab(id).map(|t| t.url.clone())).flatten().unwrap_or_default();
    // Only websites: extension pages and local files open windows as before.
    if !(page.starts_with("http://") || page.starts_with("https://")) {
        return true;
    }
    let site = crate::permissions::site_of(&page);
    let incognito = tab_incognito(id);
    if let Some(a) = crate::permissions::get(&site, "popups", incognito) {
        return a;
    }
    if site.is_empty() {
        return false;
    }
    if POPUP_ASKING.with(|a| a.borrow().as_deref() == Some(site.as_str())) {
        return false; // already asking this site
    }
    POPUP_ASKING.with(|a| *a.borrow_mut() = Some(site.clone()));
    let target = target.to_string();
    app::later(move || {
        let text = crate::i18n::trf(crate::permissions::ask_text(&["popups"]), &[&site]);
        popup::ask_permission(crate::permissions::ask_title(&["popups"]), &text, move |a| {
            POPUP_ASKING.with(|x| *x.borrow_mut() = None);
            if let Some(a) = a {
                crate::permissions::set(&site, "popups", Some(a), incognito);
            }
            if a == Some(true) && util::is_web_url(&target) {
                if incognito {
                    tabs::new_incognito_url(target);
                } else {
                    tabs::new_tab(Some(target), true);
                }
            }
        });
    });
    false
}
