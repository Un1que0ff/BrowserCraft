// Ad & tracker blocking with Brave's adblock-rust engine (same lists as on Windows).
//
//  * Network blocking: the rules are converted once into WebKit content-blocker
//    rules, which WebKit compiles and applies itself (fast, nothing per request).
//  * Cosmetic filtering: per-site CSS + scriptlets injected when a page starts,
//    plus generic hide rules computed from the page's classes/ids.
//  * Lists are downloaded in the background, compiled once and cached in
//    <data>/filters; refreshed every 4 days.
use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use adblock::Engine;
use adblock::lists::{FilterSet, ParseOptions};
use gtk::glib;
use gtk::glib::translate::ToGlibPtr;
use webkit2gtk::UserContentManager;
use webkit2gtk::ffi as wk;

use crate::{app, util};

const RESOURCES: (&str, &str) =
    ("resources.json", "https://raw.githubusercontent.com/brave/adblock-resources/master/dist/resources.json");
const REFRESH_SECS: u64 = 4 * 24 * 3600;
/// WebKit refuses content-blocker lists above 150 000 rules.
const MAX_RULES: usize = 145_000;
const FILTER_ID: &str = "suppa-adblock";

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
    static STORE: Cell<*mut wk::WebKitUserContentFilterStore> = const { Cell::new(std::ptr::null_mut()) };
    static FILTER: Cell<*mut wk::WebKitUserContentFilter> = const { Cell::new(std::ptr::null_mut()) };
    /// The latest pages' cosmetic exceptions (see `remember`).
    static COSMETIC: RefCell<Vec<Cosmetic>> = const { RefCell::new(Vec::new()) };
}

/// What a page's address gave for the generic rules (`url_cosmetic_resources`),
/// kept from the start of the page for its class / id list a moment later.
struct Cosmetic {
    url: String,
    generichide: bool,
    exceptions: HashSet<String>,
}

fn remember(url: &str, generichide: bool, exceptions: &HashSet<String>) {
    COSMETIC.with(|c| {
        let mut c = c.borrow_mut();
        c.retain(|x| x.url != url);
        if c.len() >= 8 {
            c.remove(0);
        }
        c.push(Cosmetic { url: url.to_string(), generichide, exceptions: exceptions.clone() });
    });
}

/// The page's class names and ids, sent by COLLECTOR_SCRIPT.
#[derive(serde::Deserialize)]
struct Collected {
    #[serde(default)]
    c: Vec<String>,
    #[serde(default)]
    i: Vec<String>,
}

/// Loads (or downloads + compiles) the filters on a background thread.
/// A build is running / another one was asked for meanwhile (Settings: several
/// lists switched quickly): one at a time, then once more with the latest choice.
static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static AGAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
struct Busy;
impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

