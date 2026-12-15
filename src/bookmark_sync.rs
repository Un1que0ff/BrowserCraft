// Saved tabs (BrowserCraft's bookmarks) in the sync file next to the passwords
// (sync.rs, Settings -> Passwords -> Sync and share). This is the part without
// Windows code, so its tests run on Linux too; saved.rs and sync.rs use it.
//
// Every link and folder of the saved-tabs bar is one entry of the file's
// "bookmarks" list, merged per entry like the passwords: the newer "t" wins,
// and a deleted item stays as {"id", "del": true, "t"} so the deletion is
// passed on. An entry:
//   {"id": "...", "t": <changed, ms>, "kind": "link" | "folder", "title": "...",
//    "url": "https://..." (links), "icon": "https://..." (links, may be empty),
//    "folder": "<title of the folder the link is in>" ("" = on the bar itself),
//    "pos": 2.5}
// Folders are always on the bar and have a name; links are on the bar or in
// one folder (that has an entry too: else they are moved onto the bar). Items
// are shown in "pos" order (smallest first). An item is known by what it is
// and where: a folder by its title, a link by its folder and address, so the
// same bookmark saved on two devices becomes one entry. New entries get that as
// their id ("F\u{1}<title>", "L\u{1}<folder>\u{1}<url>"); entries from other
// devices keep whatever id they have. Renaming a folder, or moving a link into
// another folder, is a deletion plus a new entry.
//
// What changed on this device is found by comparing the bar with how it was
// after the last sync (`Base`, kept in saved-sync.json), never with the synced
// list: changes from other devices that are not on the bar yet must not look
// like deletions made here.
use std::collections::{HashMap, HashSet};

pub type Obj = serde_json::Map<String, serde_json::Value>;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub is_folder: bool,
    /// Links: the folder they are in ("" = on the bar). Folders: "".
    pub folder: String,
    pub title: String,
    pub url: String,
    pub icon: String,
    pub pos: f64,
}

/// How the bar was after the last sync: key -> (entry id, item).
pub type Base = HashMap<String, (String, Item)>;

impl Item {
    pub fn link(folder: &str, title: &str, url: &str, icon: &str) -> Item {
        // Only web addresses as icons (no big data: images in the file).
        let icon = if icon.starts_with("http") && icon.len() <= 2048 { icon } else { "" };
        Item { is_folder: false, folder: folder.to_string(), title: title.to_string(), url: url.to_string(), icon: icon.to_string(), pos: 0.0 }
    }

    pub fn folder(title: &str) -> Item {
        Item { is_folder: true, folder: String::new(), title: title.to_string(), url: String::new(), icon: String::new(), pos: 0.0 }
    }

    /// What it is and where (also the id of an entry made here).
    pub fn key(&self) -> String {
        if self.is_folder { format!("F\u{1}{}", self.title) } else { format!("L\u{1}{}\u{1}{}", self.folder, self.url) }
    }

    /// The folder it is shown in ("" = the bar).
    fn parent(&self) -> &str {
        if self.is_folder { "" } else { &self.folder }
    }

    pub fn to_obj(&self, id: &str, t: Option<i64>) -> Obj {
        let mut o = Obj::new();
        o.insert("id".into(), id.into());
        if let Some(t) = t {
            o.insert("t".into(), t.into());
        }
        o.insert("kind".into(), if self.is_folder { "folder" } else { "link" }.into());
        o.insert("title".into(), self.title.clone().into());
        if !self.is_folder {
            o.insert("url".into(), self.url.clone().into());
            o.insert("icon".into(), self.icon.clone().into());
            o.insert("folder".into(), self.folder.clone().into());
        }
        o.insert("pos".into(), self.pos.into());
        o
    }

    pub fn from_obj(o: &Obj) -> Option<Item> {
        let st = |k: &str| o.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let mut it = match o.get("kind").and_then(|v| v.as_str())? {
            // A folder without a name would be the bar itself.
            "folder" if !st("title").is_empty() => Item::folder(&st("title")),
            "link" if !st("url").is_empty() => Item::link(&st("folder"), &st("title"), &st("url"), &st("icon")),
            _ => return None,
        };
        it.pos = o.get("pos").and_then(|v| v.as_f64()).filter(|p| p.is_finite()).unwrap_or(0.0);
        Some(it)
    }
}

