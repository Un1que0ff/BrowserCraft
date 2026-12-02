// Downloads: BrowserCraft's own list, like on Windows.
//   * a popup next to ≡ opens when a download starts (and from the download
//     button next to the address bar), with progress, Open, Show in folder,
//     Stop (WebKitGTK downloads can't be paused)
//   * the Downloads page (browsercraft://downloads/, Ctrl+J) lists every download
//   * Save video / Save as MP3 (savemedia.rs) show up here too
// The list is kept in downloads.json (downloads from incognito tabs are not).
use std::cell::RefCell;
use std::time::Instant;

use gtk::glib;
use crate::wk::*;

use crate::app;
use crate::popup::{self, Item};
use crate::util;

const FILE: &str = "downloads.json";
const MAX: usize = 300;

struct Dl {
    id: u64,
    url: String,
    path: String,
    total: i64,
    got: i64,
    /// "active", "done", "cancelled", "failed"
    state: String,
    t: i64,
    incognito: bool,
    op: Option<webkit2gtk::Download>,
    /// Made by BrowserCraft itself (Save video / MP3): progress from external_progress.
    ext: bool,
    kind: String,
    title: String,
    note: String,
}

#[derive(Default)]
struct Store {
    list: Vec<Dl>,
    loaded: bool,
    next_id: u64,
    popup_open: bool,
    last_notice: Option<Instant>,
    notice_pending: bool,
}

thread_local! {
    static S: RefCell<Store> = RefCell::new(Store::default());
}

fn with<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    S.with(|s| {
        let mut s = s.borrow_mut();
        if !s.loaded {
            s.loaded = true;
            load(&mut s);
        }
        f(&mut s)
    })
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn load(s: &mut Store) {
    let Ok(text) = std::fs::read_to_string(util::data_dir().join(FILE)) else { return };
    let Ok(v) = serde_json::from_str::<Vec<serde_json::Value>>(&text) else { return };
    for x in v {
        let st = x["state"].as_str().unwrap_or("done");
        s.next_id += 1;
        s.list.push(Dl {
            id: s.next_id,
            url: x["url"].as_str().unwrap_or("").into(),
            path: x["path"].as_str().unwrap_or("").into(),
            total: x["total"].as_i64().unwrap_or(0),
            got: x["got"].as_i64().unwrap_or(0),
            // Downloads that were still running when BrowserCraft closed did not finish.
            state: if st == "active" || st == "paused" { "failed".into() } else { st.into() },
            t: x["t"].as_i64().unwrap_or(0),
            incognito: false,
            op: None,
            ext: x["ext"].as_bool().unwrap_or(false),
            kind: x["kind"].as_str().unwrap_or("").into(),
            title: x["title"].as_str().unwrap_or("").into(),
            note: String::new(),
        });
    }
}

fn save(s: &Store) {
    let v: Vec<_> = s
        .list
        .iter()
        .filter(|d| !d.incognito)
        .map(|d| serde_json::json!({ "url": d.url, "path": d.path, "total": d.total, "got": d.got, "state": d.state, "t": d.t, "ext": d.ext, "kind": d.kind, "title": d.title }))
        .collect();
    let _ = std::fs::write(util::data_dir().join(FILE), serde_json::Value::Array(v).to_string());
}

fn file_name(path: &str, url: &str) -> String {
    let p = path.rsplit('/').next().unwrap_or("");
    if !p.is_empty() {
        return p.to_string();
    }
    url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("download").to_string()
}

fn size(b: i64) -> String {
    let b = b.max(0) as f64;
    if b >= 1e9 {
        format!("{:.1} GB", b / 1e9)
    } else if b >= 1e6 {
        format!("{:.1} MB", b / 1e6)
    } else if b >= 1e3 {
        format!("{:.0} KB", b / 1e3)
    } else {
        format!("{b} B")
    }
}

/// Long names are shortened in the middle, so the end and the extension stay visible.
fn short_name(name: &str, max: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max {
        return name.to_string();
    }
    let dot = name.rfind('.').map(|i| name[i..].chars().count()).filter(|n| *n <= 7).unwrap_or(0);
    let tail = (dot + 10).min(max / 2);
    let head = max - tail - 1;
    let a: String = chars[..head].iter().collect();
    let b: String = chars[chars.len() - tail..].iter().collect();
    format!("{}…{}", a.trim_end(), b.trim_start())
}

