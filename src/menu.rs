// Menus: the "≡" main menu (Update, Extensions, Ad blocker, Log, Theme,
// Settings...), the ad-blocker menu and the tab right-click menu. They are drawn
// by the themed popup (popup.rs + scripts\menu.html).
use windows::Win32::Foundation::POINT;

use crate::app::{self, *};
use crate::popup::{self, Item};
use crate::{tabs, util};

/// Runs a chosen command id.
fn run(pick: Option<i64>) {
    if let Some(id) = pick {
        if id > 0 {
            crate::window::command(id as u16);
        }
    }
}

pub fn show_main() {
    use crate::i18n::{tr, trf};
    let Some((closed, update, building, dark, blocked, ext_count, locked, show_saved, dl_button, player_button, awake, muted, donate)) = app::with(|s| {
        (
            !s.closed.is_empty(),
            s.ui.update_available,
            s.building,
            s.settings.dark,
            s.active_tab().map(|t| t.blocked).unwrap_or(0),
            s.extensions.len(),
            s.settings.lock_sizes,
            s.settings.show_saved,
            s.settings.dl_button,
            s.settings.player_button,
            s.active_tab().map(|t| t.awake).unwrap_or(false),
            s.active_tab().map(|t| t.muted).unwrap_or(false),
            s.settings.show_donate,
        )
    }) else {
        return;
    };
    let upd = if building {
        tr("Building new version...")
    } else if update {
        tr("Update  ●  changes ready")
    } else {
        tr("Restart and reload scripts")
    };
    let ext_label = if ext_count > 0 { trf("Extensions ({})", &[&ext_count.to_string()]) } else { tr("Extensions") };
    // Grouped so the everyday things are on top and every setting is one
    // click away: tabs, your stuff, this page, add-ons, look, settings, help.
    let mut items = Vec::new();
    if update || building {
        items.push(Item::cmd(CMD_UPDATE, upd.clone()).glyph("update").enabled(!building).hot(update && !building));
        items.push(Item::sep());
    }
    items.extend([
        Item::cmd(CMD_NEW_TAB, tr("New tab")).glyph("newtab").key("Ctrl+T"),
        Item::cmd(CMD_NEW_INCOGNITO, tr("New incognito tab")).glyph("incognito").key("Ctrl+Shift+N"),
        Item::cmd(CMD_REOPEN_TAB, tr("Reopen closed tab")).glyph("reopen").key("Ctrl+Shift+T").enabled(closed),
        Item::sep(),
        Item::cmd(CMD_TAB_SEARCH, tr("Search tabs and history")).glyph("search").key("Ctrl+Shift+A"),
        Item::cmd(CMD_HISTORY, tr("History")).glyph("history").key("Ctrl+H"),
        Item::cmd(CMD_DOWNLOADS, tr("Downloads")).glyph("downloads").key("Ctrl+J"),
        Item::cmd(CMD_PASSWORDS, tr("Passwords")).glyph("key"),
        Item::cmd(CMD_WALLET, tr("Addresses and payments")).glyph("card"),
        Item::cmd(CMD_PLAYER, tr("Player")).glyph("music").key("Ctrl+Shift+M"),
        Item::sep(),
        Item::sub(
            tr("This page"),
            vec![
                Item::cmd(CMD_ZOOM_IN, tr("Zoom in")).glyph("zoomin").key("Ctrl++"),
                Item::cmd(CMD_ZOOM_OUT, tr("Zoom out")).glyph("zoomout").key("Ctrl+-"),
                Item::cmd(CMD_ZOOM_RESET, tr("Reset zoom")).glyph("zoomreset").key("Ctrl+0"),
                Item::sep(),
                Item::cmd(CMD_KEEP_AWAKE, tr("Keep this tab awake (never sleeps)")).glyph("sun").checked(awake),
                Item::cmd(CMD_MUTE_TAB, if muted { tr("Unmute this tab") } else { tr("Mute this tab") }).glyph("sound").key("Ctrl+M"),
                Item::sep(),
                Item::cmd(CMD_SAVE_VIDEO, tr("Save video")).glyph("downloads"),
                Item::cmd(CMD_SAVE_MP3, tr("Save as MP3")).glyph("music"),
                Item::sep(),
                Item::cmd(CMD_STAR, tr("Save to saved tabs")).glyph("star").key("Ctrl+D"),
                Item::cmd(CMD_PRINT, tr("Print...")).glyph("print").key("Ctrl+P"),
                Item::cmd(CMD_VIEW_SOURCE, tr("Page source")).glyph("code").key("Ctrl+U"),
                Item::cmd(CMD_DEVTOOLS, tr("Developer tools")).glyph("tool").key("F12"),
            ],
        )
        .glyph("page"),
        Item::cmd(CMD_TRANSLATE_PAGE, tr("Translate page")).glyph("translate"),
        Item::cmd(CMD_READER, tr("Reader mode")).glyph("reader").key("F9"),
        Item::cmd(CMD_FULLSCREEN, tr("Full screen")).glyph("fullscreen").key("F11"),
        Item::sep(),
        Item::sub(trf("Ad blocker - {} blocked", &[&blocked.to_string()]), adblock_items()).glyph("shield"),
        Item::sub(ext_label, crate::extensions::menu_items()).glyph("puzzle"),
        Item::cmd(CMD_EXT_OPEN_STORE, tr("Get extensions (Chrome Web Store)")).glyph("store"),
        Item::sep(),
        Item::sub(
            tr("Look and toolbar"),
            vec![
                Item::cmd(CMD_TOGGLE_THEME, if dark { tr("Switch to light theme") } else { tr("Switch to dark theme") }).glyph(if dark { "sun" } else { "moon" }),
                Item::sep(),
                Item::new(SHOW_SAVED_ID, tr("Show saved tabs bar")).glyph("bookmark").checked(show_saved).key("Ctrl+Shift+B"),
                Item::new(SHOW_DL_ID, tr("Show download button")).glyph("downloads").checked(dl_button),
                Item::cmd(CMD_TOGGLE_PLAYER_BTN, tr("Show player button")).glyph("music").checked(player_button),
                Item::cmd(CMD_LOCK_SIZES, tr("Lock bar sizes")).glyph("lock").checked(locked),
                Item::sep(),
                Item::cmd(CMD_SETTINGS, tr("More in Settings...")).glyph("settings"),
            ],
        )
        .glyph("palette"),
        Item::cmd(CMD_SETTINGS, tr("Settings")).glyph("settings").key("Alt+S"),
        Item::sub(tr("Backup and import"), crate::import::menu_items()).glyph("archive"),
        Item::cmd(CMD_CHECK_UPDATE, tr("Check for updates")).glyph("update"),
        Item::sub(
            tr("Help and feedback"),
            vec![
                Item::cmd(CMD_SHORTCUTS, tr("Keyboard shortcuts")).glyph("keyboard").key("F1"),
                Item::cmd(CMD_WHATS_NEW, tr("What's new")).glyph("sparkle"),
                Item::sep(),
                Item::cmd(CMD_FEATURE, tr("Want a new feature? Write me")).glyph("bulb"),
                Item::cmd(CMD_BUG, tr("Report a bug")).glyph("bug"),
                Item::sep(),
                Item::cmd(CMD_ABOUT, tr("About BrowserCraft")).glyph("info"),
            ],
        )
        .glyph("help"),
        Item::sub(
            tr("Advanced"),
            vec![
                Item::cmd(CMD_UPDATE, upd).glyph("reopen").enabled(!building).hot(update && !building),
                Item::cmd(CMD_TASK_MANAGER, tr("Task manager")).glyph("activity").key("Shift+Esc"),
                Item::cmd(CMD_SLEEP_NOW, tr("Sleep background tabs now")).glyph("moon"),
                Item::cmd(CMD_GEN_PASSWORD, tr("Copy a strong password")).glyph("key").key("Ctrl+Shift+G"),
                Item::sep(),
                Item::cmd(CMD_OPEN_LOG, tr("Log")).glyph("list"),
                Item::cmd(CMD_OPEN_SCRIPTS, tr("Open scripts folder")).glyph("folder"),
                Item::cmd(CMD_OPEN_DATA_DIR, tr("Open data folder")).glyph("folder"),
            ],
        )
        .glyph("wrench"),
        Item::sep(),
        Item::cmd(CMD_CLOSE_WINDOW, tr("Exit")).glyph("exit"),
    ]);
    // Settings -> Appearance -> "Buy me a coffee" in the menu (can be turned off).
    if donate {
        items.push(Item::sep());
        items.push(Item::cmd(CMD_DONATE, "Buy me a coffee"));
    }
    popup::show("main", items, crate::ui::menu_anchor(), true, move |pick| {
        if pick == Some(SHOW_SAVED_ID) {
            crate::settings_page::set_saved_bar(!show_saved);
        } else if pick == Some(SHOW_DL_ID) {
            app::with(|s| {
                s.settings.dl_button = !dl_button;
                crate::settings::save(&s.settings);
            });
            crate::downloads::sync_bar();
            crate::settings_page::broadcast();
        } else if let Some(id) = pick.filter(|&id| crate::import::run(id)) {
            let _ = id;
        } else {
            run(pick);
        }
    });
}

