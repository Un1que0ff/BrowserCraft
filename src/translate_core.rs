// ≡ -> Translate page, shared by Windows and Linux: the page is translated where
// it is. A small script collects the page's text (and placeholders / tooltips),
// BrowserCraft itself asks Google Translate for it (so no site can block it, and
// nothing reloads), and the script puts the translations in place of the
// words - the page keeps its look, layout, scripts and your login. Text the
// page adds later (feeds, menus) is translated as it appears. Pressing
// Translate page again switches back to the original.
use std::sync::Mutex;

/// One batch of texts from a tab, waiting for Google.
struct Job {
    tab: u32,
    batch: u64,
    tl: String,
    texts: Vec<String>,
}

static QUEUE: Mutex<Vec<Job>> = Mutex::new(Vec::new());
static DONE: Mutex<Vec<(u32, u64, Vec<String>)>> = Mutex::new(Vec::new());
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A `suppa-translate:{...}` message from a page (`b` batch id, `tl` language,
/// `t` texts). `get` fetches a URL as text (background thread); `wake` tells
/// the UI thread that `take_done` has results.
pub fn request(tab: u32, json: &str, get: fn(&str) -> Result<String, String>, wake: fn()) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return };
    let texts: Vec<String> = v["t"].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
    let tl: String = v["tl"].as_str().unwrap_or("en").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(8).collect();
    if texts.is_empty() {
        return;
    }
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push(Job { tab, batch: v["b"].as_u64().unwrap_or(0), tl, texts });
    // One worker, one request at a time (Google limits many at once).
    if RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        loop {
            let job = {
                let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                if q.is_empty() {
                    RUNNING.store(false, std::sync::atomic::Ordering::SeqCst);
                    break;
                }
                q.remove(0)
            };
            let out = translate(&job.tl, &job.texts, get);
            DONE.lock().unwrap_or_else(|e| e.into_inner()).push((job.tab, job.batch, out));
            wake();
        }
    });
}

/// UI thread: finished batches (tab id, batch id, translations).
pub fn take_done() -> Vec<(u32, u64, Vec<String>)> {
    std::mem::take(&mut *DONE.lock().unwrap_or_else(|e| e.into_inner()))
}

/// A whole batch came back empty: Google did not answer. True at most once a
/// minute (the caller tells the user).
pub fn should_warn(list: &[String]) -> bool {
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    if list.is_empty() || list.iter().any(|x| !x.is_empty()) {
        return false;
    }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|t| t.elapsed().as_secs() < 60) {
        return false;
    }
    *last = Some(std::time::Instant::now());
    true
}

pub const FAILED: &str = "The page was not translated\n\nGoogle Translate did not answer. Check your internet connection and try again.";

/// The script that puts a batch in place.
pub fn apply_js(batch: u64, list: &[String]) -> String {
    format!("window.__suppaTr && window.__suppaTr.apply({batch}, {})", serde_json::Value::from(list.to_vec()))
}

fn enc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Translations of `texts` (an empty string where one failed: the original stays).
fn translate(tl: &str, texts: &[String], get: fn(&str) -> Result<String, String>) -> Vec<String> {
    let mut url = format!("https://translate.googleapis.com/translate_a/t?client=gtx&sl=auto&tl={tl}&format=text");
    for t in texts {
        url += "&q=";
        url += &enc(t);
    }
    match get(&url) {
        Ok(body) => match parse_many(&body, texts.len()) {
            Some(list) => return list,
            None => crate::util::log(&format!("translate: unexpected answer: {}", body.chars().take(200).collect::<String>())),
        },
        Err(e) => {
            crate::util::log(&format!("translate: {e}"));
            return vec![String::new(); texts.len()];
        }
    }
    // One by one (another answer shape, or the batch was refused).
    texts
        .iter()
        .map(|t| {
            let url = format!("https://translate.googleapis.com/translate_a/single?client=gtx&dt=t&sl=auto&tl={tl}&q={}", enc(t));
            get(&url).ok().and_then(|b| parse_single(&b)).unwrap_or_default()
        })
        .collect()
}

