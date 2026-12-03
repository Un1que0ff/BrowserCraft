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
//    pages; BrowserCraft does not get around it, it says so and links the
//    notices, which you open like any page.
// The idea comes from "New Google Unlocked" by momenbasel
// (https://github.com/momenbasel/new-google-unlocked), a fork of "Google
// Unlocked" by Ibit (https://github.com/Ibit-to/google-unlocked). This is
// BrowserCraft's own code: theirs has no license to copy it under.
use std::sync::Mutex;

struct Job {
    tab: u32,
    notices: Vec<String>,
}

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
pub fn request(tab: u32, page_url: &str, json: &str, get: fn(&str) -> Result<String, String>, wake: fn()) {
    if !is_google(page_url) {
        return;
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
    let mut notices: Vec<String> = v["notices"].as_array().map(|a| a.iter().filter_map(|x| notice_url(x.as_str()?)).collect()).unwrap_or_default();
    notices.dedup();
    notices.truncate(8);
    if notices.is_empty() {
        return;
    }
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push(Job { tab, notices });
    if RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || loop {
        let job = {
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
            match get(n) {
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
