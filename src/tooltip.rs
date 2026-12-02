// Tooltips in BrowserCraft's theme (tabs, toolbar buttons): a small window that never
// takes focus or clicks, drawn in the theme's panel / text / border colours
// with the interface's corner roundness. The bar (ui.js) asks for it instead of
// showing the browser's own (white) tooltips.
use std::cell::RefCell;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, w};

use crate::{app, ui};

thread_local! {
    static TIP: RefCell<(HWND, Vec<u16>)> = const { RefCell::new((HWND(std::ptr::null_mut()), Vec::new())) };
}

fn colors() -> (COLORREF, COLORREF, COLORREF) {
    app::with(|s| {
        (ui::palette_color(&s.settings, "panel"), ui::palette_color(&s.settings, "fg"), ui::palette_color(&s.settings, "border"))
    })
    .unwrap_or((COLORREF(0x1f1f1f), COLORREF(0xececec), COLORREF(0x383838)))
}

fn font(dpi: u32) -> HFONT {
    let (face, size) = app::with(|s| (s.settings.ui_font.clone(), s.settings.text_size)).unwrap_or_default();
    let face = if face.is_empty() { "Segoe UI".to_string() } else { face };
    let pt = 9.0 * size.max(50) as f64 / 100.0 * app::with(|s| ui::zoom(s)).unwrap_or(1.0);
    unsafe {
        CreateFontW(
            -((pt * dpi as f64 / 72.0).round() as i32),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            &HSTRING::from(face),
        )
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_NCHITTEST => LRESULT(-1), // HTTRANSPARENT: clicks go through
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                let mut rc = RECT::default();
                let _ = GetClientRect(h, &mut rc);
                let (bg, fg, border) = colors();
                let br = CreateSolidBrush(bg);
                FillRect(dc, &rc, br);
                let _ = DeleteObject(br.into());
                // outline (the window itself is cut to the rounded shape)
                let pen = CreatePen(PS_SOLID, 1, border);
                let old_pen = SelectObject(dc, pen.into());
                let old_br = SelectObject(dc, GetStockObject(NULL_BRUSH));
                let r = corner(h);
                let _ = RoundRect(dc, 0, 0, rc.right, rc.bottom, r, r);
                SelectObject(dc, old_pen);
                SelectObject(dc, old_br);
                let _ = DeleteObject(pen.into());
                let dpi = windows::Win32::UI::HiDpi::GetDpiForWindow(h).max(96);
                let f = font(dpi);
                let old_f = SelectObject(dc, f.into());
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, fg);
                let pad = ui::sc(8, dpi);
                let mut tr = RECT { left: pad, top: ui::sc(5, dpi), right: rc.right - pad, bottom: rc.bottom - ui::sc(5, dpi) };
                TIP.with(|t| {
                    let mut text = t.borrow().1.clone();
                    let _ = DrawTextW(dc, &mut text, &mut tr, DT_LEFT | DT_WORDBREAK | DT_NOPREFIX);
                });
                SelectObject(dc, old_f);
                let _ = DeleteObject(f.into());
                let _ = EndPaint(h, &ps);
                LRESULT(0)
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

/// Corner diameter in px (the interface roundness, smaller for a tooltip).
fn corner(h: HWND) -> i32 {
    let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(h).max(96) };
    let r = app::with(|s| s.settings.radius).unwrap_or(10).clamp(0, 12);
    ui::sc(r, dpi)
}

fn window() -> HWND {
    let h = TIP.with(|t| t.borrow().0);
    if !h.is_invalid() {
        return h;
    }
    unsafe {
        let hinst = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hinst.into(), lpszClassName: w!("SuppaTip"), ..Default::default() };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TRANSPARENT,
            w!("SuppaTip"),
            w!(""),
            WS_POPUP,
            0,
            0,
            10,
            10,
            Some(app::hwnd()),
            None,
            Some(hinst.into()),
            None,
        )
        .unwrap_or_default();
        TIP.with(|t| t.borrow_mut().0 = h);
        h
    }
}

/// Shows `text` with its top-left corner near `at` (screen px), kept on the monitor.
pub fn show(text: &str, at: POINT) {
    let text = text.trim();
    if text.is_empty() {
        hide();
        return;
    }
    let h = window();
    if h.is_invalid() {
        return;
    }
    let wide: Vec<u16> = text.encode_utf16().collect();
    TIP.with(|t| t.borrow_mut().1 = wide.clone());
    unsafe {
        let dpi = windows::Win32::UI::HiDpi::GetDpiForWindow(app::hwnd()).max(96);
        // Measure the text (wrapped at ~360 px).
        let dc = GetDC(Some(h));
        let f = font(dpi);
        let old = SelectObject(dc, f.into());
        let max_w = ui::sc(360, dpi);
        let mut r = RECT { left: 0, top: 0, right: max_w, bottom: 0 };
        let mut t = wide.clone();
        let _ = DrawTextW(dc, &mut t, &mut r, DT_LEFT | DT_WORDBREAK | DT_NOPREFIX | DT_CALCRECT);
        SelectObject(dc, old);
        let _ = DeleteObject(f.into());
        ReleaseDC(Some(h), dc);
        let w = r.right + ui::sc(16, dpi) + 2;
        let ht = r.bottom + ui::sc(10, dpi) + 2;
        let mon = windows::Win32::Graphics::Gdi::MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        let wa = mi.rcWork;
        let x = at.x.clamp(wa.left, (wa.right - w).max(wa.left));
        let y = if at.y + ht > wa.bottom { at.y - ht - ui::sc(30, dpi) } else { at.y };
        let c = corner(h);
        let rgn = CreateRoundRectRgn(0, 0, w + 1, ht + 1, c, c);
        SetWindowRgn(h, Some(rgn), true);
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, w, ht, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(h), None, true);
    }
}

pub fn hide() {
    let h = TIP.with(|t| t.borrow().0);
    if !h.is_invalid() {
        unsafe {
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}
