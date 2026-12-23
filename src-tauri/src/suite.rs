//! Hand-off between Nitride apps (tinytools INTEGRATION.md). Verbatim in every app: change it in
//! `template/` and run `sync-suite.sh`, never in an app. No Tauri types; std + serde only.
//!
//! Each app announces itself in `<config dir>/nitride/apps/<id>.json`. The Send to menu is built
//! from those manifests, the default install paths, and the built-in catalogue below.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Manifest format version.
pub const VERSION: u32 = 1;
/// Above this many characters of paths, the selection goes in a `--list` file.
pub const MAX_ARGS_LEN: usize = 8000;

/// What a tool accepts. `ext` holds lowercase extensions; `"*"` means any file.
#[derive(Debug, Clone, Copy)]
pub struct Kinds {
    pub ext: &'static [&'static str],
    pub folders: bool,
    pub urls: bool,
    /// Exactly one item (Disk, Search, Sort take one folder).
    pub single: bool,
}

/// One action. `ext` narrows the files it applies to; empty means everything the tool accepts.
#[derive(Debug, Clone, Copy)]
pub struct ActionDef {
    pub id: &'static str,
    pub label: &'static str,
    pub ext: &'static [&'static str],
}

/// A tool as compiled in: the catalogue, and each app's own identity (`app.rs`).
#[derive(Debug, Clone, Copy)]
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub accepts: Kinds,
    pub actions: &'static [ActionDef],
    /// The repo is public: offer "Get …" when not installed.
    pub public: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Accepts {
    pub ext: Vec<String>,
    pub folders: bool,
    pub urls: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub single: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ext: Vec<String>,
}

/// `<apps dir>/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub v: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub exe: PathBuf,
    #[serde(default)]
    pub accepts: Accepts,
    #[serde(default)]
    pub actions: Vec<Action>,
}

fn is_false(b: &bool) -> bool {
    !b
}

fn strings(s: &[&str]) -> Vec<String> {
    s.iter().map(|e| e.to_string()).collect()
}