pub fn start(force_update: bool) {
    if BUSY.swap(true, std::sync::atomic::Ordering::SeqCst) {
        AGAIN.store(true, std::sync::atomic::Ordering::SeqCst);
        return;
    }
    // The lists turned on (Settings -> Privacy -> Ad blocker) and BrowserCraft's own rules.
    let (lists, builtin) = app::with(|s| (crate::filter_lists::enabled(&s.settings.adblock_lists), crate::filter_lists::builtin_rules(&s.settings)))
        .unwrap_or_else(|| (crate::filter_lists::enabled(&crate::filter_lists::default_ids()), String::new()));
    std::thread::spawn(move || {
        let _busy = Busy;
        let dir = util::sub_dir("filters");
        let dat = dir.join("engine.dat");
        let cb = dir.join("webkit-rules.json");
        let stale = util::file_age_secs(&dat).map(|a| a > REFRESH_SECS).unwrap_or(true);
        let marker = dir.join("lists.ver");
        let mut custom = crate::scripts::custom_filters();
        if !builtin.is_empty() {
            custom.push(("browsercraft".to_string(), builtin));
        }
        let mut wanted: String = lists.iter().map(|l| l.url).collect::<Vec<_>>().join("\n");
        wanted.push_str("\nwebkit-rules:1");
        // (how the lists are read: the uBlock lists with uBlock's trusted scriptlets)
        wanted.push_str("\nscriptlets:trusted-1");
        for (name, text) in &custom {
            let mut h: u64 = 0xcbf29ce484222325;
            for b in text.bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
            wanted.push_str(&format!("\ncustom:{name}:{h:x}"));
        }
        let changed = std::fs::read_to_string(&marker).map(|m| m != wanted).unwrap_or(true);
        let mut rules_changed = false;

        // uBlock Origin's scriptlets for its lists, from its latest release (a
        // question every few days, the files only for a new release). On their
        // own thread, so a slow network never holds up the ad blocker; when new
        // ones came, the engine is loaded once more.
        std::thread::spawn({
            let dir = dir.clone();
            move || {
                let get = |u: &str| util::get_bytes(u, 16 << 20);
                match crate::ubo_resources::refresh(&dir, force_update, REFRESH_SECS, &get) {
                    Ok(Some(tag)) => {
                        util::log(&format!("adblock: uBlock Origin {tag} scriptlets"));
                        glib::MainContext::default().invoke(|| start(false));
                    }
                    Ok(None) => {}
                    Err(e) => util::log(&format!("adblock: uBlock Origin scriptlets: {e}")),
                }
            }
        });

        if force_update || stale || changed || !cb.exists() {
            let bust = util::unix_now();
            std::thread::scope(|sc| {
                for (file, url) in lists.iter().map(|l| (l.file, l.url)).chain(std::iter::once(RESOURCES)) {
                    let dir = &dir;
                    sc.spawn(move || {
                        if let Err(e) = util::download(&crate::filter_lists::fresh_url(url, bust), &dir.join(file)) {
                            util::log(&format!("adblock: {e}"));
                        }
                    });
                }
            });
            // (text, may use uBlock's trusted scriptlets: uBlock's lists and BrowserCraft's rules)
            let texts: Vec<(String, bool)> = lists
                .iter()
                .filter_map(|l| std::fs::read_to_string(dir.join(l.file)).ok().map(|t| (t, crate::filter_lists::trusted(l))))
                .chain(custom.into_iter().map(|(n, t)| (t, n == "browsercraft")))
                .collect();
            if !texts.is_empty() {
                // Engine (cosmetic rules) ...
                let mut set = FilterSet::new(false);
                for (t, trusted) in &texts {
                    set.add_filter_list(t.clone(), parse_options(*trusted));
                }
                let engine = Engine::new_with_filter_set(set);
                let tmp = dir.join("engine.dat.new");
                let ok = std::fs::write(&tmp, engine.serialize()).is_ok() && std::fs::rename(&tmp, &dat).is_ok();
                // ... and the WebKit network rules.
                let mut set = FilterSet::new(true);
                for (t, _) in &texts {
                    set.add_filter_list(t.clone(), ParseOptions::default());
                }
                match set.into_content_blocking() {
                    Ok((mut rules, _)) => {
                        if rules.len() > MAX_RULES {
                            // Keep the exceptions (they come last) so allowed sites stay allowed.
                            let cut = rules.len() - MAX_RULES;
                            rules.drain(MAX_RULES / 2..MAX_RULES / 2 + cut);
                        }
                        let json = serde_json::to_string(&rules).unwrap_or_else(|_| "[]".into());
                        rules_changed = std::fs::write(&cb, json).is_ok();
                        util::log(&format!("adblock: {} WebKit network rules", rules.len()));
                    }
                    Err(()) => util::log("adblock: could not convert the rules for WebKit"),
                }
                if ok {
                    let _ = std::fs::write(&marker, &wanted);
                }
            }
        }

        clean_store(&dir.join("webkit-store"));
        // Loaded here, not on the main thread (it only takes the finished engine).
        let t0 = std::time::Instant::now();
        let engine = load_engine(&dat, &dir);
        if engine.is_some() {
            util::log(&format!("adblock: engine loaded in {} ms (background)", t0.elapsed().as_millis()));
        }
        drop(_busy); // before "ready": a build asked for from now on starts at once
        glib::MainContext::default().invoke(move || on_ready(engine, rules_changed));
    });
}

