// Desktop notifications (Settings -> Privacy -> Notifications, on by default):
//  * websites' notifications (the Notifications API) are shown as desktop
//    notifications; with the setting off websites can't ask for them at all;
//  * BrowserCraft's own: a download or saved video finished while BrowserCraft is not in front.
// Clicking a notification brings BrowserCraft back (to the tab that sent it, or the downloads).
use gtk::gio;
use gtk::prelude::*;

use crate::app;

/// Click on a notification: what to do.
pub enum Click {
    Downloads,
    Tab(u32),
    Nothing,
}

pub fn enabled() -> bool {
    app::with(|s| s.settings.notifications).unwrap_or(true)
}

/// The actions a notification click runs (registered once at start).
pub fn register(app_: &gtk::Application) {
    let dl = gio::SimpleAction::new("show-downloads", None);
    dl.connect_activate(|_, _| {
        present();
        crate::downloads::open_page();
    });
    app_.add_action(&dl);
    let tab = gio::SimpleAction::new("show-tab", Some(gtk::glib::VariantTy::UINT32));
    tab.connect_activate(|_, p| {
        present();
        if let Some(id) = p.and_then(|v| v.get::<u32>()) {
            if let Some(i) = app::with(|s| s.tab_index(id)).flatten() {
                crate::tabs::activate(i);
            }
        }
    });
    app_.add_action(&tab);
    let front = gio::SimpleAction::new("show-window", None);
    front.connect_activate(|_, _| present());
    app_.add_action(&front);
}

fn present() {
    if let Some(w) = app::with(|s| s.window.clone()) {
        w.present();
    }
}

/// Shows a desktop notification (UI thread).
pub fn show(title: &str, text: &str, click: Click) {
    if !enabled() {
        return;
    }
    let Some(app_) = gio::Application::default() else { return };
    let n = gio::Notification::new(title);
    if !text.is_empty() {
        n.set_body(Some(text));
    }
    n.set_icon(&gio::ThemedIcon::new("browsercraft"));
    match click {
        Click::Downloads => n.set_default_action("app.show-downloads"),
        Click::Tab(id) => n.set_default_action_and_target_value("app.show-tab", Some(&id.to_variant())),
        Click::Nothing => n.set_default_action("app.show-window"),
    }
    app_.send_notification(None, &n);
}

/// BrowserCraft is the window in front (then its own notifications aren't needed).
pub fn in_front() -> bool {
    app::with(|s| s.window.is_active()).unwrap_or(false)
}
