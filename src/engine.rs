use chrono::{DateTime, Local, NaiveDate};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{self, Metadata};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};
use std::sync::RwLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error(e.to_string())
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error(e.to_string())
    }
}
fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(Error(message.into()))
}

/// Where state is kept. None means the usual place (~/FileSutra, the Desktop).
pub struct Config {
    pub history: Option<PathBuf>,
    pub protected: Option<PathBuf>,
    pub log_dir: Option<PathBuf>,
    pub old_history: Option<PathBuf>, // the Python version's history/, only read and undone
    pub no_drives: bool, // tests: never look at real external drives
}

pub static CONFIG: RwLock<Config> = RwLock::new(Config { history: None, protected: None, log_dir: None, old_history: None, no_drives: false });

fn config(pick: fn(&Config) -> &Option<PathBuf>, default: &str) -> PathBuf {
    pick(&CONFIG.read().unwrap()).clone().unwrap_or_else(|| home().join(default))
}
fn history_dir() -> PathBuf {
    config(|c| &c.history, "FileSutra/history")
}
fn protected_file() -> PathBuf {
    config(|c| &c.protected, "FileSutra/protected.json")
}

const VOLUMES: &str = "/Volumes";
const WINDOWS: bool = cfg!(windows);
pub const TRASH_NAME: &str = "File Sutra Trash";
const CATEGORIES: [(&str, &str); 12] = [
    ("Photos", "jpg jpeg png gif heic webp tif tiff bmp raw cr2 nef arw svg avif"),
    ("Videos", "mp4 mov m4v avi mkv webm"),
    ("Audio", "mp3 wav m4a aac flac aiff ogg"),
    ("PDFs", "pdf"),
    ("Documents", "doc docx txt rtf md pages odt epub gdoc"),
    ("Sheets", "xls xlsx csv tsv numbers gsheet"),
    ("Slides", "ppt pptx key gslides"),
    ("Design", "psd psb indd blend c4d ai fig sketch prproj aep drp xd mogrt cube"),
    ("Archives", "zip rar 7z tar gz tgz bz2"),
    ("Installers", "dmg pkg iso exe msi apk"),
    ("Code", "py js ts jsx tsx html css json sh ipynb java c cpp swift go rs"),
    ("Fonts", "ttf otf woff woff2"),
];
const EXTRA: [&str; 3] = ["Screenshots", "Invoices", "Other"];
const PARTIAL: &[&str] = &[".crdownload", ".part", ".partial", ".download"];
const IMAGES: &[&str] = &[".jpg", ".jpeg", ".png", ".gif", ".webp"];
// folders that belong together are one thing: never opened, split or de-duplicated
const BUNDLES: &[&str] = &[".app", ".photoslibrary", ".fcpbundle", ".imovielibrary", ".musiclibrary",
    ".tvlibrary", ".framework", ".bundle", ".rtfd", ".logicx", ".band", ".sparsebundle"];
const PROJECT_FILES: &[&str] = &["package.json", "Cargo.toml", "go.mod", "Makefile", "pyproject.toml"];
const PROJECT_EXTS: &[&str] = &[".prproj", ".aep", ".drp", ".xcodeproj", ".sln"];
const KEEP: &[&str] = &["desktop.ini", "thumbs.db"];
// passwords, certificates and wallets: never listed, moved or removed
const IMPORTANT: &[&str] = &[".kdbx", ".pem", ".p12", ".pfx", ".keychain", ".keychain-db", ".wallet", ".gpg", ".asc", ".ppk", ".ovpn", ".env"];
const MODEL_EXTS: &[&str] = &[".gguf", ".safetensors", ".pt", ".pth", ".ckpt", ".onnx", ".mlmodel", ".tflite"];
const SHORTCUTS: &[&str] = &[".lnk", ".url"];
const SKIP_DIRS: &[&str] = &["$recycle.bin", "system volume information", "windows", "program files",
    "program files (x86)", "programdata", "appdata", "file sutra trash"];
const RENAMABLE: &[&str] = &["Photos", "Screenshots", "Videos", "Audio", "PDFs", "Documents", "Sheets", "Slides", "Invoices"];

#[derive(Serialize, Clone, Debug)]
pub struct Item {
    pub path: String,
    pub root: String,
    pub name: String,
    pub size: u64,
    pub cat: String,
    pub action: String,
    pub to: String,
    pub note: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tick: Option<bool>,
}

fn item(path: &Path, root: &Path, size: u64, cat: &str, action: &str, note: &str) -> Item {
    Item { path: text(path), root: text(root), name: name_of(path), size, cat: cat.into(), action: action.into(),
           to: String::new(), note: note.into(), tick: None }
}

#[derive(Serialize)]
pub struct Scan {
    pub items: Vec<Item>,
    pub scanned: usize,
    pub used: u64,
    pub total: u64,
}

// ---- paths, the way Python's pathlib treats them ----

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
fn name_of(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}
/// ".ext" or "": a leading or trailing dot is not an extension.
fn suffix(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 && i < name.len() - 1 => &name[i..],
        _ => "",
    }
}
fn stem(name: &str) -> &str {
    &name[..name.len() - suffix(name).len()]
}
fn ext_of(path: &Path) -> String {
    suffix(&name_of(path)).to_lowercase()
}
fn one_of(set: &[&str], value: &str) -> bool {
    set.contains(&value)
}

pub fn home() -> PathBuf {
    #[allow(deprecated)]
    std::env::home_dir().unwrap_or_default()
}

/// Windows paths ignore case, as in Python.
fn folded(path: &Path) -> PathBuf {
    if WINDOWS { PathBuf::from(text(path).to_lowercase()) } else { path.to_path_buf() }
}
/// path is base, or inside it
fn within(path: &Path, base: &Path) -> bool {
    folded(path).starts_with(folded(base))
}
/// base is one of path's parents
fn below(path: &Path, base: &Path) -> bool {
    within(path, base) && folded(path) != folded(base)
}
fn external(path: &Path) -> bool {
    below(path, Path::new(VOLUMES))
}