/// How a list is read: `trusted` for uBlock's own lists and BrowserCraft's rules
/// (they may use uBlock's trusted scriptlets, as in uBlock).
fn parse_options(trusted: bool) -> ParseOptions {
    if trusted {
        ParseOptions { permissions: crate::ubo_resources::TRUSTED, ..Default::default() }
    } else {
        ParseOptions::default()
    }
}

/// The engine from its cache (engine.dat) with the scriptlet resources:
/// uBlock Origin's, then Brave's.
fn load_engine(dat: &std::path::Path, dir: &std::path::Path) -> Option<Engine> {
    let bytes = std::fs::read(dat).ok()?;
    let mut engine = Engine::default();
    if engine.deserialize(&bytes).is_err() {
        // Corrupt/old cache: delete so the next start rebuilds it.
        let _ = std::fs::remove_file(dat);
        return None;
    }
    engine.use_resources(crate::ubo_resources::load(dir, &dir.join(RESOURCES.0)));
    Some(engine)
}

/// On the main thread once the background loader is finished.
fn on_ready(engine: Option<Engine>, rules_changed: bool) {
    // Lists changed again while this one was built: build once more.
    if AGAIN.swap(false, std::sync::atomic::Ordering::SeqCst) {
        start(false);
    }
    if let Some(engine) = engine {
        ENGINE.with(|e| *e.borrow_mut() = Some(engine));
        COSMETIC.with(|c| c.borrow_mut().clear());
        util::log(&format!("startup: ad blocker ready at {} ms", util::since_start_ms()));
        // YouTube's script in every tab (tabs::add_scripts); YouTube pages that
        // opened without it load again (they would show YouTube's wall).
        let missed = crate::tabs::views_without_early_script();
        crate::tabs::apply_scripts_setting();
        for v in missed {
            webkit2gtk::WebViewExt::reload(&v);
        }
    }
    load_webkit_filter(rules_changed);
}

pub fn is_ready() -> bool {
    ENGINE.with(|e| e.borrow().is_some())
}

// ---- WebKit content blocker -----------------------------------------------------------

fn store() -> *mut wk::WebKitUserContentFilterStore {
    STORE.with(|s| {
        if s.get().is_null() {
            let path = util::sub_dir("filters").join("webkit-store");
            let c = std::ffi::CString::new(path.to_string_lossy().as_bytes()).unwrap_or_default();
            s.set(unsafe { wk::webkit_user_content_filter_store_new(c.as_ptr()) });
        }
        s.get()
    })
}

