// uBlock Origin's scriptlets and redirect files for the ad blocker (Windows and Linux).
//
// The uBlock filter lists run small scripts of uBlock Origin on pages
// ("scriptlets": `youtube.com##+js(json-prune-fetch-response, adPlacements ...)`):
// that is how they take the ads out of YouTube's player data before the player
// sees them, so YouTube has no blocked ad to notice. adblock-rust runs them, but
// needs them as resources, and uBlock keeps them as JavaScript modules
// (src/js/resources/*.js in github.com/gorhill/uBlock). This file turns the files
// of uBlock's latest release into adblock-rust resources the way uBlock puts them
// together itself: each function's source, the helper functions it needs, and
// whether it is a "trusted" scriptlet (only uBlock's own lists may use those).
// It also makes the files uBlock serves instead of a blocked ad script
// (`$redirect=noop.js`, src/web_accessible_resources).
//
// The files are downloaded from uBlock's release on GitHub (like the filter
// lists, never bundled), only when there is a new release. uBlock Origin is by
// Raymond Hill and contributors (GPL-3.0); this file only reads their files.
use std::collections::{HashMap, HashSet};

use adblock::resources::{MimeType, PermissionMask, Resource, ResourceType};

/// The latest uBlock Origin release ("tag_name").
pub const LATEST: &str = "https://api.github.com/repos/gorhill/uBlock/releases/latest";
/// The same, from jsDelivr ("version"), when GitHub's API is out of reach
/// (it allows 60 questions an hour per address).
pub const LATEST_FALLBACK: &str = "https://data.jsdelivr.com/v1/packages/gh/gorhill/uBlock/resolved?specifier=latest";
/// The converted resources (in the filters folder) and the release they are from.
pub const FILE: &str = "ubo-resources.json";
const VER: &str = "ubo.ver";
/// Goes up when this file makes different resources, so they are made again.
const CONVERTER: u32 = 1;
/// The file that imports all the scriptlet modules.
pub const ENTRY: &str = "src/js/resources/scriptlets.js";
/// The list of redirect files, and where they are.
pub const REDIRECTS: &str = "src/js/redirect-resources.js";
pub const WAR_DIR: &str = "src/web_accessible_resources/";
/// Permission of uBlock's trusted scriptlets: the uBlock lists are read with it.
pub const TRUSTED: PermissionMask = PermissionMask::from_bits(1);

/// A file of a uBlock release.
pub fn url(tag: &str, path: &str) -> String {
    format!("https://raw.githubusercontent.com/gorhill/uBlock/{tag}/{path}")
}

/// The release's version from GitHub's answer, if it looks like one ("1.77.4").
pub fn tag_of(release_json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(release_json).ok()?;
    let tag = v["tag_name"].as_str().or_else(|| v["version"].as_str())?;
    (!tag.is_empty() && tag.len() < 40 && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')).then(|| tag.to_string())
}

/// The modules a module imports (paths in the repository).
pub fn imports(path: &str, text: &str) -> Vec<String> {
    static RE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r#"(?m)^\s*import\s+(?:[^'";]*?\s+from\s+)?['"](\.{1,2}/[A-Za-z0-9_./-]+\.js)['"]"#).unwrap());
    let dir = path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    RE.captures_iter(text).filter_map(|c| join(dir, &c[1])).collect()
}

/// "src/js/resources" + "../x.js" -> "src/js/x.js" (never out of the repository).
fn join(dir: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in rel.split('/') {
        match p {
            "." | "" => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

// ---- reading the modules ---------------------------------------------------------------

/// Top-level functions and classes: name -> source. uBlock's code starts them at
/// the start of a line and ends them with a "}" line.
fn definitions(files: &[(String, String)]) -> (HashMap<String, String>, HashMap<String, String>) {
    static START: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^(?:export\s+)?((?:async\s+)?function\s*\*?\s*([A-Za-z_$][\w$]*)\s*\(|class\s+([A-Za-z_$][\w$]*)[\s{])").unwrap()
    });
    // `import { a as b }` and `const b = a;`: b is a.
    static IMPORT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?m)^import\s*\{([^}]*)\}").unwrap());
    static ALIAS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"([A-Za-z_$][\w$]*)\s+as\s+([A-Za-z_$][\w$]*)").unwrap());
    static CONST: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"(?m)^(?:export\s+)?const\s+([A-Za-z_$][\w$]*)\s*=\s*([A-Za-z_$][\w$]*)\s*;").unwrap());
    let mut defs = HashMap::new();
    let mut aliases = HashMap::new();
    for (_, text) in files {
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            if let Some(c) = START.captures(lines[i]) {
                let name = c.get(2).or(c.get(3)).map(|m| m.as_str().to_string()).unwrap_or_default();
                let Some(end) = (i + 1..lines.len()).find(|&j| lines[j] == "}") else { break };
                let first = &lines[i][c.get(1).map(|m| m.start()).unwrap_or(0)..];
                let mut src = String::from(first);
                for l in &lines[i + 1..=end] {
                    src.push('\n');
                    src.push_str(l);
                }
                if balanced(&src) {
                    defs.insert(name, src);
                }
                i = end;
            }
            i += 1;
        }
        for names in IMPORT.captures_iter(text) {
            for c in ALIAS.captures_iter(&names[1]) {
                aliases.insert(c[2].to_string(), c[1].to_string());
            }
        }
        for c in CONST.captures_iter(text) {
            aliases.insert(c[1].to_string(), c[2].to_string());
        }
    }
    (defs, aliases)
}

