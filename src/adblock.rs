// Ad & tracker blocking using Brave's adblock-rust engine.
//
//  * Network blocking: every request goes through `check()` (microseconds).
//  * Cosmetic filtering: per-site CSS + scriptlets injected at document start,
//    plus generic hide rules computed from the page's classes/ids.
//  * Filter lists are downloaded in the background, compiled once and cached
//    as engine.dat (fast startup); refreshed every 4 days. Which lists:
//    Settings -> Privacy -> Ad blocker (filter_lists.rs).
use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::Mutex;

use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::Foundation::HWND;

use crate::app::WM_APP_ADBLOCK_READY;
use crate::util;

const RESOURCES: (&str, &str) = (
    "resources.json",
    "https://raw.githubusercontent.com/brave/adblock-resources/master/dist/resources.json",
);
const REFRESH_SECS: u64 = 4 * 24 * 3600;

/// The engine loaded by the background thread, taken by the UI thread.
static PENDING: Mutex<Option<Engine>> = Mutex::new(None);

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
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
    t: String,
    #[serde(default)]
    c: Vec<String>,
    #[serde(default)]
    i: Vec<String>,
}

/// Loads (or downloads + compiles) the filter engine on a background thread.
/// Posts WM_APP_ADBLOCK_READY to `hwnd` when done.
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

