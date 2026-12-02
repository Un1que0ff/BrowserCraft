// Passwords, addresses, payment cards and PayPal accounts on Linux.
// The same entries and format as the Windows vault (../src/vault.rs); the
// differences are what WebKitGTK and Linux give:
//  * WebKitGTK has no password manager of its own, so BrowserCraft offers to
//    save a password when you sign in (scripts/forms.js sends it), and the key
//    button in password fields fills it in.
//  * vault.dat is encrypted with AES-256-GCM. The key is kept in your
//    desktop's keyring (GNOME Keyring / KWallet, through `secret-tool`) when
//    there is one, otherwise in vault.key in the data folder, readable only by
//    you (like Firefox without a primary password).
//  * If vault.dat exists but its key can't be found (keyring locked or gone),
//    nothing is written over it: the vault stays as it is until the key is back.
//
// Every entry is a JSON object with "id", "t" (changed, ms) and "del" (deleted).
use std::sync::Mutex;

use aes_gcm::aead::rand_core::RngCore;
use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Nonce};

use crate::popup::{self, Item, POINT};
use crate::{app, util};

pub type Obj = serde_json::Map<String, serde_json::Value>;

pub const KINDS: [&str; 4] = ["logins", "addresses", "cards", "paypal"];
const MAGIC: &[u8] = b"BCV1";

#[derive(Default, Clone)]
pub struct Vault {
    pub lists: [Vec<Obj>; 4],
}

impl Vault {
    pub fn list(&self, kind: &str) -> &Vec<Obj> {
        &self.lists[kind_index(kind)]
    }
    pub fn list_mut(&mut self, kind: &str) -> &mut Vec<Obj> {
        &mut self.lists[kind_index(kind)]
    }
    pub fn to_json(&self) -> serde_json::Value {
        let mut m = Obj::new();
        for (i, k) in KINDS.iter().enumerate() {
            m.insert(k.to_string(), serde_json::Value::Array(self.lists[i].iter().cloned().map(serde_json::Value::Object).collect()));
        }
        serde_json::Value::Object(m)
    }
    pub fn from_json(v: &serde_json::Value) -> Vault {
        let mut out = Vault::default();
        for (i, k) in KINDS.iter().enumerate() {
            if let Some(a) = v[k].as_array() {
                out.lists[i] = a.iter().filter_map(|x| x.as_object().cloned()).filter(|o| !s(o, "id").is_empty()).collect();
            }
        }
        out
    }
}

fn kind_index(kind: &str) -> usize {
    KINDS.iter().position(|k| *k == kind).unwrap_or(0)
}

pub fn s(o: &Obj, k: &str) -> String {
    o.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string()
}
pub fn deleted(o: &Obj) -> bool {
    o.get("del").and_then(|v| v.as_bool()).unwrap_or(false)
}
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

struct State {
    vault: Vault,
    /// vault.dat exists but could not be opened: never written over.
    locked: bool,
}

static VAULT: Mutex<Option<State>> = Mutex::new(None);

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = VAULT.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(load());
    }
    f(g.as_mut().unwrap())
}

pub fn with<R>(f: impl FnOnce(&mut Vault) -> R) -> R {
    with_state(|st| f(&mut st.vault))
}

/// Changes the vault and saves it.
pub fn change<R>(f: impl FnOnce(&mut Vault) -> R) -> R {
    with_state(|st| {
        let r = f(&mut st.vault);
        if st.locked {
            util::log("vault: not saved - its key is missing (keyring locked?)");
        } else {
            save(&st.vault);
        }
        r
    })
}

pub fn is_locked() -> bool {
    with_state(|st| st.locked)
}

fn path() -> std::path::PathBuf {
    util::data_dir().join("vault.dat")
}

fn load() -> State {
    let Ok(raw) = std::fs::read(path()) else { return State { vault: Vault::default(), locked: false } };
    match key(false).and_then(|k| decrypt(&k, &raw)) {
        Some(plain) => State {
            vault: serde_json::from_slice::<serde_json::Value>(&plain).map(|v| Vault::from_json(&v)).unwrap_or_default(),
            locked: false,
        },
        None => {
            util::log("vault: could not be opened (its key is missing or the keyring is locked)");
            State { vault: Vault::default(), locked: true }
        }
    }
}

