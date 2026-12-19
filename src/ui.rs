// Top bar host. The bar itself is HTML/CSS/JS from the scripts folder
// (scripts\ui.html), shown in a small WebView above the page. This file:
//   * creates that WebView and passes messages to/from it,
//   * lays out the bar and the page, paints the rounded frame around the page,
//   * applies dark/light mode to the title bar and menus.
use std::cell::Cell;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, Interface, PCSTR, PWSTR, w};

use crate::app::{self, *};
use crate::{newtab, scripts, settings, tabs, util};

/// Room the bar rows take at each window edge, in window px: (top, bottom, left, right).
/// Each row (tabs, address bar, saved tabs) can be at any edge (Settings -> Layout);
/// rows at the top/bottom are stacked, rows at the left/right share one column.
pub fn edges(s: &app::State) -> (i32, i32, i32, i32) {
    if s.fullscreen.is_some() {
        return (0, 0, 0, 0);
    }
    let st = &s.settings;
    let (mut t, mut b, mut l, mut r) = (0, 0, false, false);
    for (row, h) in [("tabs", st.row_tabs), ("nav", st.row_nav), ("saved", st.row_saved)] {
        if row == "saved" && !st.show_saved {
            continue;
        }
        match st.row_pos(row) {
            "bottom" => b += h,
            "left" => l = true,
            "right" => r = true,
            _ => t += h,
        }
    }
    let side = if l || r { scaled(st.side_width, s) } else { 0 };
    (scaled(t, s), scaled(b, s), if l { side } else { 0 }, if r { side } else { 0 })
}

/// No row at the top: the window buttons float over the page (see winbtn.rs).
pub fn floating_buttons(s: &app::State) -> bool {
    s.fullscreen.is_none() && edges(s).0 == 0
}

pub struct Ui {
    pub controller: Option<ICoreWebView2Controller>,
    pub webview: Option<ICoreWebView2>,
    pub ready: bool,
    pub dark: bool,
    pub bg: COLORREF,
    pub border: COLORREF,
    pub update_available: bool,
    /// Current accent colour as shown by the bar (menus use it too).
    pub accent: String,
    /// Pixel shift (pixel_shift.rs): where text and icons are now (CSS px) and the step.
    pub shift: (i32, i32),
    pub shift_step: u64,
}

impl Ui {
    pub fn new(dark: bool) -> Self {
        let (bg, border) = default_colors(dark);
        Ui { controller: None, webview: None, ready: false, dark, bg, border, update_available: false, accent: "#b07cff".into(), shift: (0, 0), shift_step: 0 }
    }
    pub fn with_colors(self, bg: COLORREF, border: COLORREF) -> Self {
        Ui { bg, border, ..self }
    }
}

fn default_colors(dark: bool) -> (COLORREF, COLORREF) {
    if dark { (rgb(0x16, 0x16, 0x16), rgb(0x38, 0x38, 0x38)) } else { (rgb(0xf2, 0xf2, 0xf2), rgb(0xd0, 0xd0, 0xd0)) }
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

fn parse_hex(s: &str) -> Option<COLORREF> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

pub fn sc(v: i32, dpi: u32) -> i32 {
    v * dpi as i32 / 96
}

/// Interface scale (Settings -> Interface scale) as a factor, e.g. 1.25.
pub fn zoom(s: &app::State) -> f64 {
    s.settings.ui_scale as f64 / 100.0
}

/// CSS px of the bar -> window px (DPI x interface scale).
pub fn scaled(css: i32, s: &app::State) -> i32 {
    (css as f64 * s.dpi as f64 / 96.0 * zoom(s)).round() as i32
}

/// Area where the active web page is shown (inside the rounded frame).
pub fn content_rect(s: &app::State) -> RECT {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(s.hwnd, &mut rc);
    }
    if s.fullscreen.is_some() {
        return rc;
    }
    // The page fills the window, except where the bar rows are.
    // A thin strip stays free at the top (no row on top) so the window can be resized there.
    let (t, b, l, r) = edges(s);
    let r = RECT { left: l, top: t.max(top_strip(s)), right: rc.right - r, bottom: rc.bottom - b };
    let r = shift_page(s, r);
    RECT { right: r.right.max(r.left), bottom: r.bottom.max(r.top), ..r }
}

/// Pixel shift with "web pages too": the page is made `distance` px smaller on
/// every side and moved inside that room, so it never covers the bar.
fn shift_page(s: &app::State, r: RECT) -> RECT {
    let st = &s.settings;
    if !(st.pixel_shift && st.shift_pages) {
        return r;
    }
    let d = sc(crate::pixel_shift::valid_distance(st.shift_px), s.dpi);
    let (x, y) = (sc(s.ui.shift.0, s.dpi), sc(s.ui.shift.1, s.dpi));
    RECT { left: r.left + d + x, top: r.top + d + y, right: r.right - d + x, bottom: r.bottom - d + y }
}

/// Pixel shift: starts, changes or stops its timer (at start and after a change
/// in Settings) and puts everything at the place for now.
pub fn shift_restart() {
    let Some((on, secs)) = app::with(|s| {
        s.ui.shift_step = crate::pixel_shift::step_now(s.settings.shift_interval);
        (s.settings.pixel_shift, s.settings.shift_interval)
    }) else {
        return;
    };
    unsafe {
        if on {
            SetTimer(Some(app::hwnd()), app::TIMER_SHIFT, secs.saturating_mul(1000), None);
        } else {
            let _ = KillTimer(Some(app::hwnd()), app::TIMER_SHIFT);
        }
    }
    shift_apply();
}

