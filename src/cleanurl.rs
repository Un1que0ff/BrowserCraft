// Clean links: tracking parameters (utm_..., fbclid, gclid, Google's ei / ved /
// sca_esv...) are taken out of an address before the page opens, and
// tracking redirects (google.com/url?q=...) go straight to their target.
// Settings -> Privacy -> Clean links (on by default). Shared by Windows and Linux.
//
// The rules are those of ClearURLs (https://github.com/ClearURLs/Rules, by
// Kevin Röbert and contributors, LGPL-3.0): BrowserCraft downloads the rules
// file (data.min.json) and applies it with its own code below, the way the
// ClearURLs add-on describes: per provider (urlPattern, exceptions), the
// "rules" (+ "referralMarketing") are full-match, case-insensitive patterns
// for parameter names in the query and the #fragment, "rawRules" are cut out
// of the whole address, and "redirections" give the real target in their
// first group.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use regex::{Regex, RegexBuilder};

pub const RULES_URL: &str = "https://raw.githubusercontent.com/ClearURLs/Rules/master/data.min.json";
pub const FILE: &str = "clearurls.json";
const REFRESH_SECS: u64 = 4 * 24 * 3600;

struct Provider {
    pattern: Regex,
    exceptions: Vec<Regex>,
    params: Vec<Regex>,
    raw: Vec<Regex>,
    redirections: Vec<Regex>,
}

/// The rules in use. They are read and compiled on a background thread (that
/// took ~90 ms on the UI thread at every start); pages use them from there.
static RULES: Mutex<Option<Arc<Vec<Provider>>>> = Mutex::new(None);
static LOADED: Condvar = Condvar::new();
/// The rules file is being read (a page opening right at start waits for it).
static LOADING: AtomicBool = AtomicBool::new(false);

/// Google search options (Web only, no filtering...) and
/// the search itself: never taken out.
const KEEP: [&str; 13] = ["q", "udm", "tbm", "tbs", "filter", "pws", "nfpr", "start", "num", "hl", "gl", "lr", "safe"];

fn re(p: &str) -> Option<Regex> {
    // Patterns written for JavaScript that Rust's regex cannot read are skipped.
    RegexBuilder::new(p).case_insensitive(true).size_limit(1 << 20).build().ok()
}

/// Many patterns as one regex (one compile, one match instead of dozens);
/// when that can't be compiled, each pattern that can on its own.
fn any_of(patterns: &[String], whole: bool) -> Vec<Regex> {
    if patterns.is_empty() {
        return Vec::new();
    }
    let (open, close) = if whole { ("^(?:", ")$") } else { ("(?:", ")") };
    let joined = patterns.iter().map(|p| format!("(?:{p})")).collect::<Vec<_>>().join("|");
    if let Some(r) = RegexBuilder::new(&format!("{open}{joined}{close}")).case_insensitive(true).size_limit(4 << 20).build().ok() {
        return vec![r];
    }
    patterns.iter().filter_map(|p| re(&format!("{open}{p}{close}"))).collect()
}