fn plain(path: PathBuf) -> PathBuf {
    if !WINDOWS {
        return path;
    }
    let s = text(&path);
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else {
        s.strip_prefix(r"\\?\").map(PathBuf::from).unwrap_or(path)
    }
}

/// Like Path.resolve(): follows links as far as the path exists.
pub fn resolve(path: &Path) -> PathBuf {
    let full = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if let Ok(p) = fs::canonicalize(&full) {
        return plain(p);
    }
    match (full.parent(), full.file_name()) {
        (Some(parent), Some(name)) => resolve(parent).join(name),
        _ => full,
    }
}

fn expand(raw: &str) -> PathBuf {
    if raw == "~" {
        return home();
    }
    match raw.strip_prefix("~/").or_else(|| raw.strip_prefix(r"~\").filter(|_| WINDOWS)) {
        Some(rest) => home().join(rest),
        None => PathBuf::from(raw),
    }
}

/// Something is there, even a broken link: never write over it.
fn taken(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

pub fn category(path: &Path) -> &'static str {
    let (name, ext) = (name_of(path).to_lowercase(), ext_of(path));
    let ext = ext.as_str();
    if (one_of(IMAGES, ext) || ext == ".heic") && (name.starts_with("screenshot") || name.starts_with("screen shot")) {
        return "Screenshots";
    }
    if (one_of(IMAGES, ext) || ext == ".pdf") && (name.contains("invoice") || name.contains("receipt")) {
        return "Invoices";
    }
    let bare = ext.strip_prefix('.').unwrap_or("");
    CATEGORIES.iter().find(|(_, exts)| exts.split(' ').any(|e| e == bare)).map_or("Other", |(c, _)| c)
}

fn ours(name: &str) -> bool {
    CATEGORIES.iter().any(|(c, _)| *c == name) || one_of(&EXTRA, name)
}

/// The Google Drive account folder (Mac desktop app) that path is inside, or None.
fn google_drive(path: &Path) -> Option<PathBuf> {
    let base = resolve(&home()).join("Library").join("CloudStorage");
    if !below(path, &base) {
        return None;
    }
    let account = base.join(path.components().nth(base.components().count())?);
    (name_of(&account).starts_with("GoogleDrive-") && path != account).then_some(account)
}

fn same_drive(a: &Path, b: &Path) -> bool {
    let drive = |p: &Path| p.components().next().map(|c| c.as_os_str().to_string_lossy().to_uppercase());
    drive(a) == drive(b)
}

/// Only ordinary folders in the home folder, Google Drive or another drive.
pub fn check_folder(raw: impl AsRef<Path>) -> Result<PathBuf> {
    let path = resolve(&expand(&text(raw.as_ref())));
    let home = resolve(&home());
    if !path.is_dir() {
        return fail(format!("That folder does not exist: {}", path.display()));
    }
    let temp = resolve(&std::env::temp_dir());
    let other_drive = if WINDOWS { !same_drive(&path, &home) } else { external(&path) };
    if !below(&path, &temp) && !other_drive && google_drive(&path).is_none() {
        if !below(&path, &home) {
            return fail("Pick a folder like Downloads, or another drive.");
        }
        let first = path.components().nth(home.components().count()).map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
        if first == "Library" || first == "AppData" || first.starts_with('.') {
            return fail("System and hidden folders are off limits.");
        }
    }
    if one_of(SKIP_DIRS, &name_of(&path).to_lowercase()) {
        return fail("System folders are off limits.");
    }
    if path.join(".git").exists() || one_of(BUNDLES, &ext_of(&path)) {
        return fail(format!("{} belongs together (a project or app library). Leaving it alone.", name_of(&path)));
    }
    Ok(path)
}

fn listing(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<io::Result<Vec<_>>>()?;
    out.sort();
    Ok(out)
}

pub fn drives() -> Vec<PathBuf> {
    if CONFIG.read().unwrap().no_drives {
        return vec![];
    }
    if WINDOWS {
        return ('A'..='Z')
            .map(|c| PathBuf::from(format!("{c}:\\")))
            .filter(|p| !same_drive(p, &home()) && p.exists())
            .collect();
    }
    let found = listing(Path::new(VOLUMES)).unwrap_or_default();
    found.into_iter().filter(|p| p.is_dir() && resolve(p) != Path::new("/")).collect()
}

pub fn places() -> Value {
    let home = home();
    let mut found = vec![];
    for base in [home.clone(), home.join("OneDrive")] {
        found.extend(["Downloads", "Desktop", "Documents"].iter().map(|n| base.join(n)).filter(|p| p.is_dir()));
    }
    let icloud = home.join("Library/Mobile Documents/com~apple~CloudDocs");
    let synced = icloud.join("Documents").exists() || icloud.join("Desktop").exists() || home.join("OneDrive/Desktop").exists();
    let mut warn = String::from(if synced {
        "Your Desktop or Documents sync online (iCloud or OneDrive): moving files there also moves them on your other devices."
    } else {
        ""
    });
    let gdrive: Vec<PathBuf> = listing(&home.join("Library").join("CloudStorage")).unwrap_or_default().into_iter()
        .filter(|p| name_of(p).starts_with("GoogleDrive-"))
        .map(|p| p.join("My Drive"))
        .filter(|p| p.exists())
        .collect();
    if !gdrive.is_empty() {
        warn += " Moving files in Google Drive also moves them online and on your other devices.";
    }
    let all: Vec<String> = found.iter().chain(&gdrive).chain(&drives()).map(|p| text(p)).collect();
    json!({"places": all, "warning": warn.trim()})
}

// ---- walking ----

struct Entry {
    path: PathBuf,
    name: String,
    dir: bool,
    link: bool,
    raw: fs::DirEntry,
}

/// One folder's contents, sorted by name. Unreadable folders are skipped, as os.walk does.
fn entries(dir: &Path) -> Option<Vec<Entry>> {
    let mut out: Vec<Entry> = fs::read_dir(dir).ok()?.filter_map(|e| e.ok()).filter_map(|raw| {
        let kind = raw.file_type().ok()?;
        let path = raw.path();
        let link = kind.is_symlink();
        let is_dir = if link { path.is_dir() } else { kind.is_dir() };
        let name = raw.file_name().to_string_lossy().into_owned();
        Some(Entry { path, name, dir: is_dir, link, raw })
    }).collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Some(out)
}

// files that only mean something next to another with the same name: subtitles, photo edits, lyrics
const COMPANIONS: &[&str] = &[".srt", ".sub", ".ass", ".vtt", ".idx", ".smi", ".xmp", ".aae", ".thm", ".lrc", ".nfo"];

/// True when `side` is the companion of `main`: "Dark.mkv" with "Dark.srt" or "Dark.en.srt".
fn goes_with(side: &Path, main: &Path) -> bool {
    let (side_name, main_name) = (name_of(side).to_lowercase(), name_of(main).to_lowercase());
    let (a, b) = (stem(&side_name), stem(&main_name));
    one_of(COMPANIONS, &ext_of(side)) && !one_of(COMPANIONS, &ext_of(main)) && side.parent() == main.parent()
        && (a == b || a.strip_prefix(b).is_some_and(|rest| rest.starts_with('.')))
}

/// Companions follow their file, wherever it goes or stays.
fn keep_together(items: &mut [Item], named: &mut HashSet<String>) {
    let mains: Vec<(PathBuf, String, String)> = items.iter()
        .filter(|i| !one_of(COMPANIONS, &ext_of(Path::new(&i.path))))
        .map(|i| (PathBuf::from(&i.path), i.action.clone(), i.to.clone()))
        .collect();
    for it in items.iter_mut() {
        let side = PathBuf::from(&it.path);
        if it.action == "trash" || !one_of(COMPANIONS, &ext_of(&side)) {
            continue;
        }
        if let Some((_, action, to)) = mains.iter().find(|m| goes_with(&side, &m.0)) {
            if action == "move" {
                (it.action, it.to) = ("move".into(), to.clone());
                named.insert(it.path.clone());
            } else {
                it.action = "stay".into();
            }
        }
    }
}

fn is_link(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink())
}

/// True when reaching `dir` goes through a link: a stick could point "Photos" anywhere.
/// The folders directly in your home folder may be links you made yourself.
fn through_link(dir: &Path) -> bool {
    let home = resolve(&home());
    let drives = drives();
    dir.ancestors()
        .take_while(|a| *a != home && a.parent() != Some(home.as_path()) && !drives.iter().any(|d| d == a))
        .any(is_link)
}

fn is_project(entries: &[Entry]) -> bool {
    entries.iter().any(|e| {
        e.name == ".git" || one_of(PROJECT_FILES, &e.name) || one_of(PROJECT_EXTS, &suffix(&e.name).to_lowercase())
    })
}

fn enter(e: &Entry, keep: &[PathBuf]) -> bool {
    // names that are not valid Unicode cannot be sent to the page, so they are left alone
    e.dir && !e.link && e.path.to_str().is_some() && !e.name.starts_with('.') && !one_of(SKIP_DIRS, &e.name.to_lowercase())
        && !one_of(BUNDLES, &suffix(&e.name).to_lowercase()) && !is_protected(&e.path, keep)
}

struct Found {
    path: PathBuf,
    root: PathBuf,
    size: u64,
}

/// some words, optionally with one character between them ("backup.?codes")
fn joined(low: &str, first: &str, second: &str) -> bool {
    low.match_indices(first).any(|(i, _)| {
        let rest = &low[i + first.len()..];
        let mut skipped = rest.chars();
        skipped.next();
        rest.starts_with(second) || skipped.as_str().starts_with(second)
    })
}

fn secret_name(name: &str) -> bool {
    let low = name.to_lowercase();
    ["password", "passwd", "credential", "secret", "recovery", "id_rsa", "id_ed25519"].iter().any(|w| low.contains(w))
        || [("backup", "codes"), ("service", "account"), ("license", "key"), ("licence", "key")].iter().any(|(a, b)| joined(&low, a, b))
}

fn model_name(name: &str) -> bool {
    let low = name.to_lowercase();
    ["huggingface", "ollama", "torch", "whisper", "model", "pypoetry", "virtualenv", "comfy", "diffus", "llama"]
        .iter().any(|w| low.contains(w)) || joined(&low, "lm", "studio")
}

/// Loose files of root, plus files in subfolders when deep. Projects, bundles and protected skipped.
fn walk(root: &Path, deep: bool, keep: &[PathBuf]) -> Vec<Found> {
    let system = resolve(&home()); // its Library folder belongs to macOS and apps
    visit(root, root, deep, keep, &system)
}

fn visit(dir: &Path, root: &Path, deep: bool, keep: &[PathBuf], system: &Path) -> Vec<Found> {
    let Some(all) = entries(dir) else { return vec![] };
    if dir != root && is_project(&all) {
        return vec![];
    }
    let mut out = vec![];
    for e in &all {
        let ext = suffix(&e.name).to_lowercase();
        if e.dir || e.link || e.path.to_str().is_none() || e.name.starts_with('.') || one_of(KEEP, &e.name.to_lowercase())
            || secret_name(&e.name) || one_of(SHORTCUTS, &ext) || one_of(IMPORTANT, &ext) || is_protected(&e.path, keep)
        {
            continue;
        }
        if let Ok(meta) = e.raw.metadata() {
            if meta.is_file() {
                out.push(Found { path: e.path.clone(), root: root.to_path_buf(), size: meta.len() });
            }
        }
    }
    let subs: Vec<&Path> = all.iter()
        .filter(|e| deep && enter(e, keep) && !(dir == system && e.name == "Library"))
        .map(|e| e.path.as_path())
        .collect();
    let next = |d: &&Path| visit(d, root, deep, keep, system);
    // USB sticks and hard disks get slower when asked for several things at once
    let below: Vec<Vec<Found>> = if external(dir) || dir == Path::new(VOLUMES) {
        subs.iter().map(next).collect()
    } else {
        subs.par_iter().map(next).collect()
    };
    out.extend(below.into_iter().flatten());
    out
}

fn empty_folders(dir: &Path, root: &Path, deep: bool, keep: &[PathBuf], out: &mut Vec<PathBuf>) {
    let Some(all) = entries(dir) else { return };
    if dir != root {
        if is_project(&all) {
            return;
        }
        if all.iter().all(|e| hidden_junk(&e.name)) && !ours(&name_of(dir)) && dir.to_str().is_some() {
            out.push(dir.to_path_buf());
        }
        if !deep {
            return;
        }
    }
    for e in all.iter().filter(|e| enter(e, keep)) {
        empty_folders(&e.path, root, deep, keep, out);
    }
}

fn hidden_junk(name: &str) -> bool {
    let low = name.to_lowercase();
    one_of(KEEP, &low) || low == ".ds_store"
}

/// A folder with nothing in it but the files computers make by themselves.
fn is_empty(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.is_dir())
        && entries(path).is_some_and(|all| all.iter().all(|e| hidden_junk(&e.name)))
}

// ---- duplicates ----

/// The file is only in the cloud (macOS dataless, OneDrive): reading it would download it.
fn cloud_only(meta: &Metadata) -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::os::macos::fs::MetadataExt;
        meta.st_flags() & 0x4000_0000 != 0
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & (0x400000 | 0x1000) != 0
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = meta;
        false
    }
}

pub fn online_only(path: &Path) -> io::Result<bool> {
    Ok(cloud_only(&fs::metadata(path)?))
}

fn digest(path: &Path, limit: u64) -> io::Result<[u8; 32]> {
    let mut file = fs::File::open(path)?.take(limit);
    let (mut hash, mut buf) = (Sha256::new(), vec![0; 1 << 20]);
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hash.finalize().into());
        }
        hash.update(&buf[..n]);
    }
}

