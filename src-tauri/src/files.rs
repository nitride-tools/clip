//! Renaming and moving clips on disk. Nothing is ever overwritten. Names are checked against
//! Windows' rules on every platform, so a clip renamed here can be opened on any of them.

use serde::Serialize;
use std::path::{Path, PathBuf};

const RESERVED_CHARS: &str = "<>:\"/\\|?*";
pub const DEVICES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A rename that never replaces: `to` appearing at any moment, even after the caller looked, is
/// left alone (`std::fs::rename` would replace it). Done by giving the file its new name as a hard
/// link first, where the disk and the file allow one.
pub fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    let taken = || Error::new(ErrorKind::AlreadyExists, "The name is taken");
    // Not for a link, nor a read-only file (neither name could be removed again).
    if std::fs::symlink_metadata(from)?.is_file() && !std::fs::metadata(from)?.permissions().readonly() {
        match std::fs::hard_link(from, to) {
            Ok(()) => {
                return std::fs::remove_file(from).inspect_err(|_| {
                    let _ = std::fs::remove_file(to);
                })
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => return Err(taken()),
            // No hard links here (exFAT, many shares), or another drive: `rename` says which.
            Err(_) => {}
        }
    }
    if to.symlink_metadata().is_ok() {
        return Err(taken());
    }
    std::fs::rename(from, to)
}

/// Why `name` cannot be a file name on Windows, or `None` when it can.
pub fn name_problem(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        return Some("The name is empty".into());
    }
    if let Some(c) = name.chars().find(|c| RESERVED_CHARS.contains(*c) || c.is_control()) {
        return Some(if c.is_control() { "The name has a control character".into() } else { format!("A name cannot contain {c}") });
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Some("A name cannot end with a dot or a space".into());
    }
    if name.starts_with(' ') {
        return Some("A name cannot start with a space".into());
    }
    let base = name.split('.').next().unwrap_or(name).trim_end().to_ascii_uppercase();
    if DEVICES.contains(&base.as_str()) {
        return Some(format!("{base} is reserved by Windows"));
    }
    if name.chars().count() > 255 {
        return Some("The name is too long".into());
    }
    None
}

/// Rename `path` to `name` in its own folder; returns the new path. An existing file is never replaced.
pub fn rename(path: &Path, name: &str) -> Result<PathBuf, String> {
    if let Some(p) = name_problem(name) {
        return Err(p);
    }
    let old = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let to = path.with_file_name(name);
    if old == name {
        return Ok(to);
    }
    // A change of case alone is the same file on a case-insensitive disk.
    let same_file = old.eq_ignore_ascii_case(name);
    if to.exists() && !same_file {
        return Err(format!("{name} already exists"));
    }
    when_free(|| if same_file { std::fs::rename(path, &to) } else { rename_new(path, &to) }).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!("{name} already exists"),
        _ => format!("Could not rename: {e}"),
    })?;
    Ok(to)
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Moved {
    pub from: String,
    pub to: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Failed {
    pub path: String,
    pub error: String,
}

/// What a move did, file by file: moved, left because the name is taken there, or failed.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct MoveReport {
    pub moved: Vec<Moved>,
    /// Names that already exist in the destination; those files stay where they are.
    pub conflicts: Vec<String>,
    pub failed: Vec<Failed>,
}

