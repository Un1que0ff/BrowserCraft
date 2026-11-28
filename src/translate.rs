// Google Translate:
//  * right-click selected text -> "Translate": opens Google Translate with it;
//  * ≡ -> Translate page: the page is translated where it is, keeping its look,
//    links and your login (Google's translate widget, its bar hidden). Sites
//    that don't allow outside scripts get Google's translated copy instead
//    (translate.goog).
// Into the interface language (Settings -> Appearance -> Language).
use windows::core::HSTRING;

use webview2_com::Microsoft::Web::WebView2::Win32::*;

use crate::{app, tabs, util};

/// Google's code for the interface language.
fn target() -> &'static str {
    match crate::i18n::lang() {
        "ru" => "ru",
        "de" => "de",
        "es" => "es",
        "zh" => "zh-CN",
        _ => "en",
    }
}

/// Right-click -> Translate: the selected text in Google Translate (new tab).
pub fn selection(text: &str) {
    let text: String = text.trim().chars().take(4500).collect();
    if text.is_empty() {
        return;
    }
    let url = format!("https://translate.google.com/?sl=auto&tl={}&op=translate&text={}", target(), util::url_encode(&text));
    tabs::new_tab(Some(url), true);
}

/// Google's translated copy of a page.
fn proxy_url(url: &str) -> String {
    format!("https://translate.google.com/translate?sl=auto&tl={}&u={}", target(), util::url_encode(url))
}

/// ≡ -> Translate page.
pub fn page() {
    let r = app::with(|s| s.active_tab().and_then(|t| Some((t.webview.clone()?, t.url.clone())))).flatten();
    let Some((wv, url)) = r else { return };
    if !util::is_web_url(&url) {
        return;
    }
    let js = PAGE_JS.replace("__TL__", target());
    unsafe {
        let _ = wv.ExecuteScript(&HSTRING::from(js), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
    }
}

/// The page reported that the widget could not load there (content security
/// policy, trusted types): open Google's translated copy instead.
pub fn fallback(id: u32) {
    let r = app::with(|s| s.tab(id).and_then(|t| Some((t.webview.clone()?, t.url.clone())))).flatten();
    let Some((wv, url)) = r else { return };
    if url.contains("translate.goog") || url.contains("translate.google.") {
        return;
    }
    util::log("translate: widget blocked by the page, using Google's translated copy");
    unsafe {
        let _ = wv.Navigate(&HSTRING::from(proxy_url(&url)));
    }
}

/// Loads Google's translate widget into the page and picks the language; hides
/// its bar so the page looks as before. Reports back if the page blocks it.
const PAGE_JS: &str = r#"(function (tl) {
  var fail = function () { try { window.chrome.webview.postMessage('suppa-translate-failed'); } catch (e) {} };
  var pick = function () {
    var n = 0;
    var t = setInterval(function () {
      var c = document.querySelector('.goog-te-combo');
      if (c && c.options.length > 1) {
        c.value = tl;
        c.dispatchEvent(new Event('change'));
        clearInterval(t);
      } else if (++n > 60) { clearInterval(t); fail(); }
    }, 200);
  };
  if (window.__suppaGT) { pick(); return; }
  window.__suppaGT = true;
  try {
    var st = document.createElement('style');
    st.textContent = '.goog-te-banner-frame,.skiptranslate>iframe,#goog-gt-tt,.goog-te-balloon-frame,#google_translate_element,.VIpgJd-ZVi9od-ORHb-OEVmcd{display:none!important}'
      + 'body{top:0!important}.goog-text-highlight{background:none!important;box-shadow:none!important}';
    (document.head || document.documentElement).appendChild(st);
    var d = document.createElement('div');
    d.id = 'google_translate_element';
    d.style.display = 'none';
    document.body.appendChild(d);
    window.googleTranslateElementInit = function () {
      new google.translate.TranslateElement({ pageLanguage: 'auto', autoDisplay: false }, 'google_translate_element');
      pick();
    };
    document.addEventListener('securitypolicyviolation', function (e) {
      if (String(e.blockedURI).indexOf('translate') >= 0) fail();
    });
    var s = document.createElement('script');
    s.src = 'https://translate.google.com/translate_a/element.js?cb=googleTranslateElementInit';
    s.onerror = fail;
    (document.head || document.documentElement).appendChild(s);
  } catch (e) { fail(); }
})('__TL__')"#;