/// Groups of two or more files with the same size and the same first `limit` bytes.
fn grouped<'a>(groups: Vec<Vec<&'a Found>>, limit: u64) -> Vec<Vec<&'a Found>> {
    let files: Vec<&Found> = groups.into_iter().flatten().collect();
    // asked right before reading, so an online-only file is never opened
    let read = |f: &&'a Found| -> Option<(&'a Found, (u64, [u8; 32]))> {
        if online_only(&f.path).ok()? {
            return None;
        }
        let hash = if limit == 0 { [0; 32] } else { digest(&f.path, limit).ok()? };
        Some((*f, (f.size, hash)))
    };
    let (slow, fast): (Vec<&Found>, Vec<&Found>) = files.into_iter().partition(|f| external(&f.path));
    let mut keys: Vec<_> = fast.par_iter().map(read).collect();
    keys.extend(slow.iter().map(read));
    let mut at = HashMap::new();
    let mut out: Vec<Vec<&Found>> = vec![];
    for (file, key) in keys.into_iter().flatten() {
        let i = *at.entry(key).or_insert_with(|| {
            out.push(vec![]);
            out.len() - 1
        });
        out[i].push(file);
    }
    out.retain(|g| g.len() > 1);
    out
}

/// Byte-identical copies, as {copy: the one that stays}. A filed copy beats a loose one.
fn duplicates<'a>(files: Vec<&'a Found>) -> HashMap<&'a Path, &'a Path> {
    let files = files.into_iter().filter(|f| f.size > 0).collect();
    let same_size = grouped(vec![files], 0);
    let same_start = grouped(same_size, 1 << 16);
    let mut extra = HashMap::new();
    for mut same in grouped(same_start, u64::MAX) {
        same.sort_by_cached_key(|f| {
            let name = name_of(&f.path);
            (f.path.parent() == Some(f.root.as_path()), name.chars().count(), name)
        });
        let keeper = same[0].path.as_path();
        for other in &same[1..] {
            if !same_file::is_same_file(keeper, &other.path).unwrap_or(true) {
                extra.insert(other.path.as_path(), keeper);
            }
        }
    }
    extra
}

/// One entry per path, in the order first seen; a later root wins (a Python dict).
fn unique(files: Vec<Found>) -> Vec<Found> {
    let mut at: HashMap<PathBuf, usize> = HashMap::new();
    let mut out: Vec<Found> = vec![];
    for f in files {
        match at.get(&f.path) {
            Some(&i) => out[i] = f,
            None => {
                at.insert(f.path.clone(), out.len());
                out.push(f);
            }
        }
    }
    out
}

fn kept() -> Vec<PathBuf> {
    protected().into_iter().map(PathBuf::from).collect()
}

/// Everything that would happen. Reads only.
pub fn plan(roots: &[PathBuf], deep: bool) -> Result<Vec<Item>> {
    let keep = kept();
    let mut all = vec![];
    for root in roots {
        if is_protected(root, &keep) {
            return fail(format!("{} is protected. Remove it from the protected list first.", name_of(root)));
        }
        all.extend(walk(root, deep, &keep));
    }
    let found = unique(all);
    let copies = duplicates(found.iter().collect());
    let mut items: Vec<Item> = found.iter().map(|f| {
        let cat = category(&f.path);
        let mut it = item(&f.path, &f.root, f.size, cat, "stay", "");
        if let Some(keeper) = copies.get(f.path.as_path()) {
            it.action = "trash".into();
            it.note = format!("Exact copy. Keeping {}", keeper.display());
        } else if one_of(PARTIAL, &ext_of(&f.path)) {
            it.note = "Unfinished download".into();
        } else if f.size == 0 {
            it.note = "Empty file".into();
        } else if f.path.parent() == Some(f.root.as_path()) && !stays(&f.root, cat) {
            it.action = "move".into();
            it.to = text(&f.root.join(cat));
        }
        if it.note.is_empty() && cat == "Installers" {
            it.note = "Old installer".into();
        }
        it
    }).collect();
    for root in roots {
        let mut empty = vec![];
        empty_folders(root, root, deep, &keep, &mut empty);
        items.extend(empty.iter().map(|p| item(p, root, 0, "Empty folders", "empty", "Empty folder")));
    }
    Ok(items)
}

fn size_of(path: &Path) -> u64 {
    match fs::metadata(path) {
        Ok(m) if m.is_file() => return m.len(),
        _ => {}
    }
    let (mut total, mut todo) = (0, vec![path.to_path_buf()]);
    while let Some(dir) = todo.pop() {
        let Ok(found) = fs::read_dir(dir) else { continue };
        for e in found.filter_map(|e| e.ok()) {
            match e.metadata() {
                Ok(m) if m.is_dir() => todo.push(e.path()),
                Ok(m) => total += m.len(),
                Err(_) => {}
            }
        }
    }
    total
}

fn env_dir(var: &str, default: &str) -> PathBuf {
    std::env::var_os(var).map(PathBuf::from).unwrap_or_else(|| home().join(default))
}

fn older(meta: &Metadata, age: Duration) -> bool {
    meta.modified().is_ok_and(|m| m <= SystemTime::now() - age)
}

/// App caches, temp files and Claude's space. Lists only; memory, settings and skills are never offered.
pub fn claude_storage(days: u64, min_cache: u64) -> Vec<Item> {
    let home = home();
    let app = if WINDOWS { env_dir("APPDATA", "AppData/Roaming") } else { home.join("Library/Application Support") }.join("Claude");
    let keep = kept();
    let mut items = vec![];
    let mut add = |path: &Path, size: Option<u64>, cat: &str, note: &str, action: &str| {
        let real = resolve(path);
        if is_protected(&real, &keep) || keep.iter().any(|k| below(k, &real)) {
            return;
        }
        let size = size.unwrap_or_else(|| size_of(path));
        if size > 0 {
            items.push(item(path, path.parent().unwrap_or(path), size, cat, action, note));
        }
    };

    let old = Duration::from_secs(days * 86400);
    for project in listing(&home.join(".claude").join("projects")).unwrap_or_default() {
        for chat in listing(&project).unwrap_or_default() {
            // a chat is its log plus a folder of the same name
            if !name_of(&chat).ends_with(".jsonl") || !fs::metadata(&chat).is_ok_and(|m| older(&m, old)) {
                continue;
            }
            let note = format!("Chat older than {days} days. It cannot be resumed once removed");
            add(&chat, None, "Old chats", &note, "stay");
            let extra = chat.with_file_name(stem(&name_of(&chat)));
            if extra.is_dir() {
                add(&extra, None, "Old chats", &note, "stay");
            }
        }
    }
    for name in ["Cache", "Code Cache", "GPUCache", "DawnGraphiteCache", "DawnWebGPUCache"] {
        add(&app.join(name), None, "Caches", "Cache, rebuilt by itself. Quit Claude first", "stay");
    }
    add(&home.join(".claude").join("debug"), None, "Caches", "Old error logs", "stay");
    let caches = if WINDOWS { env_dir("LOCALAPPDATA", "AppData/Local").join("Temp") } else { home.join("Library").join("Caches") };
    // Apple's own caches belong to the system; recent temp files may be in use
    let sized: Vec<(PathBuf, u64)> = listing(&caches).unwrap_or_default().into_par_iter()
        .filter_map(|path| {
            let meta = path.symlink_metadata().ok()?;
            let name = name_of(&path);
            if meta.is_symlink() || name.starts_with("com.apple.") || name.starts_with('.') || name == "CloudKit"
                || (WINDOWS && !older(&meta, Duration::from_secs(86400)))
            {
                return None;
            }
            let size = size_of(&path);
            (size >= min_cache).then_some((path, size))
        })
        .collect();
    for (path, size) in sized {
        add(&path, Some(size), "App caches", "Cache, usually rebuilt or downloaded again. Quit that app first", "stay");
    }
    add(&app.join("vm_bundles"), None, "Claude's computer", "Shown for information. Claude needs it", "info");
    items
}

fn is_backup_drive(path: &Path) -> bool {
    path.join("Backups.backupdb").exists() || path.join("backup_manifest.plist").exists()
}

/// (used, total) bytes of the disk holding path.
fn disk_usage(path: &Path) -> (u64, u64) {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return (0, 0) };
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
            return (0, 0);
        }
        #[allow(clippy::unnecessary_cast)]
        let (blocks, free, unit) = (s.f_blocks as u64, s.f_bfree as u64, s.f_frsize as u64);
        ((blocks - free) * unit, blocks * unit)
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        extern "system" {
            fn GetDiskFreeSpaceExW(dir: *const u16, avail: *mut u64, total: *mut u64, free: *mut u64) -> i32;
        }
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let (mut avail, mut total, mut free) = (0, 0, 0);
        if unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) } == 0 {
            return (0, 0);
        }
        (total - free, total)
    }
}

/// Your files on this computer and other drives, never system files. Lists only, moves nothing.
pub fn whole_storage(min_copy: u64, top: usize) -> Scan {
    let home = resolve(&home());
    let keep = kept();
    let mut all = walk(&home, true, &keep);
    for drive in drives().into_iter().filter(|d| !is_backup_drive(d)) {
        all.extend(walk(&drive, true, &keep));
    }
    let found = unique(all);
    let copies = duplicates(found.iter().filter(|f| f.size >= min_copy).collect());
    let mut by_size: Vec<&Found> = found.iter().collect();
    by_size.sort_by_key(|f| std::cmp::Reverse(f.size));
    let biggest: HashSet<&Path> = by_size.iter().take(top).map(|f| f.path.as_path()).collect();
    let mut items = vec![];
    for f in &found {
        let cat = category(&f.path);
        let keeper = copies.get(f.path.as_path());
        let note = match keeper {
            Some(k) => format!("Exact copy. Keeping {}", k.display()),
            None if one_of(PARTIAL, &ext_of(&f.path)) => "Unfinished download".into(),
            None if cat == "Installers" => "Old installer".into(),
            None => String::new(),
        };
        if !note.is_empty() || biggest.contains(f.path.as_path()) {
            items.push(item(&f.path, &f.root, f.size, cat, if keeper.is_some() { "trash" } else { "stay" }, &note));
        }
    }
    let (used, total) = disk_usage(&home);
    items.extend(claude_storage(30, 10_000_000));
    Scan { items, scanned: found.len(), used, total }
}