impl Tool {
    pub fn manifest(&self, version: &str, exe: PathBuf) -> Manifest {
        let a = self.accepts;
        Manifest {
            v: VERSION,
            id: self.id.into(),
            name: self.name.into(),
            version: version.into(),
            exe,
            accepts: Accepts { ext: strings(a.ext), folders: a.folders, urls: a.urls, single: a.single },
            actions: self.actions.iter().map(|x| Action { id: x.id.into(), label: x.label.into(), ext: strings(x.ext) }).collect(),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Catalogue

const VIDEO: &[&str] = &["mp4", "mkv", "mov", "webm", "avi", "m4v", "ts", "mts", "m2ts", "wmv", "flv", "mpg", "mpeg", "3gp", "ogv"];
const AV: &[&str] = &[
    "mp4", "mkv", "mov", "webm", "avi", "m4v", "ts", "mts", "m2ts", "wmv", "flv", "mpg", "mpeg", "3gp", "ogv", "mp3", "m4a", "aac", "wav", "flac", "ogg", "opus", "wma", "aiff", "aif",
];
const IMAGE: &[&str] = &["jpg", "jpeg", "png", "webp", "avif", "gif", "bmp", "tif", "tiff", "heic", "heif"];
const PDF_IN: &[&str] = &["pdf", "jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp", "gif"];
const PDF_IMAGES: &[&str] = &["jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp", "gif"];
const SUMS: &[&str] = &["sha256", "sha512", "sha1", "md5", "b3", "blake3", "sfv", "sums"];
const ANY: &[&str] = &["*"];
const NONE: &[&str] = &[];

const fn kinds(ext: &'static [&'static str], folders: bool, urls: bool, single: bool) -> Kinds {
    Kinds { ext, folders, urls, single }
}
const fn act(id: &'static str, label: &'static str, ext: &'static [&'static str]) -> ActionDef {
    ActionDef { id, label, ext }
}

/// Every Nitride tool. Ids and names from REPOS.md, kinds and actions from INTEGRATION.md.
pub const CATALOGUE: &[Tool] = &[
    Tool { id: "clip", name: "Nitride Clip", accepts: kinds(VIDEO, false, false, false), actions: &[act("open", "Open in Clip", NONE)], public: true },
    Tool {
        id: "convert",
        name: "Nitride Convert",
        accepts: kinds(AV, false, false, false),
        actions: &[act("open", "Open in Convert", NONE), act("to-gif", "Make GIF", VIDEO), act("extract-audio", "Extract audio", VIDEO)],
        public: false,
    },
    Tool {
        id: "images",
        name: "Nitride Images",
        accepts: kinds(IMAGE, true, false, false),
        actions: &[act("open", "Open in Images", NONE), act("compress", "Compress in Images", NONE)],
        public: false,
    },
    Tool {
        id: "pdf",
        name: "Nitride PDF",
        accepts: kinds(PDF_IN, false, false, false),
        actions: &[act("open", "Open in PDF", &["pdf"]), act("to-pdf", "Images to PDF", PDF_IMAGES), act("merge", "Merge PDFs", &["pdf"])],
        public: false,
    },
    Tool { id: "rename", name: "Nitride Rename", accepts: kinds(ANY, true, false, false), actions: &[act("open", "Rename", NONE)], public: false },
    Tool {
        id: "hash",
        name: "Nitride Hash",
        accepts: kinds(ANY, false, false, false),
        actions: &[act("open", "Hash", NONE), act("verify", "Verify checksums", SUMS)],
        public: false,
    },
    Tool {
        id: "encrypt",
        name: "Nitride Encrypt",
        accepts: kinds(ANY, true, false, false),
        actions: &[act("encrypt", "Encrypt", NONE), act("decrypt", "Decrypt", &["age"])],
        public: false,
    },
    Tool { id: "send", name: "Nitride Send", accepts: kinds(ANY, true, false, false), actions: &[act("send", "Send to phone", NONE)], public: false },
    Tool { id: "disk", name: "Nitride Disk", accepts: kinds(NONE, true, false, true), actions: &[act("scan", "Scan in Disk", NONE)], public: false },
    Tool { id: "search", name: "Nitride Search", accepts: kinds(NONE, true, false, true), actions: &[act("search", "Search in folder", NONE)], public: false },
    Tool { id: "sort", name: "Nitride Sort", accepts: kinds(NONE, true, false, true), actions: &[act("open", "Sort folder", NONE)], public: false },
    Tool { id: "media", name: "Nitride Media", accepts: kinds(NONE, false, true, false), actions: &[act("download", "Download in Media", NONE)], public: false },
    Tool {
        id: "downloads",
        name: "Nitride Downloads",
        accepts: kinds(NONE, false, true, false),
        actions: &[act("download", "Download in Downloads", NONE)],
        public: false,
    },
    Tool { id: "ports", name: "Nitride Ports", accepts: kinds(NONE, false, false, false), actions: &[], public: false },
];

pub fn releases_url(id: &str) -> String {
    format!("https://github.com/nitride-tools/{id}/releases/latest")
}

/// The releases page of a public catalogue tool; `None` for anything else.
pub fn get_url(id: &str) -> Option<String> {
    CATALOGUE.iter().find(|t| t.id == id && t.public).map(|t| releases_url(t.id))
}

// ---------------------------------------------------------------------------------------------
// Manifests

/// The per-user config dir (`%APPDATA%`, `~/Library/Application Support`, `$XDG_CONFIG_HOME`).
fn config_dir(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let abs = |v: OsString| Some(PathBuf::from(v)).filter(|p| p.is_absolute());
    if cfg!(windows) {
        env("APPDATA").and_then(abs)
    } else if cfg!(target_os = "macos") {
        env("HOME").and_then(abs).map(|h| h.join("Library").join("Application Support"))
    } else {
        env("XDG_CONFIG_HOME").and_then(abs).or_else(|| env("HOME").and_then(abs).map(|h| h.join(".config")))
    }
}

/// `<config dir>/nitride/apps`, or `$NITRIDE_APPS_DIR` (tests, screenshots).
pub fn apps_dir() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    env("NITRIDE_APPS_DIR").map(PathBuf::from).or_else(|| config_dir(&env).map(|c| c.join("nitride").join("apps")))
}

/// This executable, or `$APPIMAGE` when running from an AppImage (the real path is a temporary mount).
pub fn own_exe() -> Option<PathBuf> {
    if cfg!(target_os = "linux") {
        if let Some(a) = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_file()) {
            return Some(a);
        }
    }
    std::env::current_exe().ok()
}

/// Writes `<dir>/<id>.json` unless it already holds exactly this. Returns whether it wrote.
pub fn write_manifest(dir: &Path, m: &Manifest) -> std::io::Result<bool> {
    let file = dir.join(format!("{}.json", m.id));
    let json = serde_json::to_string_pretty(m).map_err(std::io::Error::other)?;
    if std::fs::read_to_string(&file).is_ok_and(|old| old == json) {
        return Ok(false);
    }
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{}.{}.tmp", m.id, std::process::id()));
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &file)?;
    Ok(true)
}