fn save(v: &Vault) {
    let Some(k) = key(true) else {
        util::log("vault: no key - not saved");
        return;
    };
    let text = v.to_json().to_string();
    let Some(b) = encrypt(&k, text.as_bytes()) else { return };
    let tmp = path().with_extension("tmp");
    if std::fs::write(&tmp, b).is_ok() {
        set_private(&tmp);
        let _ = std::fs::rename(&tmp, path());
    }
}

fn set_private(p: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o600));
}

// ---- encryption ------------------------------------------------------------------------

fn encrypt(key: &[u8; 32], plain: &[u8]) -> Option<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    let ct = cipher.encrypt(Nonce::from_slice(&nonce), plain).ok()?;
    Some([MAGIC, &nonce, &ct].concat())
}

fn decrypt(key: &[u8; 32], data: &[u8]) -> Option<Vec<u8>> {
    let rest = data.strip_prefix(MAGIC)?;
    if rest.len() < 12 + 16 {
        return None;
    }
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    cipher.decrypt(Nonce::from_slice(&rest[..12]), &rest[12..]).ok()
}

static KEY: Mutex<Option<[u8; 32]>> = Mutex::new(None);

fn key_file() -> std::path::PathBuf {
    util::data_dir().join("vault.key")
}

fn decode_key(text: &str) -> Option<[u8; 32]> {
    let b = gtk::glib::base64_decode(text.trim());
    <[u8; 32]>::try_from(b.as_slice()).ok()
}

/// From the desktop keyring (Secret Service) through `secret-tool`.
fn keyring_lookup() -> Option<[u8; 32]> {
    let out = std::process::Command::new("secret-tool").args(["lookup", "application", "BrowserCraft", "purpose", "vault-key"]).output().ok()?;
    out.status.success().then(|| decode_key(&String::from_utf8_lossy(&out.stdout))).flatten()
}

fn keyring_store(k: &[u8; 32]) -> bool {
    use std::io::Write;
    let child = std::process::Command::new("secret-tool")
        .args(["store", "--label=BrowserCraft passwords key", "application", "BrowserCraft", "purpose", "vault-key"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return false };
    if let Some(mut i) = child.stdin.take() {
        let _ = i.write_all(gtk::glib::base64_encode(k).as_bytes());
    }
    child.wait().map(|s| s.success()).unwrap_or(false) && keyring_lookup().as_ref() == Some(k)
}

/// The vault's key: the key file, else the keyring; a new one when `create`
/// and there is no vault yet (never for an existing vault.dat).
fn key(create: bool) -> Option<[u8; 32]> {
    let mut g = KEY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(k) = *g {
        return Some(k);
    }
    let found = std::fs::read_to_string(key_file()).ok().and_then(|t| decode_key(&t)).or_else(keyring_lookup);
    if let Some(k) = found {
        *g = Some(k);
        return Some(k);
    }
    if !create || path().exists() {
        return None;
    }
    let mut k = [0u8; 32];
    OsRng.fill_bytes(&mut k);
    if keyring_store(&k) {
        util::log("vault: new key kept in the desktop keyring");
    } else {
        let f = key_file();
        let tmp = f.with_extension("tmp");
        if std::fs::write(&tmp, gtk::glib::base64_encode(&k).as_bytes()).is_err() {
            return None;
        }
        set_private(&tmp);
        let _ = std::fs::rename(&tmp, &f);
        util::log("vault: no desktop keyring - new key kept in vault.key (only you can read it)");
    }
    *g = Some(k);
    Some(k)
}

/// Where the key is (for Settings).
pub fn key_place() -> &'static str {
    if key_file().exists() {
        "file"
    } else if keyring_lookup().is_some() {
        "keyring"
    } else {
        "none"
    }
}

pub fn random_bytes(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    OsRng.fill_bytes(&mut b);
    b
}

fn new_id() -> String {
    random_bytes(9).iter().map(|b| format!("{b:02x}")).collect()
}

// ---- strong passwords --------------------------------------------------------------------

const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
const DIGIT: &[u8] = b"23456789";
const SYMBOL: &[u8] = b"!@#$%^&*-_=+?";