fn tidy_folders() -> Vec<PathBuf> {
    let home = resolve(&home());
    let mine = ["Downloads", "Desktop", "Documents", "Pictures", "Movies", "Videos", "Music"];
    let mut found: Vec<PathBuf> = mine.iter().map(|n| home.join(n)).filter(|p| p.is_dir()).collect();
    // other drives too, but never a backup or a bootable stick
    found.extend(drives().into_iter().filter(|d| !is_backup_drive(d) && !is_boot_drive(d)));
    found
}

fn is_boot_drive(path: &Path) -> bool {
    ["autorun.inf", "bootmgr", "Boot", "EFI", "sources"].iter().any(|n| path.join(n).exists())
}

/// Outside Downloads and Desktop only known kinds of file move: not system files at the top of a
/// drive, and not a document that is already in Documents.
fn stays(root: &Path, cat: &str) -> bool {
    let name = name_of(root);
    if name == "Downloads" || name == "Desktop" {
        return false;
    }
    let own = match name.as_str() {
        "Documents" => "Documents",
        "Pictures" => "Photos",
        "Movies" | "Videos" => "Videos",
        "Music" => "Audio",
        _ => "",
    };
    cat == "Other" || cat == own
}

// ---- smart homes: films and series together, papers by what they are, media in its own folder ----

fn words(name: &str) -> Vec<&str> {
    name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect()
}

/// "S01E02": the season and episode mark of a series.
fn episode(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    let digits = |p: &str, most: usize| !p.is_empty() && p.len() <= most && p.bytes().all(|b| b.is_ascii_digit());
    w.strip_prefix('s').and_then(|r| r.split_once('e')).is_some_and(|(a, b)| digits(a, 2) && digits(b, 3))
}

/// The season a "S02E05" mark or "Season 2" words give, and where the show's name ends.
fn season(all: &[&str]) -> Option<(usize, u32)> {
    if let Some(at) = all.iter().position(|w| episode(w)) {
        return Some((at, all[at][1..].split(['e', 'E']).next()?.parse().ok()?));
    }
    // "S01" on its own, as whole-season files are named, needs a second sign that this is a show
    let tagged = all.iter().any(|w| one_of(&["series", "ep", "web", "720p", "1080p", "2160p"], &w.to_lowercase()));
    let alone = |w: &&str| w.len() == 3 && w.starts_with(['s', 'S']) && w[1..].bytes().all(|b| b.is_ascii_digit());
    if let Some(at) = all.iter().position(alone).filter(|_| tagged) {
        return Some((at, all[at][1..].parse().ok()?));
    }
    let at = all.iter().position(|w| w.eq_ignore_ascii_case("season"))?;
    Some((at, all.get(at + 1)?.parse().ok()?))
}

/// The folder a video belongs in below the videos folder: a show's season, the films, or the folder itself.
fn film_folder(name: &str, size: u64, films: &str) -> PathBuf {
    let all = words(stem(name));
    if let Some((at, number)) = season(&all) {
        let show = all[..at].join(" ");
        return if show.is_empty() { "Series".into() } else { Path::new("Series").join(show).join(format!("Season {number}")) };
    }
    let quality = all.iter().any(|w| one_of(&["480p", "720p", "1080p", "2160p", "bluray", "brrip", "webrip", "hdrip", "dvdrip", "x264", "x265", "hevc"], &w.to_lowercase()));
    // a short "480p" clip is not a film: it has to be big too
    if quality && size > 300_000_000 { films.into() } else { PathBuf::new() }
}

/// The group an important paper belongs to, judged by its name.
fn paper_group(name: &str) -> Option<&'static str> {
    let low = name.to_lowercase();
    let all = words(&low);
    let has = |set: &[&str]| all.iter().any(|w| set.contains(w));
    let ext = suffix(&low);
    if has(&["passport", "aadhaar", "aadhar", "pancard", "marksheet", "certificate", "voter"]) || low.contains("pan card") || low.contains("driving licen") {
        Some("IDs and Certificates")
    } else if has(&["resume", "cv", "biodata"]) || low.contains("curriculum vitae") {
        Some("Resumes")
    } else if has(&["invoice", "receipt"]) || (has(&["bill"]) && has(&["electricity", "water", "gas", "phone", "mobile", "internet", "broadband", "rent", "jan", "feb", "mar", "march", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"])) {
        Some("Invoices")
    } else if ext == ".epub" || has(&["book", "ebook", "edition", "libgen", "oceanofpdf"]) || low.contains("z-lib") || low.contains("anna's archive") {
        Some("Books")
    } else {
        None
    }
}

/// Where this file belongs, and whether its name said so. None: leave the plain rules to it.
fn belongs(path: &Path, size: u64) -> Option<(PathBuf, bool)> {
    let home = resolve(&home());
    // files of the home folder go to its folders; a drive keeps its own
    let base = if within(path, &home) { home } else { drives().into_iter().find(|d| within(path, d))? };
    let videos = match (base.join("Movies").is_dir(), base.join("Videos").is_dir()) {
        (true, false) => "Movies",
        (false, true) => "Videos",
        _ => if WINDOWS { "Videos" } else { "Movies" },
    };
    let name = name_of(path);
    let cat = category(path);
    let settled = |dir: &str| within(path, &base.join(dir));
    // notes older versions left lying around
    if name.starts_with("cleanup-log-") && name.ends_with(".txt") {
        return Some((resolve(&self::home()).join("FileSutra").join("logs"), true));
    }
    let paper = matches!(cat, "PDFs" | "Documents" | "Invoices") || (cat == "Photos" && paper_group(&name) == Some("IDs and Certificates"));
    if paper {
        if let Some(group) = paper_group(&name) {
            return Some((base.join("Documents").join(group), true));
        }
    }
    match cat {
        "Videos" => {
            let inside = film_folder(&name, size, if videos == "Movies" { "Films" } else { "Movies" });
            let named = !inside.as_os_str().is_empty();
            // your own clips are filed by date, unless you already put them in a folder
            if !named && settled(videos) && path.parent() != Some(base.join(videos).as_path()) {
                return None;
            }
            Some((base.join(videos).join(inside), named))
        }
        "Photos" if !settled("Pictures") || path.parent() == Some(base.join("Pictures").as_path()) => Some((base.join("Pictures"), true)),
        "Screenshots" if !settled("Pictures") => Some((base.join("Pictures").join(cat), false)),
        "Audio" if !settled("Music") => Some((base.join("Music"), true)),
        "PDFs" | "Documents" | "Sheets" | "Slides" if !settled("Documents") => {
            let folder = if cat == "Documents" { "Notes" } else { cat };
            Some((base.join("Documents").join(folder), false))
        }
        _ => None,
    }
}

/// Keeps Desktop and Downloads clear of the kinds that have no home folder of their own.
fn leftovers(path: &Path, root: &Path, loose: bool) -> Option<(PathBuf, bool)> {
    let cat = category(path);
    if !loose || !matches!(cat, "Design" | "Archives" | "Installers" | "Code" | "Fonts" | "Other") {
        return None;
    }
    let home = resolve(&home());
    match name_of(root).as_str() {
        "Desktop" if cat == "Installers" => Some((home.join("Downloads").join(cat), true)),
        "Desktop" => Some((home.join("Documents").join(cat), true)),
        "Downloads" => Some((root.join(cat), true)),
        _ => None,
    }
}

/// When a photo or clip was taken: what the camera wrote in it, else when the file last changed.
fn taken_on(path: &Path) -> NaiveDate {
    let camera = || -> Option<NaiveDate> {
        let mut file = io::BufReader::new(fs::File::open(path).ok()?);
        let data = exif::Reader::new().read_from_container(&mut file).ok()?;
        let written = data.get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY)?.display_value().to_string();
        NaiveDate::parse_from_str(written.get(..10)?, "%Y-%m-%d").ok()
    };
    camera().unwrap_or_else(|| {
        let changed = fs::metadata(path).and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);
        DateTime::<Local>::from(changed).date_naive()
    })
}

/// One folder per photo, in the same order. The method is filecluster's (github.com/izikeros/filecluster):
/// pictures taken close together are one event. Days that follow each other are one event, and five or
/// more make a folder of their own; a few odd ones go by month.
fn events(days: &[NaiveDate]) -> Vec<PathBuf> {
    let mut sorted = days.to_vec();
    sorted.sort();
    let mut runs: Vec<Vec<NaiveDate>> = vec![];
    for day in sorted {
        match runs.last_mut() {
            Some(run) if (day - run[run.len() - 1]).num_days() <= 1 => run.push(day),
            _ => runs.push(vec![day]),
        }
    }
    days.iter().map(|day| {
        let run = runs.iter().find(|r| r.contains(day)).expect("every day is in a run");
        let (first, last) = (run[0], run[run.len() - 1]);
        let length = (last - first).num_days();
        let on_day = run.iter().filter(|d| *d == day).count();
        // something added every day for weeks is not one event: then each busy day stands alone
        let (year, folder) = if (1..=14).contains(&length) && run.len() >= 5 {
            (first, format!("{} to {}", first.format("%Y-%m-%d"), last.format("%m-%d")))
        } else if on_day >= 5 {
            (*day, day.format("%Y-%m-%d").to_string())
        } else {
            (*day, day.format("%m %B").to_string())
        };
        Path::new(&year.format("%Y").to_string()).join(folder)
    }).collect()
}

/// An event folder you already have that covers this day ("2026-10-04 to 10-07 Goa" too).
fn existing_event(pictures: &Path, day: NaiveDate) -> Option<PathBuf> {
    let year = day.format("%Y").to_string();
    let date = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    entries(&pictures.join(&year))?.into_iter().filter(|e| e.dir && !e.link).find_map(|e| {
        let first = date(e.name.get(..10)?)?;
        let last = e.name.get(10..19).and_then(|rest| rest.strip_prefix(" to ")).and_then(|md| date(&format!("{year}-{md}"))).unwrap_or(first);
        (first..=last).contains(&day).then(|| Path::new(&year).join(&e.name))
    })
}

