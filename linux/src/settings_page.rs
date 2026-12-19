// The Settings tab (browsercraft://settings/ = scripts/settings.html, the same page as
// on Windows). The page asks for the current values with {cmd:"get"}, changes
// one with {cmd:"set", key, value} and runs buttons with {cmd:"action", name}.
use webkit2gtk::WebView;

use crate::app::{self, *};
use crate::settings::{self, SEARCH_ENGINES};
use crate::{tabs, ui, util};

pub fn on_message(view: &WebView, json: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
    match v.get("cmd").and_then(|c| c.as_str()).unwrap_or("") {
        "get" => send_state(view),
        // Settings -> Passwords / Addresses and payments.
        c @ ("wallet" | "pw") => crate::vault::on_settings_message(view, c, &v),
        // Site permissions: {cmd:"perm", op:"list"|"set"|"remove"|"clear", site, kind, value}
        "perm" => {
            let list = crate::permissions::on_settings(&v);
            tabs::run_js(view, &format!("window.__suppaRecv && window.__suppaRecv({list})"));
        }
        "set" => {
            let key = v.get("key").and_then(|k| k.as_str()).unwrap_or("").to_string();
            let value = v.get("value").cloned().unwrap_or(serde_json::Value::Null);
            set(&key, &value);
            send_state(view);
        }
        "action" => {
            let name = v.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
            let cmd = match name.as_str() {
                "clear_data" => CMD_CLEAR_DATA,
                "open_scripts" => CMD_OPEN_SCRIPTS,
                "open_data" => CMD_OPEN_DATA_DIR,
                "update_lists" => CMD_UPDATE_LISTS,
                "update" => CMD_UPDATE,
                "log" => CMD_OPEN_LOG,
                "incognito" => CMD_NEW_INCOGNITO,
                "make_default" => CMD_MAKE_DEFAULT,
                "check_update" => CMD_CHECK_UPDATE,
                "whats_new" => CMD_WHATS_NEW,
                "history" => CMD_HISTORY,
                "downloads" => CMD_DOWNLOADS,
                "download_dir" => CMD_DL_FOLDER,
                "download_dir_reset" => CMD_DL_FOLDER_RESET,
                "feature" => CMD_FEATURE,
                "bug" => CMD_BUG,
                "donate" => CMD_DONATE,
                "clear_history" => {
                    app::later(|| {
                        crate::popup::confirm("Delete all history?", "Pages you visited are removed from BrowserCraft's history and the start page shortcuts.", "Delete", "Cancel", |yes| {
                            if yes {
                                crate::history::clear(0);
                            }
                        })
                    });
                    return;
                }
                "import_passwords" => {
                    app::later(import_passwords);
                    return;
                }
                "export_passwords" => {
                    app::later(export_passwords);
                    return;
                }
                "clear_passwords" => {
                    app::later(|| {
                        crate::popup::confirm("Delete all saved passwords?", "This cannot be undone.", "Delete all", "Cancel", |yes| {
                            if yes {
                                crate::vault::clear_logins();
                                broadcast_passwords();
                            }
                        })
                    });
                    return;
                }
                "store" | "backup" | "restore" | "import" | "load_unpacked" => {
                    app::later(move || {
                        crate::popup::message(&format!(
                            "Not in the Linux version yet\n\"{}\" is only available in BrowserCraft for Windows for now.",
                            match name.as_str() {
                                "store" | "load_unpacked" => "Extensions",
                                "import" => "Import bookmarks",
                                _ => "Backup and restore",
                            }
                        ))
                    });
                    return;
                }
                _ => return,
            };
            app::post_command(cmd);
        }
        _ => {}
    }
}

