// Sync and share passwords, addresses, cards, PayPal accounts and the saved tabs
// (bookmarks) through Dropbox or Google Drive (Settings -> Passwords -> Sync and
// share; off until you turn it on).
//
// BrowserCraft writes one file, suppa-vault.json, through the Dropbox or Google
// Drive app on this PC (BrowserCraft itself never talks to their servers and needs
// no login): <Dropbox>\Apps\BrowserCraft\ or <Google Drive>\My Drive\BrowserCraft\.
// AndroidCraft (BrowserCraft for Android) opens the same file, so the phone and
// the PCs share one list. The file is encrypted with a passphrase you choose:
// PBKDF2-SHA256 (310 000 rounds) -> AES-256-GCM, both from Windows (CNG), so
// Dropbox / Google and anyone without the passphrase see only random bytes.
//
// Every device with the same file and passphrase gets the same passwords and
// saved tabs, so does anyone you share that folder with ("sharing"). Changes are
// merged per entry (the newer one wins, deletions are passed on); passwords from
// other devices go into the engine's own password store at the next start, saved
// tabs onto the bar right away (saved.rs, bookmark_sync.rs). The file's format
// is in docs/sync-file.md. Another folder (OneDrive, a USB stick...) can be chosen too.
use std::path::PathBuf;
use std::sync::Mutex;

use base64::Engine;
use windows::Win32::Security::Cryptography::*;

use crate::app::{self, *};
use crate::util;
use crate::vault::{self, Obj, Vault, deleted, s, t};

const ROUNDS: u64 = 310_000;
const FILE: &str = "suppa-vault.json";

struct State {
    status: String,
    ok: bool,
    last: Option<std::time::SystemTime>,
    running: bool,
    /// Asked to sync while one was running: once more after it.
    again: bool,
    /// Modified time of the sync file when it was last read or written.
    seen: Option<std::time::SystemTime>,
    /// (salt, key) of the last derivation (PBKDF2 is slow on purpose).
    key: Option<(Vec<u8>, Vec<u8>)>,
}

static STATE: Mutex<State> = Mutex::new(State { status: String::new(), ok: true, last: None, running: false, again: false, seen: None, key: None });

fn st<R>(f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut STATE.lock().unwrap_or_else(|e| e.into_inner()))
}

fn enabled() -> bool {
    app::with(|s| s.settings.sync_on).unwrap_or(false)
}

/// The Dropbox folder of this PC (from the Dropbox app's info.json).
pub fn dropbox_dir() -> Option<PathBuf> {
    for var in ["LOCALAPPDATA", "APPDATA"] {
        let Ok(base) = std::env::var(var) else { continue };
        let Ok(text) = std::fs::read_to_string(PathBuf::from(base).join("Dropbox").join("info.json")) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        for acc in ["personal", "business"] {
            if let Some(p) = v[acc]["path"].as_str() {
                if std::path::Path::new(p).is_dir() {
                    return Some(PathBuf::from(p));
                }
            }
        }
    }
    let home = PathBuf::from(std::env::var("USERPROFILE").ok()?).join("Dropbox");
    home.is_dir().then_some(home)
}

/// The Google Drive app's "My Drive" folder on this PC. Google Drive for desktop
/// shows a drive (G: by default) named "Google Drive" with "My Drive" in it
/// (its name follows Windows' language); older versions and "mirror" mode use a
/// folder in your user folder.
pub fn gdrive_dir() -> Option<PathBuf> {
    // Checking every drive takes a moment (Settings asks often): remembered for 30 s.
    static FOUND: Mutex<Option<(std::time::Instant, Option<PathBuf>)>> = Mutex::new(None);
    let mut f = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, p)) = f.as_ref() {
        if at.elapsed().as_secs() < 30 {
            return p.clone();
        }
    }
    let p = find_gdrive();
    *f = Some((std::time::Instant::now(), p.clone()));
    p
}

