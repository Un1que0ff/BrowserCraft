// `BrowserCraft.exe --self-test <result file>` (automated tests, CI): BrowserCraft
// starts normally, waits until its bar (the interface) is ready and a page
// has loaded in the engine, writes "ok" and the times to the result file and
// closes. If that doesn't happen within 90 seconds it writes "fail: ..." and
// exits with code 2. Use BROWSERCRAFT_DATA_DIR=<empty folder> for a fresh profile.
// The same file is used by the Linux version.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

static ON: AtomicBool = AtomicBool::new(false);
static BAR_MS: AtomicU64 = AtomicU64::new(0);
static PAGE_MS: AtomicU64 = AtomicU64::new(0);
static DONE: AtomicBool = AtomicBool::new(false);
static OUT: Mutex<Option<std::path::PathBuf>> = Mutex::new(None);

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
                "fail: timeout (bar ready: {}, page loaded: {})",
                BAR_MS.load(Ordering::SeqCst) > 0,
                PAGE_MS.load(Ordering::SeqCst) > 0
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

/// Both happened (in either order): write the result.
pub fn finish_if_ready() -> bool {
    let (bar, page) = (BAR_MS.load(Ordering::SeqCst), PAGE_MS.load(Ordering::SeqCst));
    if !active() || bar == 0 || page == 0 || DONE.swap(true, Ordering::SeqCst) {
        return false;
    }
    write(&format!("ok\nbar ready: {bar} ms\npage loaded: {page} ms\nversion: {}", env!("CARGO_PKG_VERSION")));
    true
}