/// One step (TIMER_SHIFT): one pixel further.
pub fn shift_tick() {
    app::with(|s| s.ui.shift_step = s.ui.shift_step.wrapping_add(1));
    shift_apply();
}

fn shift_apply() {
    let Some(o) = app::with(|s| {
        let st = &s.settings;
        s.ui.shift = if st.pixel_shift { crate::pixel_shift::offset(s.ui.shift_step, st.shift_px) } else { (0, 0) };
        s.ui.shift
    }) else {
        return;
    };
    post_json(format!("{{\"type\":\"shift\",\"x\":{},\"y\":{}}}", o.0, o.1));
    // The page moves too (or goes back to its full size when turned off).
    layout();
}

/// No row at the top: height of the free strip at the window's top edge
/// (for resizing; 0 when maximized).
pub fn top_strip(s: &app::State) -> i32 {
    let max = unsafe { IsZoomed(s.hwnd).as_bool() };
    if edges(s).0 == 0 && s.fullscreen.is_none() && !max { sc(4, s.dpi) } else { 0 }
}

/// The bar WebView fills the whole window, behind the page (its rows sit
/// around the page; the hole in the middle is covered by the page).
fn bar_rect(s: &app::State) -> RECT {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(s.hwnd, &mut rc);
    }
    rc
}

/// Is a client point in the free top strip (bar at the bottom)? Used for resizing.
pub fn in_top_strip(y: i32) -> bool {
    app::with(|s| y >= 0 && y < top_strip(s)).unwrap_or(false)
}

// ---- Theme ---------------------------------------------------------------------------

type SetPreferredAppMode = unsafe extern "system" fn(i32) -> i32;
type FlushMenuThemes = unsafe extern "system" fn();

/// Dark title bar + dark popup menus (Windows 10 1903+).
pub fn apply_window_theme(hwnd: HWND, dark: bool) {
    unsafe {
        let v = BOOL(dark as i32);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &v as *const _ as *const _, 4);
        // uxtheme ordinals 135/136 (undocumented but stable; used by many apps).
        if let Ok(ux) = LoadLibraryW(w!("uxtheme.dll")) {
            if let Some(f) = GetProcAddress(ux, PCSTR(135 as *const u8)) {
                let set: SetPreferredAppMode = std::mem::transmute(f);
                set(if dark { 2 } else { 3 }); // ForceDark / ForceLight
            }
            if let Some(f) = GetProcAddress(ux, PCSTR(136 as *const u8)) {
                let flush: FlushMenuThemes = std::mem::transmute(f);
                flush();
            }
        }
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
}

/// Paints the window background (seen only while the bar/page are loading).
pub fn paint(hwnd: HWND) {
    let bg = app::with(|s| s.ui.bg).unwrap_or(rgb(0x16, 0x16, 0x16));
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let brush = CreateSolidBrush(bg);
        FillRect(hdc, &rc, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
        let _ = EndPaint(hwnd, &ps);
    }
}

// ---- Bar WebView ------------------------------------------------------------------------

thread_local! {
    /// Child window that holds the bar WebView. It covers the whole window and
    /// is kept at the bottom, so the page (a sibling) is always drawn on top.
    static HOST: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
}

unsafe extern "system" fn host_proc(h: HWND, msg: u32, wp: windows::Win32::Foundation::WPARAM, lp: windows::Win32::Foundation::LPARAM) -> windows::Win32::Foundation::LRESULT {
    unsafe {
        if msg == WM_PAINT {
            paint(h);
            return windows::Win32::Foundation::LRESULT(0);
        }
        if msg == WM_ERASEBKGND {
            return windows::Win32::Foundation::LRESULT(1);
        }
        DefWindowProcW(h, msg, wp, lp)
    }
}

fn create_host(parent: HWND) -> HWND {
    unsafe {
        let hinst = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(host_proc),
            hInstance: hinst.into(),
            lpszClassName: w!("SuppaBarHost"),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let mut rc = RECT::default();
        let _ = GetClientRect(parent, &mut rc);
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("SuppaBarHost"),
            w!(""),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
            0,
            0,
            rc.right,
            rc.bottom,
            Some(parent),
            None,
            Some(hinst.into()),
            None,
        )
        .unwrap_or_default()
    }
}