/// A random password with upper and lower case letters, digits and symbols.
pub fn generate(len: usize) -> String {
    let len = len.clamp(8, 64);
    let all: Vec<u8> = [UPPER, LOWER, DIGIT, SYMBOL].concat();
    let mut pool = Vec::new();
    let mut pick = |n: usize| -> usize {
        let limit = 256 - 256 % n;
        loop {
            if pool.is_empty() {
                pool = random_bytes(64);
            }
            let b = pool.pop().unwrap() as usize;
            if b < limit {
                return b % n;
            }
        }
    };
    loop {
        let pw: Vec<u8> = (0..len).map(|_| all[pick(all.len())]).collect();
        let count = |set: &[u8]| pw.iter().filter(|c| set.contains(c)).count();
        let need = if len >= 12 { 2 } else { 1 };
        if [UPPER, LOWER, DIGIT, SYMBOL].iter().all(|set| count(set) >= need) {
            return String::from_utf8(pw).unwrap_or_default();
        }
    }
}

// ---- entries -----------------------------------------------------------------------------

/// "https://www.site.com:8443/path?x" -> "https://www.site.com:8443"
pub fn origin(url: &str) -> Option<String> {
    let url = url.trim();
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    let host = host.rsplit('@').next()?.to_string();
    (!host.is_empty()).then(|| format!("{scheme}://{host}"))
}

pub fn login_id(origin: &str, user: &str) -> String {
    format!("{origin}\u{1}{user}")
}

/// Saves a login (new or changed password). Returns true when something changed.
pub fn put_login(origin: &str, user: &str, password: &str, generated: bool) -> bool {
    let id = login_id(origin, user);
    change(|v| {
        let list = v.list_mut("logins");
        if let Some(o) = list.iter_mut().find(|o| s(o, "id") == id) {
            if !deleted(o) && s(o, "password") == password {
                return false;
            }
            o.insert("password".into(), password.into());
            o.insert("del".into(), false.into());
            o.insert("t".into(), now_ms().into());
            return true;
        }
        let mut o = Obj::new();
        o.insert("id".into(), id.into());
        o.insert("origin".into(), origin.into());
        o.insert("user".into(), user.into());
        o.insert("password".into(), password.into());
        o.insert("generated".into(), generated.into());
        o.insert("t".into(), now_ms().into());
        list.push(o);
        true
    })
}

pub fn forget_login(origin: &str, user: &str) {
    let id = login_id(origin, user);
    change(|v| {
        if let Some(o) = v.list_mut("logins").iter_mut().find(|o| s(o, "id") == id) {
            o.insert("del".into(), true.into());
            o.insert("password".into(), "".into());
            o.insert("t".into(), now_ms().into());
        }
    });
}

pub fn live(kind: &str) -> Vec<Obj> {
    with(|v| v.list(kind).iter().filter(|o| !deleted(o)).cloned().collect())
}

fn digits(x: &str) -> String {
    x.chars().filter(|c| c.is_ascii_digit()).collect()
}

pub fn card_label(o: &Obj) -> String {
    let n = digits(&s(o, "number"));
    let last = if n.len() >= 4 { &n[n.len() - 4..] } else { n.as_str() };
    let p2: u32 = n.get(..2).and_then(|x| x.parse().ok()).unwrap_or(0);
    let p4: u32 = n.get(..4).and_then(|x| x.parse().ok()).unwrap_or(0);
    let brand = match n.chars().next() {
        Some('4') => "Visa",
        Some('5') if (51..=55).contains(&p2) => "Mastercard",
        Some('2') if (2221..=2720).contains(&p4) => "Mastercard",
        Some('3') if p2 == 34 || p2 == 37 => "Amex",
        Some('6') => "Discover",
        _ => "Card",
    };
    format!("{brand} •••• {last}")
}

fn address_label(o: &Obj) -> String {
    let parts: Vec<String> = ["name", "street1", "city"].iter().map(|k| s(o, k)).filter(|x| !x.is_empty()).collect();
    let label = s(o, "label");
    if label.is_empty() { parts.join(", ") } else { format!("{label} - {}", parts.join(", ")) }
}

const ADDRESS_FIELDS: [&str; 12] =
    ["label", "name", "company", "street1", "street2", "city", "region", "zip", "country", "phone", "email", "id"];
