// Save video / Save as MP3 (page right-click menu on a video or audio, the
// player popup, ≡ -> This page).
//
//  * A plain video / audio file (a <video src="https://...mp4">) is downloaded
//    straight into the Downloads folder.
//  * Streaming sites (YouTube, Vimeo, SoundCloud, ... - their players play
//    pieces, not one file) and every MP3 go through yt-dlp + FFmpeg, two free
//    programs. BrowserCraft asks once before downloading them (from GitHub)
//    into its data folder (tools/), and keeps yt-dlp up to date.
// The files land in your Downloads folder; a notice tells when they are done.
// Linux: yt-dlp from GitHub into BrowserCraft's data folder; FFmpeg from the system
// when it has one (else a copy from GitHub too).
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::app;
use crate::util;

fn ytdlp_url() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux_aarch64"
    } else {
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux"
    }
}
fn ffmpeg_url() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linuxarm64-gpl.tar.xz"
    } else {
        "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-gpl.tar.xz"
    }
}

/// Results waiting to be shown on the UI thread: (title, text).
static DONE: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn tools() -> PathBuf {
    util::sub_dir("tools")
}
fn ytdlp() -> PathBuf {
    tools().join("yt-dlp")
}
fn ffmpeg() -> PathBuf {
    tools().join("ffmpeg")
}
/// FFmpeg from the system (most distributions have it) or BrowserCraft's own copy.
fn have_ffmpeg() -> bool {
    ffmpeg().exists() || in_path("ffmpeg")
}
fn in_path(name: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
}

/// A file name Windows accepts (no \ / : * ? " < > |, no trailing dots or spaces).
fn safe_name(name: &str, default: &str) -> String {
    let n: String = name.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    let n = n.trim().trim_end_matches(['.', ' ']).to_string();
    let n: String = n.chars().take(150).collect();
    if n.is_empty() { default.to_string() } else if !n.contains('.') { format!("{n}.mp4") } else { n }
}

/// The download folder (Settings -> Privacy -> Download folder). Read on the UI
/// thread: the settings are not visible from the worker threads.
fn downloads_dir() -> PathBuf {
    crate::downloads::folder()
}

fn report(title: &str, text: &str) {
    DONE.lock().unwrap_or_else(|e| e.into_inner()).push((title.to_string(), text.to_string()));
    gtk::glib::MainContext::default().invoke(on_done);
}

/// UI thread: show what went wrong.
fn on_done() {
    let list = std::mem::take(&mut *DONE.lock().unwrap_or_else(|e| e.into_inner()));
    for (t, x) in list {
        crate::popup::message(&format!("{}\n\n{}", crate::i18n::tr(&t), x));
    }
}

/// A direct media file (not a stream, not blob:).
fn is_direct(src: &str) -> bool {
    let path = src.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    src.starts_with("http") && [".mp4", ".webm", ".mkv", ".mov", ".m4v", ".mp3", ".m4a", ".ogg", ".opus", ".wav", ".flac", ".aac"].iter().any(|e| path.ends_with(e))
}

/// Pages where "Save video" makes sense even without right-clicking the video.
pub fn is_video_page(url: &str) -> bool {
    let host = util::host_of(url);
    let host = host.strip_prefix("www.").unwrap_or(&host).strip_prefix("m.").unwrap_or(&host).to_string();
    (host == "youtube.com" && (url.contains("/watch") || url.contains("/shorts/") || url.contains("/live/")))
        || host == "youtu.be"
        || host == "music.youtube.com" && url.contains("watch")
        || ["vimeo.com", "dailymotion.com", "soundcloud.com", "twitch.tv", "tiktok.com", "x.com", "twitter.com", "reddit.com", "bandcamp.com", "rumble.com", "bilibili.com", "facebook.com", "instagram.com"]
            .iter()
            .any(|h| host == *h || host.ends_with(&format!(".{h}")))
}

/// Name to show for a page's video until yt-dlp tells the real title.
fn page_title(page: &str) -> String {
    let t = app::with(|s| s.tabs.iter().find(|t| t.url == page).map(|t| t.title.clone())).flatten().unwrap_or_default();
    if t.is_empty() { util::host_of(page) } else { t }
}