/// Re-aims the moves of loose files, and looks once inside the folders File Sutra made earlier.
fn smart(items: &mut Vec<Item>, tidy: &[PathBuf], keep: &[PathBuf], linked: &HashSet<String>, named: &mut HashSet<String>) {
    let mut seen: HashSet<String> = items.iter().map(|i| i.path.clone()).collect();
    let mut more = vec![];
    for root in tidy {
        for (cat, _) in CATEGORIES {
            let folder = root.join(cat);
            if is_link(&folder) {
                continue;
            }
            let Some(inside) = entries(&folder) else { continue };
            if is_project(&inside) || is_protected(&folder, keep) {
                continue;
            }
            for f in walk(&folder, false, keep) {
                if seen.insert(text(&f.path)) {
                    more.push(item(&f.path, root, f.size, category(&f.path), "stay", ""));
                }
            }
        }
    }
    items.append(&mut more);
    let mut media = vec![];
    for it in items.iter_mut() {
        let path = Path::new(&it.path);
        if it.action == "trash" || it.action == "empty" || it.size == 0 || one_of(PARTIAL, &ext_of(path)) || linked.contains(&it.root) {
            continue;
        }
        // only loose files, or ones in a folder of ours: folders the owner made stay as they are
        let root = Path::new(&it.root);
        let loose = path.parent() == Some(root);
        let in_ours = path.parent().is_some_and(|p| p.parent() == Some(root) && ours(&name_of(p)));
        if !tidy.iter().any(|t| t == root) || !(loose || in_ours) {
            continue;
        }
        let Some((to, by_name)) = belongs(path, it.size).or_else(|| leftovers(path, root, loose)) else { continue };
        // photos and your own clips wait: their folder depends on what else was taken around then
        let cat = category(path);
        if (cat == "Photos" && to.ends_with("Pictures")) || (cat == "Videos" && (to.ends_with("Movies") || to.ends_with("Videos"))) {
            // your clips sit with the photos of the same days, in one folder
            let to = if cat == "Videos" { to.parent().map_or_else(|| to.clone(), |p| p.join("Pictures")) } else { to };
            media.push((it.path.clone(), to, taken_on(path)));
            continue;
        }
        if path.parent() == Some(to.as_path()) {
            it.action = "stay".into();
            continue;
        }
        (it.action, it.to) = ("move".into(), text(&to));
        // Desktop and Downloads are cleared even of a single file
        if by_name || matches!(name_of(root).as_str(), "Desktop" | "Downloads") {
            named.insert(it.path.clone());
        }
    }
    let mut folders = events(&media.iter().map(|m| m.2).collect::<Vec<_>>());
    for (folder, (_, to, day)) in folders.iter_mut().zip(&media) {
        if let Some(old) = existing_event(to, *day) {
            *folder = old;
        }
    }
    let places: HashMap<String, PathBuf> = media.into_iter().zip(folders).map(|((path, to, _), folder)| (path, to.join(folder))).collect();
    for it in items.iter_mut() {
        let Some(to) = places.get(&it.path) else { continue };
        if Path::new(&it.path).parent() == Some(to.as_path()) {
            it.action = "stay".into();
        } else {
            (it.action, it.to) = ("move".into(), text(to));
            named.insert(it.path.clone());
        }
    }
}

// ---- look-alike photos: the idea of gpic (github.com/viktomas/gpic) ----

/// 64 bits that stay nearly the same when a picture barely changes: is each dot brighter than the next?
fn fingerprint(path: &Path) -> Option<u64> {
    let mut picture = image::open(path).ok()?.to_rgba8();
    // see-through parts count as white, as a saved copy without them would show
    for p in picture.pixels_mut() {
        let a = u32::from(p[3]);
        p.0 = [0, 1, 2, 3].map(|c| ((u32::from(p[c]) * a + 255 * (255 - a)) / 255) as u8);
    }
    let small = image::imageops::grayscale(&image::imageops::resize(&picture, 9, 8, image::imageops::FilterType::Triangle));
    let mut bits = 0;
    for y in 0..8 {
        for x in 0..8 {
            bits = bits << 1 | u64::from(small.get_pixel(x, y)[0] > small.get_pixel(x + 1, y)[0]);
        }
    }
    Some(bits)
}

/// Each photo joins the first one it looks like; only real groups are returned.
fn alike(marks: &[u64]) -> Vec<Vec<usize>> {
    let mut taken = vec![false; marks.len()];
    let mut groups = vec![];
    for a in 0..marks.len() {
        if taken[a] {
            continue;
        }
        let group: Vec<usize> = (a..marks.len()).filter(|&b| !taken[b] && (marks[a] ^ marks[b]).count_ones() <= 6).collect();
        group.iter().for_each(|&b| taken[b] = true);
        if group.len() > 1 {
            groups.push(group);
        }
    }
    groups
}

/// Photos in Pictures, Downloads and Desktop that look nearly the same, biggest first in each group.
/// Reads only: nothing is ticked or removed here.
pub fn similar_photos() -> Vec<Vec<Item>> {
    let home = resolve(&home());
    let keep = kept();
    let found: Vec<Found> = ["Pictures", "Downloads", "Desktop"].iter()
        .map(|n| home.join(n))
        .filter(|p| p.is_dir() && !is_protected(p, &keep))
        .flat_map(|p| walk(&p, true, &keep))
        .filter(|f| one_of(&[".jpg", ".jpeg", ".png", ".webp"], &ext_of(&f.path)) && f.size > 0 && f.size < 60_000_000)
        .filter(|f| !online_only(&f.path).unwrap_or(true))
        .collect();
    let marked: Vec<(&Found, u64)> = found.par_iter().filter_map(|f| Some((f, fingerprint(&f.path)?))).collect();
    alike(&marked.iter().map(|m| m.1).collect::<Vec<_>>()).into_iter().map(|group| {
        let mut items: Vec<Item> = group.iter().map(|&i| {
            let f = marked[i].0;
            item(&f.path, &f.root, f.size, "Photos", "stay", "")
        }).collect();
        items.sort_by_key(|i| std::cmp::Reverse(i.size));
        items
    }).collect()
}

// ---- search ----

#[derive(Serialize, Clone, Debug)]
pub struct Hit {
    pub path: String,
    pub name: String,
    pub size: u64,
}

type Indexed = (PathBuf, u64, u64); // path, size, seconds since 1970

// File Sutra's own list of every file, so a search answers while you type
static INDEX: RwLock<Vec<Indexed>> = RwLock::new(Vec::new());

fn places_to_search() -> Vec<PathBuf> {
    let mut places = vec![resolve(&home())];
    places.extend(drives());
    places
}

fn index_file() -> PathBuf {
    config(|c| &c.log_dir, "FileSutra/logs").join("index.json")
}

/// Reads the list saved last time, so search works the moment the app opens.
pub fn load_index() {
    if let Ok(saved) = fs::read(index_file()).map_err(|_| ()).and_then(|b| serde_json::from_slice(&b).map_err(|_| ())) {
        *INDEX.write().unwrap() = saved;
    }
}

/// Walks the disks again and saves the list. Reads names, sizes and dates only.
pub fn refresh_index() -> usize {
    let keep = kept();
    let fresh: Vec<Indexed> = places_to_search().iter()
        .flat_map(|p| walk(p, true, &keep))
        .map(|f| {
            let when = fs::metadata(&f.path).and_then(|m| m.modified()).ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            (f.path, f.size, when)
        })
        .collect();
    let file = index_file();
    if let (Some(dir), Ok(body)) = (file.parent(), serde_json::to_vec(&fresh)) {
        let _ = fs::create_dir_all(dir).and_then(|_| fs::write(&file, body));
        // the list names every file: nobody else using this computer may read it
        #[cfg(unix)]
        let _ = fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o600));
    }
    let count = fresh.len();
    *INDEX.write().unwrap() = fresh;
    count
}

fn of_kind(path: &Path, kind: &str) -> bool {
    match kind {
        "" => true,
        "Documents" => matches!(category(path), "PDFs" | "Documents" | "Sheets" | "Slides" | "Invoices"),
        "Photos" => matches!(category(path), "Photos" | "Screenshots"),
        other => category(path) == other,
    }
}

/// Finds files by words in their name or folder. `deep` also asks a Mac to look inside documents.
pub fn search(query: &str, kind: &str, deep: bool) -> Vec<Hit> {
    let wanted: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    if wanted.is_empty() {
        return vec![];
    }
    let home = resolve(&home());
    let secret = |p: &Path| p.strip_prefix(&home).unwrap_or(p).components().any(|c| {
        let n = c.as_os_str().to_string_lossy().into_owned();
        n.starts_with('.') || n == "Library" || secret_name(&n)
    }) || one_of(IMPORTANT, &ext_of(p));
    let has_all = |text: &str| wanted.iter().all(|w| text.contains(w.as_str()));
    // 2: the name says it, 1: the folder helps to say it, 0: only the words inside
    let rank = |p: &Path| match () {
        _ if has_all(&name_of(p).to_lowercase()) => 2,
        _ if has_all(&text(p.strip_prefix(&home).unwrap_or(p)).to_lowercase()) => 1,
        _ => 0,
    };
    if INDEX.read().unwrap().is_empty() {
        refresh_index();
    }
    let mut found: Vec<(u8, u64, &Path, u64)> = vec![];
    let index = INDEX.read().unwrap();
    for (path, size, when) in index.iter() {
        let r = rank(path);
        if r > 0 && of_kind(path, kind) && !secret(path) {
            found.push((r, *when, path, *size));
        }
    }
    let mut inside = vec![];
    if deep && cfg!(target_os = "macos") {
        for place in places_to_search() {
            if let Ok(out) = std::process::Command::new("mdfind").arg("-onlyin").arg(place).arg(query.trim_start_matches('-')).output() {
                inside.extend(String::from_utf8_lossy(&out.stdout).lines().take(500).map(PathBuf::from));
            }
        }
    }
    let mut seen: HashSet<&Path> = found.iter().map(|f| f.2).collect();
    for p in &inside {
        if let Ok(meta) = fs::metadata(p) {
            if meta.is_file() && of_kind(p, kind) && !secret(p) && seen.insert(p) {
                let when = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
                found.push((rank(p), when, p, meta.len()));
            }
        }
    }
    found.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
    found.into_iter()
        .filter(|f| f.2.is_file()) // gone since the list was made
        .take(60)
        .map(|f| Hit { path: text(f.2), name: name_of(f.2), size: f.3 })
        .collect()
}