fn icon_of(d: &Dl) -> String {
    if !d.path.is_empty() {
        return crate::fileicon::data_url(&d.path);
    }
    let name = file_name(&d.path, &d.url);
    let guess = match d.kind.as_str() {
        "video" => "x.mp4".to_string(),
        "mp3" => "x.mp3".to_string(),
        _ if name.contains('.') => name,
        _ => "x.bin".to_string(),
    };
    crate::fileicon::data_url(&guess)
}

fn name_of(d: &Dl) -> String {
    if d.path.is_empty() && !d.title.is_empty() { d.title.clone() } else { file_name(&d.path, &d.url) }
}

fn status(d: &Dl) -> String {
    use crate::i18n::tr;
    if d.state == "active" && !d.note.is_empty() {
        let note = tr(&d.note);
        return if d.total > 0 && d.got < d.total {
            format!("{note} - {} / {}  ({}%)", size(d.got), size(d.total), d.got * 100 / d.total.max(1))
        } else if d.got > 0 && d.total <= 0 {
            format!("{note} - {}", size(d.got))
        } else {
            note
        };
    }
    match d.state.as_str() {
        "active" if d.total > 0 => format!("{} / {}  ({}%)", size(d.got), size(d.total), d.got * 100 / d.total.max(1)),
        "active" => size(d.got),
        "done" => {
            if std::path::Path::new(&d.path).exists() {
                size(d.total.max(d.got))
            } else {
                tr("Deleted")
            }
        }
        "cancelled" => tr("Cancelled"),
        _ => tr("Failed"),
    }
}

// ---- engine events ----------------------------------------------------------------------

/// A page started a download: it goes into the list and the popup opens.
pub fn on_started(dl: &webkit2gtk::Download, incognito: bool) {
    let url = dl.request().and_then(|r| r.uri()).map(|u| u.to_string()).unwrap_or_default();
    // A PDF a tab opened: shown in the tab (pdf.rs), not saved.
    if let Some(tab) = crate::pdf::take(&url) {
        crate::pdf::handle(dl, tab);
        return;
    }
    let id = with(|s| {
        s.next_id += 1;
        let id = s.next_id;
        s.list.push(Dl {
            id,
            url,
            path: String::new(),
            total: 0,
            got: 0,
            state: "active".into(),
            t: now_ms(),
            incognito,
            op: Some(dl.clone()),
            ext: false,
            kind: String::new(),
            title: String::new(),
            note: String::new(),
        });
        if s.list.len() > MAX {
            let extra = s.list.len() - MAX;
            s.list.drain(..extra);
        }
        id
    });
    dl.connect_decide_destination(move |dl, name| {
        let dir = folder();
        let name = if name.trim().is_empty() { "download" } else { name };
        let name: String = name.chars().map(|c| if c == '/' { '_' } else { c }).collect();
        let mut path = dir.join(&name);
        let (stem, ext) = match name.rsplit_once('.') {
            Some((a, b)) if !a.is_empty() => (a.to_string(), format!(".{b}")),
            _ => (name.clone(), String::new()),
        };
        let mut n = 1;
        while path.exists() {
            path = dir.join(format!("{stem} ({n}){ext}"));
            n += 1;
        }
        if let Ok(uri) = glib::filename_to_uri(&path, None) {
            dl.set_destination(&uri);
        }
        let p = path.display().to_string();
        with(|s| {
            if let Some(d) = s.list.iter_mut().find(|d| d.id == id) {
                d.path = p;
            }
        });
        util::log(&format!("download started: {}", path.display()));
        changed(true);
        true
    });
    dl.connect_received_data(move |dl, _| {
        let got = dl.received_data_length() as i64;
        let total = dl.response().map(|r| r.content_length() as i64).unwrap_or(0);
        with(|s| {
            if let Some(d) = s.list.iter_mut().find(|d| d.id == id) {
                d.got = got;
                d.total = total;
            }
        });
        changed(false);
    });
    dl.connect_finished(move |dl| {
        let dest = dl.destination().and_then(|d| glib::filename_from_uri(&d).ok()).map(|(p, _)| p);
        let name = with(|s| {
            let d = s.list.iter_mut().find(|d| d.id == id)?;
            d.op = None;
            if d.state != "active" {
                return None;
            }
            match dest.filter(|p| p.exists()) {
                Some(p) => {
                    let n = std::fs::metadata(&p).map(|m| m.len() as i64).unwrap_or(d.got);
                    d.got = n;
                    d.total = n;
                    d.path = p.display().to_string();
                    d.state = "done".into();
                    Some(name_of(d))
                }
                None => {
                    d.state = "failed".into();
                    None
                }
            }
        });
        with(|s| save(s));
        if let Some(n) = name {
            util::log(&format!("download finished: {n}"));
            finished_notice(&n);
        }
        changed(true);
    });
    dl.connect_failed(move |_, e| {
        util::log(&format!("download failed: {e}"));
        with(|s| {
            if let Some(d) = s.list.iter_mut().find(|d| d.id == id) {
                if d.state == "active" {
                    d.state = if e.matches(webkit2gtk::DownloadError::CancelledByUser) { "cancelled".into() } else { "failed".into() };
                }
                d.op = None;
            }
            save(s);
        });
        changed(true);
    });
    // The popup opens (when BrowserCraft is in front).
    if !popup::is_open() && crate::notify::in_front() {
        crate::ui::post(serde_json::json!({ "type": "dl_open" }).to_string());
    }
}

