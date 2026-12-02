// Site permissions: camera, microphone, location, notifications and pop-ups,
// allowed or blocked per site. Kept in permissions.json in the data folder
// ({"site": {"camera": "allow", "popups": "block"}, ...}); a site with no
// answer is asked. Incognito tabs keep their answers only until BrowserCraft
// closes. Settings -> Privacy -> Site permissions lists and changes them.
// Shared by the Windows and Linux versions.
use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::util;

const FILE: &str = "permissions.json";

/// The kinds of permission a site can be given, in the order Settings shows them.
pub const KINDS: [&str; 5] = ["camera", "microphone", "location", "notifications", "popups"];

type Map = BTreeMap<String, BTreeMap<String, bool>>;

thread_local! {
    static SAVED: RefCell<Option<Map>> = const { RefCell::new(None) };
    static SESSION: RefCell<Map> = const { RefCell::new(BTreeMap::new()) };
}

fn parse(text: &str) -> Map {
    let Ok(serde_json::Value::Object(o)) = serde_json::from_str::<serde_json::Value>(text) else { return Map::new() };
    let mut m = Map::new();
    for (site, v) in o {
        let Some(kinds) = v.as_object() else { continue };
        let mut k = BTreeMap::new();
        for (kind, a) in kinds {
            if KINDS.contains(&kind.as_str()) {
                match a.as_str() {
                    Some("allow") => k.insert(kind.clone(), true),
                    Some("block") => k.insert(kind.clone(), false),
                    _ => None,
                };
            }
        }
        if !k.is_empty() && !site.is_empty() {
            m.insert(site, k);
        }
    }
    m
}

fn to_json(m: &Map) -> serde_json::Value {
    let mut o = serde_json::Map::new();
    for (site, kinds) in m {
        let k: serde_json::Map<String, serde_json::Value> =
            kinds.iter().map(|(n, a)| (n.clone(), serde_json::Value::from(if *a { "allow" } else { "block" }))).collect();
        o.insert(site.clone(), serde_json::Value::Object(k));
    }
    serde_json::Value::Object(o)
}

fn with_saved<R>(f: impl FnOnce(&mut Map) -> R) -> R {
    SAVED.with(|s| {
        let mut s = s.borrow_mut();
        let m = s.get_or_insert_with(|| std::fs::read_to_string(util::data_dir().join(FILE)).map(|t| parse(&t)).unwrap_or_default());
        f(m)
    })
}