/// Copy to a part file beside the destination, then rename it into place, then remove the source.
/// For a move across drives, where a plain rename is refused.
pub fn copy_then_delete(from: &Path, to: &Path) -> std::io::Result<()> {
    // A name nothing has: a browser's half-downloaded `name.mp4.part` may be sitting right there.
    let name = to.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
    let part = (0..).map(|n| to.with_file_name(format!("{name}.{}-{n}.part", std::process::id()))).find(|p| !p.exists()).unwrap_or_else(|| to.with_extension("part"));
    let done = std::fs::copy(from, &part).and_then(|_| {
        rename_new(&part, to)
    });
    if let Err(e) = done {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::remove_file(from)
}

/// Windows refuses to rename a file another process has open. The preview's ffmpeg takes a moment
/// to exit after the player lets go, so such a refusal is tried again for a few seconds.
pub fn when_free<T>(mut op: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    const SHARING_VIOLATION: i32 = 32;
    let start = std::time::Instant::now();
    loop {
        match op() {
            Err(e) if cfg!(windows) && e.raw_os_error() == Some(SHARING_VIOLATION) && start.elapsed() < std::time::Duration::from_secs(3) => {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            r => return r,
        }
    }
}

fn move_one(from: &Path, to: &Path) -> std::io::Result<()> {
    match when_free(|| rename_new(from, to)) {
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => copy_then_delete(from, to),
        r => r,
    }
}

/// Move every file into `dir`, keeping its name.
pub fn move_into(paths: &[PathBuf], dir: &Path) -> Result<MoveReport, String> {
    if !dir.is_dir() {
        return Err("That folder does not exist".into());
    }
    let mut report = MoveReport::default();
    for from in paths {
        let Some(name) = from.file_name() else { continue };
        let to = dir.join(name);
        let shown = name.to_string_lossy().into_owned();
        if to == *from {
            continue;
        }
        if to.exists() {
            report.conflicts.push(shown);
            continue;
        }
        match move_one(from, &to) {
            Ok(()) => report.moved.push(Moved { from: from.to_string_lossy().into_owned(), to: to.to_string_lossy().into_owned() }),
            Err(e) => report.failed.push(Failed { path: from.to_string_lossy().into_owned(), error: format!("{shown}: {e}") }),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;

    #[test]
    fn names_follow_windows_rules() {
        for ok in ["clip.mp4", "a b (1).mkv", "ü.mov", "con-x.mp4", "console.mp4", "a.b.c"] {
            assert_eq!(name_problem(ok), None, "{ok}");
        }
        for bad in ["", "  ", "a<b.mp4", "a:b", "a\"b", "a/b", "a\\b", "a|b", "a?b", "a*b", "tab\there", "x.", "x ", " x", "CON", "nul.mp4", "Com1.txt", "lpt9", &"a".repeat(256)] {
            assert!(name_problem(bad).is_some(), "{bad:?}");
        }
    }

    #[test]
    fn rename_in_place_and_never_over_a_file() {
        let d = temp_dir("rename");
        std::fs::write(d.join("a.mp4"), b"a").unwrap();
        std::fs::write(d.join("b.mp4"), b"b").unwrap();
        assert_eq!(rename(&d.join("a.mp4"), "c.mp4").unwrap(), d.join("c.mp4"));
        assert!(!d.join("a.mp4").exists() && d.join("c.mp4").exists());
        assert_eq!(rename(&d.join("c.mp4"), "b.mp4").unwrap_err(), "b.mp4 already exists");
        assert_eq!(std::fs::read(d.join("b.mp4")).unwrap(), b"b");
        assert!(d.join("c.mp4").exists());
        assert!(rename(&d.join("c.mp4"), "x?.mp4").is_err() && d.join("c.mp4").exists());
        assert_eq!(rename(&d.join("c.mp4"), "c.mp4").unwrap(), d.join("c.mp4"));
        assert!(rename(&d.join("missing.mp4"), "m.mp4").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn move_keeps_names_and_reports_conflicts() {
        let d = temp_dir("move");
        let (src, dst) = (d.join("src"), d.join("dst"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&dst).unwrap();
        for n in ["a.mp4", "b.mp4", "c.mp4"] {
            std::fs::write(src.join(n), n).unwrap();
        }
        std::fs::write(dst.join("b.mp4"), b"theirs").unwrap();
        let paths: Vec<PathBuf> = ["a.mp4", "b.mp4", "c.mp4", "gone.mp4"].iter().map(|n| src.join(n)).collect();
        let r = move_into(&paths, &dst).unwrap();
        assert_eq!(r.moved.iter().map(|m| m.to.clone()).collect::<Vec<_>>(), vec![dst.join("a.mp4").to_string_lossy().into_owned(), dst.join("c.mp4").to_string_lossy().into_owned()]);
        assert_eq!(r.conflicts, vec!["b.mp4"]);
        assert_eq!(r.failed.len(), 1);
        assert_eq!(std::fs::read(dst.join("b.mp4")).unwrap(), b"theirs");
        assert_eq!(std::fs::read(src.join("b.mp4")).unwrap(), b"b.mp4");
        assert!(!src.join("a.mp4").exists() && dst.join("a.mp4").exists());
        // Moving into the folder a file is already in changes nothing.
        let same = move_into(&[dst.join("a.mp4")], &dst).unwrap();
        assert_eq!(same, MoveReport::default());
        assert!(move_into(&paths, &d.join("nope")).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_let_go_a_moment_later_is_still_renamed() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = temp_dir("busy");
        std::fs::write(d.join("a.mp4"), b"a").unwrap();
        // Shared for reading only, as ffmpeg opens its input.
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(d.join("a.mp4")).unwrap();
        let other = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(400));
            drop(held);
        });
        assert_eq!(rename(&d.join("a.mp4"), "b.mp4").unwrap(), d.join("b.mp4"));
        other.join().unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn rename_new_leaves_a_taken_name_alone() {
        let d = temp_dir("new");
        let (a, b, c) = (d.join("a"), d.join("b"), d.join("c"));
        std::fs::write(&a, b"a").unwrap();
        std::fs::write(&b, b"theirs").unwrap();
        assert_eq!(rename_new(&a, &b).unwrap_err().kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!((std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap()), (b"a".to_vec(), b"theirs".to_vec()));
        rename_new(&a, &c).unwrap();
        assert!(!a.exists() && std::fs::read(&c).unwrap() == b"a");
        // A read-only file moves too, and ends up under one name.
        let mut p = std::fs::metadata(&c).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&c, p.clone()).unwrap();
        rename_new(&c, &a).unwrap();
        assert!(a.exists() && !c.exists());
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&a, p).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn copy_then_delete_leaves_one_file_and_no_part() {
        let d = temp_dir("xdev");
        std::fs::write(d.join("a.mp4"), b"data").unwrap();
        copy_then_delete(&d.join("a.mp4"), &d.join("b.mp4")).unwrap();
        assert!(!d.join("a.mp4").exists());
        assert_eq!(std::fs::read(d.join("b.mp4")).unwrap(), b"data");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "no part file stays");
        // The name appearing meanwhile is not overwritten, the source stays, the part file goes.
        std::fs::write(d.join("c.mp4"), b"src").unwrap();
        std::fs::write(d.join("b.mp4"), b"theirs").unwrap();
        assert!(copy_then_delete(&d.join("c.mp4"), &d.join("b.mp4")).is_err());
        assert!(d.join("c.mp4").exists());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 2, "no part file stays");
        // Somebody else's part file is left alone.
        std::fs::write(d.join("e.mp4.part"), b"download").unwrap();
        copy_then_delete(&d.join("c.mp4"), &d.join("e.mp4")).unwrap();
        assert_eq!(std::fs::read(d.join("e.mp4.part")).unwrap(), b"download");
        assert_eq!(std::fs::read(d.join("b.mp4")).unwrap(), b"theirs");
        let _ = std::fs::remove_dir_all(&d);
    }
}
