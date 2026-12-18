// Small helpers: wide strings, data folders, URL handling, downloads.
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{MESSAGEBOX_STYLE, MessageBoxW, PostMessageW, SW_SHOWNORMAL};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

pub fn take_pwstr(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    webview2_com::take_pwstr(p)
}

/// %LOCALAPPDATA%\BrowserCraft (created on demand).
/// BrowserCraft was called Suppa Browser before 0.15: the first time, its
/// folder (SuppaBrowser) is moved here, and a junction is left at the old
/// place, so paths saved inside (extensions, the engine's profile) keep working.
pub fn data_dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        // Tests (CI): a separate, throwaway profile.
        if let Some(d) = std::env::var_os("BROWSERCRAFT_DATA_DIR").map(PathBuf::from).filter(|d| d.is_absolute()) {
            let _ = std::fs::create_dir_all(&d);
            return d;
        }
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let dir = migrate_old_dir(&base.join("SuppaBrowser"), &base.join("BrowserCraft"));
        let _ = std::fs::create_dir_all(&dir);
        dir
    })
    .clone()
}

/// Moves the old data folder to its new name and links the old name to it.
/// Returns the folder to use (the old one if it could not be moved now, e.g.
/// while the old program still runs).
pub fn migrate_old_dir(old: &Path, new: &Path) -> PathBuf {
    let is_link = std::fs::symlink_metadata(old).map(|m| m.file_type().is_symlink() || m.file_type().is_dir() && is_junction(old)).unwrap_or(false);
    if new.exists() || !old.is_dir() || is_link {
        return new.to_path_buf();
    }
    if std::fs::rename(old, new).is_err() {
        return old.to_path_buf();
    }
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("cmd")
        .arg("/c")
        .arg("mklink")
        .arg("/J")
        .arg(old)
        .arg(new)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output();
    let _ = std::fs::write(new.join("renamed-from-suppa.txt"), old.display().to_string());
    new.to_path_buf()
}

/// A directory junction (what `mklink /J` makes): a reparse point.
fn is_junction(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    std::fs::symlink_metadata(p).map(|m| m.file_attributes() & 0x400 != 0).unwrap_or(false)
}

pub fn sub_dir(name: &str) -> PathBuf {
    let d = data_dir().join(name);
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn message_box(hwnd: HWND, text: &str, style: MESSAGEBOX_STYLE) -> i32 {
    unsafe { MessageBoxW(Some(hwnd), &HSTRING::from(text), w!("BrowserCraft"), style).0 }
}

/// A message in the browser's own themed dialog (first line = title).
/// (`message_box` is kept only for when the browser engine itself failed.)
pub fn info(_hwnd: HWND, text: &str) {
    crate::popup::message(text);
}

pub fn post(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) {
    unsafe {
        let _ = PostMessageW(Some(hwnd), msg, WPARAM(wparam), LPARAM(lparam));
    }
}

pub fn open_in_explorer(path: &Path) {
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(path.as_os_str()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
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
    let host = if host.starts_with('[') {
        host
    } else {
        host.split(':').next().unwrap_or(host)
    };
    host.to_ascii_lowercase()
}

pub fn is_web_url(url: &str) -> bool {
    let l = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://") || l.starts_with("ws://") || l.starts_with("wss://")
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
/// gets https://, anything else becomes a search.
/// Windows "Save as" dialog. Returns the chosen path.
pub fn save_dialog(title: &str, default_name: &str, type_name: &str, pattern: &str) -> Option<std::path::PathBuf> {
    file_dialog(true, title, default_name, type_name, pattern)
}

/// Windows "Open" dialog. Returns the chosen file.
pub fn open_dialog(title: &str, type_name: &str, pattern: &str) -> Option<std::path::PathBuf> {
    file_dialog(false, title, "", type_name, pattern)
}

fn file_dialog(save: bool, title: &str, default_name: &str, type_name: &str, pattern: &str) -> Option<std::path::PathBuf> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FileOpenDialog, FileSaveDialog, IFileDialog, SIGDN_FILESYSPATH};
    use windows::core::{HSTRING, Interface, PCWSTR};
    unsafe {
        let dlg: IFileDialog = if save {
            CoCreateInstance::<_, windows::Win32::UI::Shell::IFileSaveDialog>(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?.cast().ok()?
        } else {
            CoCreateInstance::<_, windows::Win32::UI::Shell::IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?.cast().ok()?
        };
        let (n, p) = (HSTRING::from(type_name), HSTRING::from(pattern));
        let spec = [COMDLG_FILTERSPEC { pszName: PCWSTR(n.as_ptr()), pszSpec: PCWSTR(p.as_ptr()) }];
        let _ = dlg.SetFileTypes(&spec);
        let _ = dlg.SetTitle(&HSTRING::from(title));
        if !default_name.is_empty() {
            let _ = dlg.SetFileName(&HSTRING::from(default_name));
        }
        if let Some(ext) = pattern.strip_prefix("*.") {
            let _ = dlg.SetDefaultExtension(&HSTRING::from(ext));
        }
        dlg.Show(Some(crate::app::hwnd())).ok()?;
        let item = dlg.GetResult().ok()?;
        let path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as *const _));
        s.map(std::path::PathBuf::from)
    }
}