/// Keeps the window stack right: the bar's window under every page, the
/// floating window buttons above them.
pub fn restack() {
    let host = HOST.with(|h| h.get());
    if !host.is_invalid() {
        unsafe {
            let _ = SetWindowPos(host, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
    crate::winbtn::layout();
}

/// Creates the bar WebView (called once the WebView2 environment exists).
pub fn create(env: &ICoreWebView2Environment, hwnd: HWND) {
    let host = create_host(hwnd);
    HOST.with(|h| h.set(host));
    unsafe {
        let _ = SetWindowPos(host, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
    crate::winbtn::init(hwnd);
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |res, ctrl| {
        if let (Ok(()), Some(c)) = (res, ctrl) {
            setup(c);
        }
        Ok(())
    }));
    unsafe {
        let _ = env.CreateCoreWebView2Controller(if host.is_invalid() { hwnd } else { host }, &handler);
    }
}

fn setup(c: ICoreWebView2Controller) {
    let Ok(wv) = (unsafe { c.CoreWebView2() }) else { return };
    let r = app::with(|s| (bar_rect(s), s.fullscreen.is_none(), s.ui.bg));
    let Some((rect, visible, bg)) = r else { return };
    unsafe {
        if let Ok(c2) = c.cast::<ICoreWebView2Controller2>() {
            let b = bg.0;
            let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: b as u8, G: (b >> 8) as u8, B: (b >> 16) as u8 });
        }
        let _ = c.SetBounds(rect);
        let _ = c.SetIsVisible(visible);
        if let Ok(st) = wv.Settings() {
            let _ = st.SetIsStatusBarEnabled(false);
            let _ = st.SetAreDefaultContextMenusEnabled(false);
            let _ = st.SetIsZoomControlEnabled(false);
            let _ = st.SetAreDevToolsEnabled(true);
            if let Ok(s3) = st.cast::<ICoreWebView2Settings3>() {
                let _ = s3.SetAreBrowserAcceleratorKeysEnabled(false);
            }
        }
        let mut token = 0i64;
        serve_ui_files(&wv);
        let _ = wv.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut p = PWSTR::null();
                let _ = args.WebMessageAsJson(&mut p);
                on_message(&util::take_pwstr(p));
                Ok(())
            })),
            &mut token,
        );
        // Shortcuts (Ctrl+T, Ctrl+W, ...) also work while the bar has focus.
        let _ = c.add_AcceleratorKeyPressed(&crate::webview::accelerator_handler(), &mut token);
        // Bar links must never open new windows.
        let _ = wv.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    let _ = a.SetHandled(true);
                }
                Ok(())
            })),
            &mut token,
        );
        let _ = wv.Navigate(&HSTRING::from(scripts::UI_URL));
    }
    app::with(|s| {
        s.ui.controller = Some(c.clone());
        s.ui.webview = Some(wv.clone());
    });
}

/// Serves https://browsercraft.ui/* (bar, menus) from the scripts folder.
pub fn serve_ui_files(wv: &ICoreWebView2) {
    let mut token = 0i64;
    unsafe {
        let _ = wv.AddWebResourceRequestedFilter(w!("https://browsercraft.ui/*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        let _ = wv.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else { return Ok(()) };
                let req = args.Request()?;
                let mut p = PWSTR::null();
                req.Uri(&mut p)?;
                let uri = util::take_pwstr(p);
                let env = app::with(|s| s.env.clone()).flatten();
                if let Some(env) = env {
                    let (status, mime, body) = match scripts::serve(&uri) {
                        Some((m, b)) => (200, m, b),
                        None => (404, "text/plain", b"not found".to_vec()),
                    };
                    let stream = windows::Win32::UI::Shell::SHCreateMemStream(Some(&body));
                    if let Ok(resp) = env.CreateWebResourceResponse(
                        stream.as_ref(),
                        status,
                        w!("OK"),
                        &HSTRING::from(format!("Content-Type: {mime}\r\nCache-Control: no-store")),
                    ) {
                        let _ = args.SetResponse(&resp);
                    }
                }
                Ok(())
            })),
            &mut token,
        );
    }
}

/// Sends a JSON message to the bar.
pub fn post(json: String) {
    post_json(json);
}

/// Bar CSS pixel position -> screen pixels.
fn bar_to_screen(x: f64, y: f64) -> POINT {
    let r = app::with(|s| (s.ui.controller.clone(), bar_rect(s), s.hwnd, zoom(s)));
    let Some((c, rect, hwnd, z)) = r else { return POINT::default() };
    let mut scale = 1.0f64;
    unsafe {
        if let Some(c3) = c.and_then(|c| c.cast::<ICoreWebView2Controller3>().ok()) {
            let _ = c3.RasterizationScale(&mut scale);
        }
    }
    let scale = scale * z;
    let mut pt = POINT { x: rect.left + (x * scale) as i32, y: rect.top + (y * scale) as i32 };
    unsafe {
        let _ = windows::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut pt);
    }
    pt
}

/// Screen pixels -> bar CSS pixels, if the point is over the bar.
pub fn screen_to_bar(pt: POINT) -> Option<(f64, f64)> {
    let (c, rect, hwnd, z) = app::with(|s| (s.ui.controller.clone(), bar_rect(s), s.hwnd, zoom(s)))?;
    let mut scale = 1.0f64;
    let mut p = pt;
    unsafe {
        if let Some(c3) = c.and_then(|c| c.cast::<ICoreWebView2Controller3>().ok()) {
            let _ = c3.RasterizationScale(&mut scale);
        }
        let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut p);
    }
    let inside = p.x >= rect.left && p.x < rect.right && p.y >= rect.top && p.y < rect.bottom;
    // Not over the page (the bar lies behind it there).
    let page = app::with(|s| content_rect(s)).unwrap_or_default();
    let inside = inside && !(p.x >= page.left && p.x < page.right && p.y >= page.top && p.y < page.bottom);
    let scale = scale * z;
    inside.then(|| ((p.x - rect.left) as f64 / scale, (p.y - rect.top) as f64 / scale))
}