/// Announces this app. Called once at startup, off the main thread. A debug build only does so in
/// `$NITRIDE_APPS_DIR`, or other apps would open it instead of the installed copy.
pub fn announce(me: &Tool, version: &str) -> std::io::Result<bool> {
    if cfg!(debug_assertions) && std::env::var_os("NITRIDE_APPS_DIR").is_none() {
        return Ok(false);
    }
    let dir = apps_dir().ok_or_else(|| std::io::Error::other("no config dir"))?;
    let exe = own_exe().ok_or_else(|| std::io::Error::other("no executable path"))?;
    write_manifest(&dir, &me.manifest(version, exe))
}

/// Every readable manifest in `dir` that is named after its id and whose executable still exists.
pub fn read_manifests(dir: &Path) -> Vec<Manifest> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<Manifest> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| {
            let m = serde_json::from_str::<Manifest>(&std::fs::read_to_string(&p).ok()?).ok()?;
            (p.file_stem()? == m.id.as_str()).then_some(m)
        })
        .filter(|m| m.v >= 1 && !m.id.is_empty() && m.exe.is_absolute() && m.exe.is_file())
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out.dedup_by(|a, b| a.id == b.id);
    out
}

// ---------------------------------------------------------------------------------------------
// Probing default install paths (installed but never started)

fn exe_name(id: &str) -> String {
    format!("nitride-{id}{}", std::env::consts::EXE_SUFFIX)
}

/// Where an installer puts the tool, most likely first. Plus `nitride-<id>` on `PATH`.
pub fn default_paths(id: &str, name: &str, env: &dyn Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let exe = exe_name(id);
    let mut out = Vec::new();
    if cfg!(windows) {
        for var in ["LOCALAPPDATA", "ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = env(var).map(PathBuf::from) {
                out.push(base.join(name).join(&exe));
                if var == "LOCALAPPDATA" {
                    out.push(base.join("Programs").join(name).join(&exe));
                }
            }
        }
    } else if cfg!(target_os = "macos") {
        let bundle = |root: PathBuf| root.join(format!("{name}.app")).join("Contents").join("MacOS").join(&exe);
        out.push(bundle(PathBuf::from("/Applications")));
        if let Some(h) = env("HOME") {
            out.push(bundle(PathBuf::from(h).join("Applications")));
        }
    }
    if let Some(path) = env("PATH") {
        out.extend(std::env::split_paths(&path).filter(|d| d.is_absolute()).map(|d| d.join(&exe)));
    }
    out
}

pub fn probe(id: &str, name: &str, env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    default_paths(id, name, env).into_iter().find(|p| p.is_file())
}

// ---------------------------------------------------------------------------------------------
// Matching a selection

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Url,
    Folder,
    /// Lowercase extension, empty when there is none.
    File(String),
}

pub fn is_url(s: &str) -> bool {
    let l = s.get(..8).unwrap_or(s).to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

pub fn classify(s: &str) -> Item {
    if is_url(s) {
        return Item::Url;
    }
    let p = Path::new(s);
    if p.is_dir() {
        return Item::Folder;
    }
    Item::File(p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default())
}

fn ext_ok(list: &[String], ext: &str) -> bool {
    list.iter().any(|e| e == "*" || e.eq_ignore_ascii_case(ext))
}

/// Actions of `m` that take every item of the selection.
pub fn matching_actions(m: &Manifest, items: &[Item]) -> Vec<Action> {
    let a = &m.accepts;
    if items.is_empty() || (a.single && items.len() != 1) {
        return Vec::new();
    }
    let tool_ok = items.iter().all(|i| match i {
        Item::Url => a.urls,
        Item::Folder => a.folders,
        Item::File(e) => ext_ok(&a.ext, e),
    });
    if !tool_ok {
        return Vec::new();
    }
    m.actions
        .iter()
        .filter(|x| x.ext.is_empty() || items.iter().all(|i| matches!(i, Item::File(e) if ext_ok(&x.ext, e))))
        .map(|x| Action { ext: Vec::new(), ..x.clone() })
        .collect()
}

/// One row source for the Send to menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub id: String,
    pub name: String,
    pub installed: bool,
    pub actions: Vec<Action>,
    /// Releases page (used for tools that are not installed).
    pub url: String,
    #[serde(skip)]
    pub exe: Option<PathBuf>,
}

