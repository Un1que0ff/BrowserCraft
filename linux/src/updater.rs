// Updates from GitHub releases (github.com/Un1que0ff/BrowserCraft), like on Windows.
//   * once a day (Settings -> Update and files -> "Check for updates
//     automatically") and from ≡ -> Check for updates, BrowserCraft asks GitHub for
//     the latest release. Only the version is compared; nothing about you is sent.
//   * "Update now" downloads the Linux package, puts the new browsercraft and its
//     interface files in place (your filter rules and user scripts stay) and
//     starts BrowserCraft again with your tabs. A development build opens the download page.
//   * After an update, "What's new" shows that version's release notes.
use std::sync::Mutex;

use crate::app;
use crate::util;

const REPO_API: &str = "https://api.github.com/repos/Un1que0ff/BrowserCraft/releases";
const RELEASES: &str = "https://github.com/Un1que0ff/BrowserCraft/releases";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const LAST_CHECK: &str = "update-check.txt";
const LAST_VERSION: &str = "last-version.txt";

#[derive(Clone)]
struct Release {
    version: String,
    notes: String,
    package_url: String,
    page: String,
}

static CHECKED: Mutex<Option<(bool, Result<Release, String>)>> = Mutex::new(None);
static NOTES: Mutex<Option<Result<Release, String>>> = Mutex::new(None);
static INSTALLED: Mutex<Option<Result<(), String>>> = Mutex::new(None);

thread_local! {
    static SHOW_NEWS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FOUND: std::cell::RefCell<Option<Release>> = const { std::cell::RefCell::new(None) };
}

/// "0.10.0" -> (0, 10, 0)
fn parse(v: &str) -> (u32, u32, u32) {
    let mut p = v.trim().trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0));
    (p.next().unwrap_or(0), p.next().unwrap_or(0), p.next().unwrap_or(0))
}

fn fetch(url: &str) -> Result<Release, String> {
    let tmp = util::data_dir().join(format!("update-info-{}.json", util::unix_now()));
    util::download(url, &tmp)?;
    let text = std::fs::read_to_string(&tmp).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&tmp);
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("GitHub answer: {e}"))?;
    let tag = v["tag_name"].as_str().ok_or("GitHub sent no version")?;
    let package_url = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str().is_some_and(|n| n.starts_with("BrowserCraft-") && n.ends_with("-linux-x64.tar.gz"))))
        .and_then(|x| x["browser_download_url"].as_str())
        .unwrap_or("")
        .to_string();
    Ok(Release {
        version: tag.trim_start_matches('v').to_string(),
        notes: v["body"].as_str().unwrap_or("").to_string(),
        package_url,
        page: v["html_url"].as_str().unwrap_or(RELEASES).to_string(),
    })
}

// ---- startup ----------------------------------------------------------------------------

/// At startup: was BrowserCraft updated since the last run? Then "What's new" shows.
pub fn note_version() {
    let path = util::data_dir().join(LAST_VERSION);
    let last = std::fs::read_to_string(&path).ok();
    let used_before = last.is_some() || util::data_dir().join("settings.ini").exists();
    let updated = match &last {
        Some(l) => parse(l) < parse(VERSION),
        None => used_before,
    };
    if updated {
        SHOW_NEWS.with(|s| s.set(true));
    }
    let _ = std::fs::write(&path, VERSION);
}

/// The window is ready: "What's new" after an update, and the daily check.
pub fn on_ready() {
    if SHOW_NEWS.with(|s| s.replace(false)) {
        whats_new();
    }
    let on = app::with(|s| s.settings.auto_update && !s.secondary).unwrap_or(false);
    if !on {
        return;
    }
    let path = util::data_dir().join(LAST_CHECK);
    let last: u64 = std::fs::read_to_string(&path).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    if util::unix_now().saturating_sub(last) >= 24 * 3600 {
        let _ = std::fs::write(&path, util::unix_now().to_string());
        check(false);
    }
}

// ---- check ------------------------------------------------------------------------------