/// A notification when a download finished while BrowserCraft is in the background.
fn finished_notice(name: &str) {
    if !crate::notify::in_front() {
        crate::notify::show(&crate::i18n::tr("Download finished"), name, crate::notify::Click::Downloads);
    }
}

/// Something changed: bar button, open popup and Downloads pages follow.
/// Progress ticks are throttled; state changes go through at once.
fn changed(now: bool) {
    let due = with(|s| {
        let due = now || s.last_notice.is_none_or(|t| t.elapsed().as_millis() >= 400);
        if due {
            s.last_notice = Some(Instant::now());
        } else if !s.notice_pending {
            // The last tick of a burst still goes out.
            s.notice_pending = true;
            glib::timeout_add_local_once(std::time::Duration::from_millis(450), || {
                with(|s| s.notice_pending = false);
                changed(true);
            });
        }
        due
    });
    if due {
        app::later(notify);
    }
}

/// Tell everyone: the bar's button, the open popup and the Downloads pages.
pub fn notify() {
    sync_bar();
    if with(|s| s.popup_open) && popup::open_key() == "downloads" {
        popup::refresh(popup_items());
    }
    crate::pages::broadcast("downloads", &list_json());
}

/// The download button next to the address bar.
pub fn sync_bar() {
    let show = app::with(|s| s.settings.dl_button).unwrap_or(true);
    let (active, got, total) = with(|s| {
        let act: Vec<&Dl> = s.list.iter().filter(|d| d.state == "active").collect();
        (act.len(), act.iter().map(|d| d.got).sum::<i64>(), act.iter().map(|d| d.total).sum::<i64>())
    });
    let p = if total > 0 { got as f64 / total as f64 } else { -1.0 };
    crate::ui::post(serde_json::json!({ "type": "dl", "show": show, "active": active, "p": p }).to_string());
}

// ---- the popup next to ≡ --------------------------------------------------------------

const BASE: i64 = 800_000;
const ALL: i64 = BASE - 1;
const FOLDER: i64 = BASE - 2;
const A_OPEN: i64 = 0;
const A_FOLDER: i64 = 1;
const A_CANCEL: i64 = 4;
const A_REMOVE: i64 = 5;
const A_RETRY: i64 = 6;