const CARD_FIELDS: [&str; 5] = ["label", "name", "number", "exp", "id"];

fn clean(kind: &str, item: &serde_json::Value) -> Option<Obj> {
    let fields: &[&str] = match kind {
        "addresses" => &ADDRESS_FIELDS,
        "cards" => &CARD_FIELDS,
        "paypal" => &["email", "name", "id"],
        _ => return None,
    };
    let mut o = Obj::new();
    for f in fields {
        let v = item.get(*f).and_then(|x| x.as_str()).unwrap_or("").trim().chars().take(200).collect::<String>();
        o.insert(f.to_string(), v.into());
    }
    if kind == "cards" {
        let n = digits(&s(&o, "number"));
        if n.len() < 12 || n.len() > 19 {
            return None;
        }
        o.insert("number".into(), n.into());
    }
    if kind == "paypal" && !s(&o, "email").contains('@') {
        return None;
    }
    if kind == "addresses" && ["name", "street1", "city", "zip", "email", "phone"].iter().all(|k| s(&o, k).is_empty()) {
        return None;
    }
    Some(o)
}

pub fn put(kind: &str, item: &serde_json::Value) -> bool {
    let Some(mut o) = clean(kind, item) else { return false };
    if s(&o, "id").is_empty() {
        o.insert("id".into(), new_id().into());
    }
    o.insert("t".into(), now_ms().into());
    let id = s(&o, "id");
    change(|v| {
        let list = v.list_mut(kind);
        if let Some(x) = list.iter_mut().find(|x| s(x, "id") == id) {
            *x = o;
        } else {
            list.push(o);
        }
    });
    true
}

pub fn delete(kind: &str, id: &str) {
    change(|v| {
        if let Some(o) = v.list_mut(kind).iter_mut().find(|o| s(o, "id") == id) {
            o.retain(|k, _| k == "id");
            o.insert("del".into(), true.into());
            o.insert("t".into(), now_ms().into());
        }
    });
}

/// Settings -> Addresses and payments (card numbers and passwords are never in it).
pub fn wallet_json() -> serde_json::Value {
    let masked: Vec<serde_json::Value> = live("cards")
        .iter()
        .map(|o| serde_json::json!({ "id": s(o, "id"), "label": s(o, "label"), "name": s(o, "name"), "exp": s(o, "exp"), "masked": card_label(o) }))
        .collect();
    serde_json::json!({
        "type": "wallet",
        "addresses": live("addresses"),
        "cards": masked,
        "paypal": live("paypal"),
        // On Linux every login is in the Passwords list above (pw_list).
        "logins": [],
        "sync": { "on": false },
        "locked": is_locked(),
    })
}

/// Settings -> Passwords: every saved login (not the passwords themselves).
pub fn pw_json() -> serde_json::Value {
    let mut items: Vec<serde_json::Value> = live("logins")
        .iter()
        .map(|o| {
            let origin = s(o, "origin");
            serde_json::json!({ "site": util::host_of(&origin).trim_start_matches("www.").to_string(), "url": origin, "realm": origin, "user": s(o, "user"), "bad": false })
        })
        .collect();
    items.sort_by_key(|x| x["site"].as_str().unwrap_or("").to_string());
    let mut j = serde_json::json!({ "type": "pw_list", "items": items, "pending": 0 });
    if is_locked() {
        j["error"] = "The saved passwords can't be opened: their key is missing (is your desktop keyring locked?).".into();
    }
    j
}

pub fn secret(kind: &str, id: &str) -> Option<String> {
    let o = live(kind).into_iter().find(|o| s(o, "id") == id)?;
    Some(match kind {
        "cards" => s(&o, "number"),
        "logins" => s(&o, "password"),
        _ => return None,
    })
}

pub fn login_password(origin: &str, user: &str) -> Option<String> {
    secret("logins", &login_id(origin, user))
}

// ---- filling pages -----------------------------------------------------------------------

const PICK_ADDRESS: i64 = 1_000;
const PICK_CARD: i64 = 2_000;
const PICK_PAYPAL: i64 = 3_000;
const PICK_LOGIN: i64 = 4_000;
const PICK_GENERATE: i64 = 9_001;
const PICK_MANAGE: i64 = 9_002;
const PICK_PAYPAL_BUTTON: i64 = 9_003;
const PICK_MANAGE_PW: i64 = 9_004;