/// Installed tools (from manifests, else default paths) that take the whole selection, sorted by
/// name; then public catalogue tools that would take it but are not installed. Never `me`.
pub fn targets(me: &str, selection: &[Item], manifests: &[Manifest], probe: &dyn Fn(&Tool) -> Option<PathBuf>) -> Vec<Target> {
    let mut installed = Vec::new();
    let mut seen: HashSet<&str> = HashSet::from([me]);
    for m in manifests {
        if !seen.insert(&m.id) {
            continue;
        }
        let actions = matching_actions(m, selection);
        if !actions.is_empty() {
            installed.push(Target { id: m.id.clone(), name: m.name.clone(), installed: true, actions, url: releases_url(&m.id), exe: Some(m.exe.clone()) });
        }
    }
    let mut get = Vec::new();
    for t in CATALOGUE.iter().filter(|t| !seen.contains(t.id)) {
        let m = t.manifest("", PathBuf::new());
        let actions = matching_actions(&m, selection);
        if actions.is_empty() {
            continue;
        }
        if let Some(exe) = probe(t) {
            installed.push(Target { id: m.id, name: m.name, installed: true, actions, url: releases_url(t.id), exe: Some(exe) });
        } else if t.public {
            get.push(Target { id: m.id, name: m.name, installed: false, actions: Vec::new(), url: releases_url(t.id), exe: None });
        }
    }
    installed.sort_by(|a, b| a.name.cmp(&b.name));
    get.sort_by(|a, b| a.name.cmp(&b.name));
    installed.extend(get);
    installed
}

/// `targets` against the real apps dir and default install paths.
pub fn find_targets(me: &str, selection: &[String]) -> Vec<Target> {
    let items: Vec<Item> = selection.iter().map(|s| classify(s)).collect();
    let manifests = apps_dir().map(|d| read_manifests(&d)).unwrap_or_default();
    let env = |k: &str| std::env::var_os(k);
    targets(me, &items, &manifests, &|t| probe(t.id, t.name, &env))
}

// ---------------------------------------------------------------------------------------------
// Launch contract: nitride-<id> [--from=<id>] [--action=<name>] [--list=<file>] [paths or URLs…]

const LIST_PREFIX: &str = "nitride-list-";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Launch {
    pub from: Option<String>,
    pub action: Option<String>,
    /// Absolute paths that exist, and http(s) URLs, in the order given.
    pub paths: Vec<String>,
}

impl Launch {
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }
}

fn resolve(arg: &str, cwd: &Path) -> Option<String> {
    if is_url(arg) {
        return Some(arg.to_string());
    }
    let p = PathBuf::from(arg);
    let p = if p.is_absolute() { p } else { cwd.join(p) };
    p.exists().then(|| p.to_string_lossy().into_owned())
}

/// A selection written by `send_args`, not some file of the user's.
fn is_own_list(file: &Path) -> bool {
    file.starts_with(std::env::temp_dir()) && file.file_name().is_some_and(|n| n.to_string_lossy().starts_with(LIST_PREFIX))
}

/// Parses the arguments after the program name. Relative paths resolve against `cwd`; missing
/// paths and unknown options are dropped; a `--list` file is read, and deleted if
/// `send_args` made it.
pub fn parse_launch(args: impl IntoIterator<Item = String>, cwd: &Path) -> Launch {
    let mut l = Launch::default();
    let mut options = true;
    for a in args {
        if options && a == "--" {
            options = false;
        } else if options && a.starts_with('-') {
            let (k, v) = a.split_once('=').unwrap_or((&a, ""));
            let v = v.trim();
            match k {
                "--from" if !v.is_empty() => l.from = Some(v.to_string()),
                "--action" if !v.is_empty() => l.action = Some(v.to_string()),
                "--list" if !v.is_empty() => {
                    let file = cwd.join(v);
                    if let Ok(text) = std::fs::read_to_string(&file) {
                        l.paths.extend(text.lines().map(str::trim).filter(|s| !s.is_empty()).filter_map(|s| resolve(s, cwd)));
                        if is_own_list(&file) {
                            let _ = std::fs::remove_file(&file);
                        }
                    }
                }
                _ => {}
            }
        } else if let Some(p) = resolve(&a, cwd) {
            l.paths.push(p);
        }
    }
    l
}

/// Arguments for a hand-off. Long selections go in a `--list` file in `list_dir`.
pub fn send_args(from: &str, action: Option<&str>, paths: &[String], list_dir: &Path) -> std::io::Result<Vec<OsString>> {
    let mut args: Vec<OsString> = vec![format!("--from={from}").into()];
    if let Some(a) = action.filter(|a| !a.is_empty()) {
        args.push(format!("--action={a}").into());
    }
    let len: usize = paths.iter().map(|p| p.len() + 3).sum();
    if len > MAX_ARGS_LEN {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let file = list_dir.join(format!("{LIST_PREFIX}{}-{nanos}.txt", std::process::id()));
        std::fs::write(&file, paths.join("\n"))?;
        let mut arg = OsString::from("--list=");
        arg.push(file.as_os_str());
        args.push(arg);
    } else {
        // `--` so a path that starts with '-' is never read as an option.
        args.push("--".into());
        args.extend(paths.iter().map(OsString::from));
    }
    Ok(args)
}