fn popup_items() -> Vec<Item> {
    use crate::i18n::tr;
    with(|s| {
        let mut items = Vec::new();
        let recent: Vec<&Dl> = s.list.iter().rev().take(8).collect();
        if recent.is_empty() {
            items.push(Item::new(0, tr("No downloads yet")).enabled(false));
        }
        for d in recent {
            let a = |x: i64| BASE + d.id as i64 * 10 + x;
            let mut ctx = Vec::new();
            match d.state.as_str() {
                "active" => ctx.push(Item::new(a(A_CANCEL), tr("Cancel"))),
                "done" => {
                    ctx.push(Item::new(a(A_OPEN), tr("Open")));
                    ctx.push(Item::new(a(A_FOLDER), tr("Show in folder")));
                }
                _ => ctx.push(Item::new(a(A_RETRY), tr("Download again"))),
            }
            ctx.push(Item::sep());
            ctx.push(Item::new(a(A_REMOVE), tr("Remove from list")));
            let click = match d.state.as_str() {
                "done" => a(A_OPEN),
                "active" => FOLDER,
                _ => a(A_RETRY),
            };
            let mut it = Item::new(click, short_name(&name_of(d), 44)).key(&status(d)).icon(&icon_of(d)).ctx(ctx);
            if d.state == "active" {
                it = it.button(a(A_CANCEL), "stop", &tr("Stop downloading"));
            }
            items.push(it);
        }
        items.push(Item::sep());
        items.push(Item::new(ALL, tr("Show all downloads")).key("Ctrl+J"));
        items.push(Item::new(FOLDER, tr("Open downloads folder")));
        items
    })
}

/// The download button or a new download: the popup next to ≡.
pub fn show_popup() {
    with(|s| s.popup_open = true);
    popup::show_cards(
        "downloads",
        popup_items(),
        crate::ui::menu_anchor(),
        true,
        |pick| {
            with(|s| s.popup_open = false);
            match pick {
                Some(ALL) => open_page(),
                Some(FOLDER) => open_folder(),
                Some(id) if id >= BASE => act((id - BASE) as u64 / 10, (id - BASE) % 10),
                _ => {}
            }
        },
        |data| {
            let id = data["btn"].as_i64().unwrap_or(0);
            if id >= BASE {
                act((id - BASE) as u64 / 10, (id - BASE) % 10);
            }
        },
    );
}

pub fn open_page() {
    crate::tabs::open_internal(crate::pages::DOWNLOADS_URL);
}

fn open_folder() {
    let dir = with(|s| s.list.iter().rev().find(|d| !d.path.is_empty()).map(|d| d.path.clone()))
        .and_then(|p| std::path::Path::new(&p).parent().map(|x| x.to_path_buf()))
        .filter(|p| p.exists())
        .unwrap_or_else(folder);
    util::open_path(&dir);
}