fn fill(view: &webkit2gtk::WebView, kind: &str, data: serde_json::Value) {
    crate::tabs::run_js(view, &format!("window.__suppaFill && window.__suppaFill({}, {})", serde_json::Value::from(kind), data));
}

/// The key button in a field was clicked (scripts/forms.js). `msg`: {kind, user, paypal}.
pub fn on_fill_request(view: &webkit2gtk::WebView, page: &str, msg: &serde_json::Value, incognito: bool) {
    use crate::i18n::{tr, trf};
    if !app::with(|s| s.settings.fill_forms).unwrap_or(true) {
        return;
    }
    let kind = msg["kind"].as_str().unwrap_or("").to_string();
    let user_typed = msg["user"].as_str().unwrap_or("").to_string();
    let Some(origin) = origin(page) else { return };
    let mut items = Vec::new();
    let addresses = live("addresses");
    let cards = live("cards");
    let paypal = live("paypal");
    let logins: Vec<Obj> = live("logins").into_iter().filter(|o| s(o, "origin") == origin).collect();
    let mut generated = String::new();
    match kind.as_str() {
        "address" => {
            for (i, a) in addresses.iter().enumerate() {
                items.push(Item::new(PICK_ADDRESS + i as i64, address_label(a)));
            }
            if addresses.is_empty() {
                items.push(Item::new(0, tr("No saved addresses yet")).enabled(false));
            }
        }
        "card" => {
            for (i, c) in cards.iter().enumerate() {
                let label = s(c, "label");
                let name = if label.is_empty() { s(c, "name") } else { label };
                items.push(Item::new(PICK_CARD + i as i64, card_label(c)).key(&format!("{}  {}", name, s(c, "exp"))));
            }
            if cards.is_empty() {
                items.push(Item::new(0, tr("No saved cards yet")).enabled(false));
            }
            if msg["paypal"].as_bool().unwrap_or(false) {
                items.push(Item::sep());
                items.push(Item::new(PICK_PAYPAL_BUTTON, tr("Pay with PayPal instead")));
            }
        }
        "paypal" => {
            for (i, p) in paypal.iter().enumerate() {
                items.push(Item::new(PICK_PAYPAL + i as i64, s(p, "email")).key("PayPal"));
            }
            if paypal.is_empty() {
                items.push(Item::new(0, tr("No saved PayPal accounts yet")).enabled(false));
            }
        }
        "login" | "newpw" => {
            if kind == "newpw" {
                generated = generate(16);
                items.push(Item::new(PICK_GENERATE, trf("Use a strong password:  {}", &[&generated])).hot(true));
                items.push(Item::new(0, tr("BrowserCraft saves it for this site")).enabled(false));
            }
            for (i, l) in logins.iter().enumerate() {
                let u = s(l, "user");
                items.push(Item::new(PICK_LOGIN + i as i64, if u.is_empty() { "(no user name)".to_string() } else { u }).key("••••••••"));
            }
            if logins.is_empty() && kind == "login" {
                items.push(Item::new(0, tr("No saved passwords for this site")).enabled(false));
            }
        }
        _ => return,
    }
    items.push(Item::sep());
    if kind == "login" || kind == "newpw" {
        items.push(Item::new(PICK_MANAGE_PW, tr("Manage passwords...")));
    } else {
        items.push(Item::new(PICK_MANAGE, tr("Manage addresses and payments...")));
    }
    let mut pt: POINT = popup::cursor_pos();
    pt.y += 12;
    let view = view.clone();
    popup::show("fill", items, pt, false, move |pick| {
        let Some(id) = pick else { return };
        match id {
            PICK_MANAGE => crate::tabs::open_internal("browsercraft://settings/#wallet"),
            PICK_MANAGE_PW => crate::tabs::open_internal("browsercraft://settings/#passwords"),
            PICK_PAYPAL_BUTTON => crate::tabs::run_js(&view, "window.__suppaFill && window.__suppaFill('paypal_button', {})"),
            PICK_GENERATE => {
                fill(&view, "newpw", serde_json::json!({ "password": generated }));
                if !incognito {
                    put_login(&origin, &user_typed, &generated, true);
                    remember_recent(&origin, &user_typed, &generated);
                }
            }
            i if (PICK_LOGIN..PICK_LOGIN + 900).contains(&i) => {
                if let Some(l) = logins.get((i - PICK_LOGIN) as usize) {
                    fill(&view, "login", serde_json::json!({ "user": s(l, "user"), "password": s(l, "password") }));
                }
            }
            i if (PICK_ADDRESS..PICK_ADDRESS + 900).contains(&i) => {
                if let Some(a) = addresses.get((i - PICK_ADDRESS) as usize) {
                    fill(&view, "address", serde_json::Value::Object(a.clone()));
                }
            }
            i if (PICK_PAYPAL..PICK_PAYPAL + 900).contains(&i) => {
                if let Some(p) = paypal.get((i - PICK_PAYPAL) as usize) {
                    fill(&view, "paypal", serde_json::json!({ "email": s(p, "email") }));
                }
            }
            i if (PICK_CARD..PICK_CARD + 900).contains(&i) => {
                if let Some(c) = cards.get((i - PICK_CARD) as usize) {
                    fill(&view, "card", serde_json::json!({ "name": s(c, "name"), "number": s(c, "number"), "exp": s(c, "exp") }));
                }
            }
            _ => {}
        }
    });
}

