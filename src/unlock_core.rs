// Settings -> Start and search -> "Unlock Google search results" (off by
// default), shared by Windows and Linux. On Google's result pages
// (scripts/unlocked.js):
//  * the search runs again once with filter=0 (no "omitted similar results"),
//    pws=0 (not personalised) and nfpr=1 (no silent "search instead for");
//  * a "Web only" button shows plain web results (udm=14, no AI Overview);
//  * results Google removed after copyright (DMCA) requests come back: Google
//    links the request at Lumen (lumendatabase.org); BrowserCraft reads those
//    public notices itself and the page lists the sites named in them, with
//    Wayback Machine and archive.ph links. Since late 2026 Lumen shows a bot
//    check ("Making sure you're not a bot!") to programs that download its
//    pages. BrowserCraft does not solve it: the box then links the notices,
//    and once you have passed the check yourself in a tab, Lumen's pass (a
//    cookie in the browser) goes with BrowserCraft's reads, like with any
//    page you open, so the sites are listed again until the pass expires.
// The idea comes from "New Google Unlocked" by momenbasel
// (https://github.com/momenbasel/new-google-unlocked), a fork of "Google
// Unlocked" by Ibit (https://github.com/Ibit-to/google-unlocked). This is
// BrowserCraft's own code: theirs has no license to copy it under.
use std::sync::Mutex;

struct Job {
    tab: u32,
    notices: Vec<String>,
    with: Fetch,
}

/// How the notices are read: as the tab's browser would ask for them.
#[derive(Clone, Default)]
pub struct Fetch {
    /// "name=value; ..." of the browser's lumendatabase.org cookies (your
    /// pass of Lumen's bot check, if you passed it), or empty.
    pub cookie: String,
    /// The browser's User-Agent (Lumen's pass belongs to that browser).
    pub user_agent: String,
    /// Accept-Language as the browser sends it, a few likely forms in order:
    /// Lumen's pass is only valid with the same languages header as the
    /// request that passed the check.
    pub languages: Vec<String>,
}

/// The Accept-Language header the browser really sent to Lumen (Windows notes
/// it when you open a Lumen page), used first.
static SEEN_LANG: Mutex<Option<String>> = Mutex::new(None);
/// The form that worked last time.
static GOOD_LANG: Mutex<Option<String>> = Mutex::new(None);

/// A request of the browser to lumendatabase.org: its Accept-Language header.
/// (Windows only: WebKitGTK does not show a page's request headers to BrowserCraft.)
#[cfg_attr(not(windows), allow(dead_code))]
pub fn note_language_header(url: &str, value: &str) {
    let host = crate::util::host_of(url);
    if (host == "lumendatabase.org" || host == "www.lumendatabase.org") && !value.is_empty() && value.len() < 300 && !value.chars().any(|c| c.is_control()) {
        *SEEN_LANG.lock().unwrap_or_else(|e| e.into_inner()) = Some(value.to_string());
    }
}

/// Likely Accept-Language headers for the page's languages (navigator.languages):
/// the one seen, Chromium's form ("en-US,en;q=0.9,ru;q=0.8") and WebKit's
/// ("en-US,en;q=0.90,ru;q=0.80"). The one that worked before comes first.
pub fn language_headers(langs: &[String]) -> Vec<String> {
    let langs: Vec<&str> = langs
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && l.len() <= 35 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .take(10)
        .collect();
    let mut out: Vec<String> = Vec::new();
    let mut add = |h: String| {
        if !h.is_empty() && !out.contains(&h) {
            out.push(h);
        }
    };
    if let Some(h) = GOOD_LANG.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        add(h);
    }
    if let Some(h) = SEEN_LANG.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        add(h);
    }
    let q = |i: usize, two: bool| {
        let v = (10 - i.min(9)) as f64 / 10.0;
        if two { format!("{v:.2}") } else { format!("{v:.1}") }
    };
    for two in [false, true] {
        add(langs.iter().enumerate().map(|(i, l)| if i == 0 { l.to_string() } else { format!("{l};q={}", q(i, two)) }).collect::<Vec<_>>().join(","));
    }
    out
}

/// The address whose cookies go with the reads.
pub const LUMEN: &str = "https://lumendatabase.org/";

static QUEUE: Mutex<Vec<Job>> = Mutex::new(Vec::new());
static DONE: Mutex<Vec<(u32, Found)>> = Mutex::new(Vec::new());

