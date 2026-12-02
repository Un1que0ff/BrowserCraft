// The icon Windows shows for a file (the program that opens it; an .exe's own
// icon), as a small PNG data URL for BrowserCraft's menus and pages (downloads).
// Cached per file type (per file for .exe / .ico / .lnk, which have their own).
use std::cell::RefCell;
use std::collections::HashMap;

use base64::Engine;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::HSTRING;

thread_local! {
    static CACHE: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// Icon for `path` ("" when Windows has none). UI thread.
pub fn data_url(path: &str) -> String {
    let p = std::path::Path::new(path);
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let own = matches!(ext.as_str(), "exe" | "ico" | "lnk" | "msi" | "appx" | "msix") && p.exists();
    let key = if own { path.to_lowercase() } else { format!(".{ext}") };
    if let Some(v) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return v;
    }
    let url = unsafe { load(if own { path.to_string() } else { format!("file.{}", if ext.is_empty() { "bin" } else { &ext }) }, !own) }.unwrap_or_default();
    CACHE.with(|c| c.borrow_mut().insert(key, url.clone()));
    url
}

unsafe fn load(path: String, by_type: bool) -> Option<String> {
    unsafe {
        let mut info = SHFILEINFOW::default();
        let mut flags = SHGFI_ICON | SHGFI_LARGEICON;
        if by_type {
            flags |= SHGFI_USEFILEATTRIBUTES;
        }
        let r = SHGetFileInfoW(&HSTRING::from(path), FILE_ATTRIBUTE_NORMAL, Some(&mut info), std::mem::size_of::<SHFILEINFOW>() as u32, flags);
        if r == 0 || info.hIcon.is_invalid() {
            return None;
        }
        let png = icon_png(info.hIcon);
        let _ = DestroyIcon(info.hIcon);
        png.map(|b| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
    }
}

/// HICON -> PNG bytes (32-bit colour with alpha; icons without alpha use their mask).
unsafe fn icon_png(icon: HICON) -> Option<Vec<u8>> {
    unsafe {
        let mut ii = ICONINFO::default();
        GetIconInfo(icon, &mut ii).ok()?;
        let free = |ii: &ICONINFO| {
            if !ii.hbmColor.is_invalid() {
                let _ = DeleteObject(ii.hbmColor.into());
            }
            if !ii.hbmMask.is_invalid() {
                let _ = DeleteObject(ii.hbmMask.into());
            }
        };
        if ii.hbmColor.is_invalid() {
            free(&ii);
            return None;
        }
        let mut bm = BITMAP::default();
        GetObjectW(ii.hbmColor.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _));
        let (w, h) = (bm.bmWidth.max(1), bm.bmHeight.max(1));
        let dc = CreateCompatibleDC(None);
        let read = |bmp: HBITMAP| -> Vec<u8> {
            let mut bi = BITMAPINFO::default();
            bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h; // top-down
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mut buf = vec![0u8; (w * h * 4) as usize];
            GetDIBits(dc, bmp, 0, h as u32, Some(buf.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
            buf
        };
        let mut px = read(ii.hbmColor);
        if px.chunks(4).all(|c| c[3] == 0) {
            // No alpha: the mask says what is see-through.
            let mask = read(ii.hbmMask);
            for (c, m) in px.chunks_mut(4).zip(mask.chunks(4)) {
                c[3] = if m[0] > 127 { 0 } else { 255 };
            }
        }
        let _ = DeleteDC(dc);
        free(&ii);
        for c in px.chunks_mut(4) {
            c.swap(0, 2); // BGRA -> RGBA
        }
        Some(png(w as u32, h as u32, &px))
    }
}

/// A minimal PNG writer (stored deflate blocks; icons are tiny).
fn png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xffff_ffffu32;
        for &b in data {
            c ^= b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = kind.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc(&c).to_be_bytes());
    }
    // Raw scanlines with filter byte 0.
    let mut raw = Vec::with_capacity((w * 4 + 1) as usize * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * w as usize * 4..(y + 1) * w as usize * 4]);
    }
    // zlib: header, stored blocks, adler32.
    let mut z = vec![0x78, 0x01];
    for (i, part) in raw.chunks(65535).enumerate() {
        let last = (i + 1) * 65535 >= raw.len();
        z.push(last as u8);
        z.extend_from_slice(&(part.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(part.len() as u16)).to_le_bytes());
        z.extend_from_slice(part);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn png_header() {
        let p = super::png(1, 1, &[255, 0, 0, 255]);
        assert_eq!(&p[1..4], b"PNG");
    }
}

/// The font families installed on this PC (for Settings -> Appearance -> Font).
pub fn fonts() -> Vec<String> {
    use windows::Win32::Foundation::LPARAM;
    unsafe extern "system" fn each(lf: *const LOGFONTW, _tm: *const TEXTMETRICW, _kind: u32, lp: LPARAM) -> i32 {
        unsafe {
            let list = &mut *(lp.0 as *mut Vec<String>);
            let face = &(*lf).lfFaceName;
            let name = String::from_utf16_lossy(&face[..face.iter().position(|&c| c == 0).unwrap_or(face.len())]);
            // "@Font" = the same font turned for vertical writing
            if !name.is_empty() && !name.starts_with('@') {
                list.push(name);
            }
        }
        1
    }
    let mut list: Vec<String> = Vec::new();
    unsafe {
        let dc = GetDC(None);
        let lf = LOGFONTW { lfCharSet: DEFAULT_CHARSET, ..Default::default() };
        EnumFontFamiliesExW(dc, &lf, Some(each), LPARAM(&mut list as *mut _ as isize), 0);
        ReleaseDC(None, dc);
    }
    list.sort_by_key(|n| n.to_lowercase());
    list.dedup();
    list
}