/// Screen point under the ≡ button (right edge of the bar) for notices.
pub fn corner_anchor() -> POINT {
    // Top-right corner of the page area.
    let Some((rc, h, right)) = app::with(|s| (content_rect(s), s.hwnd, scaled(12, s))) else {
        return POINT::default();
    };
    let mut pt = POINT { x: rc.right - right, y: rc.top + right / 2 };
    unsafe {
        let _ = windows::Win32::Graphics::Gdi::ClientToScreen(h, &mut pt);
    }
    pt
}

/// Keyboard focus to the bar (e.g. for renaming a saved tab).
pub fn focus_bar() {
    if let Some(Some(c)) = app::with(|s| s.ui.controller.clone()) {
        unsafe {
            let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }
}

fn post_json(json: String) {
    if let Some(Some(wv)) = app::with(|s| if s.ui.ready { s.ui.webview.clone() } else { None }) {
        unsafe {
            let _ = wv.PostWebMessageAsJson(&HSTRING::from(json));
        }
    }
}

pub fn command_for(name: &str) -> Option<u16> {
    Some(match name {
        "new_tab" => CMD_NEW_TAB,
        "close_tab" => CMD_CLOSE_TAB,
        "back" => CMD_BACK,
        "forward" => CMD_FORWARD,
        "reload" => CMD_RELOAD,
        "home" => CMD_HOME,
        "update" => CMD_UPDATE,
        "log" => CMD_OPEN_LOG,
        "minimize" => CMD_MINIMIZE,
        "maximize" => CMD_MAXIMIZE,
        "close_window" => CMD_CLOSE_WINDOW,
        "settings" => CMD_SETTINGS,
        "incognito" => CMD_NEW_INCOGNITO,
        "theme" => CMD_TOGGLE_THEME,
        "reopen" => CMD_REOPEN_TAB,
        "fullscreen" => CMD_FULLSCREEN,
        "downloads" => CMD_DOWNLOADS,
        "history" => CMD_HISTORY,
        _ => return None,
    })
}

thread_local! {
    static MENU_AT: Cell<POINT> = const { Cell::new(POINT { x: 0, y: 0 }) };
    static SYNC_PENDING: Cell<bool> = const { Cell::new(false) };
    static DEFAULT_ASKED: Cell<bool> = const { Cell::new(false) };
}

/// Screen position where the last requested menu should open.
pub fn menu_anchor() -> POINT {
    MENU_AT.with(|m| m.get())
}

fn on_message(json: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
    let hwnd = app::hwnd();
    let s_str = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let num = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
    match v.get("cmd").and_then(|c| c.as_str()).unwrap_or("") {
        "ready" => {
            app::with(|s| s.ui.ready = true);
            crate::selftest::bar_ready();
            if crate::selftest::finish_if_ready() {
                util::post(hwnd, WM_APP_COMMAND, CMD_CLOSE_WINDOW as usize, 0);
            }
            if !DEFAULT_ASKED.with(|a| a.get()) {
                util::log(&format!("startup: bar ready at {} ms", util::since_start_ms()));
            }
            push_theme();
            layout(); // applies the interface scale to the bar
            sync_now();
            post_update();
            crate::saved::sync();
            crate::extensions::toolbar_sync();
            crate::downloads::sync_bar();
            crate::media::sync_bar();
            // Once per start (not after an Update restart): offer to become the default browser.
            let first = !DEFAULT_ASKED.with(|a| a.replace(true));
            if first && !std::env::args().any(|a| a == "--restart" || a == "--window") {
                crate::default_browser::maybe_ask(corner_anchor());
            }
            if first {
                crate::sync::sync_now(); // Dropbox (when turned on)
                crate::passwords::show_result(); // after a password import
                crate::passwords::import_from_args();
                crate::updater::on_ready(); // What's new, daily update check
            }
        }
        "drag" => {
            // Hit-test codes: caption = move the window, top edges = resize.
            let ht = match s_str("edge").as_str() {
                "top" => 12usize,     // HTTOP
                "topleft" => 13,      // HTTOPLEFT
                "topright" => 14,     // HTTOPRIGHT
                _ => 2,               // HTCAPTION
            };
            util::post(hwnd, WM_APP_NC_DRAG, ht, 0);
        }
        // Address bar suggestions while typing (suggest.rs).
        "suggest" => {
            let seq = num("seq") as u64;
            let at = bar_to_screen(num("x"), num("y"));
            let fill = crate::suggest::on_type(&s_str("text"), seq, at, num("w"), |u| util::get_text(u, "", ""), suggest_wake);
            let deleting = v.get("noFill").and_then(|x| x.as_bool()).unwrap_or(false);
            if let Some(text) = fill.filter(|_| !deleting) {
                post_json(serde_json::json!({ "type": "autofill", "text": text, "seq": seq }).to_string());
            }
        }
        "suggest_move" => {
            if let Some(text) = crate::suggest::on_move(num("d") as i32) {
                post_json(serde_json::json!({ "type": "addr_text", "text": text }).to_string());
            }
        }
        "suggest_hide" => crate::suggest::hide(),
        "navigate" => {
            // A suggestion chosen with the arrow keys (a tab to switch to...), else the text.
            if !crate::suggest::on_enter(&s_str("text")) {
                tabs::navigate_active(&s_str("text"));
            }
            focus_webview();
        }
        "activate" => tabs::activate(num("index") as usize),
        "close" => {
            let i = num("index") as usize;
            util::post(hwnd, WM_APP_CLOSE_TAB_INDEX, i, 0);
        }
        // Middle-click on Back / Forward.
        "history_tab" => {
            let dir = if num("dir") < 0.0 { -1 } else { 1 };
            crate::tabs::open_history_entry(dir);
        }
        "run" => {
            if let Some(cmd) = command_for(&s_str("name")) {
                util::post(hwnd, WM_APP_COMMAND, cmd as usize, 0);
            }
        }
        "star" => crate::saved::toggle_active(),
        "ext_click" => crate::extensions::toolbar_click(&s_str("id"), bar_to_screen(num("x"), num("y"))),
        "ext_menu" => crate::extensions::toolbar_menu(&s_str("id"), bar_to_screen(num("x"), num("y"))),
        "move_tab" => tabs::move_tab(num("from") as usize, num("to") as usize),
        // Tab groups
        "tab_group" => crate::groups::group_with(num("from") as usize, num("target") as usize),
        "group_toggle" => crate::groups::toggle(num("id") as u32),
        "group_menu" => crate::groups::menu(num("id") as u32, bar_to_screen(num("x"), num("y"))),
        "group_rename" => crate::groups::rename(num("id") as u32, &s_str("name")),
        "tab_detach" => tabs::detach(num("index") as usize),
        "rows" => {
            // Row heights dragged in the bar (live while dragging; saved at the end).
            use crate::settings::{ROW_NAV, ROW_SAVED, ROW_TABS, clamp_row};
            let save = v.get("save").and_then(|b| b.as_bool()).unwrap_or(false);
            app::with(|s| {
                if s.settings.lock_sizes {
                    return;
                }
                s.settings.row_tabs = clamp_row(num("tabs") as i32, ROW_TABS);
                s.settings.row_nav = clamp_row(num("nav") as i32, ROW_NAV);
                s.settings.row_saved = clamp_row(num("saved") as i32, ROW_SAVED);
                // Width of the side bar (bar on the left/right)
                if v.get("side").is_some() {
                    s.settings.side_width = clamp_row(num("side") as i32, crate::settings::SIDE_W);
                }
                if save {
                    settings::save(&s.settings);
                }
            });
            layout();
        }
        "tab_menu" => {
            let pt = bar_to_screen(num("x"), num("y"));
            crate::menu::show_tab(num("index") as usize, pt);
        }
        c @ ("saved_open" | "saved_folder" | "saved_menu" | "saved_move" | "saved_rename") => {
            let pt = bar_to_screen(num("x"), num("y"));
            crate::saved::on_message(c, &v, pt);
        }
        "menu" => {
            // CSS px in the bar -> screen px.
            MENU_AT.with(|m| m.set(bar_to_screen(num("x"), num("y"))));
            let cmd = match s_str("which").as_str() {
                "extensions" => CMD_EXT_MENU,
                "adblock" => CMD_ADBLOCK_MENU,
                "downloads" => CMD_DL_POPUP,
                "player" => CMD_PLAYER_POPUP,
                _ => CMD_MENU,
            };
            util::post(hwnd, WM_APP_COMMAND, cmd as usize, 0);
        }
        "set_theme" => {
            let dark = v.get("dark").and_then(|d| d.as_bool()).unwrap_or(true);
            let (dbg, dborder) = default_colors(dark);
            let bg = parse_hex(&s_str("bg")).unwrap_or(dbg);
            let border = parse_hex(&s_str("border")).unwrap_or(dborder);
            app::with(|s| {
                s.ui.dark = dark;
                s.ui.bg = bg;
                s.ui.border = border;
                if s.settings.dark != dark {
                    s.settings.set_dark(dark);
                }
                settings::save(&s.settings);
            });
            request_sync(); // the accent of the new theme
            apply_window_theme(hwnd, dark);
            crate::winbtn::refresh();
            let host = HOST.with(|h| h.get());
            if !host.is_invalid() {
                unsafe {
                    let _ = InvalidateRect(Some(host), None, true);
                }
            }
        }
        "focus_page" => focus_webview(),
        // Tooltips in the theme (instead of the browser's white ones).
        "tip" => crate::tooltip::show(&s_str("text"), bar_to_screen(num("x"), num("y"))),
        "tip_hide" => crate::tooltip::hide(),
        // Speaker on a tab: its volume popup (mute + slider).
        "tab_volume" => crate::media::volume_popup(num("index") as usize, bar_to_screen(num("x"), num("y"))),
        "tab_mute" => {
            if let Some(id) = app::with(|s| s.tabs.get(num("index") as usize).map(|t| t.id)).flatten() {
                crate::media::toggle_mute(id);
            }
        }
        _ => {}
    }
}

/// Sends theme + accent colour to the bar (it answers with set_theme).
pub fn push_theme() {
    let r = app::with(|s| {
        let st = &s.settings;
        serde_json::json!({
            "type": "init", "dark": st.dark, "accent": accent_for_bar(st), "saved": st.show_saved,
            "rows": [st.row_tabs, st.row_nav, st.row_saved], "locked": st.lock_sizes, "radius": st.radius,
            "colors": colors_json(st),
            "on_accent": st.on_accent,
            "order": st.row_order, "bar_pos": st.bar_pos, "side_width": st.side_width,
            "pos": { "tabs": st.tabs_pos, "nav": st.nav_pos, "saved": st.saved_pos },
            "tab_corners": st.tab_corners, "squircle": st.corner_shape == "squircle",
            "theme": st.theme_name(), "icons": st.icon_pack,
            "lang": crate::i18n::resolve(&st.language),
            "font": st.ui_font, "text_size": st.text_size,
            "shift": [s.ui.shift.0, s.ui.shift.1], "tab_style": st.tab_style,
            "animations": st.animations, "effects": st.effects, "tab_width": st.tab_width,
        })
        .to_string()
    });
    if let Some(json) = r {
        post_json(json);
    }
}

fn personalize(name: &windows::core::HSTRING) -> Option<u32> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let mut v = 0u32;
    let mut size = 4u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            name,
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut u32 as *mut _),
            Some(&mut size),
        )
        .ok().ok()?;
    }
    Some(v)
}