/// The defined function or class a name stands for.
fn resolve<'a>(name: &'a str, defs: &HashMap<String, String>, aliases: &'a HashMap<String, String>) -> Option<&'a str> {
    let mut n = name;
    for _ in 0..8 {
        if defs.contains_key(n) {
            return Some(n);
        }
        n = aliases.get(n)?;
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
enum Val {
    Str(String),
    Ident(String),
    Bool(bool),
    List(Vec<Val>),
    Other,
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Str(String),
    Word(String),
    Punct(char),
}

/// Tokens of a small JavaScript object literal (strings, words, punctuation; comments skipped).
fn tokens(s: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                i += 1;
            }
            i += 2;
        } else if ch == '\'' || ch == '"' {
            let mut v = String::new();
            i += 1;
            loop {
                let x = *c.get(i)?;
                i += 1;
                if x == ch {
                    break;
                }
                if x == '\\' {
                    v.push(*c.get(i)?);
                    i += 1;
                } else if x == '\n' {
                    return None;
                } else {
                    v.push(x);
                }
            }
            out.push(Tok::Str(v));
        } else if ch.is_alphanumeric() || ch == '_' || ch == '$' || ch == '.' {
            let st = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '$' || c[i] == '.') {
                i += 1;
            }
            out.push(Tok::Word(c[st..i].iter().collect()));
        } else {
            out.push(Tok::Punct(ch));
            i += 1;
        }
    }
    Some(out)
}

fn value(t: &[Tok], i: &mut usize) -> Val {
    match t.get(*i) {
        Some(Tok::Str(s)) => {
            *i += 1;
            Val::Str(s.clone())
        }
        Some(Tok::Word(w)) => {
            *i += 1;
            match w.as_str() {
                "true" => Val::Bool(true),
                "false" => Val::Bool(false),
                _ => Val::Ident(w.clone()),
            }
        }
        Some(Tok::Punct('[')) => {
            *i += 1;
            let mut list = Vec::new();
            while *i < t.len() && t[*i] != Tok::Punct(']') {
                list.push(value(t, i));
                if t.get(*i) == Some(&Tok::Punct(',')) {
                    *i += 1;
                }
            }
            *i += 1;
            Val::List(list)
        }
        _ => {
            // Anything else: skipped up to the next "," or "}" at this level.
            let mut depth = 0i32;
            while let Some(x) = t.get(*i) {
                match x {
                    Tok::Punct('[' | '{' | '(') => depth += 1,
                    Tok::Punct(']' | '}' | ')') if depth > 0 => depth -= 1,
                    Tok::Punct(',' | '}') if depth == 0 => break,
                    _ => {}
                }
                *i += 1;
            }
            Val::Other
        }
    }
}

