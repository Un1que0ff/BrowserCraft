// The ad blocker's filter lists and site options, shared by Windows and Linux.
// Settings -> Privacy -> Ad blocker turns each list on or off; the engine is
// rebuilt when the choice changes (adblock.rs: the list addresses are part of
// its cache key). The lists are downloaded from their makers, never bundled.
// Spotify and YouTube options are BrowserCraft's own (scripts/spotify.js,
// scripts/youtube.js, and the rules in `builtin_rules`).
use crate::settings::Settings;

pub struct List {
    pub id: &'static str,
    pub name: &'static str,
    /// One line for Settings.
    pub about: &'static str,
    /// "ads", "annoyances", "safety" or "regional".
    pub group: &'static str,
    /// Where it is saved in the filters folder.
    pub file: &'static str,
    pub url: &'static str,
    /// On for a new BrowserCraft (and for one from before this choice existed).
    pub default_on: bool,
}

const fn list(id: &'static str, name: &'static str, about: &'static str, group: &'static str, file: &'static str, url: &'static str, default_on: bool) -> List {
    List { id, name, about, group, file, url, default_on }
}

pub const LISTS: &[List] = &[
    // Ads and trackers
    list("easylist", "EasyList", "The main list of ads", "ads", "easylist.txt", "https://easylist.to/easylist/easylist.txt", true),
    list("easyprivacy", "EasyPrivacy", "Trackers and analytics", "ads", "easyprivacy.txt", "https://easylist.to/easylist/easyprivacy.txt", true),
    list("ublock", "uBlock filters", "uBlock Origin's own rules, also against YouTube and Spotify ads", "ads", "ublock-filters.txt", "https://ublockorigin.github.io/uAssets/filters/filters.txt", true),
    list("ublock-quick", "uBlock filters - Quick fixes", "Fast fixes for sites that just changed their ads (YouTube...)", "ads", "ublock-quick-fixes.txt", "https://ublockorigin.github.io/uAssets/filters/quick-fixes.txt", true),
    list("ublock-privacy", "uBlock filters - Privacy", "More trackers", "ads", "ublock-privacy.txt", "https://ublockorigin.github.io/uAssets/filters/privacy.txt", false),
    list("ublock-unbreak", "uBlock filters - Unbreak", "Fixes sites the other lists break", "ads", "ublock-unbreak.txt", "https://ublockorigin.github.io/uAssets/filters/unbreak.txt", false),
    list("adguard-base", "AdGuard Base", "AdGuard's main list of ads", "ads", "adguard-base.txt", "https://filters.adtidy.org/extension/ublock/filters/2.txt", false),
    list("adguard-tracking", "AdGuard Tracking Protection", "AdGuard's list of trackers", "ads", "adguard-tracking.txt", "https://filters.adtidy.org/extension/ublock/filters/3.txt", false),
    list("peter-lowe", "Peter Lowe's list", "Ad and tracking servers", "ads", "peter-lowe.txt", "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=adblockplus&showintro=0&mimetype=plaintext", false),
    // Annoyances
    list("cookies", "Fanboy's Cookie list", "Cookie banners", "annoyances", "cookie-banners.txt", "https://secure.fanboy.co.nz/fanboy-cookiemonster.txt", true),
    list("fanboy-annoyance", "Fanboy's Annoyance list", "Pop-ups, \"sign up\" boxes, chat bubbles", "annoyances", "fanboy-annoyance.txt", "https://secure.fanboy.co.nz/fanboy-annoyance.txt", false),
    list("fanboy-social", "Fanboy's Social list", "Share and like buttons, social widgets", "annoyances", "fanboy-social.txt", "https://secure.fanboy.co.nz/fanboy-social.txt", false),
    list("adguard-annoyances", "AdGuard Annoyances", "Pop-ups, app banners, widgets", "annoyances", "adguard-annoyances.txt", "https://filters.adtidy.org/extension/ublock/filters/14.txt", false),
    // Safety
    list("ublock-badware", "uBlock filters - Badware risks", "Scam and fake-download sites", "safety", "ublock-badware.txt", "https://ublockorigin.github.io/uAssets/filters/badware.txt", false),
    list("ublock-abuse", "uBlock filters - Resource abuse", "Hidden crypto miners", "safety", "ublock-abuse.txt", "https://ublockorigin.github.io/uAssets/filters/resource-abuse.txt", false),
    list("urlhaus", "Malicious URL Blocklist", "Sites that spread malware (URLhaus)", "safety", "urlhaus.txt", "https://malware-filter.gitlab.io/malware-filter/urlhaus-filter.txt", false),
    // Regional
    list("easylist-de", "EasyList Germany", "German sites", "regional", "easylist-germany.txt", "https://easylist.to/easylistgermany/easylistgermany.txt", false),
    list("ru-adlist", "RU AdList", "Russian sites", "regional", "ru-adlist.txt", "https://easylist-downloads.adblockplus.org/advblock+cssfixes.txt", false),
    list("easylist-es", "EasyList Spanish", "Spanish sites", "regional", "easylist-spanish.txt", "https://easylist-downloads.adblockplus.org/easylistspanish.txt", false),
    list("easylist-zh", "EasyList China", "Chinese sites", "regional", "easylist-china.txt", "https://easylist-downloads.adblockplus.org/easylistchina.txt", false),
];