/// Starts `exe` detached with the hand-off arguments. Errors carry the real reason.
pub fn spawn(exe: &Path, args: &[OsString]) -> Result<(), String> {
    let mut cmd = Command::new(exe);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(dir) = exe.parent().filter(|d| d.is_dir()) {
        cmd.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
        // Ours, not the target's: it would announce itself with this path.
        cmd.env_remove("APPIMAGE").env_remove("APPDIR");
    }
    let mut child = cmd.spawn().map_err(|e| format!("{}: {e}", exe.display()))?;
    // Reap it when it exits so no zombie is left behind.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Hands `paths` to tool `id` with `action`. Looks the tool up again; never trusts a path from the UI.
pub fn send(me: &str, id: &str, action: Option<&str>, paths: &[String]) -> Result<(), String> {
    let target = find_targets(me, paths).into_iter().find(|t| t.id == id && t.installed).ok_or_else(|| format!("{id}: not installed"))?;
    if let Some(a) = action {
        if !target.actions.iter().any(|x| x.id == a) {
            return Err(format!("{}: cannot {a} these items", target.name));
        }
    }
    let exe = target.exe.ok_or_else(|| format!("{id}: not installed"))?;
    let args = send_args(me, action, paths, &std::env::temp_dir()).map_err(|e| e.to_string())?;
    spawn(&exe, &args)
}

// ---------------------------------------------------------------------------------------------
// Migration from older app identifiers

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_tree(&e.path(), &target)?;
        } else {
            std::fs::copy(e.path(), target)?;
        }
    }
    Ok(())
}

