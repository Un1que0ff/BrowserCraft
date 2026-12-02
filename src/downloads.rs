// Downloads: BrowserCraft's own list instead of the engine's download box.
//   * a popup next to the ≡ button opens when a download starts (and from the
//     download button that appears there), with progress, Open, Show in folder,
//     Pause / Resume, Cancel
//   * the Downloads page (browsercraft.downloads, Ctrl+J) lists every download
// The list is kept in downloads.json (downloads from incognito tabs are not).
use std::cell::RefCell;
use std::time::Instant;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::core::BOOL;
use windows::core::HSTRING;

use crate::app::{self, *};
use crate::popup::{self, Item};
use crate::util;
use crate::webview::get_str;

const FILE: &str = "downloads.json";
const MAX: usize = 300;

struct Dl {
    id: u64,
    url: String,
    path: String,
    total: i64,
    got: i64,
    /// "active", "paused", "done", "cancelled", "failed"
    state: String,
    t: i64,
    incognito: bool,
    op: Option<ICoreWebView2DownloadOperation>,
    /// Polls without the file growing (finishes downloads of unknown size).
    stalled: u32,
    /// Made by BrowserCraft itself (Save video / MP3, the video tools), not by a page:
    /// progress comes from `external_update`, Cancel stops it there.
    ext: bool,
    /// For ext downloads: "video" or "mp3" (Download again), the name to show
    /// until the file is known, and a note in the status ("Converting to MP3").
    kind: String,
    title: String,
    note: String,
    /// Looked for the file under another name once (see find_moved).
    looked: bool,
}

#[derive(Default)]
struct Store {
    list: Vec<Dl>,
    loaded: bool,
    next_id: u64,
    popup_open: bool,
    last_notice: Option<Instant>,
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
            stalled: 0,
            ext: x["ext"].as_bool().unwrap_or(false),
            kind: x["kind"].as_str().unwrap_or("").into(),
            title: x["title"].as_str().unwrap_or("").into(),
            note: String::new(),
            looked: false,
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
    let p = path.rsplit(['\\', '/']).next().unwrap_or("");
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

/// Long names are shortened in the middle, so the end and the extension stay
/// visible: "8K DLSS 5 3x Forza Hor…Rocket 1000.mp4".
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

/// The file's icon (the program that opens it). Before a saved video / MP3 has
/// its file, the icon of its kind.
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

/// A finished download whose file is not where it was recorded (Windows named
/// it "file (1).exe", or the name came back wrong): the newest file in the
/// same folder that starts with the same name and was made around that time.
fn find_moved(s: &mut Store) {
    for d in s.list.iter_mut().filter(|d| d.state == "done" && !d.looked) {
        if d.path.is_empty() || std::path::Path::new(&d.path).exists() {
            continue;
        }
        d.looked = true;
        let p = std::path::PathBuf::from(&d.path);
        let dir = p.parent().map(|x| x.to_path_buf()).filter(|x| x.is_dir()).unwrap_or_else(folder);
        let stem = p.file_stem().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        let key: String = stem.chars().filter(|c| c.is_ascii_alphanumeric()).take(12).collect();
        if key.len() < 3 {
            continue;
        }
        let since = std::time::UNIX_EPOCH + std::time::Duration::from_millis(d.t.max(0) as u64) - std::time::Duration::from_secs(120);
        let found = std::fs::read_dir(&dir).ok().into_iter().flatten().flatten().filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            let simple: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            if !simple.starts_with(&key) || name.ends_with(".part") || name.ends_with(".crdownload") {
                return None;
            }
            let t = e.metadata().ok()?.modified().ok()?;
            (t >= since).then_some((t, e.path()))
        });
        if let Some((_, f)) = found.max_by_key(|(t, _)| *t) {
            d.path = f.display().to_string();
        }
    }
}

/// Name shown in the lists.
fn name_of(d: &Dl) -> String {
    if d.path.is_empty() && !d.title.is_empty() { d.title.clone() } else { file_name(&d.path, &d.url) }
}