/// Save the media of `page` (and the element's own address `src`, if known).
/// `audio` = convert to MP3. It shows in the downloads (button, popup,
/// Downloads page) with its progress, and can be cancelled there.
pub fn save(page: String, src: String, audio: bool) {
    // Live streams can't be saved (they have no end).
    let live = app::with(|s| s.tabs.iter().any(|t| t.url == page && t.media.as_ref().is_some_and(|m| m["live"].as_bool().unwrap_or(false))))
        .unwrap_or(false);
    if live {
        crate::popup::message(&format!("{}\n\n{}", crate::i18n::tr("Live streams can't be saved"), crate::i18n::tr("A live stream has no end. Save it once it is over and available as a video.")));
        return;
    }
    if !audio && is_direct(&src) {
        let name = src.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("video.mp4").to_string();
        let name = safe_name(&util::url_decode(&name), "video.mp4");
        let dest = unique(downloads_dir().join(&name));
        let id = crate::downloads::external_start(&src, &name, "video", "");
        std::thread::spawn(move || {
            let r = util::download_progress(&src, &dest, &mut |got, total| {
                crate::downloads::external_progress(id, got, total, None, None, None);
                !crate::downloads::external_cancelled(id)
            });
            match r {
                Ok(()) => crate::downloads::external_end(id, "done", Some(&dest.display().to_string())),
                Err(_) if crate::downloads::external_cancelled(id) => crate::downloads::external_end(id, "cancelled", None),
                Err(e) => {
                    crate::downloads::external_end(id, "failed", None);
                    report("The video was not saved", &e);
                }
            }
        });
        return;
    }
    // Streams: the page address (yt-dlp finds the video); a direct file: its address.
    let target = if is_direct(&src) { src } else { page };
    if !target.starts_with("http") {
        crate::popup::message("This video cannot be saved\n\nIt has no web address BrowserCraft can download from.");
        return;
    }
    let title = format!("{}{}", page_title(&target), if audio { " (MP3)" } else { "" });
    let kind = if audio { "mp3" } else { "video" };
    let start = move |note: &str| {
        let id = crate::downloads::external_start(&target, &title, kind, note);
        let target = target.clone();
        let dir = downloads_dir();
        std::thread::spawn(move || {
            if let Err(e) = get_tools(id) {
                if crate::downloads::external_cancelled(id) {
                    crate::downloads::external_end(id, "cancelled", None);
                } else {
                    crate::downloads::external_end(id, "failed", None);
                    report("The video tools could not be downloaded", &e);
                }
                return;
            }
            run_ytdlp(id, target, audio, dir);
        });
    };
    if ytdlp().exists() && have_ffmpeg() {
        start("Starting");
        return;
    }
    crate::popup::confirm(
        "Download the video tools?",
        "To save videos from streaming sites and to make MP3s, BrowserCraft uses two free programs, yt-dlp and FFmpeg (about 110 MB, from GitHub). They are kept in BrowserCraft's data folder and only run when you save something.",
        "Download and save",
        "Cancel",
        move |yes| {
            if yes {
                start("Getting the video tools")
            }
        },
    );
}

fn unique(p: PathBuf) -> PathBuf {
    if !p.exists() {
        return p;
    }
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = p.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    for i in 2..1000 {
        let q = p.with_file_name(format!("{stem} ({i}){ext}"));
        if !q.exists() {
            return q;
        }
    }
    p
}

/// yt-dlp (and FFmpeg when the system has none) into tools/, shown as download `id`.
fn get_tools(id: u64) -> Result<(), String> {
    use crate::downloads::{external_cancelled, external_progress};
    let dir = tools();
    if !ytdlp().exists() {
        let note = "Getting the video tools: yt-dlp";
        util::download_progress(ytdlp_url(), &ytdlp(), &mut |g, t| {
            external_progress(id, g, t, Some(note), None, None);
            !external_cancelled(id)
        })
        .map_err(|e| format!("yt-dlp: {e}"))?;
        make_executable(&ytdlp());
    }
    if !have_ffmpeg() {
        let tar = dir.join("ffmpeg.tar.xz");
        let note = "Getting the video tools: FFmpeg";
        util::download_progress(ffmpeg_url(), &tar, &mut |g, t| {
            external_progress(id, g, t, Some(note), None, None);
            !external_cancelled(id)
        })
        .map_err(|e| format!("FFmpeg: {e}"))?;
        external_progress(id, 0, 0, Some("Unpacking FFmpeg"), None, None);
        let out = dir.join("ffmpeg-unpack");
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        let st = std::process::Command::new("tar").arg("-xJf").arg(&tar).arg("-C").arg(&out).status().map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&tar);
        let mut r = Err("FFmpeg could not be unpacked".to_string());
        if st.success() {
            for name in ["ffmpeg", "ffprobe"] {
                if let Some(f) = find(&out, name) {
                    let to = dir.join(name);
                    r = std::fs::rename(&f, &to).map_err(|e| e.to_string());
                    make_executable(&to);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&out);
        r?;
    }
    Ok(())
}

fn make_executable(p: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755));
}

