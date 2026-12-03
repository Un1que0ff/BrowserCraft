// Themed popup menus. Every menu (≡, tab, saved tabs, folders, page right-click)
// is drawn by scripts\menu.html in a small popup window that is created once at
// startup and reused, so menus open instantly and follow the browser theme.
use std::cell::RefCell;
use std::time::Instant;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
/// A point on the screen (shared code names it this way on both platforms).
pub type Point = POINT;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PWSTR, w};

use crate::{app, ui, util};

const WM_POPUP_DISMISS: u32 = WM_APP + 50;
pub const MENU_URL: &str = "https://browsercraft.ui/menu.html";

// ---- Menu items ---------------------------------------------------------------------

#[derive(Clone, Default)]
pub struct Item {
    pub id: i64,
    pub label: String,
    pub key: String,
    pub icon: String,
    pub checked: bool,
    pub enabled: bool,
    pub sep: bool,
    pub hot: bool,
    /// Can be dragged to a new position (folder contents).
    pub drag: bool,
    pub sub: Vec<Item>,
    /// Right-click actions for this item.
    pub ctx: Vec<Item>,
    /// Dialog text: bold heading / wrapping paragraph (not clickable).
    pub heading: bool,
    pub para: bool,
    /// Custom content drawn by menu.html instead of a plain row (the player card).
    pub extra: serde_json::Value,
    /// A line icon from menu.html's GLYPHS (drawn in the theme's text colour).
    pub glyph: String,
    /// Small icon buttons at the end of the row: (id, glyph, title). A click
    /// sends {btn: id} to the popup's on_act and leaves the popup open.
    pub buttons: Vec<(i64, String, String)>,
}

impl Item {
    pub fn new(id: i64, label: impl Into<String>) -> Self {
        Item { id, label: label.into(), enabled: true, ..Default::default() }
    }
    pub fn cmd(id: u16, label: impl Into<String>) -> Self {
        Item::new(id as i64, label)
    }
    pub fn sep() -> Self {
        Item { sep: true, ..Default::default() }
    }
    pub fn sub(label: impl Into<String>, items: Vec<Item>) -> Self {
        Item { label: label.into(), enabled: true, sub: items, id: -1, ..Default::default() }
    }
    /// Bold dialog title.
    pub fn heading(text: impl Into<String>) -> Self {
        Item { label: text.into(), heading: true, ..Default::default() }
    }
    /// Wrapping dialog text.
    pub fn text(text: impl Into<String>) -> Self {
        Item { label: text.into(), para: true, ..Default::default() }
    }
    pub fn key(mut self, k: &str) -> Self {
        self.key = k.to_string();
        self
    }
    pub fn checked(mut self, c: bool) -> Self {
        self.checked = c;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn icon(mut self, i: &str) -> Self {
        self.icon = i.to_string();
        self
    }
    pub fn button(mut self, id: i64, glyph: &str, title: &str) -> Self {
        self.buttons.push((id, glyph.to_string(), title.to_string()));
        self
    }
    pub fn glyph(mut self, g: &str) -> Self {
        self.glyph = g.to_string();
        self
    }
    pub fn hot(mut self, h: bool) -> Self {
        self.hot = h;
        self
    }
    pub fn draggable(mut self) -> Self {
        self.drag = true;
        self
    }
    /// A player card (see menu.html): `data` = {kind: "player", ...}.
    pub fn card(data: serde_json::Value) -> Self {
        Item { extra: data, enabled: true, ..Default::default() }
    }
    pub fn ctx(mut self, items: Vec<Item>) -> Self {
        self.ctx = items;
        self
    }
    fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id, "l": self.label, "k": self.key, "i": self.icon,
            "c": self.checked, "e": self.enabled, "s": self.sep, "h": self.hot, "d": self.drag,
            "H": self.heading, "P": self.para, "x": self.extra, "g": self.glyph,
            "b": self.buttons.iter().map(|(id, g, t)| serde_json::json!({ "id": id, "g": g, "t": t })).collect::<Vec<_>>(),
            "sub": self.sub.iter().map(Item::json).collect::<Vec<_>>(),
            "ctx": self.ctx.iter().map(Item::json).collect::<Vec<_>>(),
        })
    }
}

