// "Make BrowserCraft the default browser".
// Windows does not let programs make themselves the default browser. So BrowserCraft
// registers itself as a browser for the current user (HKCU, no admin rights),
// then opens Windows Settings -> Default apps, where you pick BrowserCraft.
// On start, a themed popup asks once (until "Don't ask again" or it is default).
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows::core::{HSTRING, PCWSTR};

use crate::popup::{self, Item};
use crate::{app, scripts, settings, util};

// The file-type ID keeps its old name (from when BrowserCraft was Suppa
// Browser), so Windows keeps BrowserCraft as the default browser after the rename.
const PROG_ID: &str = "SuppaHTML";
/// Suppa Browser's own entries (before 0.15).
const OLD_APP_KEY: &str = r"Software\Clients\StartMenuInternet\Suppa";
const APP_KEY: &str = r"Software\Clients\StartMenuInternet\BrowserCraft";

fn set_str(path: &str, name: Option<&str>, value: &str) -> bool {
    unsafe {
        let mut key = HKEY::default();
        let r = RegCreateKeyW(HKEY_CURRENT_USER, &HSTRING::from(path), &mut key);
        if r.is_err() {
            return false;
        }
        let data: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
        let bytes = std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2);
        let name_h = name.map(HSTRING::from);
        let name_p = name_h.as_ref().map(|h| PCWSTR(h.as_ptr())).unwrap_or(PCWSTR::null());
        let ok = RegSetValueExW(key, name_p, None, REG_SZ, Some(bytes)).is_ok();
        let _ = RegCloseKey(key);
        ok
    }
}