/// First run under a new identifier: copy the first existing sibling dir named after an old
/// identifier (newest first) into `dir`. Does nothing once `dir` exists. Use for the config and
/// data dirs.
pub fn migrate_dir(dir: &Path, old_identifiers: &[&str]) -> Option<PathBuf> {
    if dir.exists() {
        return None;
    }
    let root = dir.parent()?;
    let old = old_identifiers.iter().map(|id| root.join(id)).find(|o| o.is_dir())?;
    match copy_tree(&old, dir) {
        Ok(()) => Some(old),
        Err(_) => {
            let _ = std::fs::remove_dir_all(dir);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn temp_dir(name: &str) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("nitride-suite-test-{name}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn touch(p: &Path) -> String {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "x").unwrap();
        p.to_string_lossy().into_owned()
    }

    fn tool(id: &str) -> &'static Tool {
        CATALOGUE.iter().find(|t| t.id == id).unwrap()
    }

    fn manifest(id: &str, exe: &Path) -> Manifest {
        tool(id).manifest("1.0.0", exe.to_path_buf())
    }

    fn ids(t: &[Target]) -> Vec<(&str, bool)> {
        t.iter().map(|t| (t.id.as_str(), t.installed)).collect()
    }

    fn file(e: &str) -> Item {
        Item::File(e.into())
    }

    #[test]
    fn catalogue_is_complete_and_only_clip_is_public() {
        let ids: Vec<&str> = CATALOGUE.iter().map(|t| t.id).collect();
        assert_eq!(ids, ["clip", "convert", "images", "pdf", "rename", "hash", "encrypt", "send", "disk", "search", "sort", "media", "downloads", "ports"]);
        assert!(CATALOGUE.iter().all(|t| t.name == format!("Nitride {}", t.name.trim_start_matches("Nitride "))));
        assert_eq!(CATALOGUE.iter().filter(|t| t.public).map(|t| t.id).collect::<Vec<_>>(), ["clip"]);
        assert!(CATALOGUE.iter().all(|t| t.accepts.ext.iter().all(|e| *e == e.to_lowercase())));
        assert_eq!(get_url("clip").as_deref(), Some("https://github.com/nitride-tools/clip/releases/latest"));
        assert_eq!(get_url("pdf"), None);
        assert_eq!(get_url("../x"), None);
    }

    #[test]
    fn manifest_written_only_when_changed() {
        let dir = temp_dir("write").join("nitride").join("apps");
        let m = manifest("clip", Path::new("/opt/clip/nitride-clip"));
        assert!(write_manifest(&dir, &m).unwrap());
        assert!(!write_manifest(&dir, &m).unwrap());
        let text = std::fs::read_to_string(dir.join("clip.json")).unwrap();
        assert!(text.contains("\"v\": 1") && text.contains("\"Open in Clip\""));
        assert!(!text.contains("single"), "false flags stay out of the file");
        let m2 = Manifest { version: "1.0.1".into(), ..m };
        assert!(write_manifest(&dir, &m2).unwrap());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no temp files left");
    }

    #[test]
    fn reads_manifests_with_existing_exe_only() {
        let root = temp_dir("read");
        let dir = root.join("apps");
        let clip = root.join("bin").join("nitride-clip");
        touch(&clip);
        write_manifest(&dir, &manifest("clip", &clip)).unwrap();
        write_manifest(&dir, &manifest("pdf", &root.join("gone"))).unwrap();
        std::fs::write(dir.join("broken.json"), "{").unwrap();
        std::fs::copy(dir.join("clip.json"), dir.join("hash.json")).unwrap(); // not named after its id
        std::fs::write(dir.join("notes.txt"), "{}").unwrap();
        // A tool that shipped after this app: unknown to the catalogue, still read.
        std::fs::write(
            dir.join("gallery.json"),
            format!(r#"{{"v":1,"id":"gallery","name":"Nitride Gallery","version":"0.1.0","exe":{},"accepts":{{"ext":["zip"]}},"actions":[{{"id":"open","label":"Open in Gallery"}}],"extra":true}}"#, serde_json::to_string(&clip).unwrap()),
        )
        .unwrap();
        let ms = read_manifests(&dir);
        assert_eq!(ms.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["clip", "gallery"]);
        assert_eq!(ms[0], manifest("clip", &clip));
        assert!(read_manifests(&root.join("missing")).is_empty());
    }

    #[test]
    fn classifies_items() {
        let d = temp_dir("classify");
        assert_eq!(classify("https://example.com/a.mp4"), Item::Url);
        assert_eq!(classify("HTTP://x"), Item::Url);
        assert_eq!(classify(&d.to_string_lossy()), Item::Folder);
        assert_eq!(classify("/x/Night pass.MKV"), file("mkv"));
        assert_eq!(classify("/x/README"), file(""));
    }

    #[test]
    fn matching_rules() {
        let exe = Path::new("/x");
        let clip = manifest("clip", exe);
        assert_eq!(matching_actions(&clip, &[file("mp4"), file("mkv")]).len(), 1);
        assert!(matching_actions(&clip, &[file("mp4"), file("pdf")]).is_empty(), "all items must match");
        assert!(matching_actions(&clip, &[]).is_empty());
        assert!(matching_actions(&clip, &[Item::Folder]).is_empty());

        let pdf = manifest("pdf", exe);
        let a = |items: &[Item]| matching_actions(&pdf, items).into_iter().map(|a| a.id).collect::<Vec<_>>();
        assert_eq!(a(&[file("pdf"), file("pdf")]), ["open", "merge"]);
        assert_eq!(a(&[file("png"), file("jpg")]), ["to-pdf"]);
        assert!(a(&[file("pdf"), file("png")]).is_empty());

        let disk = manifest("disk", exe);
        assert_eq!(matching_actions(&disk, &[Item::Folder]).len(), 1);
        assert!(matching_actions(&disk, &[Item::Folder, Item::Folder]).is_empty(), "one folder only");
        assert!(matching_actions(&disk, &[file("txt")]).is_empty());

        let hash = manifest("hash", exe);
        assert_eq!(matching_actions(&hash, &[file("")]).len(), 1, "any file, even without extension");
        assert_eq!(matching_actions(&hash, &[file("sha256")]).len(), 2);
        assert!(matching_actions(&hash, &[Item::Url]).is_empty());

        let media = manifest("media", exe);
        assert_eq!(matching_actions(&media, &[Item::Url]).len(), 1);
        assert!(matching_actions(&manifest("ports", exe), &[file("txt")]).is_empty());
        assert!(matching_actions(&manifest("encrypt", exe), &[Item::Folder])[0].ext.is_empty(), "ext filter not sent to the UI");
    }

    #[test]
    fn targets_installed_first_then_public_gets() {
        let none = |_: &Tool| None;
        let exe = Path::new("/x");
        // Nothing installed: only public tools are offered.
        assert_eq!(ids(&targets("hash", &[file("mp4")], &[], &none)), [("clip", false)]);
        assert!(targets("hash", &[file("pdf")], &[], &none).is_empty(), "private repos are never offered");
        // Never offers itself.
        assert!(targets("clip", &[file("mp4")], &[], &none).is_empty());
        let ms = [manifest("rename", exe), manifest("convert", exe), manifest("hash", exe)];
        let t = targets("hash", &[file("mp4")], &ms, &none);
        assert_eq!(ids(&t), [("convert", true), ("rename", true), ("clip", false)]);
        assert_eq!(t[0].actions.iter().map(|a| a.label.as_str()).collect::<Vec<_>>(), ["Open in Convert", "Make GIF", "Extract audio"]);
        assert_eq!(t[2].url, "https://github.com/nitride-tools/clip/releases/latest");
        assert!(t[2].actions.is_empty() && t[2].exe.is_none());
        // Installed but never started: found on a default path.
        let probed = |t: &Tool| (t.id == "clip").then(|| PathBuf::from("/opt/nitride-clip"));
        let t = targets("hash", &[file("mp4")], &[], &probed);
        assert_eq!(ids(&t), [("clip", true)]);
        assert_eq!(t[0].exe.as_deref(), Some(Path::new("/opt/nitride-clip")));
        // A manifest wins over the catalogue.
        let custom = Manifest { name: "Nitride Clip".into(), actions: vec![Action { id: "open".into(), label: "Play".into(), ext: vec![] }], ..manifest("clip", exe) };
        assert_eq!(targets("hash", &[file("mkv")], &[custom], &none)[0].actions[0].label, "Play");
    }

    #[test]
    fn probes_path_and_default_locations() {
        let root = temp_dir("probe");
        let bin = root.join("bin");
        let exe = bin.join(exe_name("pdf"));
        let path = std::env::join_paths([root.join("empty"), bin.clone()]).unwrap();
        let env = |k: &str| (k == "PATH").then(|| path.clone());
        assert_eq!(probe("pdf", "Nitride PDF", &env), None);
        touch(&exe);
        assert_eq!(probe("pdf", "Nitride PDF", &env), Some(exe));
        let paths = default_paths("pdf", "Nitride PDF", &|k: &str| match k {
            "LOCALAPPDATA" => Some("C:\\Users\\u\\AppData\\Local".into()),
            "HOME" => Some("/Users/u".into()),
            _ => None,
        });
        if cfg!(windows) {
            assert!(paths[0].ends_with("Nitride PDF\\nitride-pdf.exe"));
        } else if cfg!(target_os = "macos") {
            assert_eq!(paths[0], Path::new("/Applications/Nitride PDF.app/Contents/MacOS/nitride-pdf"));
        } else {
            assert!(paths.is_empty());
        }
    }

    #[test]
    fn config_dir_per_os() {
        let env = |k: &str| match k {
            "APPDATA" => Some(OsString::from(if cfg!(windows) { "C:\\Users\\u\\AppData\\Roaming" } else { "/roaming" })),
            "HOME" => Some("/home/u".into()),
            "XDG_CONFIG_HOME" => Some("relative".into()),
            _ => None,
        };
        let d = config_dir(&env).unwrap();
        if cfg!(windows) {
            assert!(d.ends_with("Roaming"));
        } else if cfg!(target_os = "macos") {
            assert_eq!(d, Path::new("/home/u/Library/Application Support"));
        } else {
            assert_eq!(d, Path::new("/home/u/.config"), "a relative XDG_CONFIG_HOME is ignored");
        }
    }

    #[test]
    fn parses_launch_arguments() {
        let cwd = temp_dir("launch");
        let a = touch(&cwd.join("a clip.mp4"));
        let sub = cwd.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        let args = ["--from=images", "--action=compress", "--unknown", "-psn_0_123", "a clip.mp4", "missing.mp4", "sub", "https://x.test/v", "--action"];
        let l = parse_launch(args.map(String::from), &cwd);
        assert_eq!(l.from.as_deref(), Some("images"));
        assert_eq!(l.action.as_deref(), Some("compress"), "an empty --action does not clear it");
        assert_eq!(l.paths, [a.clone(), sub.to_string_lossy().into_owned(), "https://x.test/v".into()]);
        // After `--` everything is a path.
        let dash = touch(&cwd.join("-odd.mp4"));
        let l = parse_launch(["--".into(), "-odd.mp4".into()], &cwd);
        assert_eq!(l.paths, [dash]);
        assert!(parse_launch(Vec::<String>::new(), &cwd).is_empty());
    }

    #[test]
    fn only_our_own_list_file_is_deleted() {
        let cwd = temp_dir("list");
        let a = touch(&cwd.join("a.mp4"));
        let b = touch(&cwd.join("b.mp4"));
        std::fs::write(cwd.join("sel.txt"), format!("{a}\r\n\nb.mp4\n/missing\n")).unwrap();
        let l = parse_launch(["--list=sel.txt".into()], &cwd);
        assert_eq!(l.paths, [a, b]);
        assert!(cwd.join("sel.txt").exists(), "the user's file stays");
        let args = send_args("pdf", None, &vec![l.paths[0].clone(); 400], &cwd).unwrap();
        let arg = args[1].to_string_lossy().into_owned();
        assert_eq!(parse_launch([arg.clone()], &cwd).paths.len(), 400);
        assert!(!Path::new(arg.strip_prefix("--list=").unwrap()).exists());
    }

    #[test]
    fn long_selections_use_a_list_file() {
        let dir = temp_dir("args");
        let short = send_args("clip", Some("open"), &["/a b.mp4".into()], &dir).unwrap();
        assert_eq!(short, ["--from=clip", "--action=open", "--", "/a b.mp4"].map(OsString::from));
        let many: Vec<String> = (0..400).map(|i| format!("/videos/some long folder name/clip number {i:04}.mp4")).collect();
        let long = send_args("clip", None, &many, &dir).unwrap();
        assert_eq!(long.len(), 2);
        let list = long[1].to_string_lossy().strip_prefix("--list=").unwrap().to_string();
        assert_eq!(std::fs::read_to_string(&list).unwrap().lines().count(), 400);
    }

    #[test]
    fn migrates_old_dir_once() {
        let root = temp_dir("migrate");
        for (id, body) in [("dev.tinytools.x", "oldest"), ("io.github.haraend.x", "newer")] {
            touch(&root.join(id).join("sub").join("f.json"));
            std::fs::write(root.join(id).join("settings.json"), body).unwrap();
        }
        let new = root.join("io.github.nitride-tools.x");
        assert_eq!(migrate_dir(&new, &["io.github.haraend.x", "dev.tinytools.x"]), Some(root.join("io.github.haraend.x")));
        assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "newer");
        assert!(new.join("sub").join("f.json").is_file());
        std::fs::write(new.join("settings.json"), "mine").unwrap();
        assert_eq!(migrate_dir(&new, &["dev.tinytools.x"]), None);
        assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "mine");
        assert_eq!(migrate_dir(&root.join("fresh"), &["nothing"]), None);
        assert!(!root.join("fresh").exists());
    }

    /// The real thing: a manifest points at a script; `send` spawns it; the script records its
    /// arguments; `parse_launch` on the receiving side gets the selection back.
    #[cfg(unix)]
    #[test]
    fn spawns_target_and_round_trips_selection() {
        use std::os::unix::fs::PermissionsExt;
        let root = temp_dir("spawn");
        let record = root.join("args.txt");
        let script = root.join("nitride-fake");
        std::fs::write(&script, format!("#!/bin/sh\nfor a in \"$@\"; do printf '%s\\n' \"$a\"; done > '{}.part'\nmv '{0}.part' '{0}'\n", record.display())).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let files: Vec<String> = ["Night pass.mkv", "-dash.mp4"].iter().map(|n| touch(&root.join("in").join(n))).collect();

        let wait = || {
            for _ in 0..100 {
                if let Ok(t) = std::fs::read_to_string(&record) {
                    let _ = std::fs::remove_file(&record);
                    return t.lines().map(String::from).collect::<Vec<_>>();
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            panic!("target never ran");
        };

        let args = send_args("pdf", Some("open"), &files, &root).unwrap();
        spawn(&script, &args).unwrap();
        let got = wait();
        assert_eq!(got[..3], ["--from=pdf", "--action=open", "--"]);
        assert_eq!(got[3..], files[..]);
        let l = parse_launch(got, Path::new("/"));
        assert_eq!((l.from.as_deref(), l.action.as_deref(), &l.paths), (Some("pdf"), Some("open"), &files));

        // Long selection: one --list file, read and deleted by the receiver.
        let many: Vec<String> = (0..300).map(|_| files[0].clone()).collect();
        spawn(&script, &send_args("pdf", None, &many, &root).unwrap()).unwrap();
        let got = wait();
        assert_eq!(got.len(), 2);
        let list = got[1].strip_prefix("--list=").unwrap().to_string();
        let l = parse_launch(got, Path::new("/"));
        assert_eq!(l.paths, many);
        assert!(!Path::new(&list).exists());

        assert!(spawn(&root.join("missing"), &[]).unwrap_err().contains("missing"));
    }
}