/// `{ name: 'x.js', aliases: [ ... ], fn: f, ... }` -> key -> value.
fn object(text: &str) -> Option<HashMap<String, Val>> {
    let t = tokens(text)?;
    let mut i = 0;
    if t.first() != Some(&Tok::Punct('{')) {
        return None;
    }
    i += 1;
    let mut out = HashMap::new();
    while i < t.len() && t[i] != Tok::Punct('}') {
        let key = match &t[i] {
            Tok::Word(w) => w.clone(),
            Tok::Str(s) => s.clone(),
            _ => return None,
        };
        i += 1;
        if t.get(i) != Some(&Tok::Punct(':')) {
            return None;
        }
        i += 1;
        out.insert(key, value(&t, &mut i));
        if t.get(i) == Some(&Tok::Punct(',')) {
            i += 1;
        }
    }
    Some(out)
}

/// A registered scriptlet: `registerScriptlet(fn, {...})` or `builtinScriptlets.push({...})`.
struct Reg {
    name: String,
    aliases: Vec<String>,
    fn_name: String,
    deps: Vec<Val>,
    trusted: bool,
}

fn registrations(files: &[(String, String)]) -> Vec<Reg> {
    let mut out = Vec::new();
    for (_, text) in files {
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let fn_arg = if let Some(rest) = line.strip_prefix("registerScriptlet(") {
                // registerScriptlet(fnName, {
                let Some((f, _)) = rest.split_once(',') else { continue };
                Some(f.trim().to_string())
            } else if line.starts_with("builtinScriptlets.push({") {
                None
            } else {
                continue;
            };
            let Some(end) = (i..lines.len()).find(|&j| lines[j].starts_with("});")) else { continue };
            let mut body = lines[i..=end].join("\n");
            // From the first "{" to the "}" of the closing "});".
            let Some(open) = body.find('{') else { continue };
            body.truncate(body.rfind("});").unwrap_or(body.len()) + 1);
            let Some(obj) = object(&body[open..]) else { continue };
            let st = |k: &str| match obj.get(k) {
                Some(Val::Str(s)) => s.clone(),
                Some(Val::Ident(s)) => s.clone(),
                _ => String::new(),
            };
            let name = st("name");
            let fn_name = fn_arg.unwrap_or_else(|| st("fn"));
            if name.is_empty() || fn_name.is_empty() {
                continue;
            }
            let aliases = match obj.get("aliases") {
                Some(Val::List(l)) => l.iter().filter_map(|v| if let Val::Str(s) = v { Some(s.clone()) } else { None }).collect(),
                _ => Vec::new(),
            };
            let deps = match obj.get("dependencies") {
                Some(Val::List(l)) => l.clone(),
                _ => Vec::new(),
            };
            out.push(Reg { name, aliases, fn_name, deps, trusted: obj.get("requiresTrust") == Some(&Val::Bool(true)) });
        }
    }
    out
}

/// uBlock's scriptlets as adblock-rust resources (`files`: the modules of `imports`,
/// from ENTRY on). Scriptlets whose source or helpers could not be read are left out.
pub fn scriptlets(files: &[(String, String)]) -> Vec<Resource> {
    let (defs, aliases) = definitions(files);
    let regs = registrations(files);
    // The registered name of each defined function (dependencies name functions too).
    let mut name_of: HashMap<&str, &str> = HashMap::new();
    for r in &regs {
        if let Some(d) = resolve(&r.fn_name, &defs, &aliases) {
            name_of.entry(d).or_insert(&r.name);
        }
    }
    let mut out: Vec<(Resource, Vec<String>)> = Vec::new();
    let mut seen = HashSet::new();
    for r in &regs {
        let Some(src) = resolve(&r.fn_name, &defs, &aliases).and_then(|d| defs.get(d)) else { continue };
        let helper = r.name.ends_with(".fn");
        // A scriptlet is called by its function's name: it must start with "function name(".
        if !helper && !src.starts_with("function ") {
            continue;
        }
        let deps: Option<Vec<String>> = r
            .deps
            .iter()
            .map(|d| match d {
                Val::Str(s) => Some(s.clone()),
                Val::Ident(i) => resolve(i, &defs, &aliases).and_then(|d| name_of.get(d)).map(|s| s.to_string()),
                _ => None,
            })
            .collect();
        let Some(deps) = deps else { continue };
        if !seen.insert(r.name.clone()) {
            continue;
        }
        let res = Resource {
            name: r.name.clone(),
            aliases: r.aliases.clone(),
            kind: ResourceType::Mime(if helper { MimeType::FnJavascript } else { MimeType::ApplicationJavascript }),
            content: base64(src.as_bytes()),
            dependencies: deps.clone(),
            permission: if r.trusted { TRUSTED } else { PermissionMask::default() },
        };
        out.push((res, deps));
    }
    // Leave out what needs a helper that is not there (until nothing changes).
    loop {
        let names: HashSet<String> = out.iter().map(|(r, _)| r.name.clone()).collect();
        let before = out.len();
        out.retain(|(_, deps)| deps.iter().all(|d| names.contains(d)));
        if out.len() == before {
            break;
        }
    }
    out.into_iter().map(|(r, _)| r).collect()
}