/// Windows apps use the light theme (Settings -> Personalization -> Colors -> app mode).
pub fn windows_light() -> bool {
    personalize(&windows::core::HSTRING::from("AppsUseLightTheme")).unwrap_or(0) != 0
}

/// The taskbar / Windows itself is light (decides the icon colour there).
pub fn windows_system_light() -> bool {
    personalize(&windows::core::HSTRING::from("SystemUsesLightTheme")).unwrap_or(0) != 0
}

/// Window + taskbar icon: white on a dark Windows theme, black on a light one
/// (icons 1 and 2 compiled in by build.rs, without a background).
pub fn apply_icon(hwnd: HWND) {
    unsafe {
        let hinst = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default();
        let id = if windows_system_light() { 2usize } else { 1 };
        for (which, metric_x, metric_y) in [(ICON_BIG, SM_CXICON, SM_CYICON), (ICON_SMALL, SM_CXSMICON, SM_CYSMICON)] {
            if let Ok(h) = LoadImageW(Some(hinst.into()), windows::core::PCWSTR(id as *const u16), IMAGE_ICON, GetSystemMetrics(metric_x), GetSystemMetrics(metric_y), LR_DEFAULTCOLOR) {
                SendMessageW(hwnd, WM_SETICON, Some(windows::Win32::Foundation::WPARAM(which as usize)), Some(windows::Win32::Foundation::LPARAM(h.0 as isize)));
            }
        }
    }
}