fn status(d: &Dl) -> String {
    if d.state == "active" && !d.note.is_empty() {
        let note = crate::i18n::tr(&d.note);
        return if d.total > 0 && d.got < d.total {
            format!("{note} - {} of {}  ({}%)", size(d.got), size(d.total), d.got * 100 / d.total.max(1))
        } else if d.got > 0 && d.total <= 0 {
            format!("{note} - {}", size(d.got))
        } else {
            note
        };
    }
    match d.state.as_str() {
        "active" if d.total > 0 => format!("{} of {}  ({}%)", size(d.got), size(d.total), d.got * 100 / d.total.max(1)),
        "active" => size(d.got),
        "paused" => format!("Paused - {}", size(d.got)),
        "done" => {
            if std::path::Path::new(&d.path).exists() {
                size(d.total.max(d.got))
            } else {
                "Deleted".into()
            }
        }
        "cancelled" => "Cancelled".into(),
        _ => "Failed".into(),
    }
}

// ---- engine events ----------------------------------------------------------------------

/// A page started a download (webview.rs): it goes into our list, the engine's
/// own download box stays hidden.
pub fn on_starting(args: &ICoreWebView2DownloadStartingEventArgs, incognito: bool) {
    unsafe {
        let Ok(op) = args.DownloadOperation() else { return };
        let _ = args.SetHandled(true);
        let path = get_str(|p| args.ResultFilePath(p));
        let url = get_str(|p| op.Uri(p));
        let mut total = 0i64;
        let _ = op.TotalBytesToReceive(&mut total);
        let id = with(|s| {
            s.next_id += 1;
            let id = s.next_id;
            s.list.push(Dl {
                id, url, path, total, got: 0, state: "active".into(), t: now_ms(), incognito, op: Some(op.clone()), stalled: 0,
                ext: false, kind: String::new(), title: String::new(), note: String::new(), looked: false,
            });
            if s.list.len() > MAX {
                let extra = s.list.len() - MAX;
                s.list.drain(..extra);
            }
            save(s);
            id
        });
        let mut token = 0i64;
        let _ = op.add_BytesReceivedChanged(
            &BytesReceivedChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(op) = sender {
                    read_op(id, &op);
                }
                changed(false);
                Ok(())
            })),
            &mut token,
        );
        let _ = op.add_StateChanged(
            &StateChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(op) = sender {
                    read_op(id, &op);
                }
                with(|s| save(s));
                changed(true);
                Ok(())
            })),
            &mut token,
        );
        start_polling();        util::log("download started");
        changed(true);
        // Show the list next to the ≡ button (only if BrowserCraft is in front).
        if !popup::is_open() && is_foreground() {
            crate::ui::post(serde_json::json!({ "type": "dl_open" }).to_string());
        }
    }
}

/// Reads a download's progress and state from the engine. False if the engine
/// no longer answers for it.
fn read_op(id: u64, op: &ICoreWebView2DownloadOperation) -> bool {
    unsafe {
        let mut st = COREWEBVIEW2_DOWNLOAD_STATE::default();
        if op.State(&mut st).is_err() {
            return false;
        }
        let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default();
        let _ = op.InterruptReason(&mut reason);
        let path = get_str(|p| op.ResultFilePath(p));
        let (mut got, mut total) = (0i64, 0i64);
        let _ = op.BytesReceived(&mut got);
        let _ = op.TotalBytesToReceive(&mut total);
        let mut can = BOOL(0);
        let _ = op.CanResume(&mut can);
        let finished = with(|s| {
            let Some(d) = s.list.iter_mut().find(|d| d.id == id) else { return None };
            let was = d.state.clone();
            if !path.is_empty() {
                d.path = path;
            }
            d.got = got;
            if total > 0 {
                d.total = total;
            }
            d.state = if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                d.op = None;
                "done".into()
            } else if st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                if reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED {
                    d.op = None;
                    "cancelled".into()
                } else if can.as_bool() {
                    "paused".into()
                } else {
                    d.op = None;
                    "failed".into()
                }
            } else if d.state == "paused" {
                "paused".into()
            } else {
                "active".into()
            };
            (was != "done" && d.state == "done" && !d.incognito).then(|| name_of(d))
        });
        if let Some(name) = finished {
            finished_notice(&name);
        }
        true
    }
}

/// A download finished while BrowserCraft is not in front: a Windows notification.
fn finished_notice(name: &str) {
    if crate::notify::in_front() {
        return;
    }
    let n = name.to_string();
    app::later(move || crate::notify::show(&crate::i18n::tr("Download finished"), &n, crate::notify::Click::Downloads));
}

