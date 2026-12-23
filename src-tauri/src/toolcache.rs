//! What ffmpeg can do, remembered between launches so the first export does not wait for the GPU
//! test encodes. An entry counts only while the ffmpeg pair and the GPU driver are the files they
//! were; it is checked again in the background after every launch that used it.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::tools::Tools;

/// A file as it was: path, size, modified time (ns).
type Stamp = (PathBuf, u64, u64);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Key {
    ffmpeg: Stamp,
    ffprobe: Stamp,
    drivers: Vec<Stamp>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Cached {
    /// The app version that wrote this: another may ask ffmpeg different questions.
    app: String,
    key: Key,
    pub tools: Tools,
    pub hw: Vec<String>,
}

fn stamp(p: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(p).ok()?;
    let t = m.modified().ok()?.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    Some((p.to_path_buf(), m.len(), t))
}

/// The libraries a GPU driver update replaces (Windows: the encoder runtimes in System32).
pub fn driver_files() -> Vec<PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let Some(root) = std::env::var_os("SystemRoot") else { return Vec::new() };
    let system = PathBuf::from(root).join("System32");
    ["nvEncodeAPI64.dll", "amfrt64.dll", "libmfxhw64.dll", "libmfx64-gen.dll"].iter().map(|f| system.join(f)).collect()
}

/// `None` when the pair cannot be read. A driver file that is not there is left out.
pub fn key(ffmpeg: &Path, ffprobe: &Path, drivers: &[PathBuf]) -> Option<Key> {
    Some(Key { ffmpeg: stamp(ffmpeg)?, ffprobe: stamp(ffprobe)?, drivers: drivers.iter().filter_map(|d| stamp(d)).collect() })
}

pub fn load(file: &Path, key: &Key, app: &str) -> Option<Cached> {
    let c: Cached = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    (c.app == app && c.key == *key).then_some(c)
}

/// Written beside and renamed over, so a reader never sees half of it. Failing only costs a check.
pub fn save(file: &Path, key: Key, app: &str, tools: &Tools, hw: &[String]) {
    let c = Cached { app: app.into(), key, tools: tools.clone(), hw: hw.to_vec() };
    let part = file.with_extension("tmp");
    let done = serde_json::to_vec(&c).ok().and_then(|b| {
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&part, b).ok()?;
        std::fs::rename(&part, file).ok()
    });
    if done.is_none() {
        let _ = std::fs::remove_file(&part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::Source;

    #[test]
    fn counts_only_while_ffmpeg_and_the_driver_are_unchanged() {
        let d = crate::testutil::temp_dir("toolcache");
        let (ff, fp, drv, file) = (d.join("ffmpeg"), d.join("ffprobe"), d.join("driver.dll"), d.join("data/caps.json"));
        for (p, b) in [(&ff, "ffmpeg"), (&fp, "ffprobe"), (&drv, "v1")] {
            std::fs::write(p, b).unwrap();
        }
        let tools = Tools { ffmpeg: ff.clone(), ffprobe: fp.clone(), source: Source::System, version: "9.0".into(), encoders: ["libx264".to_string()].into(), filters: Default::default(), xfade: Default::default() };
        let drivers = [drv.clone(), d.join("absent.dll")];
        let k = key(&ff, &fp, &drivers).unwrap();
        assert!(load(&file, &k, "1").is_none());
        save(&file, k.clone(), "1", &tools, &["h264_nvenc".into()]);
        let c = load(&file, &k, "1").unwrap();
        assert_eq!((c.tools, c.hw), (tools, vec!["h264_nvenc".to_string()]));
        assert!(load(&file, &k, "2").is_none(), "another app version");
        // A driver update, then another ffmpeg.
        std::fs::write(&drv, "v2 longer").unwrap();
        assert!(load(&file, &key(&ff, &fp, &drivers).unwrap(), "1").is_none());
        std::fs::write(&ff, "another ffmpeg").unwrap();
        assert_ne!(key(&ff, &fp, &[]).unwrap(), k);
        assert!(key(&d.join("gone"), &fp, &[]).is_none());
        std::fs::write(&file, "{ cut off").unwrap();
        assert!(load(&file, &k, "1").is_none());
        assert!(!file.with_extension("tmp").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