fn items_json(items: &[Item]) -> serde_json::Value {
    serde_json::Value::Array(items.iter().map(Item::json).collect())
}

// ---- Popup window ---------------------------------------------------------------------

type PickFn = Box<dyn FnOnce(Option<i64>)>;
type ReorderFn = Box<dyn FnMut(usize, usize)>;
type ActFn = Box<dyn FnMut(&serde_json::Value)>;

#[derive(Default)]
struct Popup {
    hwnd: HWND,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    ready: bool,
    queued: Option<String>,
    on_pick: Option<PickFn>,
    on_reorder: Option<ReorderFn>,
    /// Buttons and sliders inside a card (they don't close the popup).
    on_act: Option<ActFn>,
    anchor: POINT,
    right: bool,
    /// Dialog: centred on the browser window instead of hanging from `anchor`.
    center: bool,
    key: String,
    visible: bool,
    /// Which menu was closed by clicking outside, and when (so clicking its
    /// button again closes the menu instead of reopening it).
    hidden: Option<(String, Instant)>,
    /// Checks of the shown window against its content (see verify_fit).
    fit_tries: u32,
    /// What those checks had to change (px, width / height), per kind of popup
    /// (player, main menu, ...), applied to later placements of the same kind so
    /// the window doesn't jump back and flicker. Kept per kind: the player's
    /// correction made ordinary menus too tall (empty space at the bottom).
    fix: std::collections::HashMap<String, (i32, i32)>,
}

thread_local! {
    static P: RefCell<Popup> = RefCell::new(Popup::default());
}

fn with<R>(f: impl FnOnce(&mut Popup) -> R) -> Option<R> {
    P.with(|p| p.try_borrow_mut().ok().map(|mut g| f(&mut g)))
}

/// Creates the (hidden) popup window. Called once after the main window exists.
pub fn init(owner: HWND) {
    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class = w!("SuppaPopup");
        // No CS_DROPSHADOW: Windows draws that shadow as a square box offset to
        // the bottom-right, which looks broken around the rounded menu.
        let wc = WNDCLASSW {
            lpfnWndProc: Some(popup_proc),
            hInstance: hinst.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
        // (A see-through window with a transparent WebView was tried: WebView2
        // gives its smoothed edges a white fringe over dark pages. So the window
        // is cut to shape instead, see `place`.)
        if let Ok(h) = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class,
            w!("BrowserCraft menu"),
            WS_POPUP,
            0,
            0,
            10,
            10,
            Some(owner),
            None,
            Some(hinst.into()),
            None,
        ) {
            with(|p| p.hwnd = h);
        }
    }
}

/// Creates the menu WebView (once the WebView2 environment exists).
pub fn create(env: &ICoreWebView2Environment) {
    let Some(hwnd) = with(|p| p.hwnd) else { return };
    if hwnd.is_invalid() {
        return;
    }
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |res, ctrl| {
        if let (Ok(()), Some(c)) = (res, ctrl) {
            setup(c);
        }
        Ok(())
    }));
    unsafe {
        let _ = env.CreateCoreWebView2Controller(hwnd, &handler);
    }
}

fn setup(c: ICoreWebView2Controller) {
    let Ok(wv) = (unsafe { c.CoreWebView2() }) else { return };
    unsafe {
        if let Ok(st) = wv.Settings() {
            let _ = st.SetIsStatusBarEnabled(false);
            let _ = st.SetAreDefaultContextMenusEnabled(false);
            let _ = st.SetIsZoomControlEnabled(false);
            if let Ok(s3) = windows::core::Interface::cast::<ICoreWebView2Settings3>(&st) {
                let _ = s3.SetAreBrowserAcceleratorKeysEnabled(false);
            }
        }
        ui::serve_ui_files(&wv);
        let mut token = 0i64;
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
        // Also "ready" when WebView2 says the page finished loading: menus never
        // depend on the page's own ready message alone.
        let _ = wv.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(|_, args| {
                let mut ok = windows::core::BOOL(0);
                if let Some(a) = args {
                    let _ = a.IsSuccess(&mut ok);
                }
                if ok.as_bool() {
                    page_ready();
                }
                Ok(())
            })),
            &mut token,
        );
        let _ = wv.Navigate(&HSTRING::from(MENU_URL));
    }
    // Hidden until the first menu: low memory from the start.
    crate::webview::set_memory_low(&c, true);
    with(|p| {
        p.controller = Some(c);
        p.webview = Some(wv);
    });
}