fn id_of(o: &Obj) -> String {
    o.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string()
}
fn time_of(o: &Obj) -> i64 {
    o.get("t").and_then(|v| v.as_i64()).unwrap_or(0)
}
fn is_deleted(o: &Obj) -> bool {
    o.get("del").and_then(|v| v.as_bool()).unwrap_or(false)
}

fn tombstone(id: &str, now: i64) -> Obj {
    let mut o = Obj::new();
    o.insert("id".into(), id.into());
    o.insert("del".into(), true.into());
    o.insert("t".into(), now.into());
    o
}

/// Puts an entry into the list (replacing the one with its id).
pub fn upsert(list: &mut Vec<Obj>, o: Obj) {
    let id = id_of(&o);
    match list.iter_mut().find(|x| id_of(x) == id) {
        Some(x) => *x = o,
        None => list.push(o),
    }
}

/// Places (ascending) for the items of one folder, in their order: the longest
/// run of items still in the order they had keeps its old places, the others
/// get new ones between their neighbours. So moving one item changes only it.
pub fn place(old: &[Option<f64>]) -> Vec<f64> {
    let n = old.len();
    // Longest increasing run of old places (patience sorting, O(n log n)).
    let idx: Vec<usize> = (0..n).filter(|&i| old[i].is_some()).collect();
    let val = |k: usize| old[idx[k]].unwrap_or(0.0);
    let mut tails: Vec<usize> = Vec::new();
    let mut prev = vec![usize::MAX; idx.len()];
    for k in 0..idx.len() {
        let at = tails.partition_point(|&t| val(t) < val(k));
        if at > 0 {
            prev[k] = tails[at - 1];
        }
        if at == tails.len() {
            tails.push(k);
        } else {
            tails[at] = k;
        }
    }
    let mut keep = vec![false; n];
    let mut k = tails.last().copied().unwrap_or(usize::MAX);
    while k != usize::MAX {
        keep[idx[k]] = true;
        k = prev[k];
    }
    let mut pos = vec![0.0; n];
    let mut lo: Option<f64> = None;
    let mut i = 0;
    while i < n {
        if keep[i] {
            pos[i] = old[i].unwrap_or(0.0);
            lo = Some(pos[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < n && !keep[i] {
            i += 1;
        }
        let hi = if i < n { old[i] } else { None };
        let count = (i - start) as f64;
        for (j, p) in pos[start..i].iter_mut().enumerate() {
            let j = j as f64 + 1.0;
            *p = match (lo, hi) {
                (Some(l), Some(h)) => l + (h - l) * j / (count + 1.0),
                (Some(l), None) => l.floor() + j,
                (None, Some(h)) => h.ceil() - (count + 1.0 - j),
                (None, None) => j,
            };
        }
    }
    // After very many moves two places may no longer differ: new places for all.
    if pos.windows(2).any(|w| !(w[0] < w[1])) {
        return (1..=n).map(|x| x as f64).collect();
    }
    pos
}

/// This device's bar (in order, each folder followed by its links) as entries
/// (id, item with its place). Items that were there at the last sync keep
/// their id and, if still in the same order, their place. The same item twice
/// (one address saved twice in one folder, two folders with one title) counts once.
pub fn entries(items: Vec<Item>, base: &Base) -> Vec<(String, Item)> {
    let mut seen = HashSet::new();
    let mut out: Vec<(String, Item)> = items
        .into_iter()
        .filter(|it| seen.insert(it.key()))
        .map(|it| (base.get(&it.key()).map(|(id, _)| id.clone()).unwrap_or_else(|| it.key()), it))
        .collect();
    let mut parents: Vec<String> = Vec::new();
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, (_, it)) in out.iter().enumerate() {
        let p = it.parent().to_string();
        if !groups.contains_key(&p) {
            parents.push(p.clone());
        }
        groups.entry(p).or_default().push(i);
    }
    for p in parents {
        let ids = &groups[&p];
        let old: Vec<Option<f64>> = ids.iter().map(|&i| base.get(&out[i].1.key()).map(|(_, b)| b.pos)).collect();
        for (k, pos) in place(&old).into_iter().enumerate() {
            out[ids[k]].1.pos = pos;
        }
    }
    out
}

/// Entries -> Base.
pub fn base_of(entries: &[(String, Item)]) -> Base {
    entries.iter().map(|(id, it)| (it.key(), (id.clone(), it.clone()))).collect()
}

/// What changed on this device since the last sync: new or changed entries,
/// and the ids of entries that are gone.
pub fn local_changes(cur: &[(String, Item)], base: &Base) -> (Vec<(String, Item)>, Vec<String>) {
    let keys: HashSet<String> = cur.iter().map(|(_, it)| it.key()).collect();
    let changed = cur.iter().filter(|(_, it)| base.get(&it.key()).map(|(_, b)| b) != Some(it)).cloned().collect();
    let mut gone: Vec<String> = base.iter().filter(|(k, _)| !keys.contains(*k)).map(|(_, (id, _))| id.clone()).collect();
    gone.sort();
    (changed, gone)
}

/// Writes this device's changes into the synced list. Returns true if anything changed.
pub fn apply_local(list: &mut Vec<Obj>, changed: &[(String, Item)], gone: &[String], now: i64) -> bool {
    for (id, it) in changed {
        upsert(list, it.to_obj(id, Some(now)));
    }
    for id in gone {
        upsert(list, tombstone(id, now));
    }
    !changed.is_empty() || !gone.is_empty()
}

/// The bar from the synced list.
pub struct Rebuilt {
    /// In order: items on the bar by place, each folder followed by its links.
    pub items: Vec<(String, Item)>,
    /// Entries to write back into the list: an item that is there twice (from
    /// two devices) keeps its newer entry; a link whose folder was deleted (on
    /// another device, while it was added here) moves onto the bar.
    pub fixes: Vec<Obj>,
}

pub fn rebuild(list: &[Obj], now: i64) -> Rebuilt {
    let mut fixes = Vec::new();
    // One entry per item (key): the newest.
    let mut by_key: HashMap<String, (String, Item, i64)> = HashMap::new();
    for o in list.iter().filter(|o| !is_deleted(o)) {
        let Some(it) = Item::from_obj(o) else { continue };
        let (id, t) = (id_of(o), time_of(o));
        if id.is_empty() {
            continue;
        }
        match by_key.get(&it.key()) {
            Some((old_id, _, old_t)) if (*old_t, old_id.as_str()) >= (t, id.as_str()) => fixes.push(tombstone(&id, now)),
            Some((old_id, _, _)) => {
                fixes.push(tombstone(old_id, now));
                by_key.insert(it.key(), (id, it, t));
            }
            None => {
                by_key.insert(it.key(), (id, it, t));
            }
        }
    }
    // Links in a folder that is gone: onto the bar, after what is there.
    let folders: HashSet<String> = by_key.values().filter(|(_, it, _)| it.is_folder).map(|(_, it, _)| it.title.clone()).collect();
    let mut bar_max = by_key.values().filter(|(_, it, _)| it.parent().is_empty()).map(|(_, it, _)| it.pos).fold(0.0_f64, f64::max).floor();
    let mut orphans: Vec<(String, Item, i64)> = Vec::new();
    by_key.retain(|_, (id, it, t)| {
        if it.is_folder || it.folder.is_empty() || folders.contains(&it.folder) {
            return true;
        }
        orphans.push((id.clone(), it.clone(), *t));
        false
    });
    orphans.sort_by(|a, b| a.1.pos.total_cmp(&b.1.pos).then(a.0.cmp(&b.0)));
    for (id, mut it, _) in orphans {
        fixes.push(tombstone(&id, now));
        it.folder.clear();
        bar_max += 1.0;
        it.pos = bar_max;
        if by_key.contains_key(&it.key()) {
            continue; // that address is on the bar already
        }
        let new_id = it.key();
        fixes.push(it.to_obj(&new_id, Some(now)));
        by_key.insert(it.key(), (new_id, it, now));
    }
    // In order.
    let mut all: Vec<(String, Item)> = by_key.into_values().map(|(id, it, _)| (id, it)).collect();
    all.sort_by(|a, b| a.1.pos.total_cmp(&b.1.pos).then(a.1.key().cmp(&b.1.key())));
    let mut items = Vec::with_capacity(all.len());
    for (id, it) in all.iter().filter(|(_, it)| it.parent().is_empty()) {
        items.push((id.clone(), it.clone()));
        if it.is_folder {
            items.extend(all.iter().filter(|(_, l)| !l.is_folder && l.folder == it.title).cloned());
        }
    }
    Rebuilt { items, fixes }
}

/// The first sync of this device's bar into a file that has saved tabs of
/// other devices already: this device's own items (`fresh` ids) go after those
/// (instead of being mixed in between); an item both had keeps its place.
pub fn place_after(list: &mut [Obj], remote: &[Obj], fresh: &HashSet<String>) {
    let parent = |o: &Obj| -> String {
        if o.get("kind").and_then(|v| v.as_str()) == Some("folder") {
            String::new()
        } else {
            o.get("folder").and_then(|v| v.as_str()).unwrap_or("").to_string()
        }
    };
    let pos = |o: &Obj| o.get("pos").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let theirs: HashMap<String, f64> = remote.iter().filter(|o| !is_deleted(o)).map(|o| (id_of(o), pos(o))).collect();
    let mut max: HashMap<String, f64> = HashMap::new();
    for o in remote.iter().filter(|o| !is_deleted(o)) {
        let m = max.entry(parent(o)).or_insert(f64::MIN);
        *m = m.max(pos(o));
    }
    let mut mine: Vec<(String, f64, usize)> = Vec::new();
    for (i, o) in list.iter_mut().enumerate() {
        let id = id_of(o);
        if is_deleted(o) || !fresh.contains(&id) {
            continue;
        }
        match theirs.get(&id) {
            Some(p) => {
                o.insert("pos".into(), (*p).into());
            }
            None => mine.push((parent(o), pos(o), i)),
        }
    }
    mine.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut next: HashMap<String, f64> = HashMap::new();
    for (p, _, i) in mine {
        let Some(m) = max.get(&p) else { continue }; // nothing of theirs there
        let n = next.entry(p).or_insert(m.floor());
        *n += 1.0;
        list[i].insert("pos".into(), (*n).into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(items: &[(&str, &str)]) -> Vec<Item> {
        // ("F", title) = folder; ("folder", url) = link (folder "" = on the bar)
        items
            .iter()
            .map(|(a, b)| if *a == "F" { Item::folder(b) } else { Item::link(a, &format!("t-{b}"), b, "") })
            .collect()
    }

    fn shown(r: &[(String, Item)]) -> Vec<String> {
        r.iter().map(|(_, it)| if it.is_folder { format!("[{}]", it.title) } else if it.folder.is_empty() { it.url.clone() } else { format!("{}/{}", it.folder, it.url) }).collect()
    }

    /// Same rule as sync.rs: per id, the newer entry wins.
    fn merge(local: &mut Vec<Obj>, remote: &[Obj]) {
        for r in remote {
            match local.iter_mut().find(|l| id_of(l) == id_of(r)) {
                Some(l) if time_of(r) > time_of(l) => *l = r.clone(),
                Some(_) => {}
                None => local.push(r.clone()),
            }
        }
    }

    /// One device: its bar, its synced list (vault) and its base.
    struct Device {
        bar: Vec<Item>,
        list: Vec<Obj>,
        base: Base,
    }

    impl Device {
        fn new(bar: Vec<Item>) -> Device {
            Device { bar, list: Vec::new(), base: Base::new() }
        }
        /// A whole sync with the file at time `now`.
        fn sync(&mut self, file: &mut Vec<Obj>, now: i64) {
            let first = self.base.is_empty();
            let cur = entries(self.bar.clone(), &self.base);
            let (changed, gone) = local_changes(&cur, &self.base);
            apply_local(&mut self.list, &changed, &gone, now);
            let remote = file.clone();
            merge(&mut self.list, &remote);
            if first && !remote.is_empty() {
                let fresh: HashSet<String> = changed.iter().map(|(id, _)| id.clone()).collect();
                place_after(&mut self.list, &remote, &fresh);
            }
            let r = rebuild(&self.list, now);
            for f in r.fixes {
                upsert(&mut self.list, f);
            }
            self.bar = r.items.iter().map(|(_, it)| it.clone()).collect();
            self.base = base_of(&r.items);
            *file = self.list.clone();
        }
        fn shown(&self) -> Vec<String> {
            shown(&entries(self.bar.clone(), &self.base))
        }
    }

    #[test]
    fn places_keep_order_and_change_little() {
        assert_eq!(place(&[None, None, None]), vec![1.0, 2.0, 3.0]);
        assert_eq!(place(&[Some(1.0), Some(2.0), Some(3.0)]), vec![1.0, 2.0, 3.0]);
        // A new item between two: between their places; at the end: after them.
        assert_eq!(place(&[Some(1.0), None, Some(2.0), None]), vec![1.0, 1.5, 2.0, 3.0]);
        // The last item moved to the front: only it gets a new place.
        let p = place(&[Some(4.0), Some(1.0), Some(2.0), Some(3.0)]);
        assert_eq!(&p[1..], &[1.0, 2.0, 3.0]);
        assert!(p[0] < 1.0);
        // Always ascending.
        for old in [vec![Some(3.0), Some(1.0), None, Some(2.0), None], vec![Some(1.0), Some(1.0), Some(1.0)]] {
            let p = place(&old);
            assert!(p.windows(2).all(|w| w[0] < w[1]), "{p:?}");
        }
    }

    #[test]
    fn local_changes_are_found_against_the_base() {
        let base = base_of(&entries(bar(&[("", "a"), ("F", "Work"), ("Work", "w1"), ("", "b")]), &Base::new()));
        let same = entries(bar(&[("", "a"), ("F", "Work"), ("Work", "w1"), ("", "b")]), &base);
        assert_eq!(local_changes(&same, &base), (vec![], vec![]));
        // b moved into Work, a renamed.
        let mut now = bar(&[("", "a"), ("F", "Work"), ("Work", "w1"), ("Work", "b")]);
        now[0].title = "A!".into();
        let (changed, gone) = local_changes(&entries(now, &base), &base);
        assert_eq!(changed.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["L\u{1}\u{1}a", "L\u{1}Work\u{1}b"]);
        assert_eq!(gone, ["L\u{1}\u{1}b"]);
    }

    #[test]
    fn two_devices_share_their_saved_tabs() {
        let mut file = Vec::new();
        let mut pc = Device::new(bar(&[("", "a"), ("F", "Work"), ("Work", "w1"), ("", "b")]));
        let mut laptop = Device::new(bar(&[("", "x"), ("", "a")]));
        pc.sync(&mut file, 100);
        laptop.sync(&mut file, 200);
        // The laptop's own items come after the PC's; "a" (on both) is there once.
        assert_eq!(laptop.shown(), ["a", "[Work]", "Work/w1", "b", "x"]);
        pc.sync(&mut file, 300);
        assert_eq!(pc.shown(), laptop.shown());

        // Both change something before syncing: both changes arrive.
        pc.bar.retain(|it| it.url != "b"); // deleted on the PC
        laptop.bar.insert(0, Item::link("Work", "t-w2", "w2", "")); // added on the laptop, first in Work
        let mut n = Item::link("", "t-n", "n", "");
        n.pos = 0.0;
        laptop.bar.push(n);
        pc.sync(&mut file, 400);
        laptop.sync(&mut file, 500);
        pc.sync(&mut file, 600);
        assert_eq!(pc.shown(), ["a", "[Work]", "Work/w2", "Work/w1", "x", "n"]);
        assert_eq!(laptop.shown(), pc.shown());

        // Moved to the front on the laptop: moved on the PC too, nothing else changes.
        let i = laptop.bar.iter().position(|it| it.url == "x").unwrap();
        let x = laptop.bar.remove(i);
        laptop.bar.insert(0, x);
        laptop.sync(&mut file, 700);
        pc.sync(&mut file, 800);
        assert_eq!(pc.shown(), ["x", "a", "[Work]", "Work/w2", "Work/w1", "n"]);

        // A folder deleted on the PC while the laptop added a link to it: the link is kept, on the bar.
        pc.bar.retain(|it| !(it.is_folder || it.folder == "Work"));
        laptop.bar.push(Item::link("Work", "t-w3", "w3", ""));
        pc.sync(&mut file, 900);
        laptop.sync(&mut file, 1000);
        pc.sync(&mut file, 1100);
        assert_eq!(laptop.shown(), ["x", "a", "n", "w3"]);
        assert_eq!(pc.shown(), laptop.shown());
    }

    #[test]
    fn a_synced_bar_stays_as_it_is() {
        let mut file = Vec::new();
        let mut pc = Device::new(bar(&[("", "a"), ("F", "Work"), ("Work", "w1"), ("Work", "w2"), ("", "b")]));
        let mut laptop = Device::new(bar(&[("", "c"), ("F", "Work"), ("Work", "w3"), ("", "a")]));
        pc.sync(&mut file, 100);
        laptop.sync(&mut file, 200);
        pc.sync(&mut file, 300);
        // Moves that need places between others (1.5, 1.25...).
        for (i, now) in [(4, 400), (3, 500), (4, 600)] {
            let x = pc.bar.remove(i);
            pc.bar.insert(1, x);
            pc.sync(&mut file, now);
        }
        laptop.sync(&mut file, 700);
        assert_eq!(laptop.shown(), pc.shown());
        // From now on nothing changes by itself, also with the base read back from its file.
        let sorted = |f: &[Obj]| {
            let mut f = f.to_vec();
            f.sort_by_key(id_of);
            f
        };
        let before = sorted(&file);
        for (n, now) in [800, 900, 1000].into_iter().enumerate() {
            let d = if n % 2 == 0 { &mut pc } else { &mut laptop };
            let text = serde_json::to_string(&d.base.values().map(|(id, it)| it.to_obj(id, None)).collect::<Vec<_>>()).unwrap();
            let back: Vec<Obj> = serde_json::from_str(&text).unwrap();
            d.base = back.iter().map(|o| { let it = Item::from_obj(o).unwrap(); (it.key(), (id_of(o), it)) }).collect();
            d.sync(&mut file, now);
        }
        assert_eq!(sorted(&file), before);
    }

    #[test]
    fn changes_made_while_a_sync_runs_are_kept() {
        // saved.rs: the bar as it was pushed, then changed before the result is shown.
        let base = Base::new();
        let pushed = entries(bar(&[("", "a"), ("", "b")]), &base);
        let mut list = Vec::new();
        let (changed, gone) = local_changes(&pushed, &base);
        apply_local(&mut list, &changed, &gone, 10);
        // Meanwhile: "c" saved, "a" removed.
        let pb = base_of(&pushed);
        let (changed, gone) = local_changes(&entries(bar(&[("", "b"), ("", "c")]), &pb), &pb);
        assert!(apply_local(&mut list, &changed, &gone, 20));
        assert_eq!(shown(&rebuild(&list, 30).items), ["b", "c"]);
    }

    #[test]
    fn entries_from_another_device_keep_their_ids() {
        // An entry with its own id (e.g. made by AndroidCraft) is matched by what it is.
        let mut o = Item::link("", "Phone", "https://p.test/", "").to_obj("phone-123", Some(5));
        o.insert("pos".into(), 1.0.into());
        let r = rebuild(&[o], 10);
        assert!(r.fixes.is_empty());
        let base = base_of(&r.items);
        let cur = entries(r.items.iter().map(|(_, it)| it.clone()).collect(), &base);
        assert_eq!(cur[0].0, "phone-123");
        assert_eq!(local_changes(&cur, &base), (vec![], vec![]));
        // Unknown kinds, links without an address and broken places are skipped / fixed.
        let mut bad = Obj::new();
        bad.insert("id".into(), "z".into());
        bad.insert("kind".into(), "note".into());
        assert!(rebuild(&[bad], 10).items.is_empty());
        assert!(Item::from_obj(&Item::link("", "t", "", "").to_obj("q", None)).is_none());
        assert!(Item::from_obj(&Item::folder("").to_obj("q", None)).is_none());
        // Only web addresses as icons.
        assert_eq!(Item::link("", "t", "u", "data:image/png;base64,AAAA").icon, "");
    }
}
