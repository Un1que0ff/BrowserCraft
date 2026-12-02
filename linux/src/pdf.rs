// PDF files open in the tab (WebKitGTK has no PDF viewer of its own): the
// engine downloads the PDF into a private cache folder (with the page's
// cookies, so PDFs behind a login work), then the tab shows it in
// browsercraft://pdf/ (scripts/pdf.html, drawn with Mozilla's PDF.js in
// scripts/pdfjs). Save puts a copy in your downloads folder.
use std::cell::{Cell, RefCell};

use gtk::glib;
use crate::wk::*;

use crate::{app, util};

thread_local! {
    /// PDF addresses on their way to being shown: (address, tab id).
    static PENDING: RefCell<Vec<(String, u32)>> = const { RefCell::new(Vec::new()) };
    static NEXT: Cell<u64> = const { Cell::new(1) };
}

fn dir() -> std::path::PathBuf {
    util::sub_dir("pdf")
}

/// At start: PDFs of the last session are gone.
pub fn clean() {
    if let Ok(rd) = std::fs::read_dir(dir()) {
        for e in rd.flatten() {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// A tab's page turned out to be a PDF: it is shown instead of saved.
pub fn want_view(uri: &str, tab: u32) {
    PENDING.with(|p| {
        let mut p = p.borrow_mut();
        p.retain(|(u, _)| u != uri);
        p.push((uri.to_string(), tab));
    });
}

/// downloads.rs: is this download one of those? Then it is handled here.
pub fn take(uri: &str) -> Option<u32> {
    PENDING.with(|p| {
        let mut p = p.borrow_mut();
        let i = p.iter().position(|(u, _)| u == uri)?;
        Some(p.remove(i).1)
    })
}

pub fn handle(dl: &webkit2gtk::Download, tab: u32) {
    let n = NEXT.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    });
    let path = dir().join(format!("{n}.pdf"));
    let name = std::rc::Rc::new(RefCell::new(String::from("document.pdf")));
    {
        let (path, name) = (path.clone(), name.clone());
        dl.connect_decide_destination(move |dl, suggested| {
            if !suggested.trim().is_empty() {
                *name.borrow_mut() = suggested.replace('/', "_");
            }
            let _ = std::fs::remove_file(&path);
            if let Ok(uri) = glib::filename_to_uri(&path, None) {
                dl.set_destination(&uri);
            }
            true
        });
    }
    dl.connect_finished(move |_| {
        if std::fs::metadata(&path).map(|m| m.len() == 0).unwrap_or(true) {
            return;
        }
        let name = name.borrow().clone();
        let url = format!("browsercraft://pdf/?id={n}&name={}", util::url_encode(&name));
        if let Some(Some(v)) = app::with(|s| s.tab(tab).and_then(|t| t.view.clone())) {
            v.load_uri(&url);
        }
    });
    dl.connect_failed(|_, e| util::log(&format!("pdf: could not load: {e}")));
}

/// browsercraft://pdf/file/<id>: the PDF's bytes (only from the cache folder).
pub fn file(path: &str) -> Option<Vec<u8>> {
    let id = path.strip_prefix("file/")?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    std::fs::read(dir().join(format!("{id}.pdf"))).ok()
}

/// The viewer's Save: a copy in the downloads folder, shown in the downloads.
pub fn save(id: &str, name: &str) {
    let Some(bytes) = file(&format!("file/{id}")) else { return };
    let mut name: String = name.chars().map(|c| if c == '/' || c.is_control() { '_' } else { c }).collect();
    if !name.to_ascii_lowercase().ends_with(".pdf") {
        name.push_str(".pdf");
    }
    let folder = crate::downloads::folder();
    let (stem, ext) = name.rsplit_once('.').map(|(a, b)| (a.to_string(), format!(".{b}"))).unwrap_or((name.clone(), String::new()));
    let mut dest = folder.join(&name);
    let mut i = 1;
    while dest.exists() {
        dest = folder.join(format!("{stem} ({i}){ext}"));
        i += 1;
    }
    if std::fs::write(&dest, &bytes).is_ok() {
        let d = crate::downloads::external_start("", &name, "", "");
        crate::downloads::external_progress(d, bytes.len() as u64, bytes.len() as u64, None, None, None);
        crate::downloads::external_end(d, "done", Some(&dest.display().to_string()));
    }
}