/// A message to the open menu page (e.g. a new video frame for the player).
pub fn send(json: String) {
    post(json);
}

fn post(json: String) {
    if let Some(Some(wv)) = with(|p| p.webview.clone()) {
        unsafe {
            let _ = wv.PostWebMessageAsJson(&HSTRING::from(json));
        }
    }
}

fn theme_json() -> (bool, String) {
    app::with(|s| (s.settings.dark, s.ui.accent.clone())).unwrap_or((true, "#b07cff".into()))
}

/// Corner radius of menus/dialogs in CSS px: the roundness setting + 2 (0 = square).
/// Squircle corners: 1.6 x bigger (like the bar, see ui.js).
fn menu_radius() -> i32 {
    let r = app::with(|s| s.settings.radius).unwrap_or(10);
    let r = if squircle() { (r as f64 * 1.6).round() as i32 } else { r };
    if r <= 0 { 0 } else { r + 2 }
}

fn squircle() -> bool {
    app::with(|s| s.settings.corner_shape == "squircle").unwrap_or(false)
}

/// Window shape with squircle corners (superellipse, exponent 4), radius in px.
unsafe fn squircle_region(w: i32, h: i32, r: f64) -> HRGN {
    let r = r.min(w as f64 / 2.0).min(h as f64 / 2.0);
    let mut pts = Vec::new();
    // Corner centres, clockwise from top-right; each corner is a quarter of the curve.
    let corners = [(w as f64 - r, r, 0.0), (w as f64 - r, h as f64 - r, 90.0), (r, h as f64 - r, 180.0), (r, r, 270.0)];
    for (cx, cy, start) in corners {
        for i in 0..=16 {
            let t = (start - 90.0 + i as f64 * 90.0 / 16.0).to_radians();
            let (c, s) = (t.cos(), t.sin());
            let x = c.signum() * c.abs().sqrt() * r;
            let y = s.signum() * s.abs().sqrt() * r;
            pts.push(POINT { x: (cx + x).round() as i32, y: (cy + y).round() as i32 });
        }
    }
    unsafe { CreatePolygonRgn(&pts, WINDING) }
}

/// Shows a menu. `anchor` is in screen pixels; `right` = the menu's right edge
/// is at anchor.x (else its left edge). `on_pick` gets the chosen id, or None
/// when the menu is closed without a choice. It is always called exactly once.
pub fn show(key: &str, items: Vec<Item>, anchor: POINT, right: bool, on_pick: impl FnOnce(Option<i64>) + 'static) {
    show_ex(key, items, anchor, right, Box::new(on_pick), None);
}

/// Like `show`, and items marked `draggable` can be reordered (from, to).
pub fn show_reorder(
    key: &str,
    items: Vec<Item>,
    anchor: POINT,
    right: bool,
    on_pick: impl FnOnce(Option<i64>) + 'static,
    on_reorder: impl FnMut(usize, usize) + 'static,
) {
    show_ex(key, items, anchor, right, Box::new(on_pick), Some(Box::new(on_reorder)));
}

/// Like `show`, and cards in it send actions to `on_act` while it stays open.
pub fn show_cards(
    key: &str,
    items: Vec<Item>,
    anchor: POINT,
    right: bool,
    on_pick: impl FnOnce(Option<i64>) + 'static,
    on_act: impl FnMut(&serde_json::Value) + 'static,
) {
    show_ex(key, items, anchor, right, Box::new(on_pick), None);
    with(|p| p.on_act = Some(Box::new(on_act)));
}

/// Key of the open popup ("" when none is open).
pub fn open_key() -> String {
    with(|p| if p.visible || p.on_pick.is_some() { p.key.clone() } else { String::new() }).unwrap_or_default()
}