fn find_gdrive() -> Option<PathBuf> {
    // The "My Drive" folder in a Google Drive root.
    fn my_drive(root: &std::path::Path) -> Option<PathBuf> {
        const NAMES: [&str; 6] = ["My Drive", "Мой диск", "Meine Ablage", "Mi unidad", "我的云端硬盘", "Mon Drive"];
        for n in NAMES {
            let p = root.join(n);
            if p.is_dir() {
                return Some(p);
            }
        }
        // Another language: the one folder that is not hidden or a shared drive / shortcut store.
        let dirs: Vec<PathBuf> = std::fs::read_dir(root)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .filter(|p| {
                let n = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                !n.starts_with('.') && !n.starts_with('$') && n != "System Volume Information" && !n.to_lowercase().contains("shared")
            })
            .collect();
        (dirs.len() == 1).then(|| dirs[0].clone())
    }
    unsafe {
        use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
        let mask = GetLogicalDrives();
        for i in 3..26u32 {
            if mask & (1 << i) == 0 {
                continue;
            }
            let root = format!("{}:\\", (b'A' + i as u8) as char);
            let wroot = windows::core::HSTRING::from(root.as_str());
            // Not CD / USB drives (an empty drive can be slow to answer): 3 = fixed, 4 = network, 6 = RAM disk.
            if !matches!(GetDriveTypeW(&wroot), 3 | 4 | 6) {
                continue;
            }
            let mut label = [0u16; 64];
            if GetVolumeInformationW(&wroot, Some(&mut label), None, None, None, None).is_err() {
                continue;
            }
            let label = String::from_utf16_lossy(&label[..label.iter().position(|&c| c == 0).unwrap_or(label.len())]);
            if label == "Google Drive" {
                if let Some(p) = my_drive(std::path::Path::new(&root)) {
                    return Some(p);
                }
            }
        }
    }
    let home = PathBuf::from(std::env::var("USERPROFILE").ok()?);
    for p in [home.join("My Drive"), home.join("Google Drive").join("My Drive"), home.join("Google Drive")] {
        if p.is_dir() {
            return Some(p);
        }
    }
    None
}

/// Where the file is kept (Settings): sync_folder "" = Dropbox, "gdrive" = Google Drive, else that folder.
pub const GDRIVE: &str = "gdrive";

/// Folder that holds the sync file.
fn folder() -> Option<PathBuf> {
    let custom = app::with(|s| s.settings.sync_folder.clone()).unwrap_or_default();
    match custom.as_str() {
        "" => dropbox_dir().map(|d| d.join("Apps").join("BrowserCraft")),
        GDRIVE => gdrive_dir().map(|d| d.join("BrowserCraft")),
        _ => Some(PathBuf::from(custom)),
    }
}

/// Settings: keep the file in Dropbox ("dropbox") or Google Drive ("gdrive").
pub fn set_place(place: &str) {
    let v = match place {
        "dropbox" => "",
        "gdrive" => GDRIVE,
        _ => return,
    };
    app::with(|s| {
        s.settings.sync_folder = v.to_string();
        crate::settings::save(&s.settings);
    });
    st(|s| {
        s.seen = None;
        s.status.clear();
    });
    sync_now();
    crate::settings_page::refresh_wallet();
}

fn file() -> Option<PathBuf> {
    folder().map(|f| f.join(FILE))
}

fn key_path() -> PathBuf {
    util::data_dir().join("sync.key")
}

fn passphrase() -> Option<String> {
    let raw = std::fs::read(key_path()).ok()?;
    String::from_utf8(vault::unprotect(&raw)?).ok().filter(|p| !p.is_empty())
}

/// Settings: the passphrase for the sync file (kept encrypted for this account).
pub fn set_passphrase(p: &str) -> Result<(), String> {
    if p.chars().count() < 8 {
        return Err("Use at least 8 characters for the passphrase".into());
    }
    let enc = vault::protect(p.as_bytes()).ok_or("Windows could not encrypt the passphrase")?;
    std::fs::write(key_path(), enc).map_err(|e| e.to_string())?;
    st(|s| s.key = None);
    sync_now();
    Ok(())
}

/// For Settings: on/off, folder, last result.
pub fn status_json() -> serde_json::Value {
    let (status, ok, last, running) = st(|s| (s.status.clone(), s.ok, s.last, s.running));
    let ago = last.and_then(|t| t.elapsed().ok()).map(|d| d.as_secs());
    serde_json::json!({
        "on": enabled(),
        "folder": folder().map(|f| f.display().to_string()).unwrap_or_default(),
        "dropbox": dropbox_dir().is_some(),
        "gdrive": gdrive_dir().is_some(),
        "place": match app::with(|s| s.settings.sync_folder.clone()).unwrap_or_default().as_str() { "" => "dropbox", GDRIVE => "gdrive", _ => "custom" },
        "has_pass": passphrase().is_some(),
        "status": status, "ok": ok, "ago": ago, "running": running,
    })
}

