//! Remembered window choices persisted in the core's data folder (`ui-state.json`).
//!
//! The Electron window loads the page from `http://127.0.0.1:<http_port>`, and the core takes a
//! fresh ephemeral port on every start, so browser `localStorage` is empty on each restart.
//! Keeping these entries in `<data_dir>/ui-state.json` makes engineering plans, Odyssey picks,
//! the picked controller preset, the controller activity filter and the route sidebar's collapsed
//! state survive core restarts and cleared Chromium profiles.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use ts_rs::TS;

/// File name inside the core's data directory.
pub const FILE: &str = "ui-state.json";

/// Bounds on what a client may store so a misbehaving caller can't fill disk.
pub const MAX_KEY_LEN: usize = 128;
pub const MAX_VALUE_LEN: usize = 256 * 1024;
pub const MAX_ENTRIES: usize = 256;
pub const MAX_TOTAL_BYTES: usize = 2 * 1024 * 1024;
const MAX_READ_BYTES: u64 = 4 * 1024 * 1024;

/// `window_state`: the window's remembered choices, keyed by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct WindowStateEntries {
    pub entries: BTreeMap<String, String>,
}

/// `set_window_state`: store or remove one remembered window choice (`value: null` removes it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct SetWindowStateArgs {
    pub key: String,
    pub value: Option<String>,
}

fn path_in(data_dir: &Path) -> PathBuf {
    data_dir.join(FILE)
}

fn validate_key(key: &str) -> Result<()> {
    if key.is_empty() {
        bail!("window state key cannot be empty");
    }
    if key.len() > MAX_KEY_LEN {
        bail!("window state key exceeds {MAX_KEY_LEN} bytes");
    }
    if !key.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        bail!("window state key must contain only printable ASCII without whitespace");
    }
    Ok(())
}