thread_local! {
    /// The last generated password: (origin, user name, password, when).
    static RECENT: std::cell::RefCell<Option<(String, String, String, std::time::Instant)>> = const { std::cell::RefCell::new(None) };
    /// The last sign-in that was offered (no second question for the same one).
    static OFFERED: std::cell::RefCell<Option<(String, std::time::Instant)>> = const { std::cell::RefCell::new(None) };
}

fn remember_recent(origin: &str, user: &str, pw: &str) {
    RECENT.with(|r| *r.borrow_mut() = Some((origin.to_string(), user.to_string(), pw.to_string(), std::time::Instant::now())));
}

/// Sites where you chose "Never" (Settings -> Passwords list stays clean).
fn never_file() -> std::path::PathBuf {
    util::data_dir().join("passwords-never.txt")
}
fn is_never(origin: &str) -> bool {
    std::fs::read_to_string(never_file()).map(|t| t.lines().any(|l| l == origin)).unwrap_or(false)
}
fn add_never(origin: &str) {
    let mut t = std::fs::read_to_string(never_file()).unwrap_or_default();
    t.push_str(origin);
    t.push('\n');
    let _ = std::fs::write(never_file(), t);
}

/// A form with a password was sent (scripts/forms.js): {user, password}.
/// A generated password gets its user name; a new or changed password is
/// offered for saving (Save / Not now / Never for this site).
pub fn on_login_submit(page: &str, msg: &serde_json::Value, incognito: bool) {
    use crate::i18n::{tr, trf};
    let Some(origin) = origin(page) else { return };
    let user = msg["user"].as_str().unwrap_or("").trim().to_string();
    let password = msg["password"].as_str().unwrap_or("").to_string();
    // A password generated here a moment ago: it was saved without the user name.
    if let Some((o, old_user, pw, when)) = RECENT.with(|r| r.borrow().clone()) {
        if o == origin && when.elapsed().as_secs() < 1800 && (password.is_empty() || password == pw) {
            if !user.is_empty() && user != old_user {
                forget_login(&origin, &old_user);
                put_login(&origin, &user, &pw, true);
                remember_recent(&origin, &user, &pw);
            }
            return;
        }
    }
    let on = app::with(|s| s.settings.save_passwords).unwrap_or(true);
    if !on || incognito || password.is_empty() || password.len() > 500 || is_never(&origin) {
        return;
    }
    if login_password(&origin, &user).as_deref() == Some(password.as_str()) {
        return;
    }
    let key = format!("{origin}\u{1}{user}\u{1}{}", password.len());
    let again = OFFERED.with(|o| o.borrow().as_ref().is_some_and(|(k, t)| *k == key && t.elapsed().as_secs() < 30));
    if again {
        return;
    }
    OFFERED.with(|o| *o.borrow_mut() = Some((key, std::time::Instant::now())));
    let site = util::host_of(&origin);
    let site = site.trim_start_matches("www.").to_string();
    let update = live("logins").iter().any(|o| s(o, "origin") == origin && s(o, "user") == user);
    let title = if update { trf("Update the password for {}?", &[&site]) } else { trf("Save the password for {}?", &[&site]) };
    let who = if user.is_empty() { tr("(no user name)") } else { user.clone() };
    let items = vec![
        Item::heading(title),
        Item::text(format!("{who}\n{}", tr("BrowserCraft fills it in next time with the key button in the password field."))),
        Item::new(3, tr("Never for this site")),
        Item::new(2, tr("Not now")),
        Item::new(1, tr(if update { "Update" } else { "Save" })).hot(true),
    ];
    popup::show("dialog-savepw", items, POINT::default(), false, move |pick| match pick {
        Some(1) => {
            put_login(&origin, &user, &password, false);
        }
        Some(3) => add_never(&origin),
        _ => {}
    });
}