/// Refreshes every open Settings tab (e.g. after the theme changed from the menu).
pub fn broadcast() {
    let views = app::with(|s| {
        s.tabs
            .iter()
            .filter(|t| t.url.starts_with(tabs::SETTINGS_URL))
            .filter_map(|t| t.view.clone())
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for v in &views {
        send_state(v);
    }
}

pub fn send_state(view: &WebView) {
    let json = app::with(|s| {
        let st = &s.settings;
        let mut j = serde_json::json!({
            "type": "settings",
            "home": st.home,
            "search": st.search,
            "engines": SEARCH_ENGINES.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
            "dark": st.dark,
            "accent": st.accent,
            "radius": st.radius,
            "ui_scale": st.ui_scale,
            "on_accent": st.on_accent,
            // The colours to paint with (the choices above are for the buttons).
            "accent_color": settings::page_accent(&crate::ui::accent_for_bar(st)),
            "on_accent_color": settings::ink_for(&settings::page_accent(&crate::ui::accent_for_bar(st)), &st.on_accent),
            "bar_pos": st.bar_pos,
            // One bar panel on Linux: every row is where the bar is.
            "tabs_pos": st.bar_pos,
            "nav_pos": st.bar_pos,
            "saved_pos": st.bar_pos,
            "theme": st.theme_name(),
            "corner_shape": st.corner_shape,
            "icon_pack": st.icon_pack,
            "tab_corners": st.tab_corners,
            "row_order": st.row_order,
            "colors": ui::custom_colors_json(st),
            "palette": ui::colors_json(st),
            "windows_accent": ui::system_accent(),
            "adblock": st.adblock,
            "cookies": st.auto_cookies,
            "passwords": st.save_passwords,
            "autofill": st.autofill,
            "saved_bar": st.show_saved,
            "is_default": crate::window::is_default_browser(),
            "restore": st.restore_session,
            "sleep": st.sleep_minutes,
            "discard": st.discard_minutes,
            "allow": st.allow,
            "extensions": Vec::<String>::new(),
            "version": env!("CARGO_PKG_VERSION"),
            "platform": "linux",
            "engine": crate::window::engine_version(),
            "scripts": crate::scripts::dir().display().to_string(),
            "data": util::data_dir().display().to_string(),
        });
        // Added separately (one json! this long hits the macro's recursion limit).
        if let Some(m) = j.as_object_mut() {
            m.insert("cookie_mode".into(), st.cookie_mode.clone().into());
            m.insert("language".into(), st.language.clone().into());
            m.insert("lang".into(), crate::i18n::resolve(&st.language).into());
            m.insert("windows_lang".into(), crate::i18n::windows_lang().into());
            m.insert("languages".into(), serde_json::json!(crate::i18n::names()));
            m.insert("ui_font".into(), st.ui_font.clone().into());
            m.insert("text_size".into(), st.text_size.into());
            m.insert("fonts".into(), serde_json::json!(fonts()));
            m.insert("show_donate".into(), st.show_donate.into());
            m.insert("notifications".into(), st.notifications.into());
            m.insert("http_warning".into(), st.http_warning.into());
            m.insert("google_web_only".into(), st.google_web_only.into());
            m.insert("search_suggestions".into(), st.search_suggestions.into());
            m.insert("clean_links".into(), st.clean_links.into());
            m.insert("fill_forms".into(), st.fill_forms.into());
            m.insert("offer_save".into(), st.offer_save.into());
            m.insert("vault_key".into(), crate::vault::key_place().into());
            m.insert("flash".into(), st.flash.into());
            m.insert("adblock_options".into(), crate::filter_lists::settings_json(st));
            m.insert("reader_font".into(), st.reader_font.clone().into());
            m.insert("reader_size".into(), st.reader_size.into());
            m.insert("auto_update".into(), st.auto_update.into());
            m.insert("download_dir".into(), crate::downloads::folder().display().to_string().into());
            m.insert("download_dir_custom".into(), (!st.download_dir.is_empty()).into());
            m.insert("player_button".into(), st.player_button.into());
            m.insert("dl_button".into(), st.dl_button.into());
            for (k, v) in st.look_json() {
                m.insert(k.into(), v);
            }
            if st.theme_system {
                m.insert("theme".into(), "system".into());
            }
        }
        j.to_string()
    });
    if let Some(json) = json {
        tabs::run_js(view, &format!("window.__suppaRecv({json})"));
    }
}

fn set(key: &str, v: &serde_json::Value) {
    let b = v.as_bool().unwrap_or(false);
    let n = v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(0);
    let text = v.as_str().unwrap_or("").trim().to_string();
    let mut theme_changed = false;
    let mut scripts_changed = false;
    let mut layout_changed = false;
    let mut adblock_changed = false;
    let mut lists_changed = false;
    let mut lang_changed = false;
    let mut bar_buttons = false;
    // Look: pixel shift, tab style, animations, glow (settings.rs set_look).
    let mut shift_changed = false;
    app::with(|s| {
        let st = &mut s.settings;
        if let Some(shift) = st.set_look(key, b, n, &text) {
            shift_changed = shift;
            theme_changed = true;
        }
        match key {
            "home" => {
                st.home = if text.is_empty() {
                    settings::DEFAULT_HOME.to_string()
                } else {
                    let u = util::normalize_input(&text, st.search_base());
                    if u.is_empty() { settings::DEFAULT_HOME.to_string() } else { u }
                }
            }
            "search" => st.search = (n as usize).min(SEARCH_ENGINES.len() - 1),
            "dark" => {
                st.theme_system = false;
                st.set_dark(b);
                theme_changed = true;
            }
            "theme" if text == "system" => {
                st.theme_system = true;
                st.set_dark(ui::system_dark());
                theme_changed = true;
            }
            "theme" => {
                st.theme_system = false;
                st.set_theme(&text);
                theme_changed = true;
            }
            "corner_shape" => {
                st.corner_shape = settings::valid_corner_shape(&text);
                theme_changed = true;
            }
            "icon_pack" => {
                st.icon_pack = settings::valid_icon_pack(&text);
                theme_changed = true;
            }
            "tab_corners" => {
                st.tab_corners = settings::valid_tab_corners(&text);
                theme_changed = true;
            }
            // Per-row places are Windows-only; on Linux the whole bar moves.
            "row_pos" => {
                st.set_bar_pos(v.get("pos").and_then(|x| x.as_str()).unwrap_or("top"));
                theme_changed = true;
                layout_changed = true;
            }
            "accent" => {
                st.accent = settings::valid_accent(&text);
                theme_changed = true;
            }
            "radius" => {
                st.radius = settings::clamp_row(n as i32, settings::RADIUS);
                theme_changed = true;
            }
            "bar_pos" => {
                st.set_bar_pos(&text);
                theme_changed = true;
                layout_changed = true;
            }
            "row_order" => {
                st.row_order = settings::valid_order(&text);
                theme_changed = true;
            }
            "on_accent" => {
                st.on_accent = settings::valid_on_accent(&text);
                theme_changed = true;
            }
            "ui_scale" => {
                st.ui_scale = settings::clamp_row(n as i32, settings::UI_SCALE);
                layout_changed = true;
            }
            "color" => {
                let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("");
                let hex = v.get("hex").and_then(|x| x.as_str());
                st.set_color(name, hex);
                theme_changed = true;
            }
            "colors_reset" => {
                st.reset_colors();
                theme_changed = true;
            }
            "adblock" => {
                st.adblock = b;
                adblock_changed = true;
                scripts_changed = true;
            }
            "cookies" => {
                st.auto_cookies = b;
                scripts_changed = true;
            }
            "passwords" => {
                st.save_passwords = b;
                scripts_changed = true;
            }
            "fill_forms" => {
                st.fill_forms = b;
                scripts_changed = true;
            }
            "offer_save" => st.offer_save = b,
            "autofill" => st.autofill = b,
            "restore" => st.restore_session = b,
            "saved_bar" => {
                st.show_saved = b;
                theme_changed = true;
                layout_changed = true;
            }
            "sleep" => st.sleep_minutes = n.clamp(1, 600),
            "discard" => st.discard_minutes = n.min(1440),
            "allow_remove" => {
                st.allow.retain(|a| *a != text);
                scripts_changed = true;
            }
            "cookie_mode" => {
                st.cookie_mode = if text == "all" { "all".into() } else { "necessary".into() };
                scripts_changed = true;
            }
            "language" => {
                st.language = if crate::i18n::LANGS.contains(&text.as_str()) { text.clone() } else { "auto".into() };
                lang_changed = true;
            }
            "show_donate" => st.show_donate = b,
            "notifications" => st.notifications = b,
            "http_warning" => st.http_warning = b,
            "google_web_only" => st.google_web_only = b,
            "search_suggestions" => st.search_suggestions = b,
            "clean_links" => st.clean_links = b,
            // Settings -> Privacy -> Ad blocker: a filter list on / off, YouTube and Spotify.
            "adblock_list" => {
                let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
                let on = v.get("on").and_then(|x| x.as_bool()).unwrap_or(false);
                if crate::filter_lists::LISTS.iter().any(|l| l.id == id) {
                    st.adblock_lists.retain(|x| x != id);
                    if on {
                        st.adblock_lists.push(id.to_string());
                    }
                    lists_changed = true;
                }
            }
            "yt_skip" => {
                st.yt_skip = b;
                scripts_changed = true;
            }
            "yt_shorts" => {
                st.yt_shorts = b;
                scripts_changed = true;
            }
            "spotify_ads" => {
                st.spotify_ads = b;
                lists_changed = true;
            }
            "flash" => {
                st.flash = b;
                scripts_changed = true;
            }
            "reader_font" => st.reader_font = if text == "sans" { "sans" } else { "serif" }.to_string(),
            "reader_size" => st.reader_size = settings::clamp_row(n as i32, settings::READER_SIZE),
            "auto_update" => st.auto_update = b,
            "ui_font" => {
                // A font name only (it goes into the pages' styles).
                st.ui_font = text.chars().filter(|c| c.is_alphanumeric() || " -_.".contains(*c)).take(80).collect();
                lang_changed = true;
            }
            "text_size" => {
                st.text_size = settings::clamp_row(n as i32, settings::TEXT_SIZE);
                lang_changed = true;
            }
            "player_button" => {
                st.player_button = b;
                bar_buttons = true;
            }
            "dl_button" => {
                st.dl_button = b;
                bar_buttons = true;
            }
            _ => return,
        }
        settings::save(&s.settings);
    });
    if theme_changed || lang_changed {
        ui::push_theme();
    }
    if shift_changed {
        ui::shift_restart();
    }
    if lang_changed {
        broadcast();
    }
    if bar_buttons {
        crate::downloads::sync_bar();
        crate::media::sync_bar();
    }
    if scripts_changed {
        tabs::apply_scripts_setting();
    }
    if lists_changed {
        // The engine is rebuilt with the new lists (new ones are downloaded first).
        crate::adblock::start(false);
    }
    if adblock_changed {
        crate::adblock::reattach_all();
        ui::request_sync();
    }
    if layout_changed {
        ui::layout();
    }
}

/// Shows / hides the saved-tabs bar (Settings, or right-click the bar).
pub fn set_saved_bar(on: bool) {
    set("saved_bar", &serde_json::Value::Bool(on));
    broadcast();
}

/// Installed fonts, read once (Settings -> Appearance -> Font).
fn fonts() -> &'static Vec<String> {
    static F: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    F.get_or_init(crate::fileicon::fonts)
}

/// Every open Settings tab gets the new password list.
fn broadcast_passwords() {
    let views = app::with(|s| s.tabs.iter().filter(|t| t.url.starts_with(tabs::SETTINGS_URL)).filter_map(|t| t.view.clone()).collect::<Vec<_>>()).unwrap_or_default();
    for v in &views {
        crate::vault::on_settings_message(v, "pw", &serde_json::json!({ "op": "list" }));
    }
}

fn file_dialog(title: &str, save: bool) -> Option<std::path::PathBuf> {
    use gtk::prelude::*;
    let w = app::with(|s| s.window.clone());
    let action = if save { gtk::FileChooserAction::Save } else { gtk::FileChooserAction::Open };
    let dlg = gtk::FileChooserNative::new(Some(&crate::i18n::tr(title)), w.as_ref(), action, None, None);
    let filter = gtk::FileFilter::new();
    filter.add_pattern("*.csv");
    filter.set_name(Some("CSV"));
    dlg.add_filter(filter);
    if save {
        dlg.set_current_name("BrowserCraft passwords.csv");
        dlg.set_do_overwrite_confirmation(true);
    }
    (dlg.run() == gtk::ResponseType::Accept).then(|| dlg.filename()).flatten()
}

/// Settings -> Passwords -> Import: a .csv export of another browser.
fn import_passwords() {
    let Some(p) = file_dialog("Import passwords", false) else { return };
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    match crate::vault::import_csv(&text) {
        Ok((added, skipped)) => {
            crate::popup::message(&format!(
                "{}\n\n{}",
                crate::i18n::tr("Passwords imported"),
                crate::i18n::trf("{} new or changed, {} skipped. You can delete the .csv file now: it holds the passwords as plain text.", &[&added.to_string(), &skipped.to_string()])
            ));
            broadcast_passwords();
        }
        Err(e) => crate::popup::message(&format!("{}\n\n{}", crate::i18n::tr("Passwords not imported"), crate::i18n::tr(&e))),
    }
}

/// Settings -> Passwords -> Export: all of them to a .csv file (plain text).
fn export_passwords() {
    let Some(mut p) = file_dialog("Export passwords", true) else { return };
    if p.extension().is_none() {
        p.set_extension("csv");
    }
    let ok = std::fs::write(&p, crate::vault::export_csv()).is_ok();
    if ok {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    crate::popup::message(&if ok {
        format!("{}\n\n{}", crate::i18n::tr("Passwords exported"), crate::i18n::tr("The file holds your passwords as plain text: delete it once it is imported."))
    } else {
        crate::i18n::tr("The passwords could not be exported")
    });
}