fn get_str(path: &str, name: &str) -> Option<String> {
    unsafe {
        let mut buf = vec![0u16; 260];
        let mut size = (buf.len() * 2) as u32;
        let r = RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(path),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        );
        if r.is_err() {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

/// True when Windows really opens https links with BrowserCraft. Asked the
/// way Windows itself decides (AssocQueryString): the UserChoice value alone
/// can still name BrowserCraft after Windows stopped honouring it (it checks
/// that choice with a hash, and resets it to "Choose a default" when it fails).
pub fn is_default() -> bool {
    use windows::Win32::UI::Shell::{ASSOCF_IS_PROTOCOL, ASSOCSTR_PROGID, AssocQueryStringW};
    let mut buf = [0u16; 256];
    let mut len = buf.len() as u32;
    let r = unsafe {
        AssocQueryStringW(ASSOCF_IS_PROTOCOL, ASSOCSTR_PROGID, &HSTRING::from("https"), &HSTRING::from("open"), Some(windows::core::PWSTR(buf.as_mut_ptr())), &mut len)
    };
    if r.is_err() {
        return false;
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n]).eq_ignore_ascii_case(PROG_ID)
}

/// Registers BrowserCraft as a browser for this user (links, .htm/.html files).
fn register() -> bool {
    let exe = scripts::exe_path().display().to_string();
    let open = format!("\"{exe}\" \"%1\"");
    let icon = format!("{exe},0");
    let caps = format!(r"{APP_KEY}\Capabilities");
    let mut ok = true;
    ok &= set_str(&format!(r"Software\Classes\{PROG_ID}"), None, "BrowserCraft HTML Document");
    ok &= set_str(&format!(r"Software\Classes\{PROG_ID}\DefaultIcon"), None, &icon);
    ok &= set_str(&format!(r"Software\Classes\{PROG_ID}\shell\open\command"), None, &open);
    // Name and icon in Windows' "How do you want to open this?" list.
    ok &= set_str(&format!(r"Software\Classes\{PROG_ID}\Application"), Some("ApplicationName"), "BrowserCraft");
    ok &= set_str(&format!(r"Software\Classes\{PROG_ID}\Application"), Some("ApplicationIcon"), &icon);
    ok &= set_str(&format!(r"Software\Classes\{PROG_ID}\Application"), Some("ApplicationDescription"), "Tiny, fast, private web browser");
    ok &= set_str(&format!(r"Software\Classes\{PROG_ID}\Application"), Some("ApplicationCompany"), "Un1que0ff");
    ok &= set_str(APP_KEY, None, "BrowserCraft");
    ok &= set_str(&format!(r"{APP_KEY}\DefaultIcon"), None, &icon);
    ok &= set_str(&format!(r"{APP_KEY}\shell\open\command"), None, &format!("\"{exe}\""));
    ok &= set_str(&caps, Some("ApplicationName"), "BrowserCraft");
    ok &= set_str(&caps, Some("ApplicationDescription"), "BrowserCraft - small, fast, with a built-in ad blocker");
    ok &= set_str(&caps, Some("ApplicationIcon"), &icon);
    ok &= set_str(&format!(r"{caps}\StartMenu"), Some("StartMenuInternet"), "BrowserCraft");
    for proto in ["http", "https"] {
        ok &= set_str(&format!(r"{caps}\URLAssociations"), Some(proto), PROG_ID);
    }
    for ext in [".htm", ".html", ".xhtml", ".svg"] {
        ok &= set_str(&format!(r"{caps}\FileAssociations"), Some(ext), PROG_ID);
    }
    ok &= set_str(r"Software\RegisteredApplications", Some("BrowserCraft"), &caps);
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
    ok
}

/// On start: BrowserCraft is offered as a browser in Windows ("How do you want
/// to open this?", Default apps), like other browsers do when installed. Only
/// written when missing or pointing to another copy (a moved or updated
/// BrowserCraft); it does not change your default browser.
pub fn ensure_registered() {
    let exe = scripts::exe_path().display().to_string();
    let want = format!("\"{exe}\" \"%1\"");
    let have = get_str(&format!(r"Software\Classes\{PROG_ID}\shell\open\command"), "");
    let listed = get_str(r"Software\RegisteredApplications", "BrowserCraft").is_some();
    let named = get_str(&format!(r"Software\Classes\{PROG_ID}\Application"), "ApplicationName").is_some();
    if have.as_deref() == Some(want.as_str()) && listed && named {
        return;
    }
    if register() {
        util::log("registered as a browser with Windows (offered in \"Open with\" and Default apps)");
    }
}

/// Registers BrowserCraft and opens Windows' Default apps page.
pub fn make_default() {
    if !register() {
        util::info(app::hwnd(), "Could not register BrowserCraft as a browser");
        return;
    }
    util::log("registered as a browser; opening Default apps");
    // Windows 11 opens BrowserCraft's own page; Windows 10 opens Default apps.
    util::open_in_explorer(std::path::Path::new("ms-settings:defaultapps?registeredAppUser=BrowserCraft"));
    util::info(
        app::hwnd(),
        "Windows Settings is open.\n\nUnder \"Web browser\", click the current browser and choose BrowserCraft.",
    );
}

/// On start: ask once with a themed popup, unless BrowserCraft already is the default.
pub fn maybe_ask(anchor: windows::Win32::Foundation::POINT) {
    let ask = app::with(|s| s.settings.ask_default).unwrap_or(false);
    if !ask || is_default() {
        return;
    }
    let items = vec![
        Item::new(0, "BrowserCraft is not your default browser").enabled(false),
        Item::sep(),
        Item::new(1, "Make BrowserCraft the default browser").hot(true),
        Item::new(2, "Not now"),
        Item::new(3, "Don't ask again"),
    ];
    popup::show("default", items, anchor, true, |pick| match pick {
        Some(1) => make_default(),
        Some(3) => {
            app::with(|s| {
                s.settings.ask_default = false;
                settings::save(&s.settings);
            });
        }
        _ => {}
    });
}

/// On start: Suppa Browser (the old name) was registered as a browser, from
/// another folder: the registration now points to BrowserCraft, under its own
/// name, and the old entries go. If it was your default browser, it stays so.
pub fn migrate_old_registration() {
    let had_old = unsafe {
        let mut key = HKEY::default();
        let r = RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(OLD_APP_KEY), None, KEY_READ, &mut key);
        if r.is_ok() {
            let _ = RegCloseKey(key);
        }
        r.is_ok()
    };
    if !had_old {
        return;
    }
    if register() {
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(OLD_APP_KEY));
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(r"Software\RegisteredApplications"), &HSTRING::from("Suppa"));
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
        }
        util::log("browser registration moved from Suppa Browser to BrowserCraft");
    }
}
