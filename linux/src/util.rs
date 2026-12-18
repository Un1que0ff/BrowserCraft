// Small helpers: data folders, URL handling, downloads, log.
use std::path::{Path, PathBuf};

/// ~/.local/share/BrowserCraft (or $XDG_DATA_HOME/BrowserCraft), created on demand.
/// BrowserCraft was called Suppa Browser before 0.15: the first time, its
/// folder (SuppaBrowser) is moved here and a link is left at the old place.
pub fn data_dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        // Tests (CI): a separate, throwaway profile.
        if let Some(d) = std::env::var_os("BROWSERCRAFT_DATA_DIR").map(PathBuf::from).filter(|d| d.is_absolute()) {
            let _ = std::fs::create_dir_all(&d);
            return d;
        }
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
            .unwrap_or_else(std::env::temp_dir);
        let dir = migrate_old_dir(&base.join("SuppaBrowser"), &base.join("BrowserCraft"));
        let _ = std::fs::create_dir_all(&dir);
        dir
    })
    .clone()
}

/// Moves the old data folder to its new name and links the old name to it.
/// Returns the folder to use (the old one if it could not be moved).
pub fn migrate_old_dir(old: &Path, new: &Path) -> PathBuf {
    let is_link = std::fs::symlink_metadata(old).map(|m| m.file_type().is_symlink()).unwrap_or(false);
    if new.exists() || !old.is_dir() || is_link {
        return new.to_path_buf();
    }
    if std::fs::rename(old, new).is_err() {
        return old.to_path_buf();
    }
    let _ = std::os::unix::fs::symlink(new, old);
    let _ = std::fs::write(new.join("renamed-from-suppa.txt"), old.display().to_string());
    new.to_path_buf()
}

pub fn sub_dir(name: &str) -> PathBuf {
    let d = data_dir().join(name);
    let _ = std::fs::create_dir_all(&d);
    d
}

/// ~/Downloads (or the XDG download folder).
pub fn downloads_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    // xdg-user-dirs: XDG_DOWNLOAD_DIR="$HOME/Downloads"
    if let Ok(text) = std::fs::read_to_string(home.join(".config").join("user-dirs.dirs")) {
        for l in text.lines() {
            if let Some(v) = l.strip_prefix("XDG_DOWNLOAD_DIR=") {
                let v = v.trim_matches('"').replace("$HOME", &home.to_string_lossy());
                let p = PathBuf::from(v);
                if p.is_dir() {
                    return p;
                }
            }
        }
    }
    let d = home.join("Downloads");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Opens a folder or file with the desktop's default program.
pub fn open_path(path: &Path) {
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

/// Host part of a URL ("https://www.x.com/a" -> "www.x.com").
pub fn host_of(url: &str) -> String {
    let rest = match url.find("://") {
        Some(i) => &url[i + 3..],
        None => return String::new(),
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..end];
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = if host.starts_with('[') { host } else { host.split(':').next().unwrap_or(host) };
    host.to_ascii_lowercase()
}

pub fn is_web_url(url: &str) -> bool {
    let l = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://") || l.starts_with("ws://") || l.starts_with("wss://")
}

/// A small text page (curl), asked for with this User-Agent and extra header
/// lines ("Name: value\r\n...").
pub fn get_text(url: &str, user_agent: &str, headers: &str) -> Result<String, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args(["-fsSL", "--max-time", "8", "--max-filesize", "4000000"]);
    if !user_agent.is_empty() {
        cmd.arg("-A").arg(user_agent);
    }
    for h in headers.split("\r\n").filter(|h| !h.is_empty()) {
        cmd.arg("-H").arg(h);
    }
    let out = cmd.arg(url).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("{url}: {}", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Turns address-bar text into a URL: real URLs pass through, "example.com"
/// gets https://, files on disk become file://, anything else is a search.
pub fn normalize_input(input: &str, search_base: &str) -> String {
    let t = input.trim();
    if t.is_empty() {
        return String::new();
    }
    let lower = t.to_ascii_lowercase();
    // BrowserCraft's own pages (the Windows names work too).
    // Also the names from before 0.15 (Suppa Browser: suppa://, https://suppa.*).
    // What follows the page name (e.g. #passwords for a Settings page) is kept.
    for page in ["settings", "newtab", "history", "downloads"] {
        let prefixes = [format!("browsercraft://{page}"), format!("suppa://{page}"), format!("https://browsercraft.{page}"), format!("https://suppa.{page}")];
        for pre in prefixes {
            let Some(rest) = lower.strip_prefix(pre.as_str()) else { continue };
            if rest.is_empty() || rest.starts_with(['/', '#', '?']) {
                let tail = &t[t.len() - rest.len()..];
                return format!("browsercraft://{page}/{}", tail.trim_start_matches('/'));
            }
        }
    }
    if t.starts_with('/') || t.starts_with("~/") {
        let p = if let Some(rest) = t.strip_prefix("~/") {
            std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(rest)
        } else {
            PathBuf::from(t)
        };
        if p.exists() {
            return format!("file://{}", p.display().to_string().replace(' ', "%20"));
        }
    }
    let has_scheme = ["http://", "https://", "file://", "about:", "view-source:", "data:", "browsercraft://", "webkit://"]
        .iter()
        .any(|p| lower.starts_with(p));
    if has_scheme {
        return t.to_string();
    }
    if lower.starts_with("localhost") || lower.starts_with("127.0.0.1") {
        return format!("http://{t}");
    }
    let first = t.split(['/', '?', '#']).next().unwrap_or("");
    let looks_like_host = !t.contains(' ')
        && first.contains('.')
        && !first.starts_with('.')
        && !first.ends_with('.')
        && first.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '-' || c == ':');
    if looks_like_host {
        return format!("https://{t}");
    }
    format!("{search_base}?q={}", url_encode(t))
}

/// JS string literal (JSON-escaped).
pub fn js_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// Blocking HTTP(S) download with curl (part of every desktop Linux).
/// Call from a background thread only.
pub fn download(url: &str, dest: &Path) -> Result<(), String> {
    let tmp = dest.with_extension("part");
    let _ = std::fs::remove_file(&tmp);
    let ok = std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", "120", "-o"])
        .arg(&tmp)
        .arg(url)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let len = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if !ok || len == 0 {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("download failed: {url}"));
    }
    std::fs::rename(&tmp, dest).map_err(|e| e.to_string())
}