/// Milliseconds since BrowserCraft started (for the startup timing lines in the log).
pub fn since_start_ms() -> u128 {
    START.get_or_init(std::time::Instant::now).elapsed().as_millis()
}
static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Call first thing in main().
pub fn mark_start() {
    let _ = START.get_or_init(std::time::Instant::now);
}

pub fn normalize_input(input: &str, search_base: &str) -> String {
    let t = input.trim();
    if t.is_empty() {
        return String::new();
    }
    // A file on disk (e.g. an .html file opened from Explorer).
    if t.len() > 2 && t.as_bytes()[1] == b':' && std::path::Path::new(t.trim_matches('"')).exists() {
        return format!("file:///{}", t.trim_matches('"').replace('\\', "/").replace(' ', "%20"));
    }
    let lower = t.to_ascii_lowercase();
    let has_scheme = ["http://", "https://", "file://", "about:", "edge://", "chrome://", "chrome-extension://", "view-source:", "data:"]
        .iter()
        .any(|p| lower.starts_with(p));
    if has_scheme {
        return t.to_string();
    }
    if lower.starts_with("localhost") || lower.starts_with("127.0.0.1") {
        return format!("http://{t}");
    }
    // Windows paths
    if t.len() > 2 && t.as_bytes()[1] == b':' && (t.as_bytes()[2] == b'\\' || t.as_bytes()[2] == b'/') {
        return format!("file:///{}", t.replace('\\', "/"));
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

/// Blocking HTTP(S) download using Windows' built-in urlmon (no extra
/// dependencies). Call from a background thread only.
pub fn download(url: &str, dest: &Path) -> Result<(), String> {
    use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;
    let tmp = dest.with_extension("part");
    let _ = std::fs::remove_file(&tmp);
    unsafe {
        URLDownloadToFileW(None, &HSTRING::from(url), &HSTRING::from(tmp.as_os_str()), 0, None)
            .map_err(|e| format!("download failed: {url}: {e}"))?;
    }
    let len = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if len == 0 {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("download returned no data: {url}"));
    }
    let _ = std::fs::remove_file(dest);
    std::fs::rename(&tmp, dest).map_err(|e| e.to_string())
}

/// A small text page (up to 4 MB), asked for with this User-Agent and extra
/// header lines ("Name: value\r\n..."). Windows' own cookies are not sent.
pub fn get_text(url: &str, user_agent: &str, headers: &str) -> Result<String, String> {
    get_bytes(url, user_agent, headers, 4 << 20).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// A small file (up to `max` bytes, Err when bigger) with this User-Agent and
/// extra header lines. Any thread.
pub fn get_bytes(url: &str, user_agent: &str, headers: &str, max: usize) -> Result<Vec<u8>, String> {
    use windows::Win32::Networking::WinInet::*;
    struct H(*mut core::ffi::c_void);
    impl Drop for H {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let _ = InternetCloseHandle(self.0);
                }
            }
        }
    }
    unsafe {
        let ua = if user_agent.is_empty() { "BrowserCraft" } else { user_agent };
        let net = H(InternetOpenW(&HSTRING::from(ua), INTERNET_OPEN_TYPE_PRECONFIG.0, None, None, 0));
        if net.0.is_null() {
            return Err("no internet access".into());
        }
        let h: Vec<u16> = headers.encode_utf16().collect();
        let flags = INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_NO_COOKIES;
        let req = H(InternetOpenUrlW(net.0, &HSTRING::from(url), if h.is_empty() { None } else { Some(&h) }, flags, None));
        if req.0.is_null() {
            return Err(format!("could not connect: {}", windows::core::Error::from_thread()));
        }
        let mut code = 0u32;
        let mut len = 4u32;
        if HttpQueryInfoW(req.0, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER, Some(&mut code as *mut u32 as *mut _), &mut len, None).is_ok()
            && code >= 400
        {
            return Err(format!("{url}: the server answered {code}"));
        }
        let mut out = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut n = 0u32;
            if InternetReadFile(req.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n).is_err() {
                return Err(format!("{url}: the download broke off"));
            }
            if n == 0 {
                break;
            }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > max {
                return Err(format!("{url}: bigger than {max} bytes"));
            }
        }
        Ok(out)
    }
}