/// A compile that didn't finish (BrowserCraft closed during the few seconds
/// WebKit compiles the rules) leaves its temporary file in the store, ~17 MB
/// each time: those older than 10 minutes are removed.
fn clean_store(store: &std::path::Path) {
    let keep = format!("ContentRuleList-{FILTER_ID}");
    let Ok(rd) = std::fs::read_dir(store) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with("ContentRuleList-") && name != keep && util::file_age_secs(&e.path()).is_some_and(|a| a > 600) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Loads the compiled rules (fast), or compiles them from webkit-rules.json.
fn load_webkit_filter(recompile: bool) {
    let id = std::ffi::CString::new(FILTER_ID).unwrap();
    unsafe {
        if recompile {
            compile();
        } else {
            wk::webkit_user_content_filter_store_load(store(), id.as_ptr(), std::ptr::null_mut(), Some(loaded_cb), std::ptr::null_mut());
        }
    }
}

unsafe fn compile() {
    let Ok(json) = std::fs::read(util::sub_dir("filters").join("webkit-rules.json")) else { return };
    let bytes = glib::Bytes::from_owned(json);
    let id = std::ffi::CString::new(FILTER_ID).unwrap();
    let t0 = std::time::Instant::now();
    COMPILE_START.with(|c| c.set(Some(t0)));
    unsafe {
        wk::webkit_user_content_filter_store_save(
            store(),
            id.as_ptr(),
            bytes.to_glib_none().0,
            std::ptr::null_mut(),
            Some(saved_cb),
            std::ptr::null_mut(),
        );
    }
}

thread_local! {
    static COMPILE_START: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
}

unsafe extern "C" fn loaded_cb(src: *mut glib::gobject_ffi::GObject, res: *mut webkit2gtk::gio::ffi::GAsyncResult, _: glib::ffi::gpointer) {
    let mut err: *mut glib::ffi::GError = std::ptr::null_mut();
    let f = unsafe { wk::webkit_user_content_filter_store_load_finish(src as *mut _, res, &mut err) };
    if f.is_null() {
        if !err.is_null() {
            unsafe { glib::ffi::g_error_free(err) };
        }
        unsafe { compile() }; // not compiled yet
        return;
    }
    set_filter(f);
}

unsafe extern "C" fn saved_cb(src: *mut glib::gobject_ffi::GObject, res: *mut webkit2gtk::gio::ffi::GAsyncResult, _: glib::ffi::gpointer) {
    let mut err: *mut glib::ffi::GError = std::ptr::null_mut();
    let f = unsafe { wk::webkit_user_content_filter_store_save_finish(src as *mut _, res, &mut err) };
    if f.is_null() {
        let msg = if err.is_null() {
            "unknown error".to_string()
        } else {
            let m = unsafe { std::ffi::CStr::from_ptr((*err).message) }.to_string_lossy().to_string();
            unsafe { glib::ffi::g_error_free(err) };
            m
        };
        util::log(&format!("adblock: WebKit could not compile the rules: {msg}"));
        return;
    }
    let ms = COMPILE_START.with(|c| c.take()).map(|t| t.elapsed().as_millis()).unwrap_or(0);
    util::log(&format!("adblock: WebKit rules compiled in {ms} ms"));
    set_filter(f);
}

fn set_filter(f: *mut wk::WebKitUserContentFilter) {
    FILTER.with(|c| {
        let old = c.replace(f);
        if !old.is_null() {
            unsafe { wk::webkit_user_content_filter_unref(old) };
        }
    });
    FILTER_GEN.with(|g| g.set(g.get() + 1));
    reattach_all();
}

thread_local! {
    /// Which rules are in use (counts up with every new set of rules).
    static FILTER_GEN: Cell<u64> = const { Cell::new(0) };
}
/// What a page's content manager has: 0 = no rules, else FILTER_GEN.
const ATTACHED: &str = "bc-adblock-rules";

/// Turns network blocking on/off for one page's content manager. Only when
/// that changes: WebKit sends the whole list (145 000 rules) to the page's
/// process each time it is added.
pub fn attach(ucm: &UserContentManager, on: bool) {
    use glib::prelude::ObjectExt;
    let f = FILTER.with(|c| c.get());
    let want = if on && !f.is_null() && app::with(|s| s.settings.adblock).unwrap_or(true) { FILTER_GEN.with(|g| g.get()) } else { 0 };
    // SAFETY: this key only ever holds a u64.
    let have = unsafe { ucm.data::<u64>(ATTACHED).map(|p| *p.as_ref()) };
    if have == Some(want) {
        return;
    }
    let ptr: *mut wk::WebKitUserContentManager = ucm.to_glib_none().0;
    unsafe {
        if want != 0 {
            wk::webkit_user_content_manager_add_filter(ptr, f);
        } else {
            wk::webkit_user_content_manager_remove_all_filters(ptr);
        }
        ucm.set_data(ATTACHED, want);
    }
}

/// After the rules or the settings changed: every open tab gets them (or not).
pub fn reattach_all() {
    use crate::wk::*;
    let views = app::with(|s| s.tabs.iter().filter_map(|t| t.view.clone()).collect::<Vec<_>>()).unwrap_or_default();
    for v in views {
        let on = rules_on(&v.uri().map(|u| u.to_string()).unwrap_or_default());
        if let Some(ucm) = v.user_content_manager() {
            attach(&ucm, on);
        }
    }
}

// ---- Cosmetic filtering ----------------------------------------------------------------

fn css_rules<'a>(selectors: impl IntoIterator<Item = &'a String>) -> String {
    let mut css = String::new();
    for s in selectors {
        css.push_str(s);
        css.push_str("{display:none!important}\n");
    }
    css
}