/// Asks GitHub for the latest release. `manual`: also say "up to date" / errors.
pub fn check(manual: bool) {
    std::thread::spawn(move || {
        let r = fetch(&format!("{REPO_API}/latest"));
        if let Err(e) = &r {
            util::log(&format!("update check: {e}"));
        }
        *CHECKED.lock().unwrap_or_else(|e| e.into_inner()) = Some((manual, r));
        gtk::glib::MainContext::default().invoke(on_checked);
    });
}

/// This copy can replace itself: an installed or unpacked BrowserCraft (not a build
/// in a cargo target folder) in a folder it may write to.
fn can_update_here() -> bool {
    let dir = crate::scripts::exe_dir();
    let dev = dir.components().any(|c| c.as_os_str() == "target");
    let probe = dir.join(".browsercraft-write-test");
    let writable = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    !dev && writable
}

fn on_checked() {
    let Some((manual, r)) = CHECKED.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let rel = match r {
        Ok(rel) => rel,
        Err(e) => {
            if manual {
                crate::popup::message(&format!("{}\n\n{e}", crate::i18n::tr("Could not check for updates")));
            }
            return;
        }
    };
    util::log(&format!("update check: latest is {}", rel.version));
    if parse(&rel.version) <= parse(VERSION) {
        if manual {
            crate::popup::message(&format!(
                "{}\n\n{}",
                crate::i18n::tr("BrowserCraft is up to date"),
                crate::i18n::trf("You have the newest version, {}.", &[VERSION])
            ));
        }
        return;
    }
    let summary = summary(&rel.notes, 6).join("\n");
    let title = crate::i18n::trf("BrowserCraft {} is available", &[&rel.version]);
    FOUND.with(|f| *f.borrow_mut() = Some(rel.clone()));
    if can_update_here() && !rel.package_url.is_empty() {
        crate::popup::confirm(
            &title,
            &format!("{summary}\n\n{}", crate::i18n::tr("BrowserCraft downloads it, closes, updates itself and opens again with your tabs.")),
            "Update now",
            "Later",
            |yes| {
                if yes {
                    install()
                }
            },
        );
    } else {
        let page = rel.page.clone();
        crate::popup::confirm(
            &title,
            &format!("{summary}\n\n{}", crate::i18n::tr("This copy of BrowserCraft cannot update itself. Download the new version?")),
            "Open download page",
            "Later",
            move |yes| {
                if yes {
                    let _ = crate::tabs::new_tab(Some(page), true);
                }
            },
        );
    }
}

/// "Update now": download the package, put the new files in place, restart.
pub fn install() {
    let Some(rel) = FOUND.with(|f| f.borrow().clone()) else {
        check(true);
        return;
    };
    let dir = crate::scripts::exe_dir();
    let scripts = crate::scripts::dir().to_path_buf();
    crate::notify::show(&crate::i18n::tr("Downloading the update…"), &format!("BrowserCraft {}", rel.version), crate::notify::Click::Nothing);
    std::thread::spawn(move || {
        let r = unpack_and_replace(&rel.package_url, &dir, &scripts);
        if let Err(e) = &r {
            util::log(&format!("update failed: {e}"));
        } else {
            util::log(&format!("update: {} installed", rel.version));
        }
        *INSTALLED.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
        gtk::glib::MainContext::default().invoke(on_installed);
    });
}

fn unpack_and_replace(url: &str, dir: &std::path::Path, scripts: &std::path::Path) -> Result<(), String> {
    let work = util::data_dir().join("update");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let tar = work.join("browsercraft.tar.gz");
    util::download_progress(url, &tar, &mut |_, _| true)?;
    let ok = std::process::Command::new("tar").arg("-xzf").arg(&tar).arg("-C").arg(&work).status().map(|s| s.success()).unwrap_or(false);
    let new_exe = work.join("BrowserCraft").join("browsercraft");
    if !ok || !new_exe.is_file() {
        return Err("the downloaded package could not be unpacked".into());
    }
    // ELF program of a sensible size, not an error page.
    let head = std::fs::read(&new_exe).map_err(|e| e.to_string())?;
    if head.len() < 1_000_000 || !head.starts_with(b"\x7fELF") {
        return Err("the downloaded file is not BrowserCraft".into());
    }
    // The running program is replaced by renaming over it (Linux keeps the old one open).
    let exe = crate::scripts::exe_path();
    let staged = dir.join("browsercraft.new");
    std::fs::copy(&new_exe, &staged).map_err(|e| e.to_string())?;
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755));
    }
    std::fs::rename(&staged, &exe).map_err(|e| e.to_string())?;
    // Interface files: replaced; your own filter rules and user scripts: kept (new ones added).
    let src = work.join("BrowserCraft").join("scripts");
    copy_scripts(&src, scripts);
    let _ = std::fs::remove_dir_all(&work);
    Ok(())
}