/// A form with an address or card was sent: offer to save what is new.
pub fn on_form_saved(msg: &serde_json::Value, incognito: bool) {
    use crate::i18n::{tr, trf};
    let on = app::with(|s| s.settings.offer_save && s.settings.fill_forms).unwrap_or(false);
    if !on || incognito {
        return;
    }
    if let Some(card) = msg.get("card").and_then(|c| clean("cards", c)) {
        let n = s(&card, "number");
        if !live("cards").iter().any(|c| s(c, "number") == n) {
            let label = card_label(&card);
            let item = serde_json::Value::Object(card);
            popup::confirm(&trf("Save {} in BrowserCraft?", &[&label]), &tr("Next time BrowserCraft fills it in for you. The security code (CVC) is never saved."), &tr("Save card"), &tr("Not now"), move |yes| {
                if yes {
                    put("cards", &item);
                }
            });
            return;
        }
    }
    if let Some(addr) = msg.get("address").and_then(|a| clean("addresses", a)) {
        let same = live("addresses").iter().any(|a| ["name", "street1", "zip", "email"].iter().all(|k| s(a, k).eq_ignore_ascii_case(&s(&addr, k))));
        if !same && !s(&addr, "street1").is_empty() {
            let label = address_label(&addr);
            let item = serde_json::Value::Object(addr);
            popup::confirm(&tr("Save this address in BrowserCraft?"), &label, &tr("Save address"), &tr("Not now"), move |yes| {
                if yes {
                    put("addresses", &item);
                }
            });
        }
    }
}

// ---- Settings ----------------------------------------------------------------------------

fn reply(view: &webkit2gtk::WebView, j: serde_json::Value) {
    crate::tabs::run_js(view, &format!("window.__suppaRecv && window.__suppaRecv({j})"));
}

/// Settings messages: {cmd:"wallet", op, kind, id, item} and {cmd:"pw", op, realm, user}.
pub fn on_settings_message(view: &webkit2gtk::WebView, cmd: &str, v: &serde_json::Value) {
    use crate::i18n::tr;
    let st = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let op = st("op");
    if cmd == "pw" {
        let (realm, user) = (st("realm"), st("user"));
        match op.as_str() {
            "list" => reply(view, pw_json()),
            "reveal" => reply(view, serde_json::json!({ "type": "pw_reveal", "realm": realm, "user": user, "password": login_password(&realm, &user) })),
            "copy" => {
                let ok = login_password(&realm, &user).is_some_and(|p| set_clipboard(&p));
                reply(view, serde_json::json!({ "type": "pw_toast", "text": tr(if ok { "Password copied" } else { "Could not copy the password" }) }));
            }
            "delete" => {
                forget_login(&realm, &user);
                reply(view, pw_json());
            }
            _ => {}
        }
        return;
    }
    let (kind, id) = (st("kind"), st("id"));
    match op.as_str() {
        "list" => {
            reply(view, wallet_json());
            reply(view, pw_json());
        }
        "save" => {
            if !put(&kind, v.get("item").unwrap_or(&serde_json::Value::Null)) {
                reply(view, serde_json::json!({ "type": "pw_toast", "text": tr("Please fill in the fields first") }));
            }
            reply(view, wallet_json());
        }
        "delete" => {
            delete(&kind, &id);
            reply(view, wallet_json());
        }
        "generate" => {
            let len = v.get("len").and_then(|x| x.as_u64()).unwrap_or(16) as usize;
            reply(view, serde_json::json!({ "type": "generated", "password": generate(len) }));
        }
        "reveal" => reply(view, match secret(&kind, &id) {
            Some(x) => serde_json::json!({ "type": "wallet_reveal", "kind": kind, "id": id, "value": x }),
            None => serde_json::json!({ "type": "pw_toast", "text": tr("Not found") }),
        }),
        "copy" => {
            let ok = secret(&kind, &id).is_some_and(|x| set_clipboard(&x));
            reply(view, serde_json::json!({ "type": "pw_toast", "text": tr(if ok { "Copied" } else { "Could not copy" }) }));
        }
        _ => {}
    }
}