/// Appends a line to %LOCALAPPDATA%\BrowserCraft\browsercraft.log (for troubleshooting).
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

/// Puts text on the Windows clipboard.
pub fn set_clipboard(text: &str) -> bool {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::*;
    use windows::Win32::System::Memory::*;
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        if OpenClipboard(Some(crate::app::hwnd())).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let ok = (|| {
            let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2).ok()?;
            let p = GlobalLock(mem) as *mut u16;
            if p.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
            let _ = GlobalUnlock(mem);
            SetClipboardData(13 /* CF_UNICODETEXT */, Some(HANDLE(mem.0))).ok()
        })()
        .is_some();
        let _ = CloseClipboard();
        ok
    }
}

/// Opens Explorer with the file selected.
pub fn show_in_folder(path: &str) {
    if !Path::new(path).exists() {
        if let Some(dir) = Path::new(path).parent() {
            open_in_explorer(dir);
        }
        return;
    }
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("explorer.exe"),
            &HSTRING::from(format!("/select,\"{path}\"")),
            None,
            windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
        );
    }
}

/// "%20" -> " " (invalid sequences stay as they are).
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

/// HTTP(S) download with progress (WinINet; Windows' proxy settings apply).
/// `progress(got, total)` is called as data arrives (total 0 = unknown size);
/// it returns false to stop (the partial file is removed). Writes to
/// "<dest>.part" first, then renames. Call from a background thread only.
pub fn download_progress(url: &str, dest: &Path, progress: &mut dyn FnMut(u64, u64) -> bool) -> Result<(), String> {
    use std::io::Write;
    use windows::Win32::Networking::WinInet::*;
    struct H(*mut core::ffi::c_void);
    impl Drop for H {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let _ = InternetCloseHandle(self.0);
                }
            }
        }
    }
    let tmp = dest.with_extension("part");
    let _ = std::fs::remove_file(&tmp);
    unsafe {
        let net = H(InternetOpenW(&HSTRING::from("BrowserCraft"), INTERNET_OPEN_TYPE_PRECONFIG.0, None, None, 0));
        if net.0.is_null() {
            return Err("no internet access".into());
        }
        let req = H(InternetOpenUrlW(net.0, &HSTRING::from(url), None, INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE, None));
        if req.0.is_null() {
            return Err(format!("could not connect: {}", windows::core::Error::from_thread()));
        }
        let mut code = 0u32;
        let mut len = 4u32;
        if HttpQueryInfoW(req.0, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER, Some(&mut code as *mut u32 as *mut _), &mut len, None).is_ok()
            && code >= 400
        {
            return Err(format!("the server answered {code}"));
        }
        let mut total = 0u64;
        let mut len = 8u32;
        let _ = HttpQueryInfoW(req.0, HTTP_QUERY_CONTENT_LENGTH | HTTP_QUERY_FLAG_NUMBER64, Some(&mut total as *mut u64 as *mut _), &mut len, None);
        let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; 256 * 1024];
        let mut got = 0u64;
        let mut last = std::time::Instant::now();
        if !progress(0, total) {
            drop(file);
            let _ = std::fs::remove_file(&tmp);
            return Err("cancelled".into());
        }
        loop {
            let mut n = 0u32;
            if InternetReadFile(req.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n).is_err() {
                drop(file);
                let _ = std::fs::remove_file(&tmp);
                return Err("the download broke off".into());
            }
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n as usize]).map_err(|e| e.to_string())?;
            got += n as u64;
            // Progress at most ~8 times a second.
            if last.elapsed().as_millis() >= 120 {
                last = std::time::Instant::now();
                if !progress(got, total) {
                    drop(file);
                    let _ = std::fs::remove_file(&tmp);
                    return Err("cancelled".into());
                }
            }
        }
        drop(file);
        if got == 0 {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("download returned no data: {url}"));
        }
        progress(got, total.max(got));
    }
    let _ = std::fs::remove_file(dest);
    std::fs::rename(&tmp, dest).map_err(|e| e.to_string())
}