fn find(dir: &std::path::Path, name: &str) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find(&p, name) {
                return Some(f);
            }
        } else if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name)) {
            return Some(p);
        }
    }
    None
}

/// Background thread: yt-dlp saves the video / MP3 into Downloads, as
/// download `id` (progress, title, converting, Cancel).
fn run_ytdlp(id: u64, url: String, audio: bool, dir: PathBuf) {
    use crate::downloads::{external_cancelled, external_end, external_progress};
    use std::io::BufRead;
    // Sites change often; yt-dlp updates itself at most once a week.
    if util::file_age_secs(&ytdlp()).is_some_and(|s| s > 7 * 86400) {
        external_progress(id, 0, 0, Some("Updating yt-dlp"), None, None);
        let _ = std::process::Command::new(ytdlp()).arg("-U").output();
        let _ = filetime_touch(&ytdlp());
    }
    if external_cancelled(id) {
        external_end(id, "cancelled", None);
        return;
    }
    external_progress(id, 0, 0, Some("Starting"), None, None);
    let mut cmd = std::process::Command::new(ytdlp());
    cmd.arg("--no-playlist")
        // never start recording a live stream (it would never finish)
        .args(["--match-filters", "!is_live"])
        .arg("--no-simulate")
        // Titles in any script come back as they are.
        .args(["--encoding", "utf-8"])
        .arg("--newline")
        .arg("--progress")
        .args(["--progress-template", "download:SUPPA %(progress.downloaded_bytes)s %(progress.total_bytes)s %(progress.total_bytes_estimate)s"])
        .args(["--progress-template", "postprocess:SUPPAPP %(progress.postprocessor)s"])
        .args(["--print", "before_dl:SUPPATITLE %(title)s"])
        .args(["--print", "after_move:SUPPAFILE %(filepath)s"])
        .arg("-P")
        .arg(&dir)
        .arg("-o")
        .arg("%(title).150B [%(id)s].%(ext)s");
    if ffmpeg().exists() {
        cmd.arg("--ffmpeg-location").arg(tools());
    }
    if audio {
        cmd.args(["-x", "--audio-format", "mp3", "--audio-quality", "0", "--embed-thumbnail", "--add-metadata"]);
    } else {
        cmd.args(["-f", "bv*[ext=mp4]+ba[ext=m4a]/bv*+ba/b", "--merge-output-format", "mp4"]);
    }
    cmd.arg("--")
        .arg(&url)
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        // Its own process group: Cancel stops yt-dlp and the FFmpeg it runs.
        .process_group(0);
    util::log(&format!("save media: {} ({})", url, if audio { "mp3" } else { "video" }));
    let started = std::time::SystemTime::now() - std::time::Duration::from_secs(2);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            external_end(id, "failed", None);
            report("It was not saved", &format!("yt-dlp did not start: {e}"));
            return;
        }
    };
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let child = std::sync::Arc::new(std::sync::Mutex::new(child));
    // Cancel: stop yt-dlp.
    let watch = child.clone();
    let watcher = std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(300));
        let mut c = watch.lock().unwrap_or_else(|e| e.into_inner());
        if c.try_wait().ok().flatten().is_some() {
            return;
        }
        if external_cancelled(id) {
            // The whole group: yt-dlp and the FFmpeg it may be running.
            let pgid = format!("-{}", c.id());
            let killed = std::process::Command::new("kill").args(["-TERM", "--", &pgid]).status();
            if !killed.is_ok_and(|s| s.success()) {
                let _ = c.kill();
            }
            return;
        }
    });
    // Errors come on stderr (read in parallel so neither pipe fills up).
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(e) = stderr {
            let mut r = std::io::BufReader::new(e);
            let mut buf = Vec::new();
            while r.read_until(b'\n', &mut buf).map(|n| n > 0).unwrap_or(false) {
                text.push_str(&String::from_utf8_lossy(&buf));
                buf.clear();
            }
        }
        text
    });
    let num = |x: &str| x.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0).map(|v| v as u64);
    let mut file = String::new();
    let (mut part, mut last_got) = (1u32, 0u64);
    if let Some(o) = stdout {
        let mut r = std::io::BufReader::new(o);
        let mut buf = Vec::new();
        while r.read_until(b'\n', &mut buf).map(|n| n > 0).unwrap_or(false) {
            let line = String::from_utf8_lossy(&buf).trim().to_string();
            buf.clear();
            if let Some(rest) = line.strip_prefix("SUPPATITLE ") {
                let t = format!("{rest}{}", if audio { " (MP3)" } else { "" });
                external_progress(id, 0, 0, Some("Downloading"), Some(&t), None);
            } else if let Some(rest) = line.strip_prefix("SUPPAFILE ") {
                file = rest.to_string();
            } else if let Some(rest) = line.strip_prefix("SUPPAPP ") {
                let note = if audio {
                    "Converting to MP3"
                } else if rest.contains("Merger") {
                    "Joining video and sound"
                } else {
                    "Finishing"
                };
                external_progress(id, 1, 1, Some(note), None, None);
            } else if let Some(rest) = line.strip_prefix("SUPPA ") {
                let f: Vec<&str> = rest.split_whitespace().collect();
                let got = f.first().and_then(|x| num(x)).unwrap_or(0);
                let total = f.get(1).and_then(|x| num(x)).or_else(|| f.get(2).and_then(|x| num(x))).unwrap_or(0);
                // Video first, then the sound: a second round of progress.
                if got + 1_000_000 < last_got {
                    part += 1;
                }
                last_got = got;
                let note = if part == 1 { "Downloading" } else { "Downloading the sound" };
                external_progress(id, got, total, Some(note), None, None);
            }
        }
    }
    let status = child.lock().unwrap_or_else(|e| e.into_inner()).wait();
    // The file yt-dlp reported, or else the newest finished file it made.
    if !file.is_empty() && !std::path::Path::new(&file).exists() {
        file.clear();
    }
    if file.is_empty() {
        file = newest_since(&dir, started).map(|p| p.display().to_string()).unwrap_or_default();
    }
    let _ = watcher.join();
    let err = errors.join().unwrap_or_default();
    if external_cancelled(id) {
        external_end(id, "cancelled", None);
        return;
    }
    match status {
        Ok(s) if s.success() => external_end(id, "done", if file.is_empty() { None } else { Some(&file) }),
        _ => {
            external_end(id, "failed", None);
            let line = err.lines().filter(|l| l.contains("ERROR")).last().unwrap_or("yt-dlp could not save it").to_string();
            util::log(&format!("save media failed: {err}"));
            report("It was not saved", line.trim_start_matches("ERROR: "));
        }
    }
}

