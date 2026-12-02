// Windows notifications (Settings -> Privacy -> Notifications, on by default):
//  * websites' notifications (the Notifications API) are shown as Windows
//    notifications; with the setting off websites can't ask for them at all;
//  * BrowserCraft's own: a download or saved video finished while BrowserCraft is not in front.
// Shown through a BrowserCraft icon in the notification area that is there only while
// a notification shows; clicking the notification brings BrowserCraft back (to the
// tab that sent it, or the downloads).
use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::app::{self, *};

/// Click on a notification: what to do.
#[derive(Clone)]
pub enum Click {
    Downloads,
    Tab(u32),
    Nothing,
}

thread_local! {
    static PENDING: RefCell<Click> = const { RefCell::new(Click::Nothing) };
}

const ICON_ID: u32 = 1;
pub const TIMER_TRAY: usize = 20;

fn copy(dst: &mut [u16], s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(dst.len() - 1).collect();
    dst[..w.len()].copy_from_slice(&w);
    dst[w.len()] = 0;
}

pub fn enabled() -> bool {
    app::with(|s| s.settings.notifications).unwrap_or(true)
}

/// Shows a Windows notification (UI thread).
pub fn show(title: &str, text: &str, click: Click) {
    if !enabled() {
        return;
    }
    let hwnd = app::hwnd();
    PENDING.with(|p| *p.borrow_mut() = click);
    unsafe {
        let hinst = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default();
        let id = if crate::ui::windows_system_light() { 2usize } else { 1 };
        let icon = LoadImageW(
            Some(hinst.into()),
            windows::core::PCWSTR(id as *const u16),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        )
        .map(|h| HICON(h.0))
        .unwrap_or_default();
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: ICON_ID,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE | NIF_INFO,
            uCallbackMessage: WM_APP_TRAY,
            hIcon: icon,
            dwInfoFlags: NIIF_INFO,
            ..Default::default()
        };
        copy(&mut nid.szTip, "BrowserCraft");
        copy(&mut nid.szInfoTitle, title);
        copy(&mut nid.szInfo, if text.is_empty() { " " } else { text });
        // Added once; later notifications change it.
        if !Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool() {
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);
            nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &nid);
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
        // The icon goes away again once the notification has had its time.
        SetTimer(Some(hwnd), TIMER_TRAY, 12_000, None);
    }
}

/// TIMER_TRAY / closing: no icon left behind.
pub fn remove() {
    unsafe {
        let hwnd = app::hwnd();
        let _ = KillTimer(Some(hwnd), TIMER_TRAY);
        let nid = NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: ICON_ID, ..Default::default() };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

/// WM_APP_TRAY: the notification (or the icon) was clicked.
pub fn on_tray(_wp: WPARAM, lp: LPARAM) {
    let ev = (lp.0 & 0xFFFF) as u32;
    if ev != NIN_BALLOONUSERCLICK && ev != WM_LBUTTONUP && ev != NIN_SELECT {
        return;
    }
    let hwnd: HWND = app::hwnd();
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
    match PENDING.with(|p| p.replace(Click::Nothing)) {
        Click::Downloads => crate::downloads::open_page(),
        Click::Tab(id) => {
            if let Some(i) = app::with(|s| s.tab_index(id)).flatten() {
                crate::tabs::activate(i);
            }
        }
        Click::Nothing => {}
    }
    remove();
}

/// BrowserCraft is the window in front (then its own notifications aren't needed).
pub fn in_front() -> bool {
    unsafe { GetForegroundWindow() == app::hwnd() }
}