// ---- crypto --------------------------------------------------------------------------------

fn derive(pass: &str, salt: &[u8]) -> Result<Vec<u8>, String> {
    if let Some(k) = st(|s| s.key.clone().filter(|(sa, _)| sa == salt).map(|(_, k)| k)) {
        return Ok(k);
    }
    let mut key = vec![0u8; 32];
    unsafe {
        let mut alg = BCRYPT_ALG_HANDLE::default();
        BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_SHA256_ALGORITHM, None, BCRYPT_ALG_HANDLE_HMAC_FLAG).ok().map_err(|e| e.to_string())?;
        let r = BCryptDeriveKeyPBKDF2(alg, Some(pass.as_bytes()), Some(salt), ROUNDS, &mut key, 0).ok();
        let _ = BCryptCloseAlgorithmProvider(alg, 0);
        r.map_err(|e| e.to_string())?;
    }
    st(|s| s.key = Some((salt.to_vec(), key.clone())));
    Ok(key)
}

fn b64(b: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(b)
}
fn unb64(x: &serde_json::Value) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD.decode(x.as_str().unwrap_or("")).unwrap_or_default()
}

fn encrypt(pass: &str, salt: &[u8], plain: &[u8]) -> Result<String, String> {
    let key = derive(pass, salt)?;
    let nonce: [u8; 12] = vault::random_bytes(12).try_into().map_err(|_| "random")?;
    let (mut ct, tag) = crate::passwords::aes_gcm(&key, &nonce, plain, true, None)?;
    ct.extend_from_slice(&tag);
    Ok(serde_json::json!({
        "suppa": "vault", "v": 1, "kdf": "pbkdf2-sha256", "rounds": ROUNDS,
        "salt": b64(salt), "nonce": b64(&nonce), "data": b64(&ct),
    })
    .to_string())
}

/// -> (salt, plain JSON)
fn decrypt(pass: &str, text: &str) -> Result<(Vec<u8>, serde_json::Value), String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| "The sync file is damaged".to_string())?;
    let salt = unb64(&v["salt"]);
    let nonce: [u8; 12] = unb64(&v["nonce"]).try_into().map_err(|_| "The sync file is damaged")?;
    let data = unb64(&v["data"]);
    if data.len() < 16 || salt.is_empty() {
        return Err("The sync file is damaged".into());
    }
    let key = derive(pass, &salt)?;
    let (ct, tag) = data.split_at(data.len() - 16);
    let (plain, _) = crate::passwords::aes_gcm(&key, &nonce, ct, false, Some(tag))
        .map_err(|_| "Wrong passphrase: the sync file was made with another one".to_string())?;
    let json = serde_json::from_slice(&plain).map_err(|e| e.to_string())?;
    Ok((salt, json))
}

// ---- merge -------------------------------------------------------------------------------

/// Newer entry wins, per id. Returns the logins that came (new or changed) from `remote`.
fn merge(local: &mut Vault, remote: &Vault) -> Vec<Obj> {
    // Lists of newer versions: as the file has them.
    for (k, v) in &remote.other {
        local.other.insert(k.clone(), v.clone());
    }
    let mut came = Vec::new();
    for (i, kind) in vault::KINDS.iter().enumerate() {
        for r in &remote.lists[i] {
            let id = s(r, "id");
            match local.lists[i].iter_mut().find(|l| s(l, "id") == id) {
                Some(l) if t(r) > t(l) => {
                    *l = r.clone();
                    if *kind == "logins" {
                        came.push(r.clone());
                    }
                }
                Some(_) => {}
                None => {
                    local.lists[i].push(r.clone());
                    if *kind == "logins" {
                        came.push(r.clone());
                    }
                }
            }
        }
    }
    came
}

/// Passwords the engine saved itself (sign-in prompts, imports) go into the
/// vault, so they are synced too.
fn adopt_engine_logins(v: &mut Vault) {
    let Ok(list) = crate::passwords::read_store() else { return };
    for e in list {
        let Some(pw) = e.password else { continue };
        let Some(origin) = crate::passwords::origin(&e.realm) else { continue };
        let id = vault::login_id(&origin, &e.username);
        let logins = v.list_mut("logins");
        match logins.iter_mut().find(|o| s(o, "id") == id) {
            // Deleted on another PC (or here) stays deleted.
            Some(o) if deleted(o) => {}
            Some(o) => {
                if s(o, "password") != pw && !waiting_for_engine(&origin, &e.username) {
                    o.insert("password".into(), pw.into());
                    o.insert("t".into(), vault::now_ms().into());
                }
            }
            None => {
                let mut o = Obj::new();
                o.insert("id".into(), id.into());
                o.insert("origin".into(), origin.into());
                o.insert("user".into(), e.username.into());
                o.insert("password".into(), pw.into());
                // Old: a newer value from another PC wins.
                o.insert("t".into(), 1.into());
                logins.push(o);
            }
        }
    }
}