/// What the notices of one result page gave.
pub struct Found {
    /// Sites / addresses named in the notices.
    pub sites: Vec<String>,
    /// The notices themselves (https://lumendatabase.org/notices/<id>).
    pub notices: Vec<String>,
    /// Lumen answered every notice with its bot check instead.
    pub bot_check: bool,
}
/// The Google tabs whose notices met Lumen's bot check (newest last): once you
/// pass it in a tab, that tab reads the notices for the Google tab they belong
/// to, closes, and that Google tab shows them.
static WAITING: Mutex<Vec<(u32, Vec<String>)>> = Mutex::new(Vec::new());
/// The Lumen tab reading the notices for a Google tab: (Lumen tab, Google tab, notices).
static READING: Mutex<Option<(u32, u32, Vec<String>)>> = Mutex::new(None);
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Hosts whose pages may use this (Google's result pages in every country).
pub fn is_google(url: &str) -> bool {
    let rest = url.strip_prefix("https://").unwrap_or("");
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    // google.com, google.cat, google.de, google.co.uk, google.com.br
    let two = |s: &str| s.len() == 2 && s.chars().all(|c| c.is_ascii_lowercase());
    match host.strip_prefix("google.") {
        Some("com" | "cat") => true,
        Some(tld) => match tld.split_once('.') {
            None => two(tld),
            Some(("co" | "com", cc)) => two(cc),
            _ => false,
        },
        None => false,
    }
}

/// Only real Lumen notice addresses are ever fetched (a page can't make
/// BrowserCraft load anything else).
fn notice_url(u: &str) -> Option<String> {
    let rest = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/')?;
    let host = host.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    if host != "lumendatabase.org" && host != "chillingeffects.org" {
        return None;
    }
    let id = path.strip_prefix("notices/")?;
    let id: String = id.chars().take_while(|c| c.is_ascii_digit()).collect();
    (!id.is_empty() && id.len() <= 12).then(|| format!("https://lumendatabase.org/notices/{id}"))
}

/// A `suppa-unlock:{"notices":[...]}` message from a Google result page.
/// `get` fetches a URL as text (background thread); `wake` tells the UI thread.
/// "a=1; b=2" from cookie (name, value) pairs; anything that could break the
/// header (line breaks, control characters, ';' in names) is left out.
pub fn cookie_header(pairs: &[(String, String)]) -> String {
    let clean = |s: &str| !s.is_empty() && s.chars().all(|c| !c.is_control());
    pairs
        .iter()
        .filter(|(n, v)| clean(n) && !n.contains([';', '=', ' ']) && (v.is_empty() || clean(v)) && !v.contains(';'))
        .map(|(n, v)| format!("{n}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A User-Agent fit for a header (or empty).
pub fn clean_user_agent(ua: &str) -> String {
    if ua.chars().all(|c| !c.is_control()) && ua.len() <= 512 { ua.to_string() } else { String::new() }
}

/// The page's languages (navigator.languages, sent with the notices).
pub fn languages_of(json: &str) -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(json)
        .ok()
        .and_then(|v| v["langs"].as_array().cloned())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// The notice addresses a page sent ({notices:[...]}), checked, at most 8.
pub fn notices_of(page_url: &str, json: &str) -> Vec<String> {
    if !is_google(page_url) {
        return Vec::new();
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let mut notices: Vec<String> = v["notices"].as_array().map(|a| a.iter().filter_map(|x| notice_url(x.as_str()?)).collect()).unwrap_or_default();
    notices.dedup();
    notices.truncate(8);
    notices
}

/// Reads `notices` in the background (`get` downloads one with `with`), then
/// `wake` lets the UI thread show them.
pub fn request(tab: u32, notices: Vec<String>, with: Fetch, get: fn(&str, &Fetch) -> Result<String, String>, wake: fn()) {
    if notices.is_empty() {
        return;
    }
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push(Job { tab, notices, with });
    if RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || loop {
        let mut job = {
            let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            if q.is_empty() {
                RUNNING.store(false, std::sync::atomic::Ordering::SeqCst);
                break;
            }
            q.remove(0)
        };
        let mut sites = Vec::new();
        let mut checks = 0;
        for n in &job.notices {
            // The languages header forms are tried until one is not refused
            // (then that one is used for the rest).
            let mut answer = get(n, &job.with);
            if matches!(&answer, Ok(h) if is_bot_check(h)) && job.with.languages.len() > 1 {
                for lang in &job.with.languages[1..] {
                    let mut w = job.with.clone();
                    w.languages = vec![lang.clone()];
                    let a = get(n, &w);
                    if matches!(&a, Ok(h) if !is_bot_check(h)) {
                        *GOOD_LANG.lock().unwrap_or_else(|e| e.into_inner()) = Some(lang.clone());
                        job.with.languages = vec![lang.clone()];
                        answer = a;
                        break;
                    }
                }
            } else if matches!(&answer, Ok(h) if !is_bot_check(h)) {
                if let Some(l) = job.with.languages.first() {
                    *GOOD_LANG.lock().unwrap_or_else(|e| e.into_inner()) = Some(l.clone());
                }
            }
            match answer {
                Ok(html) if is_bot_check(&html) => checks += 1,
                Ok(html) => {
                    for s in sites_in_notice(&html) {
                        if !sites.contains(&s) {
                            sites.push(s);
                        }
                    }
                }
                Err(e) => crate::util::log(&format!("google unlocked: {e}")),
            }
        }
        sites.truncate(60);
        let bot_check = checks > 0 && checks == job.notices.len();
        if bot_check {
            let mut w = WAITING.lock().unwrap_or_else(|e| e.into_inner());
            w.retain(|(t, _)| *t != job.tab);
            w.push((job.tab, job.notices.clone()));
            if w.len() > 16 {
                w.remove(0);
            }
        }
        let found = Found { sites, notices: job.notices, bot_check };
        DONE.lock().unwrap_or_else(|e| e.into_inner()).push((job.tab, found));
        wake();
    });
}

/// UI thread: finished lookups (tab id, what the notices gave).
pub fn take_done() -> Vec<(u32, Found)> {
    std::mem::take(&mut *DONE.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The script that shows them in the page.
pub fn show_js(f: &Found) -> String {
    let info = serde_json::json!({ "notices": f.notices, "botCheck": f.bot_check });
    format!("window.__bcUnlockShow && window.__bcUnlockShow({}, {info})", serde_json::Value::from(f.sites.clone()))
}

/// Starts Unlock Google in a result page, with BrowserCraft's accent colour
/// (`shown`: the accent the bar shows now) for its buttons.
pub fn start_js(shown: &str, st: &crate::settings::Settings) -> String {
    let accent = if shown.starts_with('#') && shown.len() == 7 { shown.to_string() } else { crate::settings::page_accent(&st.accent) };
    let accent = if accent.starts_with('#') && accent.len() == 7 { accent } else { "#5b9dff".to_string() };
    let ink = crate::settings::ink_for(&accent, &st.on_accent);
    format!("window.__bcUnlock && window.__bcUnlock({})", serde_json::json!({ "accent": accent, "ink": ink, "webOnly": st.google_web_only }))
}

/// `suppa-unlock-webonly:1` / `:0` from a Google page: the "Web only" button
/// was switched. Returns true when the setting changed (then save it).
pub fn set_web_only(st: &mut crate::settings::Settings, value: &str) -> bool {
    let on = value == "1";
    if st.google_web_only == on {
        return false;
    }
    st.google_web_only = on;
    true
}

/// A tab now shows a real Lumen notice (you passed the bot check there): the
/// Google tab that was waiting for it (not the same tab) and its notices.
/// That tab then reads them itself (`read_in_tab_js`): the browser with your
/// pass, like opening them, where BrowserCraft's own downloads are refused.
pub fn passed_check(tab: u32, url: &str, title: &str) -> Option<u32> {
    let rest = url.strip_prefix("https://lumendatabase.org/notices/").or_else(|| url.strip_prefix("https://www.lumendatabase.org/notices/"))?;
    let id = rest.split(['?', '#', '/']).next().unwrap_or("");
    let real = !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) && !title.trim().is_empty() && !is_bot_check(title) && !title.to_lowercase().contains("bot");
    if !real {
        return None;
    }
    let mut w = WAITING.lock().unwrap_or_else(|e| e.into_inner());
    // The Google tab that links to this very request (the newest one).
    let same = |n: &String| n.rsplit('/').next() == Some(id);
    let i = w.iter().rposition(|(g, n)| *g != tab && n.iter().any(same))?;
    let (g, notices) = w.remove(i);
    *READING.lock().unwrap_or_else(|e| e.into_inner()) = Some((tab, g, notices));
    Some(g)
}

/// The script the Lumen tab runs: it fetches the notices from its own site
/// (same browser, same pass) and sends their pages to BrowserCraft.
pub fn read_in_tab_js(lumen_tab: u32) -> Option<String> {
    let r = READING.lock().unwrap_or_else(|e| e.into_inner());
    let (t, _, notices) = r.as_ref().filter(|(t, _, _)| *t == lumen_tab)?;
    let _ = t;
    let paths: Vec<String> = notices.iter().filter_map(|u| u.strip_prefix("https://lumendatabase.org").map(str::to_string)).collect();
    Some(format!(
        "(async function(paths){{var out=[];for(var i=0;i<paths.length;i++){{try{{var r=await fetch(paths[i],{{credentials:'include'}});out.push((await r.text()).slice(0,2000000));}}catch(e){{out.push('');}}}}\
var m='suppa-lumen:'+JSON.stringify({{pages:out}});try{{if(window.chrome&&window.chrome.webview)window.chrome.webview.postMessage(m);else window.webkit.messageHandlers.suppa.postMessage(m);}}catch(e){{}}}})({})",
        serde_json::Value::from(paths)
    ))
}

/// `suppa-lumen:{pages}` from the Lumen tab: the sites in those notices, and
/// the Google tab to show them in. Only from the tab that was asked.
pub fn on_lumen_pages(tab: u32, url: &str, json: &str) -> Option<(u32, Found)> {
    let host = crate::util::host_of(url);
    if host != "lumendatabase.org" && host != "www.lumendatabase.org" {
        return None;
    }
    let (lumen, google, notices) = {
        let mut r = READING.lock().unwrap_or_else(|e| e.into_inner());
        match r.take() {
            Some(x) if x.0 == tab => x,
            other => {
                *r = other;
                return None;
            }
        }
    };
    let _ = lumen;
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let mut sites = Vec::new();
    let mut checks = 0;
    for page in v["pages"].as_array().cloned().unwrap_or_default().iter().filter_map(|p| p.as_str()) {
        if is_bot_check(page) {
            checks += 1;
            continue;
        }
        for s in sites_in_notice(page) {
            if !sites.contains(&s) {
                sites.push(s);
            }
        }
    }
    sites.truncate(60);
    let bot_check = sites.is_empty() && checks > 0;
    Some((google, Found { sites, notices, bot_check }))
}

/// Lumen's bot check page (Anubis) instead of the notice.
pub fn is_bot_check(html: &str) -> bool {
    let head = &html[..html.len().min(4000)];
    head.contains("/.within.website/") || head.contains("not a bot") || head.contains("anubis")
}

/// The removed sites / addresses a Lumen notice page names: the text of its
/// "infringing_url" entries ("example.com - 3 URLs" -> "example.com"). Only
/// things that look like a web address are kept.
pub fn sites_in_notice(html: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(i) = rest.find("infringing_url") {
        rest = &rest[i + "infringing_url".len()..];
        let Some(gt) = rest.find('>') else { break };
        let text = &rest[gt + 1..];
        let text = &text[..text.find('<').unwrap_or(text.len())];
        let item = text.trim().split_whitespace().next().unwrap_or("").trim_end_matches(['-', ',', ';']);
        let item = item.strip_prefix("https://").or_else(|| item.strip_prefix("http://")).unwrap_or(item);
        let ok = item.len() >= 4
            && item.len() <= 200
            && item.contains('.')
            && item.chars().all(|c| c.is_ascii_alphanumeric() || "-._~/%?=&+:#".contains(c))
            && item.split('/').next().is_some_and(|h| h.contains('.') && !h.starts_with('.'));
        if ok && !out.iter().any(|x: &String| x == item) {
            out.push(item.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_header() {
        let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let h = language_headers(&l(&["en-US", "en", "ru"]));
        assert!(h.contains(&"en-US,en;q=0.9,ru;q=0.8".to_string()), "{h:?}");
        assert!(h.contains(&"en-US,en;q=0.90,ru;q=0.80".to_string()), "{h:?}");
        assert_eq!(language_headers(&l(&["en-US"]))[0], "en-US");
        assert!(language_headers(&l(&["en\r\nX: 1"])).is_empty());
        note_language_header("https://evil.test/", "xx");
        assert!(!language_headers(&l(&["de"])).contains(&"xx".to_string()));
    }

    #[test]
    fn web_only_switch() {
        let mut st = crate::settings::Settings::default();
        assert!(set_web_only(&mut st, "1") && st.google_web_only);
        assert!(!set_web_only(&mut st, "1")); // no change, nothing to save
        assert!(set_web_only(&mut st, "0") && !st.google_web_only);
        assert!(start_js("#ff9a3c", &st).contains("\"webOnly\":false"));
    }

    #[test]
    fn passing_the_check() {
        let n = vec!["https://lumendatabase.org/notices/123".to_string()];
        *WAITING.lock().unwrap() = vec![(5, vec!["https://lumendatabase.org/notices/999".to_string()]), (7, n.clone()), (6, vec!["https://lumendatabase.org/notices/888".to_string()])];
        assert_eq!(passed_check(9, "https://lumendatabase.org/notices/123", "Making sure you're not a bot!"), None);
        assert_eq!(passed_check(9, "https://evil.test/notices/123", "DMCA"), None);
        assert_eq!(passed_check(7, "https://lumendatabase.org/notices/123", "DMCA (Copyright) Complaint to Google"), None); // the Google tab itself
        assert_eq!(passed_check(9, "https://lumendatabase.org/notices/123", "DMCA (Copyright) Complaint to Google"), Some(7));
        // The Google tab of that request, not the newest one (6).
        assert_eq!(WAITING.lock().unwrap().iter().map(|w| w.0).collect::<Vec<_>>(), [5, 6]);
        // The Lumen tab reads the notices itself; only its answer counts.
        assert!(read_in_tab_js(9).unwrap().contains("/notices/123"));
        assert!(read_in_tab_js(8).is_none());
        let page = r#"{"pages":["<li class=\"infringing_url\">example.com - 3 URLs</li>"]}"#;
        assert!(on_lumen_pages(9, "https://evil.test/", page).is_none());
        let (g, f) = on_lumen_pages(9, "https://lumendatabase.org/notices/123", page).unwrap();
        assert_eq!((g, f.sites.clone(), f.bot_check), (7, vec!["example.com".to_string()], false));
        assert!(on_lumen_pages(9, "https://lumendatabase.org/notices/123", page).is_none()); // once
    }


    #[test]
    fn cookie_headers() {
        let p = |n: &str, v: &str| (n.to_string(), v.to_string());
        assert_eq!(cookie_header(&[p("techaro.lol-anubis-auth", "eyJhbGci.x.y"), p("b", "2")]), "techaro.lol-anubis-auth=eyJhbGci.x.y; b=2");
        assert_eq!(cookie_header(&[p("a", "1\r\nX-Evil: 1"), p("ok", "1")]), "ok=1");
        assert_eq!(cookie_header(&[p("a;b", "1"), p("", "x")]), "");
        assert_eq!(clean_user_agent("Mozilla/5.0\r\nX: 1"), "");
    }

    #[test]
    fn bot_check_page() {
        let check = "<!doctype html><html lang=\"en\"><head><title>Making sure you&#39;re not a bot!</title><link rel=\"stylesheet\" href=\"/.within.website/x/xess/xess.min.css?cachebuster=v1.27.0\">";
        assert!(is_bot_check(check));
        assert!(!is_bot_check("<html><title>DMCA (Copyright) Complaint to Google</title><li class=\"infringing_url\">example.com - 3 URLs</li>"));
    }

    #[test]
    fn google_hosts() {
        assert!(is_google("https://www.google.com/search?q=x"));
        assert!(is_google("https://www.google.co.uk/search?q=x"));
        assert!(is_google("https://google.de/search?q=x"));
        assert!(is_google("https://www.google.com.br/search?q=x"));
        assert!(!is_google("https://google.evil.com/search"));
        assert!(!is_google("https://google.ev.com/search"));
        assert!(!is_google("https://www.google.co.evil/search"));
        assert!(!is_google("http://www.google.com/search"));
        assert!(!is_google("https://notgoogle.com/"));
    }

    #[test]
    fn notices_only() {
        assert_eq!(notice_url("https://www.lumendatabase.org/notices/12345").as_deref(), Some("https://lumendatabase.org/notices/12345"));
        assert_eq!(notice_url("https://chillingeffects.org/notices/77?x=1").as_deref(), Some("https://lumendatabase.org/notices/77"));
        assert_eq!(notice_url("https://lumendatabase.org/admin"), None);
        assert_eq!(notice_url("https://evil.com/notices/1"), None);
    }

    #[test]
    fn notice_sites() {
        let html = r#"<li class="infringing_url">example.com - 3 URLs</li><li class="infringing_url">files.example.org/a/b</li>
            <span class="infringing_url">"><script>x</script></span><li class="infringing_url">example.com - 1 URL</li>"#;
        assert_eq!(sites_in_notice(html), vec!["example.com", "files.example.org/a/b"]);
    }
}