fn show_ex(key: &str, items: Vec<Item>, anchor: POINT, right: bool, on_pick: PickFn, on_reorder: Option<ReorderFn>) {
    crate::tooltip::hide();
    // (Not for the address bar's suggestions: they reopen with the next key you type.)
    let recently = key != PASSIVE && with(|p| matches!(&p.hidden, Some((k, t)) if k == key && t.elapsed().as_millis() < 350)).unwrap_or(false);
    if recently {
        with(|p| p.hidden = None);
        on_pick(None);
        return;
    }
    // Another menu is open: it closes without a choice.
    if let Some(Some(old)) = with(|p| p.on_pick.take()) {
        old(None);
    }
    // Normal memory while a menu is open; same interface scale as the bar.
    if let Some(Some(c)) = with(|p| p.controller.clone()) {
        crate::webview::set_memory_low(&c, false);
        let z = app::with(|s| ui::zoom(s)).unwrap_or(1.0);
        // The WebView's own background (white by default) in the theme's panel
        // colour, so no light pixel can show at the cut corners.
        let p = app::with(|s| ui::palette_color(&s.settings, "panel").0).unwrap_or(0x1f1f1f);
        unsafe {
            let _ = c.SetZoomFactor(z);
            if let Ok(c2) = windows::core::Interface::cast::<ICoreWebView2Controller2>(&c) {
                let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: p as u8, G: (p >> 8) as u8, B: (p >> 16) as u8 });
            }
        }
    }
    let (dark, accent) = theme_json();
    let msg = serde_json::json!({
        "type": "show", "items": items_json(&items), "dark": dark, "accent": accent,
        "radius": app::with(|s| s.settings.radius).unwrap_or(10),
        "squircle": squircle(),
        "colors": app::with(|s| ui::colors_json(&s.settings)).unwrap_or_default(),
        "on_accent": app::with(|s| crate::settings::ink_for(&accent, &s.settings.on_accent)).unwrap_or("#ffffff"),
        "lang": crate::i18n::lang(),
        "font": app::with(|s| s.settings.ui_font.clone()).unwrap_or_default(),
        "text_size": app::with(|s| s.settings.text_size).unwrap_or(100),
    })
    .to_string();
    let ready = with(|p| {
        p.on_pick = Some(on_pick);
        p.on_reorder = on_reorder;
        p.on_act = None;
        p.fit_tries = 0;
        p.anchor = anchor;
        p.right = right;
        p.center = key.starts_with("dialog");
        p.key = key.to_string();
        p.ready
    })
    .unwrap_or(false);
    if !ready {
        // Kept until the page says it is loaded ...
        with(|p| p.queued = Some(msg.clone()));
    }
    // ... and sent now as well: if the page is loaded but its "ready" got lost,
    // the menu still opens (a page that is not loaded yet just ignores it).
    post(msg);
}

/// The menu page is loaded: a menu that was asked for meanwhile is sent.
fn page_ready() {
    if let Some(Some(q)) = with(|p| {
        p.ready = true;
        let q = p.queued.take();
        // Only if that menu is still wanted (not closed in the meantime).
        if p.on_pick.is_some() { q } else { None }
    }) {
        post(q);
    }
}

/// `on_reorder(from, DROPPED_OUTSIDE)`: an item was dragged out of the menu.
pub const DROPPED_OUTSIDE: usize = usize::MAX;

/// Closes the open menu (no choice).
pub fn close() {
    if is_open() {
        finish(None, true);
    }
}

/// Themed Yes/No dialog in the middle of the browser. `on_yes` runs only on Yes
/// (Esc, No or clicking elsewhere = No).
pub fn confirm(title: &str, text: &str, yes: &str, no: &str, on_yes: impl FnOnce() + 'static) {
    let mut items = vec![Item::heading(title)];
    if !text.is_empty() {
        items.push(Item::text(text));
    }
    items.push(Item::sep());
    items.push(Item::new(1, yes).hot(true));
    items.push(Item::new(2, no));
    show("dialog-confirm", items, POINT::default(), false, move |pick| {
        if pick == Some(1) {
            on_yes();
        }
    });
}