/// The newest finished file in `dir` changed since `since` (not a .part / temp file).
fn newest_since(dir: &std::path::Path, since: std::time::SystemTime) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_string_lossy().to_lowercase();
            // Only what yt-dlp makes (not another download finishing meanwhile).
            const MEDIA: [&str; 11] = [".mp4", ".mkv", ".webm", ".mov", ".m4v", ".mp3", ".m4a", ".opus", ".ogg", ".wav", ".flac"];
            if !p.is_file() || name.contains(".temp.") || name.contains(".part") || !MEDIA.iter().any(|x| name.ends_with(x)) {
                return None;
            }
            let t = e.metadata().ok()?.modified().ok()?;
            (t >= since).then_some((t, p))
        })
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}

/// Marks yt-dlp as just checked for updates (its modified time = now).
fn filetime_touch(p: &std::path::Path) -> std::io::Result<()> {
    let f = std::fs::OpenOptions::new().append(true).open(p)?;
    f.set_modified(std::time::SystemTime::now())
}

/// The active tab's media (≡ -> This page, player popup).
pub fn save_tab(id: Option<u32>, audio: bool) {
    let url = app::with(|s| {
        let t = match id {
            Some(id) => s.tab(id),
            None => s.active_tab(),
        };
        t.map(|t| t.url.clone())
    })
    .flatten()
    .unwrap_or_default();
    save(url, String::new(), audio);
}