pub fn start(hwnd: HWND, force_update: bool) {
    if BUSY.swap(true, std::sync::atomic::Ordering::SeqCst) {
        AGAIN.store(true, std::sync::atomic::Ordering::SeqCst);
        return;
    }
    let hwnd_raw = hwnd.0 as isize;
    // The lists turned on (Settings -> Privacy -> Ad blocker) and BrowserCraft's own rules.
    let (lists, builtin) = crate::app::with(|s| (crate::filter_lists::enabled(&s.settings.adblock_lists), crate::filter_lists::builtin_rules(&s.settings)))
        .unwrap_or_else(|| (crate::filter_lists::enabled(&crate::filter_lists::default_ids()), String::new()));
    std::thread::spawn(move || {
        let _busy = Busy;
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let dir = util::sub_dir("filters");
        let dat = dir.join("engine.dat");
        let stale = util::file_age_secs(&dat).map(|a| a > REFRESH_SECS).unwrap_or(true);
        let marker = dir.join("lists.ver");
        // Your own rules from scripts\filters\*.txt are part of the cache key,
        // so editing them rebuilds the engine on the next start.
        let mut custom = crate::scripts::custom_filters();
        if !builtin.is_empty() {
            custom.push(("browsercraft".to_string(), builtin));
        }
        let mut wanted: String = lists.iter().map(|l| l.url).collect::<Vec<_>>().join("\n");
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

        // uBlock Origin's scriptlets for its lists, from its latest release (a
        // question every few days, the files only for a new release). On their
        // own thread, so a slow network never holds up the ad blocker; when new
        // ones came, the engine is loaded once more (on_ready -> start).
        std::thread::spawn({
            let dir = dir.clone();
            move || {
                let get = |u: &str| util::get_bytes(u, "", "", 16 << 20);
                match crate::ubo_resources::refresh(&dir, force_update, REFRESH_SECS, &get) {
                    Ok(Some(tag)) => {
                        util::log(&format!("adblock: uBlock Origin {tag} scriptlets"));
                        AGAIN.store(true, std::sync::atomic::Ordering::SeqCst);
                        util::post(HWND(hwnd_raw as *mut _), WM_APP_ADBLOCK_READY, 0, 0);
                    }
                    Ok(None) => {}
                    Err(e) => util::log(&format!("adblock: uBlock Origin scriptlets: {e}")),
                }
            }
        });

        if force_update || stale || changed {
            // All lists download at the same time (one thread each).
            let bust = util::unix_now();
            std::thread::scope(|sc| {
                for (file, url) in lists.iter().map(|l| (l.file, l.url)).chain(std::iter::once(RESOURCES)) {
                    let dir = &dir;
                    sc.spawn(move || {
                        unsafe {
                            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
                        }
                        if let Err(e) = util::download(&crate::filter_lists::fresh_url(url, bust), &dir.join(file)) {
                            util::log(&format!("adblock: {e}"));
                        }
                    });
                }
            });

            let mut set = FilterSet::new(false);
            let mut any = false;
            for l in &lists {
                if let Ok(text) = std::fs::read_to_string(dir.join(l.file)) {
                    set.add_filter_list(text, parse_options(crate::filter_lists::trusted(l)));
                    any = true;
                }
            }
            for (name, text) in custom {
                set.add_filter_list(text, parse_options(name == "browsercraft"));
            }
            if any {
                let engine = Engine::new_with_filter_set(set);
                // Write to a temp file first so a crash can't leave a half-written cache.
                let tmp = dir.join("engine.dat.new");
                let ok = std::fs::write(&tmp, engine.serialize()).is_ok()
                    && std::fs::rename(&tmp, &dat).is_ok();
                if ok {
                    let _ = std::fs::write(&marker, &wanted);
                } else {
                    util::log(&format!("adblock: could not write {}", dat.display()));
                }
            }
        }

        // Loaded here, not on the UI thread (it only takes the finished engine).
        let t0 = std::time::Instant::now();
        let engine = load_engine(&dat, &dir);
        if engine.is_some() {
            util::log(&format!("adblock: engine loaded in {} ms (background)", t0.elapsed().as_millis()));
        }
        *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = engine;
        drop(_busy); // before "ready": a build asked for from now on starts at once
        util::post(HWND(hwnd_raw as *mut _), WM_APP_ADBLOCK_READY, 0, 0);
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

/// Called on the UI thread when the background loader is finished.
pub fn on_ready() {
    // Lists changed again while this one was built: build once more.
    if AGAIN.swap(false, std::sync::atomic::Ordering::SeqCst) {
        start(crate::app::hwnd(), false);
    }
    let Some(engine) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    ENGINE.with(|e| *e.borrow_mut() = Some(engine));
    COSMETIC.with(|c| c.borrow_mut().clear());
    util::log(&format!("startup: ad blocker ready at {} ms", crate::util::since_start_ms()));
    // YouTube's script in every tab, and YouTube pages that opened before the
    // ad blocker was ready load again (they would show YouTube's wall).
    crate::webview::apply_early_scripts();
    crate::webview::reload_missed();
}

pub fn is_ready() -> bool {
    ENGINE.with(|e| e.borrow().is_some())
}

fn context_name(ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> &'static str {
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "subdocument",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xmlhttprequest",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "fetch",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_CSP_VIOLATION_REPORT => "csp_report",
        _ => "other",
    }
}

pub enum Verdict {
    Allow,
    Block,
    /// Serve this body (mime, bytes) instead of the real resource.
    Redirect(String, Vec<u8>),
}

/// Decide what to do with a network request made by a page at `source_url`.
pub fn check(url: &str, source_url: &str, ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> Verdict {
    if !util::is_web_url(url) {
        return Verdict::Allow;
    }
    // YouTube: nothing is blocked (see youtube_mode).
    if youtube_mode(source_url) {
        return Verdict::Allow;
    }
    ENGINE.with(|e| {
        let e = e.borrow();
        let Some(engine) = e.as_ref() else { return Verdict::Allow };
        let source = if util::is_web_url(source_url) { source_url } else { url };
        let Ok(req) = Request::new(url, source, context_name(ctx), "get") else {
            return Verdict::Allow;
        };
        let r = engine.check_network_request(&req);
        if !r.should_block() {
            return Verdict::Allow;
        }
        if let Some(body) = r.redirect {
            if let Some(parsed) = parse_data_url(&body) {
                return Verdict::Redirect(parsed.0, parsed.1);
            }
        }
        Verdict::Block
    })
}

fn parse_data_url(s: &str) -> Option<(String, Vec<u8>)> {
    use base64::Engine as _;
    let rest = s.strip_prefix("data:")?;
    let (meta, data) = rest.split_once(',')?;
    if let Some(mime) = meta.strip_suffix(";base64") {
        let bytes = base64::engine::general_purpose::STANDARD.decode(data).ok()?;
        Some((mime.to_string(), bytes))
    } else {
        Some((meta.to_string(), data.as_bytes().to_vec()))
    }
}

fn css_rules<'a>(selectors: impl IntoIterator<Item = &'a String>) -> String {
    // One rule per selector: an invalid selector then only drops itself.
    let mut css = String::new();
    for s in selectors {
        css.push_str(s);
        css.push_str("{display:none!important}\n");
    }
    css
}

/// YouTube's hosts. Their ad-block script is registered in every tab ahead of
/// time (early_script), not when a page starts (document_script).
const EARLY_HOSTS: [&str; 3] = ["www.youtube.com", "m.youtube.com", "music.youtube.com"];

pub fn is_early_host(host: &str) -> bool {
    EARLY_HOSTS.contains(&host)
}

/// One script for YouTube's hosts, registered in every tab before its pages
/// load (webview::apply_early_scripts). A script added when a navigation
/// starts can come too late in WebView2: YouTube's own code then reads its ad
/// data before uBlock's scriptlets take the ads out, and shows its "Ad blockers
/// violate YouTube's Terms of Service" wall. Empty until the engine is ready.
pub fn early_script() -> String {
    if !is_ready() {
        return String::new();
    }
    let Some(on) = crate::app::with(|s| EARLY_HOSTS.map(|h| s.settings.adblock && !s.settings.is_allowed(h))) else { return String::new() };
    let mut out = String::new();
    for (host, on) in EARLY_HOSTS.iter().zip(on) {
        let js = if on { page_script(&format!("https://{host}/"), false) } else { String::new() };
        if !js.is_empty() {
            out.push_str(&format!("if(location.hostname==={}){{\n{js}\n}}\n", util::js_str(host)));
        }
    }
    out
}

/// Script injected at document start for a navigation to `url`: hides
/// site-specific ad elements and runs anti-ad scriptlets (e.g. YouTube).
/// Empty when nothing applies.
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
        let host = util::host_of(url);
        // YouTube / Spotify: BrowserCraft's own scripts as well (scripts\youtube.js, spotify.js).
        // (the uBlock lists' scriptlets take the ads out of YouTube's data themselves)
        let yt = site_script(url, res.injected_script.contains("adPlacements"));
        if css.is_empty() && res.injected_script.is_empty() && yt.is_empty() {
            return String::new();
        }
        format!(
            "(function(){{try{{if(location.hostname!=={host})return;}}catch(e){{return;}}\n\
             var css={css};\n\
             if(css){{var add=function(){{var r=document.head||document.documentElement;if(!r)return false;var s=document.createElement('style');s.id='suppa-cosmetic';s.textContent=css;r.appendChild(s);return true;}};\
             if(!add())document.addEventListener('readystatechange',add,{{once:true}});}}\n\
             var scriptletGlobals={{}};\n{script}\n}})();\n{yt}",
            host = util::js_str(&host),
            css = util::js_str(&css),
            script = res.injected_script,
            yt = yt,
        )
    })
}

