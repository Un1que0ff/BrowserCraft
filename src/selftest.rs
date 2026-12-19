// `BrowserCraft.exe --self-test <result file>` (automated tests, CI): BrowserCraft
// starts normally, waits until its bar (the interface) is ready and a page
// has loaded in the engine. Then a hung page: the tab opens a page whose script
// never stops (the engine's page process stops answering, like a stuck Gmail),
// Reload is pressed, and BrowserCraft must bring the tab back by itself (a new
// page process, see sleeper::renew / the Linux terminate path). Then it writes
// "ok" and the times to the result file and closes. If that doesn't happen
// within 90 seconds it writes "fail: ..." and exits with code 2.
// Use BROWSERCRAFT_DATA_DIR=<empty folder> for a fresh profile.
// The same file is used by the Linux version.
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;

static ON: AtomicBool = AtomicBool::new(false);
static BAR_MS: AtomicU64 = AtomicU64::new(0);
static PAGE_MS: AtomicU64 = AtomicU64::new(0);
static DONE: AtomicBool = AtomicBool::new(false);
static OUT: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);
/// Hung-page part: 0 = not started, 1 = hung page opened, 2 = Reload pressed.
static HANG: AtomicU8 = AtomicU8::new(0);
static HANG_MS: AtomicU64 = AtomicU64::new(0);
static RELOAD_MS: AtomicU64 = AtomicU64::new(0);
static RECOVERED_MS: AtomicU64 = AtomicU64::new(0);
/// What the platform does for the hung-page part: open an address in the active
/// tab, and press Reload in a moment (about 2.5 s later, on the UI thread).
static HOOKS: Mutex<Option<(fn(&str), fn())>> = Mutex::new(None);

/// The hung page: loads, then after a second its script never ends.
#[cfg_attr(not(windows), allow(dead_code))]
pub const HANG_HTML: &str = "<title>bc-hang</title><p>hang test</p><script>setTimeout(function(){for(;;){}},1000)</script>";
/// The same as an address (Linux; WebView2 opens HANG_HTML with NavigateToString).
pub const HANG_URL: &str = "data:text/html,<title>bc-hang</title><p>hang test</p><script>setTimeout(function(){for(;;){}},1000)</script>";
/// The last load seen in the hung-page part (said when the test fails).
static LAST: Mutex<String> = Mutex::new(String::new());

/// Called once at start by each platform (only does something with --self-test).
pub fn set_hooks(open: fn(&str), reload_soon: fn()) {
    *HOOKS.lock().unwrap_or_else(|e| e.into_inner()) = Some((open, reload_soon));
}

fn hooks() -> Option<(fn(&str), fn())> {
    *HOOKS.lock().unwrap_or_else(|e| e.into_inner())
}

/// BrowserCraft gave a page that did not answer a new page process.
pub fn recovered() {
    if active() && HANG.load(Ordering::SeqCst) == 2 && RECOVERED_MS.load(Ordering::SeqCst) == 0 {
        RECOVERED_MS.store(now().max(1), Ordering::SeqCst);
    }
}

/// The result file when started with --self-test (and the page to open then).
pub fn from_args() -> Option<std::path::PathBuf> {
    let args: Vec<String> = std::env::args().collect();
    let i = args.iter().position(|a| a == "--self-test")?;
    let out = std::path::PathBuf::from(args.get(i + 1).cloned().unwrap_or_else(|| "browsercraft-selftest.txt".into()));
    let _ = std::fs::remove_file(&out);
    ON.store(true, Ordering::SeqCst);
    *OUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(out);
    // Nothing happened in time: fail (and don't hang the test run).
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(90));
        if !DONE.load(Ordering::SeqCst) {
            write(&format!(
                "fail: timeout (bar ready: {}, page loaded: {}, hung page opened: {}, reload pressed: {}, new page process: {}, last load: {})",
                BAR_MS.load(Ordering::SeqCst) > 0,
                PAGE_MS.load(Ordering::SeqCst) > 0,
                HANG.load(Ordering::SeqCst) >= 1,
                RELOAD_MS.load(Ordering::SeqCst) > 0,
                RECOVERED_MS.load(Ordering::SeqCst) > 0,
                LAST.lock().unwrap_or_else(|e| e.into_inner()).clone()
            ));
            std::process::exit(2);
        }
    });
    OUT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn active() -> bool {
    ON.load(Ordering::SeqCst)
}

