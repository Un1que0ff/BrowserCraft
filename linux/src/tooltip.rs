// Tooltips of the bar (a tab's full name, button names) in BrowserCraft's own colours
// and font instead of the desktop's: a small borderless window under the mouse.
use std::cell::RefCell;

use gtk::prelude::*;

use crate::app;
use crate::popup::POINT;

struct Tip {
    window: gtk::Window,
    label: gtk::Label,
    css: gtk::CssProvider,
}

thread_local! {
    static TIP: RefCell<Option<Tip>> = const { RefCell::new(None) };
}

fn create() -> Option<()> {
    if TIP.with(|t| t.borrow().is_some()) {
        return Some(());
    }
    let main = app::with(|s| s.window.clone())?;
    let window = gtk::Window::new(gtk::WindowType::Popup);
    window.set_type_hint(gtk::gdk::WindowTypeHint::Tooltip);
    window.set_transient_for(Some(&main));
    window.set_accept_focus(false);
    let label = gtk::Label::new(None);
    label.set_line_wrap(true);
    label.set_max_width_chars(60);
    label.set_xalign(0.0);
    let css = gtk::CssProvider::new();
    // The colours, border and padding are on a box around the label (GTK
    // ignores padding on the window itself).
    let frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
    for w in [window.upcast_ref::<gtk::Widget>(), frame.upcast_ref(), label.upcast_ref()] {
        w.style_context().add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
    }
    window.style_context().add_class("suppa-tipwin");
    frame.style_context().add_class("suppa-tip");
    frame.add(&label);
    window.add(&frame);
    frame.show_all();
    TIP.with(|t| *t.borrow_mut() = Some(Tip { window, label, css }));
    Some(())
}

/// Shows `text` near the screen point `at` (the mouse).
pub fn show(text: &str, at: POINT) {
    if text.trim().is_empty() || create().is_none() {
        return;
    }
    let (panel, fg, border, font, size, zoom) = app::with(|s| {
        let st = &s.settings;
        let c = st.colors();
        let get = |n: &str, d: &str| c.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).unwrap_or_else(|| d.to_string());
        let (dp, df, db) = if st.dark { ("#262626", "#ececec", "#3a3a3a") } else { ("#ffffff", "#1c1c1c", "#d4d4d4") };
        (get("panel", dp), get("fg", df), get("border", db), st.ui_font.clone(), st.text_size, crate::ui::zoom(st))
    })
    .unwrap_or_default();
    let px = (12.0 * size.max(50) as f64 / 100.0 * zoom.max(0.5)).round();
    let family = if font.is_empty() { "\"Segoe UI\", \"Inter\", \"Cantarell\", sans-serif".to_string() } else { format!("\"{}\"", font.replace('"', "")) };
    TIP.with(|t| {
        let t = t.borrow();
        let Some(t) = t.as_ref() else { return };
        let _ = t.css.load_from_data(
            format!(
                ".suppa-tipwin {{ background: {panel}; }} .suppa-tip {{ background: {panel}; border: 1px solid {border}; padding: 5px 9px; }} \
                 label {{ color: {fg}; font-family: {family}; font-size: {px}px; }}"
            )
            .as_bytes(),
        );
        t.label.set_text(text);
        // Short texts stay on one line (a wrapping label would fold them to its minimum width).
        t.label.set_line_wrap(text.chars().count() > 60);
        t.window.resize(1, 1);
        let (_, nat) = t.window.preferred_size();
        let wa = gtk::gdk::Display::default()
            .and_then(|d| d.monitor_at_point(at.x, at.y))
            .map(|m| m.workarea())
            .map(|r| (r.x(), r.y(), r.width(), r.height()))
            .unwrap_or((0, 0, 1920, 1080));
        let x = at.x.clamp(wa.0, (wa.0 + wa.2 - nat.width).max(wa.0));
        let mut y = at.y;
        if y + nat.height > wa.1 + wa.3 {
            y = at.y - nat.height - 34;
        }
        t.window.resize(nat.width.max(1), nat.height.max(1));
        t.window.move_(x, y);
        t.window.show();
    });
}

pub fn hide() {
    TIP.with(|t| {
        if let Some(t) = t.borrow().as_ref() {
            t.window.hide();
        }
    });
}