/// BrowserCraft's shortcuts (desktop, Start menu, pinned to the taskbar) get the icon
/// for the Windows theme (white on a dark taskbar, black on a light one), and
/// Windows is told to refresh its icon cache. Only shortcuts that point to this
/// BrowserCraft.exe are touched, and only when their icon is not the right one yet.
/// Runs in the background (Shell calls can be slow).
pub fn update_shortcut_icons() {
    let index = if windows_system_light() { 1 } else { 0 };
    std::thread::spawn(move || unsafe {
        use windows::Win32::System::Com::*;
        use windows::Win32::UI::Shell::*;
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(exe) = std::env::current_exe() else { return };
        let exe_s = exe.to_string_lossy().to_lowercase();
        let mut dirs = Vec::new();
        for v in ["USERPROFILE", "APPDATA", "PUBLIC"] {
            let Ok(base) = std::env::var(v) else { continue };
            let base = std::path::PathBuf::from(base);
            match v {
                "USERPROFILE" | "PUBLIC" => dirs.push(base.join("Desktop")),
                _ => {
                    dirs.push(base.join(r"Microsoft\Windows\Start Menu\Programs"));
                    dirs.push(base.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"));
                    dirs.push(base.join(r"Microsoft\Internet Explorer\Quick Launch"));
                }
            }
        }
        let mut changed = 0;
        for d in dirs {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                    continue;
                }
                let Ok(link) = CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER) else { continue };
                let Ok(file) = link.cast::<IPersistFile>() else { continue };
                if file.Load(&HSTRING::from(p.as_os_str()), STGM_READWRITE).is_err() {
                    continue;
                }
                let mut buf = [0u16; 520];
                if link.GetPath(&mut buf, std::ptr::null_mut(), 0).is_err() {
                    continue;
                }
                let target = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)]).to_lowercase();
                if target != exe_s {
                    continue;
                }
                let mut ibuf = [0u16; 520];
                let mut cur = -1i32;
                let _ = link.GetIconLocation(&mut ibuf, &mut cur);
                let icon_path = String::from_utf16_lossy(&ibuf[..ibuf.iter().position(|&c| c == 0).unwrap_or(0)]).to_lowercase();
                if cur == index && (icon_path == exe_s || icon_path.is_empty() && index == 0) {
                    continue;
                }
                if link.SetIconLocation(&HSTRING::from(exe.as_os_str()), index).is_ok() && file.Save(None, true).is_ok() {
                    changed += 1;
                }
            }
        }
        if changed > 0 || crate::updater::just_updated() {
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
            let sys = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join(r"System32\ie4uinit.exe");
            use std::os::windows::process::CommandExt;
            let _ = std::process::Command::new(sys).arg("-show").creation_flags(0x0800_0000).status();
            crate::util::log(&format!("shortcut icons: {changed} updated, icon cache refreshed"));
        }
    });
}