/// translate_a/t answers: ["a","b"] or [["a","en"],["b","en"]] (or "a" for one text).
fn parse_many(body: &str, n: usize) -> Option<Vec<String>> {
    let v: serde_json::Value = serde_json::from_str(body.trim()).ok()?;
    let one = |x: &serde_json::Value| -> Option<String> {
        match x {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Array(a) => a.first()?.as_str().map(str::to_string),
            _ => None,
        }
    };
    let list: Vec<String> = match &v {
        serde_json::Value::String(s) if n == 1 => vec![s.clone()],
        serde_json::Value::Array(a) if n == 1 && a.len() == 2 && a[0].is_string() && a[1].is_string() => vec![a[0].as_str()?.to_string()],
        serde_json::Value::Array(a) => a.iter().map(one).collect::<Option<Vec<_>>>()?,
        _ => return None,
    };
    (list.len() == n).then_some(list)
}

/// translate_a/single answers [[["sentence", "source", ...], ...], ...]: the sentences joined.
fn parse_single(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body.trim()).ok()?;
    let parts = v.get(0)?.as_array()?;
    Some(parts.iter().filter_map(|p| p.get(0).and_then(|x| x.as_str())).collect())
}

/// Collects the page's text and swaps in translations (see the top of this file).
/// `__TL__` = target language. Run again: back to the original and forth.
pub const PAGE_JS: &str = r#"(function (tl) {
  var post = function (m) {
    try {
      if (window.chrome && window.chrome.webview) window.chrome.webview.postMessage(m);
      else window.webkit.messageHandlers.suppa.postMessage(m);
    } catch (e) {}
  };
  var T = window.__suppaTr;
  if (T) { T.toggle(); return; }
  T = window.__suppaTr = { on: true, items: [], batches: {}, next: 1, cache: Object.create(null) };
  var SKIP = /^(SCRIPT|STYLE|NOSCRIPT|CODE|PRE|TEXTAREA|KBD|SAMP|VAR|SVG|MATH|IFRAME|OBJECT|CANVAS|TEMPLATE)$/;
  var LETTER = /[A-Za-zÀ-ɏͰ-ϿЀ-ӿ֐-ۿऀ-෿฀-໿ᄀ-ᇿ぀-ヿ㐀-鿿가-힯]/;
  var ATTRS = ['placeholder', 'title', 'aria-label', 'alt'];
  var skipEl = function (e) {
    for (; e; e = e.parentElement) {
      if (SKIP.test(e.tagName) || e.isContentEditable || e.getAttribute('translate') === 'no' || (e.classList && e.classList.contains('notranslate'))) return true;
    }
    return false;
  };
  var queue = [], collecting = false;
  // An item: a text node or an attribute; its original and its translation.
  var add = function (it) {
    var v = it.get();
    if (!v || !LETTER.test(v) || v.length > 4000) return;
    var m = /^(\s*)([\s\S]*?)(\s*)$/.exec(v);
    it.orig = v; it.lead = m[1]; it.core = m[2]; it.trail = m[3]; it.tr = null;
    T.items.push(it);
    // Translated before (pages like YouTube redraw the same words): no new request.
    var known = T.cache[it.core];
    if (known) {
      it.tr = it.lead + known + it.trail;
      if (T.on) { busy = true; it.set(it.tr); busy = false; }
      return;
    }
    queue.push(it);
  };
  var collect = function (root) {
    if (!root || (root.nodeType === 1 && skipEl(root))) return;
    if (root.nodeType === 3) {
      if (!root.__suppaTr && root.parentElement && !skipEl(root.parentElement)) {
        root.__suppaTr = 1;
        add({ get: function () { return root.nodeValue; }, set: function (v) { root.__suppaSet = v; root.nodeValue = v; }, node: root });
      }
      if (!collecting) send();
      return;
    }
    var w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT, {
      acceptNode: function (n) {
        if (n.nodeType === 1) return SKIP.test(n.tagName) || n.isContentEditable || n.getAttribute('translate') === 'no' || n.classList.contains('notranslate') ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_SKIP;
        return n.__suppaTr ? NodeFilter.FILTER_SKIP : NodeFilter.FILTER_ACCEPT;
      }
    });
    var n;
    var texts = [];
    while ((n = w.nextNode())) texts.push(n);
    collecting = true;
    texts.forEach(function (t) { collect(t); });
    collecting = false;
    var els = root.nodeType === 1 ? [root].concat([].slice.call(root.querySelectorAll('[placeholder],[title],[aria-label],img[alt],input[type=submit],input[type=button]'))) : [];
    els.forEach(function (el) {
      if (!el.getAttribute || skipEl(el)) return;
      el.__suppaTrA = el.__suppaTrA || {};
      ATTRS.concat(el.tagName === 'INPUT' && /^(submit|button)$/i.test(el.type) ? ['value'] : []).forEach(function (a) {
        if (el.__suppaTrA[a] || !el.getAttribute(a)) return;
        el.__suppaTrA[a] = 1;
        add({ get: function () { return el.getAttribute(a); }, set: function (v) { el.setAttribute(a, v); } });
      });
    });
    send();
  };
  var send = function () {
    while (queue.length) {
      var batch = [], len = 0;
      while (queue.length && batch.length < 60 && len + queue[0].core.length < 1800) {
        var it = queue.shift();
        batch.push(it);
        len += it.core.length;
      }
      if (!batch.length) batch.push(queue.shift());   // one long text alone
      var id = T.next++;
      T.batches[id] = batch;
      post('suppa-translate:' + JSON.stringify({ b: id, tl: tl, t: batch.map(function (x) { return x.core; }) }));
    }
  };
  T.apply = function (id, list) {
    var batch = T.batches[id];
    delete T.batches[id];
    if (!batch) return;
    busy = true;
    batch.forEach(function (it, i) {
      if (!list[i]) return;
      T.cache[it.core] = list[i];
      it.tr = it.lead + list[i] + it.trail;
      if (T.on && it.get() === it.orig) it.set(it.tr);
    });
    busy = false;
  };
  T.toggle = function () {
    T.on = !T.on;
    busy = true;
    T.items.forEach(function (it) {
      if (!it.tr) return;
      var now = it.get();
      if (T.on && now === it.orig) it.set(it.tr);
      else if (!T.on && now === it.tr) it.set(it.orig);
    });
    busy = false;
    if (T.on) collect(document.body);
  };
  // New or changed text later on (lazy-loaded lists, menus, live updates).
  var busy = false, pending = [], timer = 0;
  new MutationObserver(function (muts) {
    if (busy || !T.on) return;
    muts.forEach(function (m) {
      if (m.type === 'characterData') {
        var n = m.target;
        if (n.__suppaSet === n.nodeValue) return;
        // A page that keeps writing its own text back: leave that node alone.
        n.__suppaFlips = (n.__suppaFlips || 0) + 1;
        if (n.__suppaFlips > 8) return;
        n.__suppaTr = 0;   // the page wrote new text: translate that
        pending.push(n);
      } else {
        for (var i = 0; i < m.addedNodes.length; i++) pending.push(m.addedNodes[i]);
      }
    });
    clearTimeout(timer);
    timer = setTimeout(function () {
      var list = pending; pending = [];
      list.forEach(function (n) { if (n.isConnected) collect(n); });
    }, 400);
  }).observe(document.documentElement, { childList: true, subtree: true, characterData: true });
  collect(document.body);
  var title = document.querySelector('title');
  if (title) collect(title);
})('__TL__')"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        assert_eq!(parse_many(r#"[["Привет","en"],["Мир","en"]]"#, 2).unwrap(), vec!["Привет", "Мир"]);
        assert_eq!(parse_many(r#"["Привет","Мир"]"#, 2).unwrap(), vec!["Привет", "Мир"]);
        assert_eq!(parse_many(r#""Привет""#, 1).unwrap(), vec!["Привет"]);
        assert_eq!(parse_many(r#"["Привет","en"]"#, 1).unwrap(), vec!["Привет"]);
        assert!(parse_many(r#"["Привет"]"#, 2).is_none());
        assert_eq!(parse_single(r#"[[["Привет. ","Hello. ",null],["Мир","World",null]],null,"en"]"#).unwrap(), "Привет. Мир");
    }
}