/// Full Disk Access is one switch that covers every folder, external drive and Claude's storage.
/// Reading macOS's own permission list works only with it, and asking this way shows no pop-up.
pub fn full_access() -> bool {
    // several protected places, because which ones exist differs between versions of macOS
    !cfg!(target_os = "macos")
        || fs::File::open("/Library/Application Support/com.apple.TCC/TCC.db").is_ok()
        || ["Library/Safari", "Library/Mail", "Library/Messages"].iter().any(|p| fs::read_dir(home().join(p)).is_ok())
}

/// Opens the one settings page where that switch is.
pub fn open_access_settings() -> Result<()> {
    std::process::Command::new("open").arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles").status()?;
    Ok(())
}

const REPO: &str = "rishavm713-create/file-sutra";

/// The newer version published on GitHub, if there is one. Sends nothing about you.
pub fn newer_version() -> Option<String> {
    let out = std::process::Command::new("curl")
        .args(["-fsSL", "-m", "10", &format!("https://api.github.com/repos/{REPO}/releases/latest")])
        .output().ok()?;
    let tag = serde_json::from_slice::<Value>(&out.stdout).ok()?.get("tag_name")?.as_str()?.trim_start_matches('v').to_string();
    let parts = |v: &str| v.split('.').map(|n| n.parse().unwrap_or(0)).collect::<Vec<u32>>();
    (parts(&tag) > parts(env!("CARGO_PKG_VERSION"))).then_some(tag)
}

/// Runs the installer again by itself: it closes the app, replaces it and opens the new one.
pub fn update() -> Result<()> {
    let Some(version) = newer_version() else { return fail("No newer version found.") };
    if !version.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return fail("That version number looks wrong.");
    }
    // the released copy of the installer, not whatever is on the main branch today
    let raw = format!("https://raw.githubusercontent.com/{REPO}/v{version}");
    let mut command = if WINDOWS {
        let mut c = std::process::Command::new("powershell");
        c.args(["-NoProfile", "-Command", &format!("Start-Sleep 1; Stop-Process -Name filesutra -ErrorAction SilentlyContinue; irm {raw}/install.ps1 | iex")]);
        c
    } else {
        // [S] keeps pkill from matching this very command
        let mut c = std::process::Command::new("sh");
        c.arg("-c").arg(format!("f=$(mktemp) && curl -fsSL {raw}/install.sh -o \"$f\" && {{ sleep 1; pkill -a -f 'Contents/MacO[S]/(File Sutra|filesutra)'; bash \"$f\"; }}"));
        c
    };
    command.spawn()?;
    Ok(())
}

/// The app's own folder. Its history and logs list your file names, so only you may look.
pub fn own_folder() -> Result<PathBuf> {
    let dir = home().join("FileSutra");
    fs::create_dir_all(&dir)?;
    #[cfg(unix)]
    fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(dir)
}

/// 32 random characters that open the page, new every run.
pub fn new_key() -> Result<String> {
    let mut secret = [0u8; 16];
    getrandom::fill(&mut secret).map_err(|e| Error(e.to_string()))?;
    Ok(secret.iter().map(|b| format!("{b:02x}")).collect())
}

/// Quick Look on a Mac: a preview, the file is not opened for editing.
pub fn preview(path: &str) -> Result<()> {
    if cfg!(target_os = "macos") {
        std::process::Command::new("qlmanage").arg("-p").arg(path)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn()?;
        Ok(())
    } else {
        reveal(path)
    }
}

/// Shows the file in Finder or Explorer. It is never opened or run.
pub fn reveal(path: &str) -> Result<()> {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = std::process::Command::new("open");
        c.arg("-R").arg(path);
        c
    } else if WINDOWS {
        let mut c = std::process::Command::new("explorer");
        c.arg(format!("/select,{path}"));
        c
    } else {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(Path::new(path).parent().unwrap_or(Path::new("/")));
        c
    };
    command.status()?;
    Ok(())
}

/// One scan for everything: what can be cleaned, and how Downloads and Desktop would be tidied.
/// Only clearly safe things are marked "tick". Nothing changes until the user confirms.
pub fn auto(only: Option<&Path>) -> Result<Scan> {
    scan(only, only.is_none())
}

/// Just Downloads and Desktop (or `only`): takes seconds, so organising need not wait for the whole disk.
pub fn scan(only: Option<&Path>, whole: bool) -> Result<Scan> {
    let mut tidy = only.map_or_else(tidy_folders, |p| vec![p.to_path_buf()]);
    let mut result = if whole {
        whole_storage(1_000_000, 150)
    } else {
        Scan { items: vec![], scanned: 0, used: 0, total: 0 }
    };
    let keep = kept();
    tidy.retain(|t| !is_protected(t, &keep));
    // moving media that a project file next to it links to would break the project
    let mut linked = HashSet::new();
    for t in &tidy {
        if listing(t)?.iter().any(|p| one_of(PROJECT_EXTS, &ext_of(p))) || entries(t).is_some_and(|all| is_project(&all)) {
            linked.insert(text(t));
        }
    }
    let mut at: HashMap<String, usize> = result.items.iter().enumerate().map(|(i, it)| (it.path.clone(), i)).collect();
    for mut it in plan(&tidy, false)? {
        // what a project links to stays; papers, archives and installers still get sorted
        let paper = matches!(it.cat.as_str(), "PDFs" | "Documents" | "Sheets" | "Slides" | "Invoices" | "Archives" | "Installers");
        if linked.contains(&it.root) && it.action == "move" && !paper {
            it.action = "stay".into();
        }
        match at.get(&it.path) {
            None => {
                at.insert(it.path.clone(), result.items.len());
                result.items.push(it);
            }
            Some(&i) if it.action != "stay" => {
                let known = &mut result.items[i];
                (known.action, known.to) = (it.action, it.to);
                if known.note.is_empty() {
                    known.note = it.note;
                }
            }
            Some(_) => {}
        }
    }
    let mut named = HashSet::new();
    if only.is_none() {
        smart(&mut result.items, &tidy, &keep, &linked, &mut named);
    }
    // no folder for a file or two, and no "Other" folder: they stay where they are
    if only.is_none() {
        let mut count: HashMap<(String, String), usize> = HashMap::new();
        for i in result.items.iter().filter(|i| i.action == "move") {
            *count.entry((i.to.clone(), i.cat.clone())).or_default() += 1;
        }
        for i in result.items.iter_mut().filter(|i| i.action == "move" && !named.contains(&i.path)) {
            let few = count[&(i.to.clone(), i.cat.clone())] < 3 && !Path::new(&i.to).exists();
            if few || i.cat == "Other" {
                i.action = "stay".into();
            }
        }
    }
    keep_together(&mut result.items, &mut named);
    // only Downloads and Desktop get anything ticked for removal without being asked
    let places: Vec<String> = tidy.iter().filter(|t| only.is_some() || matches!(name_of(t).as_str(), "Downloads" | "Desktop")).map(|t| text(t) + MAIN_SEPARATOR_STR).collect();
    tick_safe(&mut result.items, &places);
    result.scanned = result.scanned.max(result.items.len());
    Ok(result)
}

/// True for a cache with AI models or a Python environment inside.
pub fn holds_keepsakes(path: &Path) -> bool {
    if model_name(&name_of(path)) {
        return true;
    }
    let mut todo = vec![path.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for e in entries(&dir).unwrap_or_default() {
            if e.dir {
                if !e.link {
                    todo.push(e.path);
                }
            } else if e.name == "pyvenv.cfg" || one_of(MODEL_EXTS, &suffix(&e.name).to_lowercase()) {
                return true;
            }
        }
    }
    false
}

/// Mark what is clearly safe. A kept copy, anything beside a project and model caches stay unticked.
fn tick_safe(items: &mut [Item], places: &[String]) {
    let keepers: HashSet<String> = items.iter().filter_map(|i| i.note.split_once("Keeping ").map(|k| k.1.to_string())).collect();
    let mut projects: HashMap<PathBuf, bool> = HashMap::new();
    for it in items {
        let path = PathBuf::from(&it.path);
        if keepers.contains(&it.path) {
            // two scans can each pick the other copy: the kept one is never removed
            if it.action == "trash" {
                it.action = "stay".into();
            }
            it.tick = Some(false);
        } else if it.cat == "App caches" || it.cat == "Caches" {
            let safe = !holds_keepsakes(&path);
            it.tick = Some(safe);
            if !safe {
                it.note = "Holds downloaded models or environments. Slow to get back".into();
            }
        } else {
            let folder = path.parent().unwrap_or(&path);
            let project = *projects.entry(folder.to_path_buf()).or_insert_with(|| {
                listing(folder).map_or(true, |all| all.iter().any(|p| one_of(PROJECT_EXTS, &ext_of(p))))
            });
            let here = places.iter().any(|p| it.path.starts_with(p.as_str()));
            it.tick = Some(!project && here && (it.action == "trash" || it.action == "empty"
                || ["Unfinished download", "Old installer", "Empty file"].contains(&it.note.as_str())));
        }
    }
}

/// What a scan found, as plain data for scripts and coding agents. Changes nothing.
pub fn report(folder: &str) -> Result<Value> {
    let only = if folder.is_empty() { None } else { Some(check_folder(folder)?) };
    let result = auto(only.as_deref())?;
    let mut safe: Vec<&Item> = result.items.iter().filter(|i| i.tick == Some(true)).collect();
    safe.sort_by_key(|i| std::cmp::Reverse(i.size));
    let list: Vec<Value> = safe.iter().take(100).map(|i| json!({"path": i.path, "size": i.size, "note": i.note, "cat": i.cat})).collect();
    Ok(json!({"files_checked": result.scanned, "safe_to_delete_bytes": safe.iter().map(|i| i.size).sum::<u64>(),
              "safe_to_delete": list, "would_organise": result.items.iter().filter(|i| i.action == "move").count()}))
}