/// The lists on for a new BrowserCraft.
pub fn default_ids() -> Vec<String> {
    LISTS.iter().filter(|l| l.default_on).map(|l| l.id.to_string()).collect()
}

/// The lists turned on, in catalogue order (unknown ids are ignored).
pub fn enabled(ids: &[String]) -> Vec<&'static List> {
    LISTS.iter().filter(|l| ids.iter().any(|i| i == l.id)).collect()
}

/// uBlock Origin's own lists may use uBlock's "trusted" scriptlets (the ones
/// that change what a site's server sends, as against YouTube's ad data), as in
/// uBlock itself; other lists and your own rules may not.
pub fn trusted(l: &List) -> bool {
    l.url.starts_with("https://ublockorigin.github.io/uAssets/")
}

/// The address with a cache-busting parameter (some list addresses have a query already).
pub fn fresh_url(url: &str, bust: u64) -> String {
    format!("{url}{}_={bust}", if url.contains('?') { '&' } else { '?' })
}

/// BrowserCraft's own rules for the site options (part of the engine's cache key).
pub fn builtin_rules(st: &Settings) -> String {
    let mut r = String::new();
    if st.spotify_ads {
        // Spotify's web player: its ad requests and ad tracking. The ads that
        // still play are muted and skipped by scripts/spotify.js.
        r.push_str(
            "! BrowserCraft - Spotify web player\n\
             ||spclient.wg.spotify.com/ads/$xmlhttprequest,other\n\
             ||spclient.wg.spotify.com/ad-logic/$xmlhttprequest,other\n\
             ||audio-ak-spotify-com.akamaized.net/ad/\n\
             ||adeventtracker.spotify.com^\n\
             ||pubads.g.doubleclick.net^$domain=open.spotify.com\n",
        );
    }
    r
}

/// For the Settings page: every list with its state, and the site options.
pub fn settings_json(st: &Settings) -> serde_json::Value {
    let lists: Vec<serde_json::Value> = LISTS
        .iter()
        .map(|l| {
            serde_json::json!({
                "id": l.id, "name": l.name, "about": l.about, "group": l.group,
                "on": st.adblock_lists.iter().any(|i| i == l.id),
            })
        })
        .collect();
    serde_json::json!({ "lists": lists, "yt_skip": st.yt_skip, "yt_shorts": st.yt_shorts, "spotify_ads": st.spotify_ads })
}

/// Options in front of scripts/youtube.js.
/// `prune`: scripts/youtube.js takes the ads out of the player's data (off when
/// the page's uBlock scriptlets already do).
pub fn youtube_options(st: &Settings, prune: bool) -> String {
    format!("window.__bcYT = {{ skip: {}, shorts: {}, prune: {prune} }};\n", st.yt_skip, st.yt_shorts)
}

pub fn is_spotify(host: &str) -> bool {
    host == "open.spotify.com"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue() {
        let mut ids: Vec<&str> = LISTS.iter().map(|l| l.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), LISTS.len(), "ids must be unique");
        let mut files: Vec<&str> = LISTS.iter().map(|l| l.file).collect();
        files.sort();
        files.dedup();
        assert_eq!(files.len(), LISTS.len(), "files must be unique");
        assert!(LISTS.iter().all(|l| l.url.starts_with("https://")));
        // The lists BrowserCraft always had stay on by default.
        assert_eq!(default_ids(), ["easylist", "easyprivacy", "ublock", "ublock-quick", "cookies"]);
        let t: Vec<&str> = LISTS.iter().filter(|l| trusted(l)).map(|l| l.id).collect();
        assert!(t.contains(&"ublock-quick") && !t.contains(&"easylist") && t.iter().all(|i| i.starts_with("ublock")), "{t:?}");
        assert_eq!(enabled(&["urlhaus".into(), "nope".into(), "easylist".into()]).iter().map(|l| l.id).collect::<Vec<_>>(), ["easylist", "urlhaus"]);
    }

    #[test]
    fn cache_busting() {
        assert_eq!(fresh_url("https://a.test/x.txt", 5), "https://a.test/x.txt?_=5");
        assert_eq!(fresh_url("https://a.test/s.php?a=1", 5), "https://a.test/s.php?a=1&_=5");
    }
}