fn copy_scripts(from: &std::path::Path, to: &std::path::Path) {
    let Ok(rd) = std::fs::read_dir(from) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name();
        let dest = to.join(&name);
        if p.is_dir() {
            let keep = name == "filters" || name == "userscripts";
            let _ = std::fs::create_dir_all(&dest);
            if let Ok(inner) = std::fs::read_dir(&p) {
                for f in inner.flatten() {
                    let d = dest.join(f.file_name());
                    if !keep || !d.exists() {
                        let _ = std::fs::copy(f.path(), d);
                    }
                }
            }
        } else {
            let _ = std::fs::copy(&p, &dest);
        }
    }
}

fn on_installed() {
    let Some(r) = INSTALLED.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    match r {
        Ok(()) => crate::window::restart(),
        Err(e) => crate::popup::message(&format!("{}\n\n{e}", crate::i18n::tr("The update could not be installed"))),
    }
}

// ---- What's new ---------------------------------------------------------------------------

/// Shows the release notes of this version (from GitHub).
pub fn whats_new() {
    std::thread::spawn(move || {
        *NOTES.lock().unwrap_or_else(|e| e.into_inner()) = Some(fetch(&format!("{REPO_API}/tags/v{VERSION}")));
        gtk::glib::MainContext::default().invoke(on_notes);
    });
}

fn on_notes() {
    use crate::popup::Item;
    let Some(r) = NOTES.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let (lines, page) = match r {
        Ok(rel) => (summary(&rel.notes, 16), rel.page),
        Err(e) => {
            util::log(&format!("what's new: {e}"));
            (vec![crate::i18n::trf("BrowserCraft was updated to {}.", &[VERSION])], RELEASES.to_string())
        }
    };
    let mut items = vec![Item::heading(crate::i18n::trf("What's new in BrowserCraft {}", &[VERSION]))];
    for l in lines {
        items.push(Item::text(l));
    }
    items.push(Item::sep());
    items.push(Item::new(1, crate::i18n::tr("OK")).hot(true));
    items.push(Item::new(2, crate::i18n::tr("Full release notes")));
    crate::popup::show("dialog-news", items, crate::popup::POINT::default(), false, move |pick| {
        if pick == Some(2) {
            let _ = crate::tabs::new_tab(Some(page), true);
        }
    });
}

/// Release notes (Markdown) -> short plain lines: headings and bullet points,
/// without pictures, links and the downloads part.
fn summary(md: &str, max: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in md.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with("![") || l.starts_with("**BrowserCraft") {
            continue;
        }
        if l.starts_with('#') {
            let h = l.trim_start_matches('#').trim();
            if h.eq_ignore_ascii_case("downloads") {
                break;
            }
            out.push(plain(h).to_uppercase());
        } else if let Some(b) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
            out.push(format!("•  {}", plain(b)));
        } else if let Some(n) = l.split_once(". ").filter(|(n, _)| n.chars().all(|c| c.is_ascii_digit())) {
            out.push(format!("{}.  {}", n.0, plain(n.1)));
        } else {
            out.push(plain(l));
        }
        if out.len() >= max {
            break;
        }
    }
    out
}

/// Strips Markdown marks: **bold**, `code`, [text](link).
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('[') {
        out += &rest[..i];
        let after = &rest[i + 1..];
        match after.find("](").and_then(|j| after[j + 2..].find(')').map(|k| (j, j + 2 + k))) {
            Some((j, end)) => {
                out += &after[..j];
                rest = &after[end + 1..];
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out += rest;
    out.replace("**", "").replace('`', "").replace(" -> ", " → ")
}