fn save() {
    let text = with_saved(|m| serde_json::to_string_pretty(&to_json(m)).unwrap_or_default());
    let path = util::data_dir().join(FILE);
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// The site a permission is kept for: the page's host, without "www.".
pub fn site_of(url: &str) -> String {
    let h = util::host_of(url);
    h.strip_prefix("www.").map(str::to_string).unwrap_or(h)
}

/// The answer for `site`: Some(true) allowed, Some(false) blocked, None ask.
pub fn get(site: &str, kind: &str, incognito: bool) -> Option<bool> {
    if site.is_empty() {
        return None;
    }
    if incognito {
        if let Some(a) = SESSION.with(|s| s.borrow().get(site).and_then(|k| k.get(kind).copied())) {
            return Some(a);
        }
        // Blocks carry over to incognito; allowances must be given again.
        return with_saved(|m| m.get(site).and_then(|k| k.get(kind).copied())).filter(|a| !a);
    }
    with_saved(|m| m.get(site).and_then(|k| k.get(kind).copied()))
}

/// Remembers (Some) or forgets (None) the answer for `site`.
pub fn set(site: &str, kind: &str, answer: Option<bool>, incognito: bool) {
    if site.is_empty() || !KINDS.contains(&kind) {
        return;
    }
    let change = |m: &mut Map| {
        match answer {
            Some(a) => {
                m.entry(site.to_string()).or_default().insert(kind.to_string(), a);
            }
            None => {
                if let Some(k) = m.get_mut(site) {
                    k.remove(kind);
                    if k.is_empty() {
                        m.remove(site);
                    }
                }
            }
        }
    };
    if incognito {
        SESSION.with(|s| change(&mut s.borrow_mut()));
    } else {
        with_saved(change);
        save();
    }
}

/// Forgets everything about `site`.
pub fn remove_site(site: &str) {
    with_saved(|m| m.remove(site));
    save();
}

/// Forgets every site's answers.
pub fn clear() {
    with_saved(|m| m.clear());
    SESSION.with(|s| s.borrow_mut().clear());
    save();
}

/// The list for Settings: {type:"perms", kinds:[...], sites:[{site, camera:"allow", ...}]}.
pub fn list_json() -> serde_json::Value {
    let sites: Vec<serde_json::Value> = with_saved(|m| {
        m.iter()
            .map(|(site, kinds)| {
                let mut o = serde_json::Map::new();
                o.insert("site".into(), site.clone().into());
                for (k, a) in kinds {
                    o.insert(k.clone(), (if *a { "allow" } else { "block" }).into());
                }
                serde_json::Value::Object(o)
            })
            .collect()
    });
    serde_json::json!({ "type": "perms", "kinds": KINDS, "sites": sites })
}

/// A site name typed in Settings ("https://www.Meet.google.com/abc" ->
/// "meet.google.com"), or None when it is not one.
pub fn clean_site(text: &str) -> Option<String> {
    let t = text.trim().to_ascii_lowercase();
    let t = t.split_once("://").map(|x| x.1).unwrap_or(&t);
    let host = t.split(['/', '?', '#', ':']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.strip_prefix("www.").unwrap_or(host);
    let ok = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-'])
        && (host.contains('.') || host == "localhost");
    ok.then(|| host.to_string())
}

/// A message from the Settings page: {cmd:"perm", op:"list"|"set"|"remove"|"clear", site, kind, value:"ask"|"allow"|"block"},
/// or op "check" with a typed site name. Returns the answer to send back.
pub fn on_settings(v: &serde_json::Value) -> serde_json::Value {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    match s("op").as_str() {
        "check" => {
            return match clean_site(&s("site")) {
                Some(site) => serde_json::json!({ "type": "perm_site", "site": site }),
                None => serde_json::json!({ "type": "perm_site", "error": crate::i18n::tr("Type a site name, like example.com") }),
            };
        }
        "set" => {
            let Some(site) = clean_site(&s("site")) else { return list_json() };
            let answer = match s("value").as_str() {
                "allow" => Some(true),
                "block" => Some(false),
                _ => None,
            };
            set(&site, &s("kind"), answer, false);
        }
        "remove" => remove_site(&s("site")),
        "clear" => clear(),
        _ => {}
    }
    list_json()
}

/// Words for the prompt: "use your camera and microphone", etc.
pub fn ask_text(kinds: &[&str]) -> &'static str {
    let cam = kinds.contains(&"camera");
    let mic = kinds.contains(&"microphone");
    match () {
        _ if cam && mic => "{} wants to use your camera and microphone.",
        _ if cam => "{} wants to use your camera.",
        _ if mic => "{} wants to use your microphone.",
        _ if kinds.contains(&"location") => "{} wants to know your location.",
        _ if kinds.contains(&"notifications") => "{} wants to show notifications.",
        _ => "{} wants to open a pop-up window.",
    }
}

/// The prompt's title.
pub fn ask_title(kinds: &[&str]) -> &'static str {
    let cam = kinds.contains(&"camera");
    let mic = kinds.contains(&"microphone");
    match () {
        _ if cam && mic => "Use your camera and microphone?",
        _ if cam => "Use your camera?",
        _ if mic => "Use your microphone?",
        _ if kinds.contains(&"location") => "Share your location?",
        _ if kinds.contains(&"notifications") => "Show notifications?",
        _ => "Allow pop-ups?",
    }
}

/// The answer for several kinds at once (camera + microphone): blocked if any
/// is blocked, allowed if all are allowed, else ask.
pub fn get_all(site: &str, kinds: &[&str], incognito: bool) -> Option<bool> {
    let answers: Vec<Option<bool>> = kinds.iter().map(|k| get(site, k, incognito)).collect();
    if answers.contains(&Some(false)) {
        return Some(false);
    }
    if !answers.is_empty() && answers.iter().all(|a| *a == Some(true)) {
        return Some(true);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_write() {
        let m = parse(r#"{"meet.google.com":{"camera":"allow","microphone":"block","bogus":"allow"},"x.com":{}}"#);
        assert_eq!(m.len(), 1);
        assert_eq!(m["meet.google.com"]["camera"], true);
        assert_eq!(m["meet.google.com"]["microphone"], false);
        assert!(!m["meet.google.com"].contains_key("bogus"));
        let back = parse(&to_json(&m).to_string());
        assert_eq!(back, m);
    }

    #[test]
    fn typed_sites() {
        assert_eq!(clean_site("https://www.Discord.com/channels/1").as_deref(), Some("discord.com"));
        assert_eq!(clean_site(" meet.google.com:443 ").as_deref(), Some("meet.google.com"));
        assert_eq!(clean_site("localhost").as_deref(), Some("localhost"));
        assert_eq!(clean_site("hello world"), None);
        assert_eq!(clean_site("nodot"), None);
        assert_eq!(clean_site(".example.com"), None);
    }

    #[test]
    fn site_names() {
        assert_eq!(site_of("https://www.Example.com:8080/a?b"), "example.com");
        assert_eq!(site_of("https://meet.google.com/abc"), "meet.google.com");
    }
}
