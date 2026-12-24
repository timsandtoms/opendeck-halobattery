//! Reads the status file that HaloBattery writes after every poll.
//!
//! HaloBattery (Settings > Advanced > Status file) writes
//! `%APPDATA%\HaloBattery\status.json`, or `status.json` beside its executable
//! in portable mode. This plugin only reads that file; it never talks to the
//! battery hardware itself.

use std::path::PathBuf;
use std::time::SystemTime;

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct StatusFile {
    pub running: bool,
    pub updated_unix: Option<i64>,
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Device {
    pub key: String,
    pub name: String,
    pub level: Option<i64>,
    pub charging: bool,
    pub full: bool,
    pub online: bool,
    pub asleep: bool,
    pub kind: String,
    pub approx: Option<String>,
    pub low_alert_at: Option<i64>,
    /// HaloBattery's estimate of the time left; `None` while charging or not known yet.
    pub seconds_left: Option<i64>,
    pub text: String,
}

/// The result of trying to read the status file.
#[derive(Debug, Clone)]
pub enum Reading {
    /// The file does not exist (the option is off, or HaloBattery never ran).
    Missing,
    /// The file exists but could not be read or parsed.
    Unreadable,
    Ok(StatusFile),
}

/// The default location, `%APPDATA%\HaloBattery\status.json`.
pub fn default_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    base.join("HaloBattery").join("status.json")
}

/// The path a button should read: its custom path when one is set, else the default.
pub fn resolve_path(custom: &str) -> PathBuf {
    let custom = custom.trim().trim_matches('"');
    if custom.is_empty() {
        return default_path();
    }
    let path = PathBuf::from(custom);
    // Accept the HaloBattery folder as well as the file itself.
    if path.is_dir() {
        path.join("status.json")
    } else {
        path
    }
}

/// When the file was last changed, used to skip re-reading an unchanged file.
pub fn modified(path: &PathBuf) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

pub fn read(path: &PathBuf) -> Reading {
    // HaloBattery replaces the file atomically, but retry briefly in case it is
    // mid-replacement at the moment we open it.
    for attempt in 0..3 {
        match std::fs::read(path) {
            Ok(bytes) => {
                let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
                return match serde_json::from_slice::<StatusFile>(bytes) {
                    Ok(status) => Reading::Ok(status),
                    Err(error) => {
                        log::warn!("Could not parse {}: {error}", path.display());
                        Reading::Unreadable
                    }
                };
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Reading::Missing,
            Err(error) => {
                if attempt == 2 {
                    log::warn!("Could not read {}: {error}", path.display());
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
    Reading::Unreadable
}

impl StatusFile {
    /// Find the device a button is set to: by key first, then by name, then the
    /// first device when the button has not been set to one yet.
    pub fn find(&self, key: &str, name: &str) -> Option<&Device> {
        if key.is_empty() && name.is_empty() {
            return self.devices.first();
        }
        self.devices
            .iter()
            .find(|d| !key.is_empty() && d.key == key)
            .or_else(|| {
                self.devices
                    .iter()
                    .find(|d| !name.is_empty() && d.name == name)
            })
    }

    /// Seconds since HaloBattery last wrote the file.
    pub fn age_seconds(&self) -> Option<i64> {
        let updated = self.updated_unix?;
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .ok()?
            .as_secs() as i64;
        Some(now - updated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "app": "Halo Battery", "version": "2.3.0", "running": true,
        "updated": "2026-12-20T13:00:00", "updated_unix": 1797771600,
        "devices": [
            {"key": "logi:1", "name": "G Pro Wireless", "level": 42, "charging": false, "full": false,
             "charging_known": true, "online": true, "asleep": false, "polling_stale": false,
             "kind": "mouse", "approx": null, "low_alert_at": 15, "seconds_left": 3600, "text": "G Pro Wireless: 42%"},
            {"key": "hs:2", "name": "Headset", "level": null, "charging": true, "full": false,
             "charging_known": true, "online": true, "asleep": false, "polling_stale": false,
             "kind": "headset", "approx": null, "low_alert_at": 20, "seconds_left": null, "text": "Headset: charging"}
        ]
    }"#;

    #[test]
    fn parses_and_finds() {
        let status: StatusFile = serde_json::from_str(SAMPLE).unwrap();
        assert!(status.running);
        assert_eq!(status.devices.len(), 2);
        assert_eq!(status.find("", "").unwrap().key, "logi:1");
        assert_eq!(status.find("hs:2", "").unwrap().name, "Headset");
        assert_eq!(status.find("gone", "Headset").unwrap().key, "hs:2");
        assert!(status.find("gone", "nobody").is_none());
        assert_eq!(status.devices[1].level, None);
        assert_eq!(status.devices[0].seconds_left, Some(3600));
    }

    #[test]
    fn tolerates_missing_fields() {
        let status: StatusFile = serde_json::from_str(r#"{"devices":[{"name":"X"}]}"#).unwrap();
        assert_eq!(status.devices[0].name, "X");
        assert!(!status.running);
    }
}