// ---- polling while downloads run ---------------------------------------------------------
// A download started from a pop-up tab that closes itself (common for download
// links) stops sending events. So while anything runs, the list is also checked
// every 0.7 s: the engine is asked directly, and the file on disk tells how far
// it really is.

static POLLING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn start_polling() {
    if POLLING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let hwnd = app::hwnd().0 as isize;
    std::thread::spawn(move || {
        while POLLING.load(std::sync::atomic::Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(700));
            util::post(windows::Win32::Foundation::HWND(hwnd as _), WM_APP_COMMAND, CMD_DL_POLL as usize, 0);
        }
    });
}

/// CMD_DL_POLL
pub fn poll() {
    let running: Vec<(u64, Option<ICoreWebView2DownloadOperation>, String, i64)> = with(|s| {
        s.list.iter().filter(|d| !d.ext && (d.state == "active" || d.state == "paused")).map(|d| (d.id, d.op.clone(), d.path.clone(), d.total)).collect()
    });
    if running.is_empty() {
        POLLING.store(false, std::sync::atomic::Ordering::SeqCst);
        return;
    }
    for (id, op, path, total) in running {
        if let Some(op) = &op {
            read_op(id, op);
        }
        // The file on disk (the engine writes straight to it, or to
        // "<file>.crdownload"): progress, and "done" once it is complete.
        let size = |p: &str| std::path::Path::new(p).metadata().map(|m| m.len() as i64).ok();
        let n = size(&format!("{path}.crdownload")).or_else(|| size(&path));
        with(|s| {
            let Some(d) = s.list.iter_mut().find(|d| d.id == id) else { return };
            if d.state != "active" {
                return;
            }
            let Some(n) = n else { return };
            if n > d.got {
                d.got = n;
                d.stalled = 0;
            } else {
                d.stalled += 1;
            }
            let complete = size(&path).is_some_and(|f| (total > 0 && f >= total) || (total <= 0 && d.stalled >= 6));
            if complete {
                d.state = "done".into();
                d.op = None;
            }
        });
    }    with(|s| save(s));
    notify();
}

fn is_foreground() -> bool {
    unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() == app::hwnd() }
}

/// Something changed: bar button, open popup and Downloads pages follow.
/// Progress ticks are throttled; state changes go through at once.
fn changed(now: bool) {
    let due = with(|s| {
        let due = now || s.last_notice.is_none_or(|t| t.elapsed().as_millis() >= 400);
        if due {
            s.last_notice = Some(Instant::now());
        }
        due
    });
    if due {
        // Posted, so nothing runs inside the engine's event.
        util::post(app::hwnd(), WM_APP_COMMAND, CMD_DL_CHANGED as usize, 0);
    }
}

/// CMD_DL_CHANGED: tell everyone.
pub fn notify() {
    sync_bar();
    if with(|s| s.popup_open) && popup::is_open() {
        popup::refresh(popup_items());
    }
    crate::pages::broadcast("browsercraft.downloads", &list_json());
}