/// YouTube's hosts. Their ad-block script is a user script of every tab, run
/// at document start (early_script), not run when a page commits (document_script).
const EARLY_HOSTS: [&str; 3] = ["www.youtube.com", "m.youtube.com", "music.youtube.com"];

pub fn is_early_host(host: &str) -> bool {
    EARLY_HOSTS.contains(&host)
}

/// One script for YouTube's hosts, added to every tab's user scripts
/// (tabs::add_scripts), so it runs before YouTube's own code: run when the page
/// commits, it can come too late, YouTube reads its ad data before uBlock's
/// scriptlets take the ads out and shows its ad-blocker wall. Empty until the
/// engine is ready.
pub fn early_script() -> String {
    if !is_ready() {
        return String::new();
    }
    let Some(on) = app::with(|s| EARLY_HOSTS.map(|h| s.settings.adblock && !s.settings.is_allowed(h))) else { return String::new() };
    let mut out = String::new();
    for (host, on) in EARLY_HOSTS.iter().zip(on) {
        let js = if on { page_script(&format!("https://{host}/"), false) } else { String::new() };
        if !js.is_empty() {
            out.push_str(&format!("if(location.hostname==={}){{\n{js}\n}}\n", util::js_str(host)));
        }
    }
    out
}

/// Script for a page at `url`: hides site-specific ad elements and runs
/// anti-ad scriptlets. Empty when nothing applies.
pub fn document_script(url: &str) -> String {
    page_script(url, true)
}

fn page_script(url: &str, keep: bool) -> String {
    if !util::is_web_url(url) {
        return String::new();
    }
    // YouTube: only BrowserCraft's own script (see youtube_mode).
    if youtube_mode(url) {
        return site_script(url, false);
    }
    ENGINE.with(|e| {
        let e = e.borrow();
        let Some(engine) = e.as_ref() else { return String::new() };
        let res = engine.url_cosmetic_resources(url);
        if keep {
            remember(url, res.generichide, &res.exceptions);
        }
        let css = css_rules(res.hide_selectors.iter());
        // YouTube / Spotify: BrowserCraft's own scripts as well (scripts/youtube.js, spotify.js).
        // (the uBlock lists' scriptlets take the ads out of YouTube's data themselves)
        let own = site_script(url, res.injected_script.contains("adPlacements"));
        if css.is_empty() && res.injected_script.is_empty() && own.is_empty() {
            return String::new();
        }
        let host = util::host_of(url);
        format!(
            "(function(){{try{{if(location.hostname!=={host})return;}}catch(e){{return;}}\n\
             var css={css};\n\
             if(css){{var add=function(){{var r=document.head||document.documentElement;if(!r)return false;var s=document.createElement('style');s.id='suppa-cosmetic';s.textContent=css;r.appendChild(s);return true;}};\
             if(!add())document.addEventListener('readystatechange',add,{{once:true}});}}\n\
             var scriptletGlobals={{}};\n{script}\n}})();\n{own}",
            host = util::js_str(&host),
            css = util::js_str(&css),
            script = res.injected_script,
        )
    })
}

/// BrowserCraft's own scripts for some sites, run with the ad blocker
/// (Settings -> Privacy -> Ad blocker): the YouTube ad skipper / Shorts
/// hider and the Spotify ad blocker. Empty elsewhere.
fn is_youtube(host: &str) -> bool {
    host == "youtube.com" || host.ends_with(".youtube.com")
}