/// The redirect files of REDIRECTS: (file name, its other names).
pub fn redirect_names(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let Some(t) = tokens(text.split_once("new Map(").map(|(_, r)| r).unwrap_or("")) else { return out };
    // [ 'name', { alias: 'x' | [ ... ], ... } ],
    let mut i = 0;
    while i + 2 < t.len() {
        if t[i] == Tok::Punct('[') {
            if let (Tok::Str(name), Tok::Punct(',')) = (&t[i + 1], &t[i + 2]) {
                let mut j = i + 3;
                let mut aliases = Vec::new();
                if t.get(j) == Some(&Tok::Punct('{')) {
                    j += 1;
                    while j < t.len() && t[j] != Tok::Punct('}') {
                        if t[j] == Tok::Word("alias".into()) && t.get(j + 1) == Some(&Tok::Punct(':')) {
                            let mut k = j + 2;
                            match value(&t, &mut k) {
                                Val::Str(s) => aliases.push(s),
                                Val::List(l) => aliases.extend(l.into_iter().filter_map(|v| if let Val::Str(s) = v { Some(s) } else { None })),
                                _ => {}
                            }
                            j = k;
                            continue;
                        }
                        j += 1;
                    }
                }
                if !name.contains('/') && !name.contains("..") {
                    out.push((name.clone(), aliases));
                }
                i = j;
            }
        }
        i += 1;
    }
    out
}

/// One redirect file as a resource.
pub fn redirect(name: &str, aliases: &[String], bytes: &[u8]) -> Resource {
    let mime = MimeType::from_extension(name);
    let text = matches!(mime, MimeType::ApplicationJavascript | MimeType::TextHtml | MimeType::TextPlain | MimeType::TextCss | MimeType::ApplicationJson | MimeType::TextXml);
    let content = if text { base64(String::from_utf8_lossy(bytes).replace('\r', "").as_bytes()) } else { base64(bytes) };
    Resource { name: name.to_string(), aliases: aliases.to_vec(), kind: ResourceType::Mime(mime), content, dependencies: Vec::new(), permission: PermissionMask::default() }
}

/// Downloads uBlock's release `tag` with `get` (one file per call, any thread) and
/// builds the resources. Err when a file is missing (the old resources stay).
pub fn build(tag: &str, get: &(dyn Fn(&str) -> Result<Vec<u8>, String> + Sync)) -> Result<Vec<Resource>, String> {
    let text = |path: &str| get(&url(tag, path)).map(|b| String::from_utf8_lossy(&b).into_owned());
    // The modules, from ENTRY on (each level at the same time).
    let mut files: Vec<(String, String)> = Vec::new();
    let mut todo = vec![ENTRY.to_string()];
    let mut known: HashSet<String> = todo.iter().cloned().collect();
    while !todo.is_empty() {
        if files.len() > 200 {
            return Err("too many modules".into());
        }
        let got: Vec<(String, Result<String, String>)> = todo.iter().cloned().zip(parallel(&todo, |p| text(p))).collect();
        todo.clear();
        for (p, r) in got {
            let t = r.map_err(|e| format!("{p}: {e}"))?;
            for m in imports(&p, &t) {
                if known.insert(m.clone()) {
                    todo.push(m);
                }
            }
            files.push((p, t));
        }
    }
    let mut out = scriptlets(&files);
    if out.len() < 20 {
        return Err(format!("only {} scriptlets found", out.len()));
    }
    // Redirect files (a missing one is left out).
    let names = redirect_names(&text(REDIRECTS)?);
    let got = parallel(&names, |(n, a)| get(&url(tag, &format!("{WAR_DIR}{n}"))).map(|b| redirect(n, a, &b)));
    out.extend(got.into_iter().flatten());
    Ok(out)
}