/// The download button next to ≡: shown once there is something this session.
pub fn sync_bar() {
    let show = crate::app::with(|s| s.settings.dl_button).unwrap_or(true);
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
// per download: BASE + id*10 + action
const A_OPEN: i64 = 0;
const A_FOLDER: i64 = 1;
const A_PAUSE: i64 = 2;
const A_RESUME: i64 = 3;
const A_CANCEL: i64 = 4;
const A_REMOVE: i64 = 5;
const A_RETRY: i64 = 6;

fn popup_items() -> Vec<Item> {
    with(|s| {
        find_moved(s);
        let mut items = Vec::new();
        let recent: Vec<&Dl> = s.list.iter().rev().take(8).collect();
        if recent.is_empty() {
            items.push(Item::new(0, "No downloads yet").enabled(false));
        }
        for d in recent {
            let a = |x: i64| BASE + d.id as i64 * 10 + x;
            let mut ctx = Vec::new();
            match d.state.as_str() {
                "active" if d.ext => ctx.push(Item::new(a(A_CANCEL), "Cancel")),
                "active" => {
                    ctx.push(Item::new(a(A_PAUSE), "Pause"));
                    ctx.push(Item::new(a(A_CANCEL), "Cancel"));
                }
                "paused" => {
                    ctx.push(Item::new(a(A_RESUME), "Resume"));
                    ctx.push(Item::new(a(A_CANCEL), "Cancel"));
                }
                "done" => {
                    ctx.push(Item::new(a(A_OPEN), "Open"));
                    ctx.push(Item::new(a(A_FOLDER), "Show in folder"));
                }
                _ => ctx.push(Item::new(a(A_RETRY), "Download again")),
            }
            ctx.push(Item::sep());
            ctx.push(Item::new(a(A_REMOVE), "Remove from list"));
            // Click: open a finished file, pause / resume a running one. Right-click: all actions.
            let click = match d.state.as_str() {
                "done" => a(A_OPEN),
                // BrowserCraft's own downloads can't pause: a click shows the folder.
                "active" if d.ext => FOLDER,
                "active" => a(A_PAUSE),
                "paused" => a(A_RESUME),
                _ => a(A_RETRY),
            };
            let mut it = Item::new(click, short_name(&name_of(d), 44)).key(&status(d)).icon(&icon_of(d)).ctx(ctx);
            // Running: pause / resume and stop right on the row.
            match d.state.as_str() {
                "active" if !d.ext => it = it.button(a(A_PAUSE), "pause", &crate::i18n::tr("Pause")),
                "paused" => it = it.button(a(A_RESUME), "play", &crate::i18n::tr("Resume")),
                _ => {}
            }
            if d.state == "active" || d.state == "paused" {
                it = it.button(a(A_CANCEL), "stop", &crate::i18n::tr("Stop downloading"));
            }
            items.push(it);
        }
        items.push(Item::sep());
        items.push(Item::new(ALL, "Show all downloads").key("Ctrl+J"));
        items.push(Item::new(FOLDER, "Open downloads folder"));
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
        // the row buttons: the popup stays open and shows the new state
        |data| {
            let id = data["btn"].as_i64().unwrap_or(0);
            if id >= BASE {
                act((id - BASE) as u64 / 10, (id - BASE) % 10);
            }
        },
    );
}

pub fn open_page() {
    crate::tabs::open_internal("https://browsercraft.downloads/");
}

fn open_folder() {
    let dir = with(|s| s.list.iter().rev().find(|d| !d.path.is_empty()).map(|d| d.path.clone()))
        .and_then(|p| std::path::Path::new(&p).parent().map(|x| x.to_path_buf()))
        .filter(|p| p.exists())
        .unwrap_or_else(folder);
    util::open_in_explorer(&dir);
}

/// Where downloads go: Settings -> Privacy -> Download folder, else Windows' Downloads.
pub fn folder() -> std::path::PathBuf {
    let custom = app::with(|s| s.settings.download_dir.clone()).unwrap_or_default();
    let d = if !custom.is_empty() && std::path::Path::new(&custom).is_dir() {
        std::path::PathBuf::from(custom)
    } else {
        std::path::PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Downloads")
    };
    let _ = std::fs::create_dir_all(&d);
    d
}

/// The engine saves new downloads in that folder (each profile: normal, incognito).
pub fn apply_folder(wv: &ICoreWebView2) {
    let dir = folder();
    unsafe {
        if let Ok(p) = windows::core::Interface::cast::<ICoreWebView2_13>(wv).and_then(|w| w.Profile()) {
            let _ = p.SetDefaultDownloadFolderPath(&HSTRING::from(dir.as_os_str()));
        }
    }
}

/// Settings -> Download folder -> Change... (or Default).
pub fn choose_folder(reset: bool) {
    let new = if reset {
        String::new()
    } else {
        match crate::extensions::pick_folder_titled("Folder for downloads") {
            Some(p) => p.display().to_string(),
            None => return,
        }
    };
    app::with(|s| {
        s.settings.download_dir = new;
        crate::settings::save(&s.settings);
    });
    let wvs = app::with(|s| s.tabs.iter().filter_map(|t| t.webview.clone()).collect::<Vec<_>>()).unwrap_or_default();
    for w in &wvs {
        apply_folder(w);
    }
    crate::settings_page::broadcast();
}

/// One action on one download.
fn act(id: u64, action: i64) {
    let Some((path, url, op, ext, kind)) =
        with(|s| s.list.iter().find(|d| d.id == id).map(|d| (d.path.clone(), d.url.clone(), d.op.clone(), d.ext, d.kind.clone())))
    else {
        return;
    };
    if ext {
        match action {
            A_CANCEL => {
                CANCEL.lock().unwrap_or_else(|e| e.into_inner()).push(id);
                with(|s| {
                    if let Some(d) = s.list.iter_mut().find(|d| d.id == id) {
                        d.note = "Cancelling...".into();
                    }
                });
                notify();
                return;
            }
            A_RETRY => {
                with(|s| s.list.retain(|d| d.id != id));
                crate::savemedia::save(url, String::new(), kind == "mp3");
                notify();
                return;
            }
            _ => {}
        }
    }
    unsafe {
        match action {
            A_OPEN => util::open_in_explorer(std::path::Path::new(&path)),
            A_FOLDER => util::show_in_folder(&path),
            A_PAUSE => {
                if let Some(op) = op {
                    let _ = op.Pause();
                    set_state(id, "paused");
                }
            }
            A_RESUME => {
                if let Some(op) = op {
                    let _ = op.Resume();
                    set_state(id, "active");
                }
            }
            A_CANCEL => {
                if let Some(op) = op {
                    let _ = op.Cancel();
                }
            }
            A_RETRY => crate::tabs::with_active_webview(|w| {
                let _ = w.Navigate(&HSTRING::from(url.as_str()));
            }),
            A_REMOVE => with(|s| {
                s.list.retain(|d| d.id != id || (d.op.is_some() || d.ext) && d.state == "active");
                save(s);
            }),
            _ => {}
        }
    }
    notify();
}

fn set_state(id: u64, st: &str) {
    with(|s| {
        if let Some(d) = s.list.iter_mut().find(|d| d.id == id) {
            d.state = st.into();
        }
        save(s);
    });
}

// ---- the Downloads page -------------------------------------------------------------------

pub fn list_json() -> serde_json::Value {
    with(|s| {
        find_moved(s);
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
        "pause" => act(id, A_PAUSE),
        "resume" => act(id, A_RESUME),
        "cancel" => act(id, A_CANCEL),
        "retry" => act(id, A_RETRY),
        "remove" => act(id, A_REMOVE),
        "open_folder" => open_folder(),
        "clear" => {
            with(|s| {
                s.list.retain(|d| d.state == "active" || d.state == "paused");
                save(s);
            });
            notify();
        }
        _ => {}
    }
}

// ---- downloads made by BrowserCraft itself ------------------------------------------------------
// Save video / Save as MP3 and the video tools run in background threads; they
// show up here like any other download (button, popup, Downloads page).

struct ExtUpdate {
    id: u64,
    got: i64,
    total: i64,
    note: Option<String>,
    title: Option<String>,
    path: Option<String>,
    /// Final state: "done", "failed" or "cancelled".
    end: Option<String>,
}

static EXT: std::sync::Mutex<Vec<ExtUpdate>> = std::sync::Mutex::new(Vec::new());
static CANCEL: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

/// A new download of BrowserCraft's own (UI thread). `url` = the page or file it
/// comes from, `kind` = "video", "mp3" or "" (tools). Returns its id.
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
            stalled: 0,
            ext: true,
            kind: kind.into(),
            title: title.into(),
            note: note.into(),
            looked: false,
        });
        if s.list.len() > MAX {
            let extra = s.list.len() - MAX;
            s.list.drain(..extra);
        }
        save(s);
        id
    });
    changed(true);
    if !popup::is_open() && is_foreground() {
        crate::ui::post(serde_json::json!({ "type": "dl_open" }).to_string());
    }
    id
}

/// Progress from any thread: bytes so far / total (0 = unknown), and
/// optionally a new note, a name, the final path.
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
    util::post(app::hwnd(), WM_APP_COMMAND, CMD_DL_EXT as usize, 0);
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
    util::post(app::hwnd(), WM_APP_COMMAND, CMD_DL_EXT as usize, 0);
}

/// Cancel was chosen for this download (asked by its thread).
pub fn external_cancelled(id: u64) -> bool {
    CANCEL.lock().unwrap_or_else(|e| e.into_inner()).contains(&id)
}

/// CMD_DL_EXT (UI thread): apply what the threads reported.
pub fn apply_external() {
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
                if e == "done" {
                    done_names.push(name_of(d));
                }
                d.state = e;
                d.note.clear();
                if d.state == "done" {
                    let size = std::fs::metadata(&d.path).map(|m| m.len() as i64).unwrap_or(d.got);
                    d.got = size;
                    d.total = size;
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