/// YouTube notices an ad blocker by what goes missing (a blocked request, a
/// hidden element, a changed script) and then shows its "Ad blockers violate
/// YouTube's Terms of Service" wall. So on YouTube pages the filter lists do
/// nothing: no blocking rules, no hidden elements, no scriptlets. Only
/// scripts/youtube.js runs (ads taken out of the player's data, an ad that
/// still comes skipped, ad slots hidden). The same as on Windows.
pub fn youtube_mode(page_url: &str) -> bool {
    util::is_web_url(page_url) && is_youtube(&util::host_of(page_url))
}

/// Blocking rules for a page at `page_url`: the ad blocker is on, the site is
/// not allowed, and it is not YouTube (youtube_mode).
pub fn rules_on(page_url: &str) -> bool {
    let host = util::host_of(page_url);
    !youtube_mode(page_url) && app::with(|s| s.settings.adblock && !s.settings.is_allowed(&host)).unwrap_or(true)
}

/// `lists_prune`: the page's filter-list scriptlets already take the ads out of
/// YouTube's player data (then scripts/youtube.js does not).
pub fn site_script(url: &str, lists_prune: bool) -> String {
    let host = util::host_of(url);
    let opts = app::with(|s| (crate::filter_lists::youtube_options(&s.settings, !lists_prune), s.settings.spotify_ads));
    let Some((yt_opts, spotify)) = opts else { return String::new() };
    if is_youtube(&host) {
        return format!("{yt_opts}{}", crate::scripts::youtube_script());
    }
    if spotify && crate::filter_lists::is_spotify(&host) {
        return crate::scripts::spotify_script().to_string();
    }
    String::new()
}

/// Collects class names / ids once the DOM is ready and sends them to BrowserCraft
/// so generic "##.ad-banner" style rules can be applied.
pub const COLLECTOR_SCRIPT: &str = r#"(function(){
if(window.top!==window)return;
function run(){try{
 var c=new Set(),i=new Set(),els=document.querySelectorAll('[id],[class]');
 for(var k=0;k<els.length&&k<20000;k++){var e=els[k];if(e.id)i.add(e.id);if(e.classList)for(var j=0;j<e.classList.length;j++)c.add(e.classList[j]);}
 window.webkit.messageHandlers.suppa.postMessage(JSON.stringify({t:'suppa-cos',c:Array.from(c).slice(0,5000),i:Array.from(i).slice(0,5000)}));
}catch(e){}}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',run,{once:true});else run();
})();"#;

/// Returns JS that injects generic hide rules for the given page, or empty.
pub fn generic_hide_script(url: &str, message_json: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<Collected>(message_json) else { return String::new() };
    if youtube_mode(url) {
        return String::new();
    }
    v.c.truncate(5000);
    v.i.truncate(5000);
    ENGINE.with(|e| {
        let e = e.borrow();
        let Some(engine) = e.as_ref() else { return String::new() };
        // Usually known from the start of the page (document_script).
        let known = COSMETIC.with(|c| c.borrow().iter().find(|x| x.url == url).map(|x| (x.generichide, x.exceptions.clone())));
        let (generichide, exceptions) = known.unwrap_or_else(|| {
            let res = engine.url_cosmetic_resources(url);
            (res.generichide, res.exceptions)
        });
        if generichide {
            return String::new();
        }
        let sels = engine.hidden_class_id_selectors(&v.c, &v.i, &exceptions);
        if sels.is_empty() {
            return String::new();
        }
        format!(
            "(function(){{var s=document.createElement('style');s.textContent={};(document.head||document.documentElement).appendChild(s);}})();",
            util::js_str(&css_rules(sels.iter()))
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_mode_only_on_youtube() {
        assert!(youtube_mode("https://www.youtube.com/watch?v=x"));
        assert!(youtube_mode("https://m.youtube.com/"));
        assert!(youtube_mode("https://music.youtube.com/"));
        assert!(!youtube_mode("https://notyoutube.com/"));
        assert!(!youtube_mode("https://youtube.com.evil.test/"));
        assert!(!youtube_mode("https://example.com/?u=youtube.com"));
        assert!(!youtube_mode(""));
    }
}