/// Like `confirm`, but `on_pick` hears both answers: true = yes, false = no or closed.
pub fn confirm_choice(title: &str, text: &str, yes: &str, no: &str, on_pick: impl FnOnce(bool) + 'static) {
    let mut items = vec![Item::heading(title)];
    if !text.is_empty() {
        items.push(Item::text(text));
    }
    items.push(Item::sep());
    items.push(Item::new(1, yes).hot(true));
    items.push(Item::new(2, no));
    // Own key: it is often shown right after a `confirm` closed.
    show("dialog-choice", items, POINT::default(), false, move |pick| on_pick(pick == Some(1)));
}

/// A site asks for a permission (camera, location...): Allow or Block, both
/// remembered by the caller. `on_answer(None)`: closed without an answer
/// (denied this time only).
pub fn ask_permission(title: &str, text: &str, on_answer: impl FnOnce(Option<bool>) + 'static) {
    let (title, text) = (crate::i18n::tr(title), crate::i18n::tr(text));
    let items = vec![
        Item::heading(&title),
        Item::text(&text),
        Item::sep(),
        Item::new(1, crate::i18n::tr("Allow")).hot(true),
        Item::new(2, crate::i18n::tr("Block")),
    ];
    show("dialog-permission", items, POINT::default(), false, move |pick| {
        on_answer(match pick {
            Some(1) => Some(true),
            Some(2) => Some(false),
            _ => None,
        })
    });
}

/// Themed message with an OK button. The first line is the title.
pub fn message(text: &str) {
    let (title, body) = match text.split_once("\n\n").or_else(|| text.split_once('\n')) {
        Some((t, b)) => (t.trim(), b.trim()),
        None => (text.trim(), ""),
    };
    let mut items = vec![Item::heading(title)];
    if !body.is_empty() {
        items.push(Item::text(body));
    }
    items.push(Item::sep());
    items.push(Item::new(1, crate::i18n::tr("OK")).hot(true));
    show("dialog-message", items, POINT::default(), false, |_| {});
}

/// Replaces the items of the open menu (e.g. after a reorder).
pub fn refresh(items: Vec<Item>) {
    post(serde_json::json!({ "type": "items", "items": items_json(&items) }).to_string());
}

fn on_message(json: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
    let num = |k: &str| v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0);
    match v.get("cmd").and_then(|c| c.as_str()).unwrap_or("") {
        "ready" => page_ready(),
        "size" => place(num("w"), num("h"), num("dpr"), num("iw")),
        "pick" => finish(Some(num("id") as i64), true),
        "close" => finish(None, true),
        "act" => {
            if let Some(Some(mut f)) = with(|p| p.on_act.take()) {
                f(v.get("data").unwrap_or(&serde_json::Value::Null));
                with(|p| {
                    if p.on_act.is_none() && p.on_pick.is_some() {
                        p.on_act = Some(f);
                    }
                });
            }
        }
        c @ ("reorder" | "drag_out") => {
            if let Some(Some(mut f)) = with(|p| p.on_reorder.take()) {
                // to == DROPPED_OUTSIDE: the item was let go outside the menu.
                let to = if c == "drag_out" { DROPPED_OUTSIDE } else { num("to") as usize };
                f(num("from") as usize, to);
                with(|p| {
                    if p.on_reorder.is_none() && p.visible {
                        p.on_reorder = Some(f);
                    }
                });
            }
        }
        _ => {}
    }
}

/// Positions the popup for content of w x h CSS pixels and shows it.
/// The address bar's suggestions: shown without taking the keyboard (you keep typing in the bar).
pub const PASSIVE: &str = "suggest";