/// Keeps `dir`/FILE at uBlock's latest release: asks which release that is when
/// the last check is older than `every` seconds (or `force`), and downloads its
/// files only when it is a new one. Ok(Some(tag)) after an update. On an error
/// the old file stays and the next start tries again.
pub fn refresh(dir: &std::path::Path, force: bool, every: u64, get: &(dyn Fn(&str) -> Result<Vec<u8>, String> + Sync)) -> Result<Option<String>, String> {
    // One at a time (the ad blocker starts again when lists are switched on or off).
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    static RUNNING: AtomicBool = AtomicBool::new(false);
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            RUNNING.store(false, SeqCst);
        }
    }
    if RUNNING.swap(true, SeqCst) {
        return Ok(None);
    }
    let _done = Done;
    let file = dir.join(FILE);
    let ver = dir.join(VER);
    let age = std::fs::metadata(&ver).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map(|d| d.as_secs());
    if !force && file.exists() && age.is_some_and(|a| a < every) {
        return Ok(None);
    }
    let tag = [LATEST, LATEST_FALLBACK]
        .iter()
        .find_map(|u| get(u).ok().and_then(|b| tag_of(&String::from_utf8_lossy(&b))))
        .ok_or("could not find uBlock Origin's latest release")?;
    let stamp = format!("{tag} {CONVERTER}");
    if file.exists() && std::fs::read_to_string(&ver).is_ok_and(|v| v == stamp) {
        let _ = std::fs::write(&ver, &stamp); // checked now
        return Ok(None);
    }
    let res = build(&tag, get)?;
    let json = serde_json::to_vec(&res).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{FILE}.new"));
    std::fs::write(&tmp, json).and_then(|_| std::fs::rename(&tmp, &file)).map_err(|e| format!("{}: {e}", file.display()))?;
    let _ = std::fs::write(&ver, &stamp);
    Ok(Some(tag))
}

/// The uBlock Origin release the resources in `dir` are from (None: none yet).
pub fn version(dir: &std::path::Path) -> Option<String> {
    let v = std::fs::read_to_string(dir.join(VER)).ok()?;
    let tag = v.split_whitespace().next()?.to_string();
    dir.join(FILE).exists().then_some(tag)
}

/// The resources for the engine: uBlock's (FILE) first, then the ones in
/// `others` (adblock-rust skips a name it already has, so uBlock's win).
pub fn load(dir: &std::path::Path, others: &std::path::Path) -> Vec<Resource> {
    let read = |p: &std::path::Path| -> Vec<Resource> { std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() };
    let mut all = read(&dir.join(FILE));
    all.extend(read(others));
    all
}

/// `f` for every item, at most 12 at the same time, results in order.
fn parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> Result<R, String> + Sync) -> Vec<Result<R, String>> {
    let mut out = Vec::with_capacity(items.len());
    for chunk in items.chunks(12) {
        std::thread::scope(|sc| {
            let hs: Vec<_> = chunk.iter().map(|x| sc.spawn(|| f(x))).collect();
            out.extend(hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("download failed".into()))));
        });
    }
    out
}

// ---- checks ----------------------------------------------------------------------------