/// Shows a file selected in the file manager (or its folder).
fn show_in_folder(path: &str) {
    let uri = glib::filename_to_uri(path, None).map(|u| u.to_string()).unwrap_or_default();
    let ok = std::process::Command::new("dbus-send")
        .args([
            "--session",
            "--dest=org.freedesktop.FileManager1",
            "--type=method_call",
            "/org/freedesktop/FileManager1",
            "org.freedesktop.FileManager1.ShowItems",
            &format!("array:string:{uri}"),
            "string:",
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        if let Some(dir) = std::path::Path::new(path).parent() {
            util::open_path(dir);
        }
    }
}

/// Where downloads go: Settings -> Privacy -> Download folder, else ~/Downloads.
pub fn folder() -> std::path::PathBuf {
    let custom = app::with(|s| s.settings.download_dir.clone()).unwrap_or_default();
    if !custom.is_empty() && std::path::Path::new(&custom).is_dir() {
        return std::path::PathBuf::from(custom);
    }
    util::downloads_dir()
}

/// Settings -> Download folder -> Change... (or Default).
pub fn choose_folder(reset: bool) {
    let new = if reset {
        String::new()
    } else {
        let w = app::with(|s| s.window.clone());
        let dlg = gtk::FileChooserNative::new(Some(&crate::i18n::tr("Folder for downloads")), w.as_ref(), gtk::FileChooserAction::SelectFolder, None, None);
        use gtk::prelude::*;
        let _ = dlg.set_current_folder(folder());
        if dlg.run() != gtk::ResponseType::Accept {
            return;
        }
        match dlg.filename() {
            Some(p) => p.display().to_string(),
            None => return,
        }
    };
    app::with(|s| {
        s.settings.download_dir = new;
        crate::settings::save(&s.settings);
    });
    crate::settings_page::broadcast();
}

fn act(id: u64, action: i64) {
    let Some((path, url, op, ext, kind)) =
        with(|s| s.list.iter().find(|d| d.id == id).map(|d| (d.path.clone(), d.url.clone(), d.op.clone(), d.ext, d.kind.clone())))
    else {
        return;
    };
    match action {
        A_OPEN => util::open_path(std::path::Path::new(&path)),
        A_FOLDER => show_in_folder(&path),
        A_CANCEL => {
            if ext {
                CANCEL.lock().unwrap_or_else(|e| e.into_inner()).push(id);
                with(|s| {
                    if let Some(d) = s.list.iter_mut().find(|d| d.id == id) {
                        d.note = "Cancelling...".into();
                    }
                });
            } else if let Some(op) = op {
                op.cancel();
                with(|s| {
                    if let Some(d) = s.list.iter_mut().find(|d| d.id == id) {
                        d.state = "cancelled".into();
                    }
                    save(s);
                });
            }
        }
        A_REMOVE => {
            if let Some(op) = op {
                op.cancel();
            }
            with(|s| {
                s.list.retain(|d| d.id != id);
                save(s);
            });
        }
        A_RETRY => {
            with(|s| {
                s.list.retain(|d| d.id != id);
                save(s);
            });
            if ext {
                crate::savemedia::save(url, String::new(), kind == "mp3");
            } else if let Some(ctx) = app::with(|s| s.ctx.clone()) {
                ctx.download_uri(&url);
            }
        }
        _ => {}
    }
    notify();
}

// ---- the Downloads page --------------------------------------------------------------------

pub fn list_json() -> serde_json::Value {
    with(|s| {
        let items: Vec<_> = s
            .list
            .iter()
            .rev()
            .map(|d| {
                serde_json::json!({
                    "id": d.id, "name": name_of(d), "ext": d.ext, "icon": icon_of(d), "url": d.url, "path": d.path,
                    "stem": name_parts(&name_of(d)).0, "suffix": name_parts(&name_of(d)).1, "badge": name_parts(&name_of(d)).2,
                    "host": util::host_of(&d.url).trim_start_matches("www.").to_string(),
                    "state": d.state, "status": status(d), "t": d.t, "got": d.got, "total": d.total,
                    "exists": d.state == "done" && std::path::Path::new(&d.path).exists(),
                    // WebKitGTK downloads can't be paused (only stopped).
                    "nopause": true,
                })
            })
            .collect();
        serde_json::json!({ "type": "dl_list", "items": items })
    })
}

/// {cmd:"dl", op, id} from the Downloads page.
pub fn on_page(op: &str, id: u64) {
    match op {
        "open" => act(id, A_OPEN),
        "folder" => act(id, A_FOLDER),
        "cancel" => act(id, A_CANCEL),
        "retry" => act(id, A_RETRY),
        "remove" => act(id, A_REMOVE),
        "open_folder" => open_folder(),
        "clear" => {
            with(|s| {
                s.list.retain(|d| d.state == "active");
                save(s);
            });
            notify();
        }
        _ => {}
    }
}

// ---- downloads made by BrowserCraft itself (Save video / MP3) ------------------------------------

struct ExtUpdate {
    id: u64,
    got: i64,
    total: i64,
    note: Option<String>,
    title: Option<String>,
    path: Option<String>,
    end: Option<String>,
}

static EXT: std::sync::Mutex<Vec<ExtUpdate>> = std::sync::Mutex::new(Vec::new());
static CANCEL: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

fn wake() {
    glib::MainContext::default().invoke(apply_external);
}

/// A new download of BrowserCraft's own (UI thread). Returns its id.
pub fn external_start(url: &str, title: &str, kind: &str, note: &str) -> u64 {
    let id = with(|s| {
        s.next_id += 1;
        let id = s.next_id;
        s.list.push(Dl {
            id,
            url: url.into(),
            path: String::new(),
            total: 0,
            got: 0,
            state: "active".into(),
            t: now_ms(),
            incognito: false,
            op: None,
            ext: true,
            kind: kind.into(),
            title: title.into(),
            note: note.into(),
        });
        if s.list.len() > MAX {
            let extra = s.list.len() - MAX;
            s.list.drain(..extra);
        }
        save(s);
        id
    });
    changed(true);
    if !popup::is_open() && crate::notify::in_front() {
        crate::ui::post(serde_json::json!({ "type": "dl_open" }).to_string());
    }
    id
}

/// Progress from any thread.
pub fn external_progress(id: u64, got: u64, total: u64, note: Option<&str>, title: Option<&str>, path: Option<&str>) {
    EXT.lock().unwrap_or_else(|e| e.into_inner()).push(ExtUpdate {
        id,
        got: got as i64,
        total: total as i64,
        note: note.map(str::to_string),
        title: title.map(str::to_string),
        path: path.map(str::to_string),
        end: None,
    });
    wake();
}

/// Finished, from any thread: "done" (with the file), "failed" or "cancelled".
pub fn external_end(id: u64, state: &str, path: Option<&str>) {
    EXT.lock().unwrap_or_else(|e| e.into_inner()).push(ExtUpdate {
        id,
        got: -1,
        total: -1,
        note: None,
        title: None,
        path: path.map(str::to_string),
        end: Some(state.to_string()),
    });
    CANCEL.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| *x != id);
    wake();
}