pub fn is_youtube(host: &str) -> bool {
    host == "youtube.com" || host.ends_with(".youtube.com")
}

/// YouTube notices an ad blocker by what goes missing: a request that was
/// blocked, an element that was hidden, a script that was changed. Then it
/// shows its "Ad blockers violate YouTube's Terms of Service" wall. So on
/// YouTube (a page there, or a request made by one) the filter lists do
/// nothing at all: no blocked requests, no hidden elements, no scriptlets. Only
/// scripts/youtube.js runs: it takes the ads out of the player's data before
/// the player reads them (so no ad is asked for and nothing is blocked), skips
/// an ad that still comes and hides the ad slots in the feed.
pub fn youtube_mode(page_url: &str) -> bool {
    util::is_web_url(page_url) && is_youtube(&util::host_of(page_url))
}

/// The YouTube / Spotify scripts for a page that has finished loading (in case
/// the per-page script was registered too late for it; they run only once per page).
pub fn youtube_late_script(url: &str) -> Option<String> {
    if !util::is_web_url(url) || !is_ready() {
        return None;
    }
    Some(site_script(url, false)).filter(|s| !s.is_empty())
}

/// BrowserCraft's own scripts for some sites, run with the ad blocker
/// (Settings -> Privacy -> Ad blocker): the YouTube ad skipper / Shorts
/// hider and the Spotify ad blocker. Empty elsewhere.
/// `lists_prune`: the page's filter-list scriptlets already take the ads out of
/// YouTube's player data (then scripts/youtube.js does not).
pub fn site_script(url: &str, lists_prune: bool) -> String {
    let host = util::host_of(url);
    let opts = crate::app::with(|s| (crate::filter_lists::youtube_options(&s.settings, !lists_prune), s.settings.spotify_ads));
    let Some((yt_opts, spotify)) = opts else { return String::new() };
    if is_youtube(&host) {
        return format!("{yt_opts}{}", crate::scripts::youtube_script());
    }
    if spotify && crate::filter_lists::is_spotify(&host) {
        return crate::scripts::spotify_script().to_string();
    }
    String::new()
}


/// Collects class names / ids once the DOM is ready and sends them to the host
/// so generic "##.ad-banner" style rules can be applied.
pub const COLLECTOR_SCRIPT: &str = r#"(function(){
if(window.top!==window)return;
function run(){try{
 var c=new Set(),i=new Set(),els=document.querySelectorAll('[id],[class]');
 for(var k=0;k<els.length&&k<20000;k++){var e=els[k];if(e.id)i.add(e.id);if(e.classList)for(var j=0;j<e.classList.length;j++)c.add(e.classList[j]);}
 window.chrome.webview.postMessage(JSON.stringify({t:'suppa-cos',c:Array.from(c).slice(0,5000),i:Array.from(i).slice(0,5000)}));
}catch(e){}}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',run,{once:true});else run();
})();"#;

/// Returns JS that injects generic hide rules for the given page, or empty.
pub fn generic_hide_script(url: &str, message_json: &str) -> String {
    let Ok(mut v) = serde_json::from_str::<Collected>(message_json) else { return String::new() };
    if v.t != "suppa-cos" || youtube_mode(url) {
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
        let css = css_rules(sels.iter());
        format!(
            "(function(){{var s=document.createElement('style');s.textContent={};(document.head||document.documentElement).appendChild(s);}})();",
            util::js_str(&css)
        )
    })
}