/// A login waiting in passwords-import.json for the next start.
fn waiting_for_engine(origin: &str, user: &str) -> bool {
    std::fs::read_to_string(util::data_dir().join("passwords-import.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["items"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .any(|it| it["origin"].as_str() == Some(origin) && it["username"].as_str() == Some(user))
}

// ---- running -------------------------------------------------------------------------------

/// The vault changed: sync a few seconds later (if sync is on).
pub fn changed() {
    if enabled() {
        // Posted: this can run on the sync thread, and timers belong to the UI thread.
        util::post(app::hwnd(), WM_APP_COMMAND, CMD_SYNC_SOON as usize, 0);
    }
}

/// CMD_SYNC_SOON (UI thread): sync 3 s after the last change.
pub fn schedule() {
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetTimer(Some(app::hwnd()), TIMER_SYNC, 3_000, None);
    }
}

/// BrowserCraft got the focus again: sync if the sync file changed meanwhile.
pub fn check_remote() {
    if !enabled() {
        return;
    }
    let Some(f) = file() else { return };
    let m = std::fs::metadata(&f).and_then(|m| m.modified()).ok();
    if m.is_some() && m != st(|s| s.seen) {
        sync_now();
    }
}

/// Syncs now, in the background (CMD_SYNC_NOW, the timer, start). UI thread.
pub fn sync_now() {
    // Running until on_done (UI thread) has put the result on the bar.
    if !enabled() || st(|s| {
        s.again |= s.running;
        std::mem::replace(&mut s.running, true)
    }) {
        return;
    }
    let Some(file) = file() else {
        let gd = app::with(|s| s.settings.sync_folder == GDRIVE).unwrap_or(false);
        finish(
            false,
            if gd {
                "No Google Drive found on this PC. Install Google Drive for desktop, or choose a folder.".into()
            } else {
                "No Dropbox folder found on this PC. Install the Dropbox app, or choose a folder.".into()
            },
        );
        return;
    };
    let Some(pass) = passphrase() else {
        finish(false, "Choose a passphrase to start syncing".into());
        return;
    };
    // The saved tabs changed here since the last sync -> the vault.
    let fresh = crate::saved::push_for_sync();
    // The result in the language of Settings (only the UI thread knows it).
    let texts = [
        crate::i18n::tr("Synced: {} passwords, {} addresses, {} cards, {} PayPal, {} saved tabs"),
        crate::i18n::tr(" - {} new from other devices (in the browser's own list after a restart)"),
    ];
    std::thread::spawn(move || {
        let r = run(&file, &pass, fresh, &texts);
        match r {
            Ok(msg) => finish(true, msg),
            Err(e) => finish(false, e),
        }
    });
}

fn finish(ok: bool, msg: String) {
    if !ok {
        util::log(&format!("sync: {msg}"));
    }
    st(|s| {
        s.ok = ok;
        s.status = msg;
        s.last = Some(std::time::SystemTime::now());
    });
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    let posted = unsafe {
        windows::Win32::UI::WindowsAndMessaging::PostMessageW(Some(app::hwnd()), WM_APP_COMMAND, WPARAM(CMD_SYNC_DONE as usize), LPARAM(0)).is_ok()
    };
    if !posted {
        st(|s| s.running = false); // no window (closing): no on_done either
    }
}

/// A text with "{}" places, the values put in.
fn fill(text: &str, args: &[String]) -> String {
    let mut s = text.to_string();
    for a in args {
        if let Some(i) = s.find("{}") {
            s.replace_range(i..i + 2, a);
        }
    }
    s
}

/// `fresh`: this PC's saved tabs on its first sync. `texts`: the result, translated.
fn run(file: &std::path::Path, pass: &str, fresh: Option<std::collections::HashSet<String>>, texts: &[String; 2]) -> Result<String, String> {
    let _ = std::fs::create_dir_all(file.parent().unwrap_or(file));
    // 1. What the other devices wrote.
    let (salt, remote) = match std::fs::read_to_string(file) {
        Ok(text) => {
            let (salt, json) = decrypt(pass, &text)?;
            (salt, Some(Vault::from_json(&json)))
        }
        Err(_) => (vault::random_bytes(16), None),
    };
    // 2. Merge into this PC's vault (and the engine's own passwords).
    let mut came = Vec::new();
    let merged = vault::with(|v| {
        adopt_engine_logins(v);
        if let Some(r) = &remote {
            came = merge(v, r);
            if let Some(fresh) = &fresh {
                crate::bookmark_sync::place_after(v.list_mut("bookmarks"), r.list("bookmarks"), fresh);
            }
        }
        vault::save(v);
        v.clone()
    });
    // 3. Passwords from other PCs -> the engine's store (next start); deletions too.
    let add: Vec<(String, String, String)> =
        came.iter().filter(|o| !deleted(o)).map(|o| (s(o, "origin"), s(o, "user"), s(o, "password"))).collect();
    if !add.is_empty() {
        if let Err(e) = crate::passwords::queue_logins(&add) {
            util::log(&format!("sync: passwords not queued for the engine: {e}"));
        }
    }
    for o in came.iter().filter(|o| deleted(o)) {
        let (origin, user) = o.get("id").and_then(|x| x.as_str()).and_then(|id| id.split_once('\u{1}')).unwrap_or(("", ""));
        if !origin.is_empty() {
            crate::passwords::delete(&format!("{origin}/"), user);
        }
    }
    // 4. Write the merged result back.
    let text = encrypt(pass, &salt, merged.to_json().to_string().as_bytes())?;
    let tmp = file.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("Could not write the sync file: {e}"))?;
    std::fs::rename(&tmp, file).map_err(|e| format!("Could not write the sync file: {e}"))?;
    let seen = std::fs::metadata(file).and_then(|m| m.modified()).ok();
    st(|s| s.seen = seen);
    let count = |k: &str| merged.list(k).iter().filter(|o| !deleted(o)).count().to_string();
    let links = merged.list("bookmarks").iter().filter(|o| !deleted(o) && s(o, "kind") == "link").count().to_string();
    let mut msg = fill(&texts[0], &[count("logins"), count("addresses"), count("cards"), count("paypal"), links]);
    if !add.is_empty() {
        msg += &fill(&texts[1], &[add.len().to_string()]);
    }
    Ok(msg)
}