fn set_clipboard(text: &str) -> bool {
    let cb = gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD);
    cb.set_text(text);
    cb.store();
    true
}

// ---- moving passwords (.csv) -------------------------------------------------------------

/// Splits CSV text into records (quotes, "" inside quotes, line breaks inside quotes).
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                if row.iter().any(|f| !f.is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Logins in a Firefox / Chrome / Edge / Brave password export: (added, skipped).
pub fn import_csv(text: &str) -> Result<(usize, usize), String> {
    let rows = parse_csv(text);
    let Some(head) = rows.first() else { return Err("The file is empty.".into()) };
    let col = |name: &str| head.iter().position(|h| h.trim().eq_ignore_ascii_case(name));
    let (Some(url), Some(user), Some(pass)) = (col("url"), col("username"), col("password")) else {
        return Err("This is not a password export: it needs the columns url, username and password.".into());
    };
    let realm = col("httpRealm");
    let (mut added, mut skipped) = (0, 0);
    for r in &rows[1..] {
        let get = |i: Option<usize>| i.and_then(|i| r.get(i)).map(|s| s.trim().to_string()).unwrap_or_default();
        let password = r.get(pass).cloned().unwrap_or_default();
        match origin(&get(Some(url))) {
            Some(o) if !password.is_empty() && get(realm).is_empty() => {
                if put_login(&o, &get(Some(user)), &password, false) {
                    added += 1;
                }
            }
            _ => skipped += 1,
        }
    }
    Ok((added, skipped))
}

fn csv_field(x: &str) -> String {
    if x.contains([',', '"', '\n', '\r']) { format!("\"{}\"", x.replace('"', "\"\"")) } else { x.to_string() }
}

/// All saved passwords as CSV (the format Chrome / Firefox / Edge import).
pub fn export_csv() -> String {
    let mut out = String::from("name,url,username,password\n");
    for o in live("logins") {
        let origin = s(&o, "origin");
        let name = util::host_of(&origin);
        out += &format!("{},{}/,{},{}\n", csv_field(&name), csv_field(&origin), csv_field(&s(&o, "user")), csv_field(&s(&o, "password")));
    }
    out
}

pub fn clear_logins() {
    change(|v| {
        for o in v.list_mut("logins").iter_mut() {
            o.insert("del".into(), true.into());
            o.insert("password".into(), "".into());
            o.insert("t".into(), now_ms().into());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let k = [7u8; 32];
        let c = encrypt(&k, b"secret data").unwrap();
        assert_eq!(decrypt(&k, &c).unwrap(), b"secret data");
        assert!(decrypt(&[8u8; 32], &c).is_none());
        assert!(decrypt(&k, b"BCV1short").is_none());
    }

    #[test]
    fn csv_and_origin() {
        let rows = parse_csv("name,url,username,password\nx,https://www.Site.com/login,ann,\"p,w\"\"d\"\n");
        assert_eq!(rows[1][3], "p,w\"d");
        assert_eq!(origin("https://www.Site.com:8443/a?b").as_deref(), Some("https://www.site.com:8443"));
        assert_eq!(origin("ftp://x.com"), None);
        assert_eq!(csv_field("a,b"), "\"a,b\"");
    }

    #[test]
    fn strong() {
        let p = generate(16);
        assert_eq!(p.len(), 16);
        assert!(p.chars().any(|c| c.is_ascii_uppercase()) && p.chars().any(|c| c.is_ascii_digit()));
    }
}