/// Windows switched light / dark: the icon follows, and so does BrowserCraft's theme
/// when it is set to "System".
pub fn on_windows_theme_changed() {
    apply_icon(app::hwnd());
    update_shortcut_icons();
    let changed = app::with(|s| {
        if !s.settings.theme_system {
            return false;
        }
        let dark = !windows_light();
        if s.settings.dark == dark {
            return false;
        }
        s.settings.set_dark(dark);
        s.ui.dark = dark;
        settings::save(&s.settings);
        true
    })
    .unwrap_or(false);
    if changed {
        push_theme();
        crate::settings_page::broadcast();
    }
}

/// The accent colour chosen in Windows settings (Personalization -> Colors).
pub fn windows_accent() -> String {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let mut v = 0u32;
    let mut size = 4u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\DWM"),
            w!("AccentColor"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut u32 as *mut _),
            Some(&mut size),
        )
        .is_ok()
    };
    // Stored as 0xAABBGGRR.
    if ok { format!("#{:02x}{:02x}{:02x}", v & 0xff, (v >> 8) & 0xff, (v >> 16) & 0xff) } else { "#0078d4".to_string() }
}

/// Accent setting as the bar understands it: "cycle" or a colour.
pub fn accent_for_bar(st: &crate::settings::Settings) -> String {
    if st.accent == "windows" { windows_accent() } else { st.accent.clone() }
}

/// Custom colours of the current theme as {"bg": "#101010", ...} (Settings -> Colors).
pub fn custom_colors_json(st: &crate::settings::Settings) -> serde_json::Value {
    serde_json::Value::Object(st.colors().iter().map(|(n, h)| (n.clone(), serde_json::Value::String(h.clone()))).collect())
}

/// Every interface colour as {"bg": "#101010", ...} (Settings::palette).
pub fn colors_json(st: &crate::settings::Settings) -> serde_json::Value {
    serde_json::Value::Object(palette(st).into_iter().map(|(n, h)| (n.to_string(), serde_json::Value::String(h))).collect())
}

/// See colors_json.
pub fn palette(st: &crate::settings::Settings) -> Vec<(&'static str, String)> {
    st.palette()
}

/// A palette colour as a COLORREF (for things Windows draws, e.g. the window buttons).
pub fn palette_color(st: &crate::settings::Settings, name: &str) -> COLORREF {
    palette(st).into_iter().find(|(n, _)| *n == name).and_then(|(_, h)| parse_hex(&h)).unwrap_or(rgb(0x80, 0x80, 0x80))
}

/// Update state of the ≡ button ("Update ≡" / "Building… ≡").
pub fn post_update() {
    if let Some((avail, building)) = app::with(|s| (s.ui.update_available, s.building)) {
        post_json(format!("{{\"type\":\"update\",\"available\":{avail},\"building\":{building}}}"));
    }
}

/// Sends tabs + address bar state to the bar (coalesced: at most once per message loop turn).
pub fn request_sync() {
    if !SYNC_PENDING.with(|p| p.replace(true)) {
        let ok = unsafe {
            PostMessageW(Some(app::hwnd()), WM_APP_UI_SYNC, windows::Win32::Foundation::WPARAM(0), windows::Win32::Foundation::LPARAM(0))
        };
        if ok.is_err() {
            // Never leave the flag stuck, or the bar would stop updating.
            SYNC_PENDING.with(|p| p.set(false));
        }
    }
}

pub fn sync_now() {
    SYNC_PENDING.with(|p| p.set(false));
    let json = app::with(|s| {
        let tabs: Vec<serde_json::Value> = s
            .tabs
            .iter()
            .map(|t| {
                let state = if t.loading {
                    "loading"
                } else if t.controller.is_none() && !t.creating && !newtab::is_newtab(&t.url) {
                    "unloaded"
                } else if t.suspended {
                    "sleep"
                } else {
                    ""
                };
                // No favicon request from the bar for incognito tabs.
                let fav = if t.incognito || !t.favicon.starts_with("http") { "" } else { t.favicon.as_str() };
                serde_json::json!({
                    "id": t.id, "t": tab_title(t), "s": state, "i": t.incognito, "f": fav, "g": t.group,
                    // sound: playing / muted / own volume; kept awake
                    "a": t.audible, "m": t.muted, "v": t.volume, "k": t.awake,
                })
            })
            .collect();
        let maximized = unsafe { IsZoomed(s.hwnd).as_bool() };
        let t = s.active_tab();
        let url = t.map(|t| if newtab::is_newtab(&t.url) { String::new() } else { t.url.clone() }).unwrap_or_default();
        let host = t.map(|t| util::host_of(&t.doc_url)).unwrap_or_default();
        let ads = if !s.settings.adblock {
            "off"
        } else if s.settings.is_allowed(&host) {
            "site"
        } else {
            "on"
        };
        let (mut back, mut fwd) = (BOOL(0), BOOL(0));
        if let Some(wv) = t.and_then(|t| t.webview.as_ref()) {
            unsafe {
                let _ = wv.CanGoBack(&mut back);
                let _ = wv.CanGoForward(&mut fwd);
            }
        }
        let title = match t {
            Some(t) if !t.title.is_empty() => format!("{} - BrowserCraft", t.title),
            _ => "BrowserCraft".to_string(),
        };
        unsafe {
            let _ = SetWindowTextW(s.hwnd, &HSTRING::from(title));
        }
        // The selected tab's accent and the text on it (the bar, menus and
        // the window frame use it).
        let accent = settings::shown_accent(&accent_for_bar(&s.settings), s.active, s.settings.dark);
        let on_accent = settings::ink_for(&accent, &s.settings.on_accent);
        let j = serde_json::json!({
            "type": "sync",
            "accent": accent,
            "on_accent": on_accent,
            "tabs": tabs,
            "active": s.active,
            "url": url,
            "blocked": t.map(|t| t.blocked).unwrap_or(0),
            "ads": ads,
            "back": back.as_bool(),
            "fwd": fwd.as_bool(),
            "max": maximized,
            "inc": t.map(|t| t.incognito).unwrap_or(false),
            "groups": crate::groups::json(s),
            "star": !url.is_empty() && crate::saved::contains(&url),
        });
        s.ui.accent = accent;
        j.to_string()
    });
    if let Some(json) = json {
        post_json(json);
    }
}