fn place(wc: f64, hc: f64, dpr: f64, inner_w: f64) {
    let Some((hwnd, mut anchor, right, ctrl, open, was_visible, center, passive)) =
        with(|p| (p.hwnd, p.anchor, p.right, p.controller.clone(), p.on_pick.is_some(), p.visible, p.center, p.key == PASSIVE))
    else {
        return;
    };
    if !open || hwnd.is_invalid() || wc < 1.0 {
        return;
    }
    let (dpi, zoom) = app::with(|s| (s.dpi as f64, ui::zoom(s))).unwrap_or((96.0, 1.0));
    // Screen pixels per CSS pixel of the menu page, straight from its WebView:
    // RasterizationScale (monitor scale and Windows text size, see the WebView2
    // docs) x ZoomFactor (interface scale). Not guessed from the main window
    // (that came out too small with text scaling), and not measured from the
    // window (a size report can arrive after the window changed: double size).
    let _ = (dpr, inner_w, was_visible);
    let mut scale = dpi / 96.0 * zoom;
    if let Some(c) = &ctrl {
        unsafe {
            let (mut rs, mut zf) = (0.0f64, 0.0f64);
            let ok_r = windows::core::Interface::cast::<ICoreWebView2Controller3>(c).and_then(|c3| c3.RasterizationScale(&mut rs)).is_ok();
            let ok_z = c.ZoomFactor(&mut zf).is_ok();
            if ok_r && ok_z && rs > 0.25 && rs < 8.0 && zf > 0.1 && zf < 8.0 {
                scale = rs * zf;
            }
        }
    }
    unsafe {
        let mon = MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        let wa = mi.rcWork;
        let fix = with(|p| p.fix.get(&p.key).copied().unwrap_or((0, 0))).unwrap_or((0, 0));
        let w = ((wc * scale).ceil() as i32 + fix.0).min(wa.right - wa.left);
        let h = ((hc * scale).ceil() as i32 + fix.1).min(wa.bottom - wa.top);
        if center {
            // Dialog: horizontally centred, a third of the way down the browser window.
            let mut wr = RECT::default();
            let _ = GetWindowRect(app::hwnd(), &mut wr);
            anchor = POINT { x: (wr.left + wr.right) / 2 - w / 2, y: wr.top + ((wr.bottom - wr.top) / 3 - h / 2).max(60) };
        }
        let x = (if right && !center { anchor.x - w } else { anchor.x }).clamp(wa.left, (wa.right - w).max(wa.left));
        let mut y = anchor.y;
        if y + h > wa.bottom {
            y = if anchor.y - h >= wa.top { anchor.y - h } else { wa.bottom - h };
        }
        let rgn = if squircle() {
            squircle_region(w, h, menu_radius() as f64 * scale)
        } else {
            // CreateRoundRectRgn takes the corner *diameter*: 2 x the CSS radius of the menu box.
            let d = (2.0 * menu_radius() as f64 * scale).round() as i32;
            CreateRoundRectRgn(0, 0, w + 1, h + 1, d, d)
        };
        SetWindowRgn(hwnd, Some(rgn), true);
        let _ = SetWindowPos(hwnd, Some(HWND_TOP), x, y, w, h, if passive { SWP_SHOWWINDOW | SWP_NOACTIVATE } else { SWP_SHOWWINDOW });
        // repaint the window background in the current theme colour
        let _ = InvalidateRect(Some(hwnd), None, true);
        if let Some(c) = &ctrl {
            let _ = c.SetBounds(RECT { left: 0, top: 0, right: w, bottom: h });
            let _ = c.SetIsVisible(true);
        }
        with(|p| {
            p.visible = true;
            p.fit_tries = 0;
        });
        // Shortly after: check against the real content that nothing is cut off.
        SetTimer(Some(hwnd), FIT_TIMER, 120, None);
        if !was_visible {
            // Watch for clicks outside the menu (works even if Windows did not
            // give the menu window focus, e.g. after a right-click).
            OUTSIDE_PREV.with(|c| c.set(mouse_buttons_down()));
            FG_AT_SHOW.with(|c| c.set(GetForegroundWindow().0 as isize));
            SetTimer(Some(hwnd), OUTSIDE_TIMER, 30, None);
            if !passive {
                let _ = SetForegroundWindow(hwnd);
                if let Some(c) = &ctrl {
                    let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                }
                post("{\"type\":\"focus\"}".into());
            }
        }
    }
}