/// Reads the ClearURLs rules (the JSON of data.min.json).
fn parse(json: &str) -> Vec<Provider> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let Some(providers) = v["providers"].as_object() else { return Vec::new() };
    let list = |p: &serde_json::Value, k: &str| -> Vec<String> {
        p[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
    };
    let mut out = Vec::new();
    for p in providers.values() {
        // "completeProvider" means blocking the whole site, which is the ad blocker's job.
        if p["completeProvider"].as_bool().unwrap_or(false) {
            continue;
        }
        let Some(pattern) = p["urlPattern"].as_str().and_then(re) else { continue };
        let names: Vec<String> = list(p, "rules").into_iter().chain(list(p, "referralMarketing")).collect();
        out.push(Provider {
            pattern,
            exceptions: any_of(&list(p, "exceptions"), false),
            params: any_of(&names, true),
            raw: list(p, "rawRules").iter().filter_map(|r| re(r)).collect(),
            redirections: list(p, "redirections").iter().filter_map(|r| re(r)).collect(),
        });
    }
    out
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && s.is_char_boundary(i + 3) {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Takes the parameters whose names match out of "a=1&b=2" (order kept).
fn strip_params(part: &str, rules: &[&Regex], google: bool) -> String {
    part.split('&')
        .filter(|kv| {
            if kv.is_empty() {
                return false;
            }
            let name = percent_decode(kv.split('=').next().unwrap_or(""));
            if google && KEEP.contains(&name.as_str()) {
                return true;
            }
            !rules.iter().any(|r| r.is_match(&name))
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// The clean address, or None when nothing changes.
fn clean_with(rules: &[Provider], url: &str) -> Option<String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) || url.len() > 8000 {
        return None;
    }
    let host = url.split("://").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let google = host.contains("google.");
    let active: Vec<&Provider> = rules.iter().filter(|p| p.pattern.is_match(url) && !p.exceptions.iter().any(|e| e.is_match(url))).collect();
    if active.is_empty() {
        return None;
    }
    // A tracking redirect: straight to its target.
    for p in &active {
        for r in &p.redirections {
            if let Some(m) = r.captures(url).and_then(|c| c.get(1)) {
                let target = percent_decode(m.as_str());
                if target.starts_with("http://") || target.starts_with("https://") {
                    return Some(clean_with(rules, &target).unwrap_or(target));
                }
            }
        }
    }
    let mut u = url.to_string();
    for p in &active {
        for r in &p.raw {
            u = r.replace_all(&u, "").into_owned();
        }
    }
    let names: Vec<&Regex> = active.iter().flat_map(|p| p.params.iter()).collect();
    let (base, frag) = match u.split_once('#') {
        Some((b, f)) => (b.to_string(), Some(f.to_string())),
        None => (u.clone(), None),
    };
    let (path, query) = match base.split_once('?') {
        Some((p, q)) => (p.to_string(), Some(q.to_string())),
        None => (base.clone(), None),
    };
    let mut out = path;
    if let Some(q) = query {
        let q = strip_params(&q, &names, google);
        if !q.is_empty() {
            out.push('?');
            out.push_str(&q);
        }
    }
    if let Some(f) = frag {
        // Only a fragment made of parameters is cleaned (not "#section").
        let f = if f.contains('=') { strip_params(&f, &names, google) } else { f };
        if !f.is_empty() {
            out.push('#');
            out.push_str(&f);
        }
    }
    (out != url).then_some(out)
}

/// The address with its tracking parts taken out (None: nothing to take out,
/// or the rules are not loaded yet).
pub fn clean(url: &str) -> Option<String> {
    clean_with(&current()?, url)
}

fn current() -> Option<Arc<Vec<Provider>>> {
    let rules = RULES.lock().unwrap_or_else(|e| e.into_inner());
    if rules.is_some() || !LOADING.load(Ordering::SeqCst) {
        return rules.clone();
    }
    // The first page, right at start: wait a moment for the rules.
    let waited = LOADED.wait_timeout_while(rules, std::time::Duration::from_millis(500), |r| r.is_none() && LOADING.load(Ordering::SeqCst));
    match waited {
        Ok((r, _)) => r.clone(),
        Err(e) => e.into_inner().0.clone(),
    }
}

/// For a page about to open: the clean address, if Clean links is on and
/// something changes.
pub fn for_navigation(url: &str) -> Option<String> {
    if !crate::app::with(|s| s.settings.clean_links).unwrap_or(false) {
        return None;
    }
    clean(url)
}

/// The rules: read from the data folder; downloaded again in the background
/// when older than 4 days (`get` downloads to a file).
/// All of it runs on a background thread.
pub fn start(dir: std::path::PathBuf, get: fn(&str, &std::path::Path) -> Result<(), String>) {
    let path = dir.join(FILE);
    let saved = path.exists();
    LOADING.store(saved, Ordering::SeqCst);
    std::thread::spawn(move || {
        if saved {
            if let Ok(text) = std::fs::read_to_string(&path) {
                set(parse(&text));
            }
            {
                let _rules = RULES.lock().unwrap_or_else(|e| e.into_inner());
                LOADING.store(false, Ordering::SeqCst);
            }
            LOADED.notify_all();
        }
        let fresh = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() < REFRESH_SECS);
        if fresh {
            return;
        }
        let tmp = path.with_extension("json.part");
        if get(RULES_URL, &tmp).is_ok() {
            if let Ok(text) = std::fs::read_to_string(&tmp) {
                let rules = parse(&text);
                if !rules.is_empty() && std::fs::rename(&tmp, &path).is_ok() {
                    set(rules);
                    return;
                }
            }
        }
        let _ = std::fs::remove_file(&tmp);
    });
}

/// The rules to use from now on.
fn set(rules: Vec<Provider>) {
    if !rules.is_empty() {
        *RULES.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(rules));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A small piece of the real file's shape.
    const RULES: &str = r#"{"providers":{
      "globalRules":{"urlPattern":".*","completeProvider":false,"rules":["(?:%3F)?utm(?:_[a-z_]*)?","(?:%3F)?fbclid","(?:%3F)?gclid"],
        "referralMarketing":["(?:%3F)?ref_?"],"rawRules":[],"exceptions":["^https?:\\/\\/(?:[a-z0-9-]+\\.)*?github\\.com"],"redirections":[],"forceRedirection":false},
      "google":{"urlPattern":"^https?:\\/\\/(?:[a-z0-9-]+\\.)*?google(?:\\.[a-z]{2,}){1,}","completeProvider":false,
        "rules":["ved","bi[a-z]*","ei","sca_esv","sxsrf","oq","gs_[a-z]*","pws","filter"],"referralMarketing":[],"rawRules":[],"exceptions":[],
        "redirections":["^https?:\\/\\/(?:[a-z0-9-]+\\.)*?google(?:\\.[a-z]{2,}){1,}\\/url\\?.*?(?:url|q)=(https?[^&]+)"],"forceRedirection":true},
      "amazon":{"urlPattern":"^https?:\\/\\/(?:[a-z0-9-]+\\.)*?amazon(?:\\.[a-z]{2,}){1,}","completeProvider":false,"rules":["pf_rd_[a-z]*"],
        "referralMarketing":["tag"],"rawRules":["\\/ref=[^/?]*"],"exceptions":[],"redirections":[],"forceRedirection":false},
      "mixed":{"urlPattern":"^https?:\\/\\/mixed\\.test","rules":["(?<=x)y","sid"],"exceptions":["(?<=x)y","\\/keep"]},
      "adtech":{"urlPattern":"^https?:\\/\\/(?:[a-z0-9-]+\\.)*?adtech(?:\\.[a-z]{2,}){1,}","completeProvider":true,"rules":[]},
      "broken":{"urlPattern":"(?<=x)y","rules":["a"]}
    }}"#;

    #[test]
    fn cleans_addresses() {
        let r = parse(RULES);
        assert_eq!(r.len(), 4); // completeProvider and a JS-only pattern are skipped
        let c = |u: &str| clean_with(&r, u);
        assert_eq!(c("https://shop.test/p?id=5&utm_source=x&utm_medium=y&fbclid=abc").as_deref(), Some("https://shop.test/p?id=5"));
        assert_eq!(c("https://shop.test/p?id=5"), None);
        assert_eq!(c("https://github.com/x?utm_source=y"), None); // an exception
        // Google: its trackers go, the search and BrowserCraft's own parameters stay.
        assert_eq!(
            c("https://www.google.com/search?q=rutracker&sca_esv=d07&ei=iXI&ved=0ah&oq=r&gs_lp=Egx&pws=0&filter=0&udm=web").as_deref(),
            Some("https://www.google.com/search?q=rutracker&pws=0&filter=0&udm=web")
        );
        // A tracking redirect goes straight to its (clean) target.
        assert_eq!(c("https://www.google.com/url?sa=t&url=https%3A%2F%2Fexample.org%2Fa%3Futm_source%3Dg&ved=1").as_deref(), Some("https://example.org/a"));
        // rawRules and referral tags.
        assert_eq!(c("https://www.amazon.de/dp/B01/ref=sr_1_3?tag=aff-21&pf_rd_r=x&th=1").as_deref(), Some("https://www.amazon.de/dp/B01?th=1"));
        // A plain #section stays; a fragment of parameters is cleaned.
        assert_eq!(c("https://a.test/doc?utm_source=x#install").as_deref(), Some("https://a.test/doc#install"));
        assert_eq!(c("https://a.test/#a=1&utm_source=x").as_deref(), Some("https://a.test/#a=1"));
        assert_eq!(c("ftp://a.test/?utm_source=x"), None);
        // A pattern Rust can't read doesn't take the provider's other ones with it.
        assert_eq!(c("https://mixed.test/a?sid=1&x=2").as_deref(), Some("https://mixed.test/a?x=2"));
        assert_eq!(c("https://mixed.test/keep?sid=1"), None);
    }
}