/// CMD_SYNC_DONE (UI thread): the saved tabs bar and Settings show the result.
pub fn on_done() {
    let ok = st(|s| s.ok);
    crate::saved::pull_after_sync(ok);
    if st(|s| {
        s.running = false;
        std::mem::take(&mut s.again)
    }) && ok
    {
        schedule(); // changed meanwhile
    }
    crate::settings_page::refresh_wallet();
}

/// Settings -> Choose folder.
pub fn choose_folder() {
    if let Some(p) = crate::extensions::pick_folder_titled("Folder to sync BrowserCraft's passwords and saved tabs with (e.g. in Dropbox or Google Drive)") {
        app::with(|s| {
            s.settings.sync_folder = p.display().to_string();
            crate::settings::save(&s.settings);
        });
        st(|s| s.seen = None);
        sync_now();
        crate::settings_page::refresh_wallet();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_passes_saved_tabs_on_and_keeps_unknown_lists() {
        let local = serde_json::json!({
            "logins": [],
            "bookmarks": [{ "id": "a", "t": 1, "kind": "link", "title": "A", "url": "https://a.test/", "icon": "", "folder": "", "pos": 1.0 }],
        });
        let remote = serde_json::json!({
            "bookmarks": [{ "id": "a", "t": 2, "del": true }, { "id": "b", "t": 1, "kind": "folder", "title": "B", "pos": 2.0 }],
            "notes": [{ "id": "n", "t": 1 }],
        });
        let mut v = Vault::from_json(&local);
        let came = merge(&mut v, &Vault::from_json(&remote));
        assert!(came.is_empty()); // only logins go to the engine
        let list = v.list("bookmarks");
        assert_eq!(list.len(), 2);
        assert!(deleted(&list[0]) && s(&list[1], "title") == "B");
        // A list of a newer BrowserCraft / AndroidCraft stays in the file.
        let out = v.to_json();
        assert_eq!(out["notes"], remote["notes"]);
        assert_eq!(Vault::from_json(&out).to_json(), out);
    }
}