/// Brackets, strings, template literals, comments and regular expressions of a
/// JavaScript function all close (so a cut-off function is never used).
fn balanced(src: &str) -> bool {
    let c: Vec<char> = src.chars().collect();
    // '{' '(' '[' = code, '`' = template literal, '$' = ${ } inside a template.
    let mut stack: Vec<char> = Vec::new();
    let mut prev = '(';
    let mut word = String::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if stack.last() == Some(&'`') {
            match ch {
                '\\' => i += 1,
                '`' => {
                    stack.pop();
                    prev = '`';
                }
                '$' if c.get(i + 1) == Some(&'{') => {
                    stack.push('$');
                    i += 1;
                    prev = '{';
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                i += 1;
            }
            if i + 1 >= c.len() {
                return false;
            }
            i += 2;
            continue;
        }
        let is_word = ch.is_alphanumeric() || ch == '_' || ch == '$';
        if is_word {
            if !(prev.is_alphanumeric() || prev == '_' || prev == '$') {
                word.clear();
            }
            word.push(ch);
            prev = ch;
            i += 1;
            continue;
        }
        match ch {
            '\'' | '"' => {
                i += 1;
                loop {
                    match c.get(i) {
                        None | Some('\n') => return false,
                        Some('\\') => i += 2,
                        Some(&x) if x == ch => break,
                        _ => i += 1,
                    }
                }
            }
            '`' => stack.push('`'),
            '/' => {
                let after_word = prev.is_alphanumeric() || prev == '_' || prev == '$';
                let keyword = ["return", "typeof", "case", "do", "else", "in", "of", "new", "delete", "void", "throw", "instanceof", "yield", "await"].contains(&word.as_str());
                let regex = if after_word { keyword } else { !matches!(prev, ')' | ']' | '}' | '`' | '\'' | '"') };
                if regex {
                    i += 1;
                    let mut class = false;
                    loop {
                        match c.get(i) {
                            None | Some('\n') => return false,
                            Some('\\') => i += 1,
                            Some('[') => class = true,
                            Some(']') => class = false,
                            Some('/') if !class => break,
                            _ => {}
                        }
                        i += 1;
                    }
                }
            }
            '{' | '(' | '[' => stack.push(ch),
            '}' => match stack.pop() {
                Some('{') => {}
                Some('$') => {} // back in the template literal
                _ => return false,
            },
            ')' => {
                if stack.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            }
            _ => {}
        }
        prev = ch;
        word.clear();
        i += 1;
    }
    stack.is_empty()
}

fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for ch in b.chunks(3) {
        let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            if k <= ch.len() {
                s.push(T[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    // Small modules in the form of uBlock's (written for this test).
    const BASE: &str = "export const registeredScriptlets = [];\nexport const registerScriptlet = (fn, details) => {\n    registeredScriptlets.push(details);\n};\n";
    const SAFE: &str = "import { registerScriptlet } from './base.js';\n\nexport function safeSelf() {\n    if ( scriptletGlobals.safeSelf ) { return scriptletGlobals.safeSelf; }\n    const s = { re: /[}{]\\/x/g, t: `a ${ 1 + {}.x } }` };\n    scriptletGlobals.safeSelf = s;\n    return s;\n}\nregisterScriptlet(safeSelf, {\n    name: 'safe-self.fn',\n});\n";
    const PRUNE: &str = "import { safeSelf } from './safe-self.js';\nimport { registerScriptlet } from './base.js';\n\n/* a comment } */\nfunction pruneThings(\n    a = '',\n    b = '}'\n) {\n    const safe = safeSelf();\n    if ( a === '' ) { return; }\n}\nregisterScriptlet(pruneThings, {\n    name: 'prune-things.js',\n    aliases: [\n        'pt.js', // short\n    ],\n    dependencies: [\n        safeSelf,\n        'missing-is-fine-not.fn',\n    ],\n});\n\nfunction trustedThing(x) {\n    return x;\n}\nregisterScriptlet(trustedThing, {\n    name: 'trusted-thing.js',\n    requiresTrust: true,\n    dependencies: [ safeSelf ],\n    world: 'ISOLATED',\n});\n";
    const ENTRY_JS: &str = "import './prune.js';\nimport { safeSelf as ss } from './safe-self.js';\nimport { registeredScriptlets } from './base.js';\nexport const builtinScriptlets = registeredScriptlets;\n\nbuiltinScriptlets.push({\n    name: 'set-x.js',\n    aliases: [ 'sx.js' ],\n    fn: setX,\n    dependencies: [\n        'safe-self.fn',\n    ],\n});\nfunction setX(v) {\n    const safe = ss();\n    window.x = v;\n}\n\nbuiltinScriptlets.push({\n    name: 'broken.js',\n    fn: broken,\n});\nfunction broken() {\n    if ( x ) {\n}\n";

    fn files() -> Vec<(String, String)> {
        vec![
            ("src/js/resources/scriptlets.js".into(), ENTRY_JS.into()),
            ("src/js/resources/prune.js".into(), PRUNE.into()),
            ("src/js/resources/safe-self.js".into(), SAFE.into()),
            ("src/js/resources/base.js".into(), BASE.into()),
        ]
    }

    fn text(r: &Resource) -> String {
        // (base64 back, for the checks)
        let t = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut bits = 0u32;
        let mut n = 0;
        let mut out = Vec::new();
        for ch in r.content.bytes().filter(|&c| c != b'=') {
            bits = bits << 6 | t.iter().position(|&x| x == ch).unwrap() as u32;
            n += 6;
            if n >= 8 {
                n -= 8;
                out.push((bits >> n) as u8);
            }
        }
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn modules_become_resources() {
        assert_eq!(imports(ENTRY, ENTRY_JS), ["src/js/resources/prune.js", "src/js/resources/safe-self.js", "src/js/resources/base.js"]);
        assert_eq!(imports("src/js/resources/x.js", "import { a } from '../urlskip.js';"), ["src/js/urlskip.js"]);
        assert!(imports("src/x.js", "import '../../../etc/passwd.js';").is_empty());
        let res = scriptlets(&files());
        let by = |n: &str| res.iter().find(|r| r.name == n);
        // A helper, its users, aliases, the trusted one; not the cut-off one, nor one missing a helper.
        let safe = by("safe-self.fn").expect("helper");
        assert_eq!(safe.kind, ResourceType::Mime(MimeType::FnJavascript));
        assert!(text(safe).starts_with("function safeSelf() {") && text(safe).ends_with("\n}"));
        let set = by("set-x.js").expect("set-x");
        assert_eq!(set.aliases, ["sx.js"]);
        assert_eq!(set.dependencies, ["safe-self.fn"]);
        assert!(text(set).starts_with("function setX(v) {"));
        let tr = by("trusted-thing.js").expect("trusted");
        assert_eq!(tr.permission.to_bits(), TRUSTED.to_bits());
        assert_eq!(tr.dependencies, ["safe-self.fn"]);
        assert!(by("prune-things.js").is_none(), "needs a helper that is not there");
        assert!(by("broken.js").is_none(), "cut off");
        assert_eq!(set.permission.to_bits(), 0);
    }

    #[test]
    fn the_engine_runs_them() {
        let mut set = adblock::lists::FilterSet::new(false);
        set.add_filter_list("a.test##+js(sx, 5)\na.test##+js(trusted-thing, 1)\n".into(), adblock::lists::ParseOptions::default());
        set.add_filter_list("b.test##+js(trusted-thing, 2)\n".into(), adblock::lists::ParseOptions { permissions: TRUSTED, ..Default::default() });
        let mut engine = adblock::Engine::new_with_filter_set(set);
        engine.use_resources(scriptlets(&files()));
        let a = engine.url_cosmetic_resources("https://a.test/").injected_script;
        assert!(a.contains("function safeSelf()") && a.contains("setX(\"5\")"), "{a}");
        assert!(!a.contains("trustedThing("), "an untrusted list cannot use a trusted scriptlet");
        let b = engine.url_cosmetic_resources("https://b.test/").injected_script;
        assert!(b.contains("trustedThing(\"2\")"), "{b}");
        // The same after the engine's cache (engine.dat), and a redirect file used as a scriptlet.
        let mut set = adblock::lists::FilterSet::new(false);
        set.add_filter_list("a.test##+js(trusted-thing, 1)\nb.test##+js(trusted-thing, 2)\nb.test##+js(noeval.js)\n".into(), adblock::lists::ParseOptions::default());
        set.add_filter_list("c.test##+js(trusted-thing, 3)\n".into(), adblock::lists::ParseOptions { permissions: TRUSTED, ..Default::default() });
        let mut engine = adblock::Engine::default();
        engine.deserialize(&adblock::Engine::new_with_filter_set(set).serialize()).unwrap();
        let mut res = scriptlets(&files());
        res.push(redirect("noeval.js", &[], b"(function() {\n    window.eval = function() {};\n})();\n"));
        engine.use_resources(res);
        let b = engine.url_cosmetic_resources("https://b.test/").injected_script;
        assert!(!b.contains("trustedThing(") && b.contains("window.eval = function() {};"), "{b}");
        let c = engine.url_cosmetic_resources("https://c.test/").injected_script;
        assert!(c.contains("trustedThing(\"3\")"), "{c}");
    }

    #[test]
    fn refresh_downloads_once() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
        let dir = std::env::temp_dir().join(format!("bc-ubo-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut entry = String::from("export const builtinScriptlets = [];\n");
        for i in 0..25 {
            entry += &format!("builtinScriptlets.push({{\n    name: 's{i}.js',\n    fn: s{i},\n}});\nfunction s{i}() {{\n    return {i};\n}}\n");
        }
        let tag = std::sync::Mutex::new("1.0.0".to_string());
        let github = AtomicBool::new(true);
        let calls = AtomicUsize::new(0);
        let get = |u: &str| -> Result<Vec<u8>, String> {
            calls.fetch_add(1, SeqCst);
            let t = tag.lock().unwrap().clone();
            if u == LATEST && github.load(SeqCst) {
                return Ok(format!("{{\"tag_name\":\"{t}\"}}").into_bytes());
            }
            if u == LATEST_FALLBACK {
                return Ok(format!("{{\"version\":\"{t}\"}}").into_bytes());
            }
            if t != "1.0.2" && u == url(&t, ENTRY) {
                return Ok(entry.clone().into_bytes());
            }
            if u == url(&t, REDIRECTS) {
                return Ok(b"export default new Map([\n    [ 'noop.js', { alias: 'noopjs' } ],\n]);\n".to_vec());
            }
            if u == url(&t, &format!("{WAR_DIR}noop.js")) {
                return Ok(b"(function(){})();".to_vec());
            }
            Err(format!("404 {u}"))
        };
        assert_eq!(refresh(&dir, false, 3600, &get).unwrap().as_deref(), Some("1.0.0"));
        let res = load(&dir, &dir.join("missing.json"));
        assert_eq!(res.len(), 26);
        assert!(res.iter().any(|r| r.name == "noop.js" && r.aliases == ["noopjs"]));
        // Checked a moment ago: nothing is asked.
        let n = calls.load(SeqCst);
        assert_eq!(refresh(&dir, false, 3600, &get).unwrap(), None);
        assert_eq!(calls.load(SeqCst), n);
        // Asked again, the same release: only the question.
        assert_eq!(refresh(&dir, true, 3600, &get).unwrap(), None);
        assert_eq!(calls.load(SeqCst), n + 1);
        // A new release is downloaded.
        *tag.lock().unwrap() = "1.0.1".into();
        assert_eq!(refresh(&dir, true, 3600, &get).unwrap().as_deref(), Some("1.0.1"));
        // GitHub out of reach (jsDelivr answers) and a release that can't be read: the old file stays.
        github.store(false, SeqCst);
        *tag.lock().unwrap() = "1.0.2".into();
        assert!(refresh(&dir, true, 3600, &get).is_err());
        assert_eq!(load(&dir, &dir.join("missing.json")).len(), 26);
        assert_eq!(std::fs::read_to_string(dir.join(VER)).unwrap(), format!("1.0.1 {CONVERTER}"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn redirect_files() {
        let js = "export default new Map([\n    [ '1x1.gif', {\n        alias: '1x1-transparent.gif',\n        data: 'blob',\n    } ],\n    [ 'noop.js', {\n        alias: [ 'noopjs', 'abp-resource:blank-js' ],\n        data: 'text',\n    } ],\n    [ 'amazon_apstag.js', {\n    } ],\n    [ '../x.js', { } ],\n]);\n";
        assert_eq!(
            redirect_names(js),
            [
                ("1x1.gif".to_string(), vec!["1x1-transparent.gif".to_string()]),
                ("noop.js".to_string(), vec!["noopjs".to_string(), "abp-resource:blank-js".to_string()]),
                ("amazon_apstag.js".to_string(), vec![]),
            ]
        );
        let r = redirect("noop.js", &["noopjs".into()], b"(function(){})();\r\n");
        assert_eq!(text(&r), "(function(){})();\n");
        assert_eq!(r.kind, ResourceType::Mime(MimeType::ApplicationJavascript));
    }

    #[test]
    fn checks() {
        assert!(balanced("function f(a = '}') {\n    const r = /[}]\\//g;\n    return `x${ {a:1}.a }`;\n}"));
        assert!(balanced("function f() { return a / b / c; }"));
        assert!(!balanced("function f() {\n    if (x) {\n}"));
        assert!(!balanced("function f() { const s = 'open; }"));
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(tag_of(r#"{"tag_name":"1.77.4"}"#).as_deref(), Some("1.77.4"));
        assert_eq!(tag_of(r#"{"tag_name":"1.77.4/../x"}"#), None);
        assert_eq!(tag_of(r#"{"type":"gh","version":"1.77.4"}"#).as_deref(), Some("1.77.4"));
    }
}