fn write(text: &str) {
    if let Some(p) = OUT.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        let _ = std::fs::write(p, format!("{text}\n"));
    }
}

fn now() -> u64 {
    crate::util::since_start_ms() as u64
}

/// The bar (ui.html) said it is ready.
pub fn bar_ready() {
    if active() && BAR_MS.load(Ordering::SeqCst) == 0 {
        BAR_MS.store(now().max(1), Ordering::SeqCst);
    }
}

/// A page finished loading. Returns true when the test is complete (the
/// caller then closes BrowserCraft).
pub fn page_loaded(ok: bool, url: &str) -> bool {
    if !active() || DONE.load(Ordering::SeqCst) {
        return false;
    }
    let phase = HANG.load(Ordering::SeqCst);
    if phase > 0 {
        *LAST.lock().unwrap_or_else(|e| e.into_inner()) = format!("{} {}", if ok { "loaded" } else { "not loaded" }, url.chars().take(80).collect::<String>());
    }
    match phase {
        0 => {
            if !ok {
                write(&format!("fail: the page did not load ({url})"));
                DONE.store(true, Ordering::SeqCst);
                return true;
            }
            if PAGE_MS.load(Ordering::SeqCst) == 0 {
                PAGE_MS.store(now().max(1), Ordering::SeqCst);
            }
            finish_if_ready()
        }
        // A view that was closed may still say its load ended (not ok): not a result.
        _ if !ok => false,
        1 => {
            // The hung page is shown (its script hangs in a second): press Reload.
            HANG.store(2, Ordering::SeqCst);
            if let Some((_, reload_soon)) = hooks() {
                RELOAD_MS.store(now().max(1), Ordering::SeqCst);
                reload_soon();
            }
            false
        }
        _ => {
            if RECOVERED_MS.load(Ordering::SeqCst) == 0 {
                // Reloaded before the page hung (a slow machine): press Reload again.
                if let Some((_, reload_soon)) = hooks() {
                    reload_soon();
                }
                return false;
            }
            DONE.store(true, Ordering::SeqCst);
            write(&format!(
                "ok\nbar ready: {} ms\npage loaded: {} ms\nhung page opened: {} ms\nnew page process: {} ms after Reload\nloaded again: {} ms\nversion: {}",
                BAR_MS.load(Ordering::SeqCst),
                PAGE_MS.load(Ordering::SeqCst),
                HANG_MS.load(Ordering::SeqCst),
                RECOVERED_MS.load(Ordering::SeqCst).saturating_sub(RELOAD_MS.load(Ordering::SeqCst) + 2500),
                now(),
                env!("CARGO_PKG_VERSION")
            ));
            true
        }
    }
}

/// Bar and first page are ready (in either order): open the hung page, or
/// (no hooks) write the result. Returns true when the test is complete.
pub fn finish_if_ready() -> bool {
    let (bar, page) = (BAR_MS.load(Ordering::SeqCst), PAGE_MS.load(Ordering::SeqCst));
    if !active() || bar == 0 || page == 0 || DONE.load(Ordering::SeqCst) {
        return false;
    }
    if let Some((open, _)) = hooks() {
        if HANG.swap(1, Ordering::SeqCst) == 0 {
            HANG_MS.store(now().max(1), Ordering::SeqCst);
            open(HANG_URL);
        }
        return false;
    }
    if DONE.swap(true, Ordering::SeqCst) {
        return false;
    }
    write(&format!("ok\nbar ready: {bar} ms\npage loaded: {page} ms\nversion: {}", env!("CARGO_PKG_VERSION")));
    true
}