// ---- moving ----

pub fn free_name(target: &Path) -> PathBuf {
    let name = name_of(target);
    let (mut n, mut candidate) = (2, target.to_path_buf());
    while taken(&candidate) {
        candidate = target.with_file_name(format!("{} {n}{}", stem(&name), suffix(&name)));
        n += 1;
    }
    candidate
}

/// A Trash on the same disk, so nothing is copied across drives and nothing is deleted for good.
pub fn trash_for(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        // USB drives have no Recycle Bin, so deleting there would be permanent: use a folder instead
        let home = home();
        let base = if same_drive(path, &home) { home } else { path.ancestors().last().unwrap_or(path).to_path_buf() };
        base.join(TRASH_NAME)
    }
    #[cfg(unix)]
    {
        let first = |base: &Path| path.components().nth(base.components().count()).map(|c| base.join(c));
        if let Some(account) = google_drive(path) {
            // moving out of Drive would download the file, so keep the Trash folder inside Drive
            if let Some(top) = first(&account) {
                return top.join(TRASH_NAME);
            }
        }
        if external(path) {
            if let Some(drive) = first(Path::new(VOLUMES)) {
                return drive.join(".Trashes").join(unsafe { libc::getuid() }.to_string());
            }
        }
        home().join(".Trash")
    }
}

/// shutil.move: rename, or copy then remove when a single file has to cross disks.
fn relocate(src: &Path, dst: &Path) -> io::Result<()> {
    let Err(e) = fs::rename(src, dst) else { return Ok(()) };
    let meta = src.symlink_metadata()?;
    if e.kind() != io::ErrorKind::CrossesDevices || !meta.is_file() {
        return Err(e);
    }
    if cloud_only(&meta) {
        return Err(e);
    }
    let mut from = fs::File::open(src)?;
    let mut to = fs::OpenOptions::new().write(true).create_new(true).open(dst)?;
    let copied = io::copy(&mut from, &mut to).and_then(|_| {
        to.set_permissions(meta.permissions())?;
        to.set_times(fs::FileTimes::new().set_modified(meta.modified()?))?;
        to.sync_all()
    });
    if let Err(e) = copied {
        drop(to);
        let _ = fs::remove_file(dst); // only the half-made copy
        return Err(e);
    }
    fs::remove_file(src)
}

fn append(path: &Path, line: &str) -> io::Result<()> {
    fs::OpenOptions::new().append(true).create(true).open(path)?.write_all(line.as_bytes())
}

fn move_into(src: &Path, dst_dir: &Path, journal: &Path, name: &str) -> io::Result<PathBuf> {
    if through_link(dst_dir) {
        return Err(io::Error::other("the folder it would go to is a link"));
    }
    fs::create_dir_all(dst_dir)?;
    let name = if name.is_empty() { name_of(src) } else { name.into() };
    // a change of capitals only is the same file to the disk, so it needs no new number
    let target = dst_dir.join(&name);
    let same = name.to_lowercase() == name_of(src).to_lowercase()
        && name != name_of(src) && src.parent() == Some(dst_dir)
        && (!taken(&target) || same_file::is_same_file(src, &target).unwrap_or(false));
    let dst = if same { target } else { free_name(&target) };
    relocate(src, &dst)?;
    // appended after every file, so Undo still works if a later move fails
    append(journal, &(serde_json::to_string(&[text(src), text(&dst)])? + "\n"))?;
    Ok(dst)
}

fn new_journal() -> Result<PathBuf> {
    let dir = history_dir();
    fs::create_dir_all(&dir)?;
    let ns = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    Ok(dir.join(format!("{}-{ns}.jsonl", Local::now().format("%Y%m%d-%H%M%S"))))
}

fn reason(src: &Path, e: &io::Error) -> String {
    let message = e.to_string();
    let message = message.split(" (os error").next().unwrap_or_default();
    format!("{}: {message}", name_of(src))
}

#[derive(Serialize, Debug)]
pub struct Applied {
    pub moved: usize,
    pub failed: Vec<String>,
    pub freed: u64,
    pub log: String,
}

/// Carry out the plan the user saw. Only ticked files (trash) go to the Trash; skip stays put.
pub fn apply(items: &[Item], trash: &[String], trash_dir: Option<&Path>, skip: &[String]) -> Result<Applied> {
    let journal = new_journal()?;
    let mut done = Applied { moved: 0, failed: vec![], freed: 0, log: String::new() };
    // not on the Desktop: the app keeps its own notes with its own files
    let mut log_dir = config(|c| &c.log_dir, "FileSutra/logs");
    if fs::create_dir_all(&log_dir).is_err() {
        log_dir = home();
    }
    let log_file = log_dir.join(format!("cleanup-log-{}.txt", Local::now().format("%Y%m%d-%H%M%S")));
    let ticked: HashSet<&str> = trash.iter().map(String::as_str).collect();
    let skip: HashSet<&str> = skip.iter().map(String::as_str).collect();
    for it in items {
        let src = Path::new(&it.path);
        let binned = ticked.contains(it.path.as_str()) && it.action != "info";
        if !binned && (it.action != "move" || skip.contains(it.path.as_str())) {
            continue;
        }
        let moved = (|| {
            if is_protected(src, &kept()) {
                return Err(io::Error::other("it is protected now"));
            }
            if it.action == "empty" && !is_empty(src) {
                return Err(io::Error::other("it is no longer empty"));
            }
            if fs::metadata(src).is_ok_and(|m| m.is_file() && m.len() != it.size) {
                return Err(io::Error::other("it changed after the scan"));
            }
            let into = if !binned {
                PathBuf::from(&it.to)
            } else {
                trash_dir.map_or_else(|| trash_for(src), Path::to_path_buf)
            };
            move_into(src, &into, &journal, "")
        })();
        let dst = match moved {
            Ok(dst) => dst,
            Err(e) => {
                done.failed.push(reason(src, &e));
                continue;
            }
        };
        done.moved += 1;
        done.freed += if binned { it.size } else { 0 };
        let kind = if binned { "TRASHED" } else { "MOVED" };
        append(&log_file, &format!("{kind}\t{}\t->\t{}\n", src.display(), dst.display()))?;
    }
    if done.moved > 0 {
        done.log = text(&log_file);
    }
    Ok(done)
}

fn journal_lines(path: &Path) -> Result<Vec<(String, String)>> {
    // a half-written last line must not lose the rest
    Ok(String::from_utf8_lossy(&fs::read(path)?).lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
}

#[derive(Serialize, Debug)]
pub struct Past {
    pub id: String,
    pub count: usize,
    pub folder: String,
    pub when: String,
    #[serde(skip)]
    journal: PathBuf,
}

/// Past sorts that can still be undone, newest first.
pub fn history() -> Result<Vec<Past>> {
    let old = CONFIG.read().unwrap().old_history.clone();
    let mut seen = HashSet::new();
    let mut journals: Vec<(String, String, PathBuf)> = std::iter::once(history_dir()).chain(old)
        .flat_map(|dir| listing(&dir).unwrap_or_default())
        .filter_map(|p| {
            let id = name_of(&p).strip_suffix(".jsonl")?.to_string();
            let order = format!("{:0>24}", id.rsplit('-').next().unwrap_or_default());
            seen.insert(id.clone()).then_some((order, id, p))
        })
        .collect();
    journals.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out = vec![];
    for (_, id, path) in journals {
        let moves = journal_lines(&path)?;
        let Some((first, _)) = moves.first() else { continue };
        let mut parts = id.split('-');
        let (day, clock) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
        let cut = |s: &str, a: usize, b: usize| s.get(a..b.min(s.len())).unwrap_or_default().to_string();
        let when = format!("{}-{}-{} {}:{}", cut(day, 0, 4), cut(day, 4, 6), cut(day, 6, day.len()), cut(clock, 0, 2), cut(clock, 2, 4));
        let folder = Path::new(first).parent().map(text).unwrap_or_default();
        out.push(Past { count: moves.len(), folder, when, id, journal: path.clone() });
    }
    Ok(out)
}

#[derive(Serialize, Debug)]
pub struct Undone {
    pub restored: usize,
    pub left: usize,
}

/// Put one sort back: the one named, or the newest.
pub fn undo(entry: &str) -> Result<Undone> {
    let past = history()?;
    let found = if entry.is_empty() { past.first() } else { past.iter().find(|p| p.id == entry) };
    let Some(found) = found else { return fail("Nothing to undo.") };
    let journal = &found.journal;
    let log = journal_lines(journal)?;
    let (mut left, mut gone) = (vec![], 0);
    for (src, dst) in log.iter().rev() {
        if !taken(Path::new(dst)) {
            // the folder is still there, so the file itself was removed (say, the Trash was emptied)
            if Path::new(dst).parent().is_some_and(Path::is_dir) {
                gone += 1; // nothing left to put back
            } else {
                left.push((src, dst)); // a renamed folder or unplugged drive: try again later
            }
            continue;
        }
        let back = || -> io::Result<()> {
            let src = Path::new(src);
            let itself = Path::new(dst).parent() == src.parent() && same_file::is_same_file(src, dst).unwrap_or(false);
            if taken(src) && !itself {
                return Err(io::Error::other("a new file has that name"));
            }
            if let Some(parent) = src.parent() {
                fs::create_dir_all(parent)?;
            }
            relocate(Path::new(dst), src)
        };
        if back().is_err() {
            left.push((src, dst));
        }
    }
    for (_, dst) in &log {
        // only our own type folders, never the Trash
        if let Some(parent) = Path::new(dst).parent() {
            if ours(&name_of(parent)) {
                let _ = fs::remove_dir(parent); // succeeds only when empty
            }
        }
    }
    if left.is_empty() {
        fs::remove_file(journal)?;
    } else {
        let mut body = String::new();
        for m in left.iter().rev() {
            body += &(serde_json::to_string(m)? + "\n");
        }
        fs::write(journal, body)?;
    }
    Ok(Undone { restored: log.len() - left.len() - gone, left: left.len() + gone })
}

// ---- protected ----

pub fn protected() -> Vec<String> {
    match fs::read_to_string(protected_file()) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => vec![],
        // unreadable or damaged: we cannot know what to leave alone, so leave everything
        read => read.ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| {
            let mut all = vec![text(&resolve(&home())), VOLUMES.to_string()];
            all.extend(drives().iter().map(|d| text(d)));
            all
        }),
    }
}