/// Cancel was chosen for this download (asked by its thread).
pub fn external_cancelled(id: u64) -> bool {
    CANCEL.lock().unwrap_or_else(|e| e.into_inner()).contains(&id)
}

fn apply_external() {
    let list = std::mem::take(&mut *EXT.lock().unwrap_or_else(|e| e.into_inner()));
    if list.is_empty() {
        return;
    }
    let mut ended = false;
    let mut done_names = Vec::new();
    with(|s| {
        for u in list {
            let Some(d) = s.list.iter_mut().find(|d| d.id == u.id) else { continue };
            if u.got >= 0 {
                d.got = u.got;
            }
            if u.total >= 0 {
                d.total = u.total;
            }
            if let Some(n) = u.note {
                d.note = n;
            }
            if let Some(t) = u.title {
                d.title = t;
            }
            if let Some(p) = u.path {
                d.path = p;
            }
            if let Some(e) = u.end {
                d.state = e;
                d.note.clear();
                if d.state == "done" {
                    let size = std::fs::metadata(&d.path).map(|m| m.len() as i64).unwrap_or(d.got);
                    d.got = size;
                    d.total = size;
                    done_names.push(name_of(d));
                }
                ended = true;
            }
        }
        if ended {
            save(s);
        }
    });
    for n in done_names {
        finished_notice(&n);
    }
    changed(ended);
}

/// How the Downloads page shows a file name: the name, its extension (kept
/// apart so a long name is cut before it), and a short label for files
/// without an icon ("pdf", "zip", "file").
pub fn name_parts(name: &str) -> (String, String, String) {
    let cut = match name.rfind('.') {
        Some(dot) if dot > 0 && name.len() - dot <= 7 => dot,
        _ => name.len(),
    };
    let badge = match name.rsplit_once('.') {
        Some((_, ext)) => ext.chars().take(4).collect(),
        None => "file".to_string(),
    };
    (name[..cut].to_string(), name[cut..].to_string(), badge)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_name_parts() {
        assert_eq!(name_parts("report.final.pdf"), ("report.final".into(), ".pdf".into(), "pdf".into()));
        assert_eq!(name_parts("archive.verylongext"), ("archive.verylongext".into(), "".into(), "very".into()));
        assert_eq!(name_parts("README"), ("README".into(), "".into(), "file".into()));
        assert_eq!(name_parts(".bashrc"), (".bashrc".into(), "".into(), "bash".into()));
        assert_eq!(name_parts("фото.jpg"), ("фото".into(), ".jpg".into(), "jpg".into()));
    }
}