fn read_unlocked(data_dir: &Path) -> Result<BTreeMap<String, String>> {
    let path = path_in(data_dir);
    let meta = match std::fs::metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    if meta.len() > MAX_READ_BYTES {
        crate::logging::log(&format!("ui-state.json ({} bytes) exceeds read limit; starting empty", meta.len()));
        return Ok(BTreeMap::new());
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    match serde_json::from_str::<BTreeMap<String, String>>(&text) {
        Ok(map) => Ok(map),
        Err(e) => {
            crate::logging::log(&format!("ui-state.json couldn't be parsed, starting empty: {e}"));
            Ok(BTreeMap::new())
        }
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{}-{n}.tmp", std::process::id()));
    let res = std::fs::write(&tmp, bytes)
        .with_context(|| format!("writing {}", tmp.display()))
        .and_then(|()| std::fs::rename(&tmp, path).with_context(|| format!("replacing {}", path.display())));
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// Read all persisted window state entries from `<data_dir>/ui-state.json`. Missing or corrupt
/// files return an empty map.
pub fn load(lock: &Mutex<()>, data_dir: &Path) -> Result<BTreeMap<String, String>> {
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    read_unlocked(data_dir)
}

/// Set or remove (`value: None`) one persisted window state entry atomically under `lock`.
pub fn set(lock: &Mutex<()>, data_dir: &Path, key: &str, value: Option<&str>) -> Result<()> {
    validate_key(key)?;
    if let Some(v) = value {
        if v.len() > MAX_VALUE_LEN {
            bail!("window state value exceeds {MAX_VALUE_LEN} bytes");
        }
    }
    let _g = lock.lock().unwrap_or_else(|e| e.into_inner());
    let mut map = read_unlocked(data_dir)?;
    match value {
        Some(v) => {
            if !map.contains_key(key) && map.len() >= MAX_ENTRIES {
                bail!("window state cannot hold more than {MAX_ENTRIES} entries");
            }
            map.insert(key.to_string(), v.to_string());
        }
        None => {
            if map.remove(key).is_none() {
                return Ok(());
            }
        }
    }
    let serialized = serde_json::to_string_pretty(&map).context("serializing ui-state.json")?;
    if serialized.len() > MAX_TOTAL_BYTES {
        bail!("window state exceeds {MAX_TOTAL_BYTES} bytes");
    }
    write_atomic(&path_in(data_dir), serialized.as_bytes())
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // tests are exempt for now (astromech-c7lc)
mod tests {
    use super::*;

    #[test]
    fn missing_file_loads_empty_and_round_trips_atomically() {
        let d = tempfile::tempdir().unwrap();
        let lock = Mutex::new(());
        assert!(load(&lock, d.path()).unwrap().is_empty());

        // Removing a missing key is a no-op and creates no file.
        set(&lock, d.path(), "astromech.preset", None).unwrap();
        assert!(!path_in(d.path()).exists());

        set(&lock, d.path(), "astromech.preset", Some("/binds/Custom.4.2.binds")).unwrap();
        set(&lock, d.path(), "astromech.activity", Some("mining")).unwrap();
        assert_eq!(
            load(&lock, d.path()).unwrap(),
            BTreeMap::from([
                ("astromech.activity".into(), "mining".into()),
                ("astromech.preset".into(), "/binds/Custom.4.2.binds".into()),
            ])
        );

        // Overwrite and remove.
        set(&lock, d.path(), "astromech.activity", Some("trading")).unwrap();
        set(&lock, d.path(), "astromech.preset", None).unwrap();
        assert_eq!(load(&lock, d.path()).unwrap(), BTreeMap::from([("astromech.activity".into(), "trading".into())]));

        // No temporary files left behind.
        let names: Vec<String> =
            std::fs::read_dir(d.path()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into()).collect();
        assert_eq!(names, vec![FILE]);
    }

    #[test]
    fn corrupt_file_recovers_as_empty() {
        let d = tempfile::tempdir().unwrap();
        let lock = Mutex::new(());
        std::fs::write(path_in(d.path()), "{not valid json").unwrap();
        assert!(load(&lock, d.path()).unwrap().is_empty());

        // A subsequent write cleanly replaces the corrupt file.
        set(&lock, d.path(), "astromech.routeCollapsed", Some("1")).unwrap();
        assert_eq!(load(&lock, d.path()).unwrap(), BTreeMap::from([("astromech.routeCollapsed".into(), "1".into())]));
    }

    #[test]
    fn validates_keys_values_and_bounds() {
        let d = tempfile::tempdir().unwrap();
        let lock = Mutex::new(());

        assert!(set(&lock, d.path(), "", Some("x")).is_err());
        assert!(set(&lock, d.path(), "has space", Some("x")).is_err());
        assert!(set(&lock, d.path(), "bad\nkey", Some("x")).is_err());
        assert!(set(&lock, d.path(), &"k".repeat(MAX_KEY_LEN + 1), Some("x")).is_err());
        assert!(set(&lock, d.path(), "ok", Some(&"v".repeat(MAX_VALUE_LEN + 1))).is_err());

        for i in 0..MAX_ENTRIES {
            set(&lock, d.path(), &format!("k.{i}"), Some("v")).unwrap();
        }
        // Overwriting an existing key still succeeds at the entry cap.
        set(&lock, d.path(), "k.0", Some("v2")).unwrap();
        // Adding one more distinct key fails.
        assert!(set(&lock, d.path(), "k.overflow", Some("v")).is_err());
    }

    #[test]
    fn enforces_total_size_bound() {
        let d = tempfile::tempdir().unwrap();
        let lock = Mutex::new(());
        let big = "x".repeat(MAX_VALUE_LEN);
        // 8 * 256 KiB = 2 MiB; JSON formatting + keys pushes the 8th over MAX_TOTAL_BYTES.
        for i in 0..7 {
            set(&lock, d.path(), &format!("big.{i}"), Some(&big)).unwrap();
        }
        assert!(set(&lock, d.path(), "big.7", Some(&big)).is_err());
        // Earlier entries remain intact on disk.
        assert_eq!(load(&lock, d.path()).unwrap().len(), 7);
    }
}
