// "Web only" on Google, shared by Windows and Linux (scripts/webonly.js):
// a button next to Google's search box switches to plain web results
// (udm=14: no AI Overview, no ads), and BrowserCraft remembers the choice
// (Settings -> Start and search -> Web only on Google).
// The idea of a button for it comes from "New Google Unlocked" by momenbasel
// (https://github.com/momenbasel/new-google-unlocked). This is BrowserCraft's
// own code: theirs has no license to copy it under.

/// Google's own sites (google.com, google.de, google.co.uk, google.com.br...), https only.
pub fn is_google(url: &str) -> bool {
    let rest = url.strip_prefix("https://").unwrap_or("");
    let host = rest.split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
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

/// What a Google result page runs after `suppa-webonly-hello`: BrowserCraft's
/// colours (`shown`: the accent the bar shows) and whether Web only is on.
pub fn start_js(shown: &str, st: &crate::settings::Settings) -> String {
    let accent = if shown.starts_with('#') && shown.len() == 7 { shown.to_string() } else { crate::settings::page_accent(&st.accent) };
    let accent = if accent.starts_with('#') && accent.len() == 7 { accent } else { "#5b9dff".to_string() };
    let ink = crate::settings::ink_for(&accent, &st.on_accent);
    format!("window.__bcWebOnly && window.__bcWebOnly({})", serde_json::json!({ "accent": accent, "ink": ink, "on": st.google_web_only }))
}

/// `suppa-webonly:1` / `:0` from a Google page: the button was switched.
/// Returns true when the setting changed (then save it).
pub fn set(st: &mut crate::settings::Settings, value: &str) -> bool {
    let on = value == "1";
    if st.google_web_only == on {
        return false;
    }
    st.google_web_only = on;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn switch() {
        let mut st = crate::settings::Settings::default();
        assert!(set(&mut st, "1") && st.google_web_only);
        assert!(!set(&mut st, "1")); // no change, nothing to save
        assert!(set(&mut st, "0") && !st.google_web_only);
        assert!(start_js("#ff9a3c", &st).contains("\"on\":false"));
    }
}