/// ≡ -> Help -> Keyboard shortcuts (F1).
pub fn show_shortcuts() {
    let mut items = vec![Item::heading(crate::i18n::tr("Keyboard shortcuts"))];
    let text: Vec<String> = crate::shortcuts::SHORTCUTS.iter().map(|(k, d)| format!("{k}  -  {d}")).collect();
    items.push(Item::text(text.join("\n")));
    items.push(Item::sep());
    items.push(Item::new(1, crate::i18n::tr("OK")).hot(true));
    popup::show("dialog-shortcuts", items, POINT::default(), false, |_| {});
}

const SHOW_SAVED_ID: i64 = 60_000;
const SHOW_DL_ID: i64 = 60_001;

pub fn show_adblock() {
    popup::show("adblock", adblock_items(), crate::ui::menu_anchor(), true, run);
}

/// The ad-blocker menu (also a submenu of ≡).
pub fn adblock_items() -> Vec<Item> {
    let r = app::with(|s| {
        let t = s.active_tab();
        let host = t.map(|t| util::host_of(&t.doc_url)).unwrap_or_default();
        let blocked = t.map(|t| t.blocked).unwrap_or(0);
        (s.settings.adblock, s.settings.is_allowed(&host), host, blocked)
    });
    let Some((on, site_off, host, blocked)) = r else { return Vec::new() };
    let status = if !crate::adblock::is_ready() {
        crate::i18n::tr("Filter lists loading...")
    } else {
        crate::i18n::trf("{} ads/trackers blocked on this page", &[&blocked.to_string()])
    };
    // uBlock Origin's scriptlets (the uBlock lists need them, e.g. against YouTube's wall).
    let ubo = match crate::ubo_resources::version(&util::sub_dir("filters")) {
        Some(v) => crate::i18n::trf("uBlock Origin scriptlets: {}", &[&v]),
        None => crate::i18n::tr("uBlock Origin scriptlets: not downloaded yet"),
    };
    let mut items = vec![
        Item::new(0, status).enabled(false),
        Item::new(0, ubo).enabled(false),
        Item::sep(),
        Item::cmd(CMD_TOGGLE_ADBLOCK, crate::i18n::tr("Ad blocker enabled")).checked(on),
    ];
    if !host.is_empty() {
        items.push(Item::cmd(CMD_TOGGLE_SITE, crate::i18n::trf("Allow ads on {}", &[&host])).checked(site_off));
    }
    items.push(Item::sep());
    items.push(Item::cmd(CMD_UPDATE_LISTS, crate::i18n::tr("Update filter lists now")));
    items.push(Item::cmd(CMD_OPEN_SCRIPTS, crate::i18n::tr("Edit my filter rules (scripts\\filters)")));
    items
}

