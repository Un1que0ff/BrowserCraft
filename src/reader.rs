// Reader mode (≡ -> This page -> Reader mode, F9): the page's article as clean
// text in BrowserCraft's theme and font (scripts/reader.js, with Readability by
// Mozilla in scripts/readability, Apache-2.0). Shared by Windows and Linux; each
// runs `script()` in the active tab.
use crate::i18n::tr;
use crate::settings::{self, Settings};

/// The interface texts of Reader mode, in the chosen language. Call it outside
/// `app::with` (tr reads the language from there).
pub fn texts() -> serde_json::Value {
    serde_json::json!({
        "title": tr("Reader mode"),
        "none": tr("This page has no article to show in Reader mode"),
        "smaller": tr("Smaller text"),
        "larger": tr("Larger text"),
        "font": tr("Serif or sans-serif font"),
        "close": tr("Close Reader mode (Esc)"),
        "minutes": tr("{} min read"),
        "serif": tr("Serif"),
        "sans": tr("Sans"),
    })
}

/// The script that opens (or, when open, closes) Reader mode on a page.
pub fn script(st: &Settings, accent: &str, text: serde_json::Value) -> String {
    let c = st.colors();
    let get = |n: &str, d: &str| c.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone()).unwrap_or_else(|| d.to_string());
    let (bg, fg, muted, border, field) = if st.dark {
        (get("bg", "#161616"), get("fg", "#ececec"), get("muted", "#9a9a9a"), get("border", "#383838"), get("field", "#272727"))
    } else {
        (get("bg", "#f7f5f0"), get("fg", "#1c1c1c"), get("muted", "#6b6b6b"), get("border", "#d8d4cc"), get("field", "#ffffff"))
    };
    let opts = serde_json::json!({
        "dark": st.dark, "bg": bg, "fg": fg, "muted": muted, "border": border, "field": field, "accent": accent,
        "font": st.reader_font, "size": st.reader_size,
        "text": text,
    });
    // Readability stays inside the function: nothing is added to the page's globals.
    format!(
        "(function(){{\nif (document.getElementById('bc-reader')) {{ if (window.__bcReaderClose) window.__bcReaderClose(); return; }}\nwindow.__bcReaderOpts = {opts};\nvar module;\n{}\n{}\n}})();",
        crate::scripts::read_text("readability/Readability.js"),
        crate::scripts::read_text("reader.js"),
    )
}

/// `suppa-reader:{font, size}`: the font or size was changed in Reader mode.
pub fn on_message(st: &mut Settings, json: &str) -> bool {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return false };
    let font = if v.get("font").and_then(|f| f.as_str()) == Some("sans") { "sans" } else { "serif" };
    let size = settings::clamp_row(v.get("size").and_then(|s| s.as_i64()).unwrap_or(st.reader_size as i64) as i32, settings::READER_SIZE);
    if st.reader_font == font && st.reader_size == size {
        return false;
    }
    st.reader_font = font.to_string();
    st.reader_size = size;
    true
}