fn is_protected(path: &Path, keep: &[PathBuf]) -> bool {
    keep.iter().any(|k| within(path, k))
}

pub fn set_protected(paths: &[String]) -> Result<Vec<String>> {
    let mut clean = vec![];
    for raw in paths.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        let path = resolve(&expand(raw));
        if !path.exists() {
            return fail(format!("That does not exist: {}", path.display()));
        }
        clean.push(text(&path));
    }
    clean.sort();
    clean.dedup();
    let file = protected_file();
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let new = file.with_extension("new");
    fs::write(&new, serde_json::to_string(&clean)?)?;
    fs::rename(new, file)?;
    Ok(protected())
}

// ---- better names ----

/// IMG_20240101_1234 and friends: the last number, when a camera made the name.
fn camera_number(stem: &str) -> Option<&str> {
    let low = stem.to_ascii_lowercase();
    ["img", "vid", "dsc", "dscn", "mvi", "pxl"].iter().filter(|p| low.starts_with(**p)).find_map(|p| {
        let rest = &stem[p.len()..];
        let rest = rest.strip_prefix(['-', '_', ' ']).unwrap_or(rest);
        if !rest.bytes().all(|b| b.is_ascii_digit() || b == b'_') {
            return None;
        }
        let number = &rest[rest.rfind('_').map_or(0, |i| i + 1)..];
        (number.len() >= 3).then_some(number)
    })
}

fn screen_name(stem: &str) -> bool {
    let low = stem.to_lowercase();
    ["screenshot", "screen shot", "whatsapp image", "whatsapp video"].iter().any(|p| {
        low.strip_prefix(p).is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    })
}

/// Drops one trailing "(2)" or " copy 3".
fn drop_copy_mark(s: &str) -> Option<&str> {
    let digit = |c: char| c.is_ascii_digit();
    if let Some(inner) = s.strip_suffix(')') {
        let before = inner.trim_end_matches(digit);
        // "(2)" is a copy mark, "(2024)" is a year
        if before.len() < inner.len() && inner.len() - before.len() <= 2 {
            return before.strip_suffix('(').map(str::trim_end);
        }
    }
    let numberless = s.trim_end_matches(digit);
    let t = if numberless.len() < s.len() { numberless.trim_end() } else { s };
    let cut = t.len().checked_sub(4)?;
    if !t.get(cut..)?.eq_ignore_ascii_case("copy") || !t[..cut].ends_with(char::is_whitespace) {
        return None;
    }
    Some(t[..cut].trim_end())
}

fn tidied(mut stem: &str) -> String {
    while let Some(shorter) = drop_copy_mark(stem) {
        stem = shorter;
    }
    let mut out = String::new();
    let mut space = false;
    let spaced = stem.replace("%20", "\u{0}");
    for c in spaced.chars() {
        if c.is_whitespace() || c == '_' {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(if c == '\u{0}' { ' ' } else { c });
            space = false;
        }
    }
    out.trim_matches([' ', '-', '.']).to_string()
}

/// A cleaner name worked out from the old one and the file's date, or "" to leave it alone.
fn better_name(path: &Path, modified: SystemTime) -> String {
    let cat = category(path);
    if !one_of(RENAMABLE, cat) {
        return String::new();
    }
    let name = name_of(path);
    let old = stem(&name);
    let when: DateTime<Local> = modified.into();
    let day = when.format("%Y-%m-%d");
    let new_stem = if let Some(number) = camera_number(old) {
        format!("{day} {} {number}", if cat == "Videos" { "Video" } else { "Photo" })
    } else if screen_name(old) {
        let kind = if old.to_lowercase().starts_with("screen") { "Screenshot" } else { "WhatsApp" };
        format!("{day} {kind} {}", when.format("%H.%M"))
    } else {
        tidied(old)
    };
    let new = format!("{new_stem}{}", suffix(&name).to_lowercase());
    if !new_stem.is_empty() && new != name { new } else { String::new() }
}

#[derive(Serialize, Clone, Debug)]
pub struct Suggestion {
    pub path: String,
    pub name: String,
    pub new: String,
}

/// Rename suggestions for Downloads and Desktop and the type folders inside them.
pub fn names(only: Option<&Path>) -> Result<Vec<Suggestion>> {
    let roots = only.map_or_else(tidy_folders, |p| vec![p.to_path_buf()]);
    let keep = kept();
    let mut out = vec![];
    let types: Vec<&str> = CATEGORIES.iter().map(|c| c.0).chain(EXTRA).collect();
    for root in roots {
        let folders = std::iter::once(root.clone()).chain(types.iter().map(|n| root.join(n)).filter(|p| p.is_dir() && !is_link(p)));
        for folder in folders {
            let found = listing(&folder)?;
            // renaming media that a project file links to would break the project
            if found.iter().any(|p| one_of(PROJECT_EXTS, &ext_of(p))) || entries(&folder).is_some_and(|all| is_project(&all)) || is_protected(&folder, &keep) {
                continue;
            }
            for p in &found {
                // renaming one of a pair would part them
                if found.iter().any(|o| goes_with(p, o) || goes_with(o, p)) {
                    continue;
                }
                let p = p.clone();
                let name = name_of(&p);
                if p.to_str().is_none() || name.starts_with('.') || is_protected(&p, &keep) {
                    continue;
                }
                let Ok(meta) = p.symlink_metadata() else { continue };
                if !meta.is_file() {
                    continue;
                }
                let new = better_name(&p, meta.modified()?);
                if !new.is_empty() {
                    out.push(Suggestion { path: text(&p), name, new });
                }
            }
        }
    }
    Ok(out)
}

#[derive(Serialize, Debug)]
pub struct Renamed {
    pub renamed: usize,
    pub failed: Vec<String>,
}

/// Rename the ticked files, in the history like any other step, so Undo works.
pub fn rename(suggestions: &[Suggestion], chosen: &[String]) -> Result<Renamed> {
    let journal = new_journal()?;
    let chosen: HashSet<&str> = chosen.iter().map(String::as_str).collect();
    let mut done = Renamed { renamed: 0, failed: vec![] };
    for s in suggestions.iter().filter(|s| chosen.contains(s.path.as_str())) {
        let src = Path::new(&s.path);
        if is_protected(src, &kept()) {
            done.failed.push(format!("{}: it is protected now", s.name));
            continue;
        }
        match move_into(src, src.parent().unwrap_or(src), &journal, &s.new) {
            Ok(_) => done.renamed += 1,
            Err(e) => done.failed.push(reason(src, &e)),
        }
    }
    Ok(done)
}

#[cfg(test)]
mod smart_tests {
    use super::*;

    #[test]
    fn look_alike_photos() {
        assert_eq!(alike(&[0b1111, u64::MAX, 0b0111]), vec![vec![0, 2]]);
        let file = std::env::temp_dir().join(format!("sutra-mark-{}.png", std::process::id()));
        image::GrayImage::from_fn(90, 80, |x, _| image::Luma([(x * 2) as u8])).save(&file).unwrap();
        assert_eq!(fingerprint(&file), Some(0), "each dot darker than the next");
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn names_that_decide_a_folder() {
        assert_eq!(film_folder("Dark.S01E02.1080p.mkv", 1, "Films"), Path::new("Series").join("Dark").join("Season 1"));
        assert_eq!(film_folder("Carrie_(2026)_S01_Hindi_1080p_Web-DL.mkv", 1, "Films"), Path::new("Series").join("Carrie 2026").join("Season 1"));
        assert_eq!(film_folder("Galaxy S24 test.mp4", 1, "Films"), PathBuf::new());
        assert_eq!(film_folder("Dark Season 2 Episode 3.mkv", 1, "Films"), Path::new("Series").join("Dark").join("Season 2"));
        let day = |d| NaiveDate::from_ymd_opt(2026, 10, d).unwrap();
        let mut trip = vec![day(12); 4];
        trip.extend([day(13), day(25)]);
        let got = events(&trip);
        assert_eq!(got[0], Path::new("2026").join("2026-10-12 to 10-13"));
        assert_eq!(got[5], Path::new("2026").join("10 October"));
        assert_eq!(film_folder("Inception.2010.1080p.BluRay.mp4", 900_000_000, "Films"), PathBuf::from("Films"));
        assert_eq!(film_folder("clip 1920x1080.mp4", 1, "Films"), PathBuf::new());
        assert_eq!(film_folder("Third wave explained (2021) 480p.mp4", 40_000_000, "Films"), PathBuf::new());
        assert_eq!(film_folder("tz-reel-9x16-39s.mp4", 1, "Films"), PathBuf::new());
        assert_eq!(film_folder("IMG_4411.mov", 900_000_000, "Films"), PathBuf::new());
        assert_eq!(paper_group("Rishav_CV.pdf"), Some("Resumes"));
        assert_eq!(paper_group("aadhaar-card.jpg"), Some("IDs and Certificates"));
        assert_eq!(paper_group("Clean Code 2nd Edition.pdf"), Some("Books"));
        assert_eq!(paper_group("electricity bill march.pdf"), Some("Invoices"));
        assert_eq!(paper_group("license.txt"), None);
        assert_eq!(paper_group("Bill Gates biography.pdf"), None);
        assert_eq!(paper_group("notes.pdf"), None);
    }
}