/// Right-click on a tab.
pub fn show_tab(index: usize, anchor: POINT) {
    let vol_row = crate::media::volume_card(index);
    let Some((saved, closed, n, inc, grouped, awake)) = app::with(|s| {
        let t = s.tabs.get(index);
        (
            t.map(|t| crate::saved::contains(&t.url)).unwrap_or(false),
            !s.closed.is_empty(),
            s.tabs.len(),
            t.map(|t| t.incognito).unwrap_or(false),
            t.map(|t| t.group != 0).unwrap_or(false),
            t.map(|t| t.awake).unwrap_or(false),
        )
    }) else {
        return;
    };
    let mut items = vec![
        Item::new(1, if saved { crate::i18n::tr("Saved ✓") } else { crate::i18n::tr("Save") }).enabled(!saved && !inc),
        Item::sep(),
        Item::new(2, crate::i18n::tr("New tab")).key("Ctrl+T"),
        Item::new(3, crate::i18n::tr("Reload")).key("F5"),
        Item::new(4, crate::i18n::tr("Duplicate")),
        Item::new(11, crate::i18n::tr("Keep awake (never sleeps in the background)")).checked(awake),
        Item::sep(),
        Item::new(5, crate::i18n::tr("Close tab")).key("Ctrl+W"),
        Item::new(6, crate::i18n::tr("Close other tabs")).enabled(n > 1),
        Item::new(7, crate::i18n::tr("Reopen closed tab")).key("Ctrl+Shift+T").enabled(closed),
        Item::sep(),
        if grouped { Item::new(9, crate::i18n::tr("Remove from group")) } else { Item::new(8, crate::i18n::tr("Add to new group")) },
        Item::new(10, crate::i18n::tr("Ungroup (whole group)")).enabled(grouped),
    ];
    // This tab's sound right in the menu: mute and a volume slider.
    if let Some(card) = vol_row {
        items.insert(0, card);
        items.insert(1, Item::sep());
    }
    let act = |data: &serde_json::Value| crate::media::volume_act(data);
    popup::show_cards("tab", items, anchor, false, move |pick| match pick {
        Some(1) => crate::saved::save_tab(index),
        Some(2) => {
            tabs::new_tab(None, true);
        }
        Some(3) => tabs::reload_index(index),
        Some(4) => tabs::duplicate_index(index),
        Some(5) => tabs::close_tab(index),
        Some(6) => tabs::close_others_except(index),
        Some(7) => tabs::reopen_closed(),
        Some(8) => crate::groups::add_to_new_group(index),
        Some(9) => crate::groups::remove_from_group(index),
        Some(10) => crate::groups::ungroup_tab(index),
        Some(11) => tabs::toggle_awake(index),
        _ => {}
    }, act);
}