pub fn tab_title(t: &app::Tab) -> String {
    // No "https://", "http://" or "www." in tab names (a page without a title
    // shows its address; some pages use their address as title).
    let clean = |s: &str| -> String {
        let s = s.trim();
        let s = s.strip_prefix("https://").or_else(|| s.strip_prefix("http://")).unwrap_or(s);
        let s = s.strip_prefix("www.").unwrap_or(s);
        s.trim_end_matches('/').to_string()
    };
    if !t.title.is_empty() {
        clean(&t.title)
    } else if newtab::is_newtab(&t.url) {
        crate::i18n::tr("New Tab")
    } else {
        clean(&util::host_of(&t.url))
    }
}

pub fn set_update_available(on: bool) {
    let changed = app::with(|s| std::mem::replace(&mut s.ui.update_available, on) != on).unwrap_or(false);
    if changed {
        if on {
            util::log("scripts folder / Rust code changed - Update button lit");
        }
        post_update();
    }
}

// ---- Hooks used by tabs.rs / webview.rs (all just schedule a bar refresh) -------------

pub fn insert_tab_item(_s: &app::State, _idx: usize) {
    request_sync();
}
pub fn update_tab_item(_s: &app::State, _idx: usize) {
    request_sync();
}
pub fn update_tab_by_id(_s: &app::State, _id: u32) {
    request_sync();
}
pub fn remove_tab_item(_s: &app::State, _idx: usize) {
    request_sync();
}
pub fn select_tab_item(_s: &app::State, _idx: usize) {
    request_sync();
}
pub fn refresh_toolbar(_s: &app::State) {
    request_sync();
}

// ---- Layout & focus ---------------------------------------------------------------------

/// Positions the bar and the active page.
pub fn layout() {
    let r = app::with(|s| {
        (
            s.ui.controller.clone(),
            bar_rect(s),
            s.fullscreen.is_none() && !s.minimized,
            s.active_tab().and_then(|t| t.controller.clone()),
            content_rect(s),
            s.hwnd,
            zoom(s),
        )
    });
    let Some((bar, bar_rc, bar_visible, page, page_rc, hwnd, bar_zoom)) = r else { return };
    let host = HOST.with(|h| h.get());
    unsafe {
        // The bar's window covers the whole window, under the page.
        let bar_rc = if host.is_invalid() {
            bar_rc
        } else {
            let _ = SetWindowPos(
                host,
                Some(HWND_BOTTOM),
                0,
                0,
                bar_rc.right,
                bar_rc.bottom,
                SWP_NOACTIVATE | if bar_visible { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW },
            );
            RECT { left: 0, top: 0, right: bar_rc.right, bottom: bar_rc.bottom }
        };
        if let Some(b) = bar {
            let _ = b.SetBounds(bar_rc);
            let _ = b.SetIsVisible(bar_visible);
            let _ = b.SetZoomFactor(bar_zoom); // Interface scale
        }
        if let Some(p) = page {
            let _ = p.SetBounds(page_rc);
        }
        let _ = InvalidateRect(Some(hwnd), None, true);
    }
    crate::winbtn::layout();
}

pub fn on_dpi_changed(s: &mut app::State, dpi: u32) {
    s.dpi = dpi;
}

pub fn focus_address() {
    let c = app::with(|s| s.ui.controller.clone()).flatten();
    if let Some(c) = c {
        unsafe {
            let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
        post_json("{\"type\":\"focus_address\"}".into());
    }
}

pub fn focus_webview() {
    if let Some(Some(c)) = app::with(|s| s.active_tab().and_then(|t| t.controller.clone())) {
        unsafe {
            let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }
}

/// Search suggestions arrived on a background thread.
pub fn suggest_wake() {
    util::post(app::hwnd(), crate::app::WM_APP_COMMAND, crate::app::CMD_SUGGEST_DONE as usize, 0);
}
