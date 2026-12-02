// The icon the desktop shows for a file (from its icon theme, by file type),
// as a data URL for BrowserCraft's menus and the Downloads page. Cached per type.
use std::cell::RefCell;
use std::collections::HashMap;

use gtk::prelude::*;

thread_local! {
    static CACHE: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// Icon for `path` ("" when the theme has none). UI thread.
pub fn data_url(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    let key = format!(".{ext}");
    if let Some(v) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return v;
    }
    let url = load(if ext.is_empty() { "file" } else { name }).unwrap_or_default();
    CACHE.with(|c| c.borrow_mut().insert(key, url.clone()));
    url
}

fn load(name: &str) -> Option<String> {
    let (ct, _) = gtk::gio::content_type_guess(Some(name), &[]);
    let icon = gtk::gio::content_type_get_icon(&ct);
    let theme = gtk::IconTheme::default()?;
    let info = theme.lookup_by_gicon(&icon, 32, gtk::IconLookupFlags::FORCE_SIZE)?;
    let file = info.filename()?;
    let bytes = std::fs::read(&file).ok()?;
    let mime = if file.extension().is_some_and(|e| e == "svg") { "image/svg+xml" } else { "image/png" };
    Some(format!("data:{mime};base64,{}", gtk::glib::base64_encode(&bytes)))
}

/// The font families installed (Settings -> Appearance -> Font).
pub fn fonts() -> Vec<String> {
    let out = std::process::Command::new("fc-list").args([":", "family"]).output();
    let mut list: Vec<String> = out
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|l| l.split(',').next())
                .map(|l| l.trim().replace('\\', ""))
                .filter(|l| !l.is_empty() && !l.starts_with('.'))
                .collect()
        })
        .unwrap_or_default();
    list.sort_by_key(|n| n.to_lowercase());
    list.dedup();
    list
}