/// Hides the popup and reports the result to whoever opened it.
fn finish(result: Option<i64>, activate_main: bool) {
    let Some((hwnd, f, ctrl)) = with(|p| {
        p.visible = false;
        p.on_reorder = None;
        p.on_act = None;
        p.hidden = if activate_main { None } else { Some((p.key.clone(), Instant::now())) };
        (p.hwnd, p.on_pick.take(), p.controller.clone())
    }) else {
        return;
    };
    unsafe {
        let _ = KillTimer(Some(hwnd), OUTSIDE_TIMER);
        let _ = ShowWindow(hwnd, SW_HIDE);
        // Hidden: no rendering and low memory until the next menu. (Not suspended:
        // a suspended page can miss the next menu's message, and an idle hidden
        // menu page uses no CPU anyway.)
        if let Some(c) = &ctrl {
            let _ = c.SetIsVisible(false);
            crate::webview::set_memory_low(c, true);
        }
        if activate_main {
            let _ = SetForegroundWindow(app::hwnd());
        }
    }
    post("{\"type\":\"hide\"}".into());
    if let Some(f) = f {
        f(result);
    }
}

const OUTSIDE_TIMER: usize = 7;
const FIT_TIMER: usize = 8;

/// The shown window against its content, with real measurements taken at the
/// same moment: the page's content size and visible size (CSS px) and the
/// window's size (px). If the content doesn't fit, the window grows by exactly
/// what is missing. Whatever the scale turned out to be, nothing stays cut off.
fn verify_fit() {
    let Some((hwnd, wv, visible, tries)) = with(|p| (p.hwnd, p.webview.clone(), p.visible, p.fit_tries)) else { return };
    let Some(wv) = wv else { return };
    if !visible || tries >= 4 {
        return;
    }
    with(|p| p.fit_tries += 1);
    const JS: &str = "(function(){var m=document.getElementById('m');if(!m)return '';m.style.maxHeight='none';m.style.minHeight='0';var r=m.getBoundingClientRect();var sh=m.scrollHeight,sw=m.scrollWidth;m.style.maxHeight='';m.style.minHeight='';return JSON.stringify({w:Math.ceil(Math.max(r.width,sw)),h:Math.ceil(Math.max(r.height,sh)),iw:innerWidth,ih:innerHeight});})()";
    unsafe {
        let _ = wv.ExecuteScript(
            &HSTRING::from(JS),
            &ExecuteScriptCompletedHandler::create(Box::new(move |res, json| {
                if res.is_err() {
                    return Ok(());
                }
                let text = serde_json::from_str::<String>(&json).unwrap_or_default();
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return Ok(()) };
                let n = |k: &str| v[k].as_f64().unwrap_or(0.0);
                let (w, h, iw, ih) = (n("w"), n("h"), n("iw"), n("ih"));
                if iw < 10.0 || ih < 10.0 || !with(|p| p.visible).unwrap_or(false) {
                    return Ok(());
                }
                grow_to_fit(hwnd, w, h, iw, ih);
                Ok(())
            })),
        );
    }
}