/// A small file (up to `max` bytes, Err when bigger), through curl. Any thread.
pub fn get_bytes(url: &str, max: usize) -> Result<Vec<u8>, String> {
    let out = std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", "60", "--max-filesize", &max.to_string(), "-A", "BrowserCraft"])
        .arg(url)
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() || out.stdout.len() > max {
        return Err(format!("download failed: {url}"));
    }
    Ok(out.stdout)
}

/// Appends a line to <data>/browsercraft.log (for troubleshooting).
pub fn log(line: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir().join("browsercraft.log")) {
        let _ = writeln!(f, "[{}] {line}", unix_now());
    }
}

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn file_age_secs(p: &Path) -> Option<u64> {
    let m = std::fs::metadata(p).ok()?.modified().ok()?;
    Some(std::time::SystemTime::now().duration_since(m).ok()?.as_secs())
}

static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

pub fn mark_start() {
    let _ = START.get_or_init(std::time::Instant::now);
}

pub fn since_start_ms() -> u128 {
    START.get_or_init(std::time::Instant::now).elapsed().as_millis()
}

pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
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

/// HTTP(S) download with progress, through curl. `progress(got, total)` is
/// called about three times a second (total 0 = unknown size); it returns false
/// to stop (the partial file is removed). Writes to "<dest>.part" first, then
/// renames. Call from a background thread only.
pub fn download_progress(url: &str, dest: &Path, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<(), String> {
    let tmp = PathBuf::from(format!("{}.part", dest.display()));
    let _ = std::fs::remove_file(&tmp);
    // The size first (servers that don't tell it: unknown).
    let total = std::process::Command::new("curl")
        .args(["-sIL", "--max-time", "20"])
        .arg(url)
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.trim().eq_ignore_ascii_case("content-length").then(|| v.trim().parse::<u64>().ok()).flatten()
                })
                .last()
                .unwrap_or(0)
        })
        .unwrap_or(0);
    let mut child = std::process::Command::new("curl")
        .args(["-fsSL", "--retry", "2", "-o"])
        .arg(&tmp)
        .arg(url)
        .spawn()
        .map_err(|e| format!("curl did not start: {e}"))?;
    let status = loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            break st;
        }
        let got = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
        if !progress(got, total) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&tmp);
            return Err("cancelled".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    };
    let len = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if !status.success() || len == 0 {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("download failed: {url}"));
    }
    progress(len, total.max(len));
    std::fs::rename(&tmp, dest).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_pages_keep_their_section() {
        let b = "https://www.google.com/search?q=";
        assert_eq!(normalize_input("browsercraft://settings/#passwords", b), "browsercraft://settings/#passwords");
        assert_eq!(normalize_input("browsercraft://settings#wallet", b), "browsercraft://settings/#wallet");
        assert_eq!(normalize_input("https://browsercraft.settings/#Privacy", b), "browsercraft://settings/#Privacy");
        assert_eq!(normalize_input("suppa://history", b), "browsercraft://history/");
        assert_eq!(normalize_input("BrowserCraft://Downloads/", b), "browsercraft://downloads/");
        assert!(!normalize_input("browsercraft://settingsx", b).starts_with("browsercraft://settings/"));
    }
}