fn grow_to_fit(hwnd: HWND, w: f64, h: f64, iw: f64, ih: f64) {
    unsafe {
        let mut rc = RECT::default();
        let mut wr = RECT::default();
        if GetClientRect(hwnd, &mut rc).is_err() || GetWindowRect(hwnd, &mut wr).is_err() {
            return;
        }
        let (cw, ch) = (rc.right, rc.bottom);
        // Screen px per CSS px, as it really is right now.
        let (sx, sy) = (cw as f64 / iw, ch as f64 / ih);
        let need_w = (w * sx).ceil() as i32;
        let need_h = (h * sy).ceil() as i32;
        // Fits, without more than 2 px left over.
        if need_w <= cw + 1 && need_h <= ch + 1 && need_h >= ch - 2 {
            return;
        }
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        let wa = mi.rcWork;
        // Wider if needed (never narrower: wrapped text would change the height),
        // and exactly as tall as the content.
        let nw = need_w.max(cw).min(wa.right - wa.left);
        let nh = need_h.max(40).min(wa.bottom - wa.top);
        // Remember it for the next placements of this kind (within a quarter of the size).
        with(|p| {
            let e = p.fix.entry(p.key.clone()).or_insert((0, 0));
            e.0 = (e.0 + nw - cw).clamp(-nw / 4, nw / 4);
            e.1 = (e.1 + nh - ch).clamp(-nh / 4, nh / 4);
        });
        let x = wr.left.clamp(wa.left, (wa.right - nw).max(wa.left));
        let mut y = wr.top;
        if y + nh > wa.bottom {
            y = (wa.bottom - nh).max(wa.top);
        }
        util::log(&format!(
            "popup fit: content {w}x{h} css, page {iw}x{ih} css, window {cw}x{ch} px -> {nw}x{nh} px"
        ));
        let scale = sy.max(0.25);
        let rgn = if squircle() {
            squircle_region(nw, nh, menu_radius() as f64 * scale)
        } else {
            let d = (2.0 * menu_radius() as f64 * scale).round() as i32;
            CreateRoundRectRgn(0, 0, nw + 1, nh + 1, d, d)
        };
        SetWindowRgn(hwnd, Some(rgn), true);
        let _ = SetWindowPos(hwnd, Some(HWND_TOP), x, y, nw, nh, SWP_NOACTIVATE);
        let _ = InvalidateRect(Some(hwnd), None, true);
        if let Some(Some(c)) = with(|p| p.controller.clone()) {
            let _ = c.SetBounds(RECT { left: 0, top: 0, right: nw, bottom: nh });
        }
        // and check once more once it has its new size
        SetTimer(Some(hwnd), FIT_TIMER, 120, None);
    }
}

thread_local! {
    static OUTSIDE_PREV: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Foreground window when the menu opened (switching away from it closes the menu).
    static FG_AT_SHOW: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}

fn mouse_buttons_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
    unsafe { [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|k| GetAsyncKeyState(k.0 as i32) as u16 & 0x8000 != 0) }
}

/// Timer while a menu is open: a mouse press outside it, or switching to
/// another app, closes it.
fn check_outside(hwnd: HWND) {
    unsafe {
        let down = mouse_buttons_down();
        let pressed = down && !OUTSIDE_PREV.with(|c| c.replace(down));
        if !down {
            OUTSIDE_PREV.with(|c| c.set(false));
        }
        let fg = GetForegroundWindow();
        let other_app = fg != hwnd && fg != app::hwnd() && !fg.is_invalid() && fg.0 as isize != FG_AT_SHOW.with(|c| c.get());
        let mut outside = false;
        if pressed {
            let mut pt = POINT::default();
            let mut rc = RECT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = GetWindowRect(hwnd, &mut rc);
            outside = pt.x < rc.left || pt.x >= rc.right || pt.y < rc.top || pt.y >= rc.bottom;
        }
        if outside || other_app {
            finish(None, false);
        }
    }
}

pub fn is_open() -> bool {
    with(|p| p.visible).unwrap_or(false)
}

unsafe extern "system" fn popup_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ACTIVATE => {
                // Clicked somewhere else: close (posted, never inside SetWindowPos).
                if wp.0 & 0xFFFF == 0 {
                    util::post(hwnd, WM_POPUP_DISMISS, 0, 0);
                }
                LRESULT(0)
            }
            WM_POPUP_DISMISS => {
                if is_open() && GetForegroundWindow() != hwnd {
                    finish(None, false);
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == FIT_TIMER => {
                let _ = KillTimer(Some(hwnd), FIT_TIMER);
                if is_open() {
                    verify_fit();
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == OUTSIDE_TIMER => {
                if is_open() {
                    check_outside(hwnd);
                } else {
                    let _ = KillTimer(Some(hwnd), OUTSIDE_TIMER);
                }
                LRESULT(0)
            }
            // The window itself in the theme's panel colour: at the cut corners
            // it shows next to the WebView, and unpainted it was white / black.
            WM_ERASEBKGND => {
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let col = app::with(|s| ui::palette_color(&s.settings, "panel")).unwrap_or(windows::Win32::Foundation::COLORREF(0x1f1f1f));
                let br = CreateSolidBrush(col);
                FillRect(HDC(wp.0 as _), &rc, br);
                let _ = DeleteObject(br.into());
                LRESULT(1)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
