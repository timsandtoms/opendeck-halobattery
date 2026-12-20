//! OpenDeck HaloBattery - plugin backend for OpenDeck.
//!
//!   opendeck-halobattery -port <n> -pluginUUID <id> -registerEvent <name> -info <json>
//!
//! Shows a device's battery level on an OpenDeck button by reading the status
//! file that HaloBattery writes. HaloBattery does all the device detection;
//! this plugin only displays what it reports.

mod render;
mod status;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime};

use openaction::*;
use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use render::View;
use status::Reading;

const ACTION_UUID: &str = "com.github.timsandtoms.opendeck-halobattery.battery";

/// A reading older than this is shown dimmed, in case HaloBattery stopped
/// without saying so. Its quiet mode can poll as rarely as every 5 minutes.
const STALE_AFTER_SECONDS: i64 = 30 * 60;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
struct ButtonSettings {
    /// HaloBattery's key for the device; empty means "the first device".
    device: String,
    /// The device's name when it was picked, used if the key ever changes.
    device_name: String,
    show_name: bool,
    /// Optional path to status.json (or its folder), for portable HaloBattery.
    status_path: String,
}

impl Default for ButtonSettings {
    fn default() -> Self {
        Self {
            device: String::new(),
            device_name: String::new(),
            show_name: true,
            status_path: String::new(),
        }
    }
}

/// Settings of every visible button, by instance id.
static BUTTONS: LazyLock<Mutex<HashMap<String, ButtonSettings>>> = LazyLock::new(Default::default);
/// The image last sent to each button, so unchanged images are not resent.
static LAST_IMAGE: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
/// Wakes the refresh loop early, e.g. when a button appears or its settings change.
static WAKE: LazyLock<Notify> = LazyLock::new(Notify::new);

struct BatteryAction;

#[async_trait]
impl Action for BatteryAction {
    const UUID: ActionUuid = ACTION_UUID;
    type Settings = ButtonSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        BUTTONS
            .lock()
            .unwrap()
            .insert(instance.instance_id.clone(), settings.clone());
        LAST_IMAGE.lock().unwrap().remove(&instance.instance_id);
        WAKE.notify_one();
        Ok(())
    }

    async fn will_disappear(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        BUTTONS.lock().unwrap().remove(&instance.instance_id);
        LAST_IMAGE.lock().unwrap().remove(&instance.instance_id);
        Ok(())
    }

    async fn did_receive_settings(
        &self,
        instance: &Instance,
        settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        BUTTONS
            .lock()
            .unwrap()
            .insert(instance.instance_id.clone(), settings.clone());
        WAKE.notify_one();
        send_status_to_inspector(instance, settings).await
    }

    async fn key_up(
        &self,
        _instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        // Pressing the button re-reads the file at once.
        WAKE.notify_one();
        Ok(())
    }

    async fn property_inspector_did_appear(
        &self,
        instance: &Instance,
        settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        send_status_to_inspector(instance, settings).await
    }

    async fn send_to_plugin(
        &self,
        instance: &Instance,
        _settings: &Self::Settings,
        payload: &serde_json::Value,
    ) -> OpenActionResult<()> {
        if payload.get("event").and_then(|e| e.as_str()) == Some("refresh") {
            // Use the settings the inspector just sent, if any, so a new path is tried at once.
            let settings = BUTTONS
                .lock()
                .unwrap()
                .get(&instance.instance_id)
                .cloned()
                .unwrap_or_default();
            send_status_to_inspector(instance, &settings).await?;
        }
        Ok(())
    }
}

/// Tell the settings panel which devices HaloBattery reports, and whether the file was found.
async fn send_status_to_inspector(
    instance: &Instance,
    settings: &ButtonSettings,
) -> OpenActionResult<()> {
    let path = status::resolve_path(&settings.status_path);
    let (state, devices) = match status::read(&path) {
        Reading::Missing => ("missing", vec![]),
        Reading::Unreadable => ("unreadable", vec![]),
        Reading::Ok(file) => (
            if file.running { "ok" } else { "not_running" },
            file.devices
                .iter()
                .map(|d| serde_json::json!({ "key": d.key, "name": d.name, "level": d.level, "kind": d.kind }))
                .collect(),
        ),
    };
    instance
        .send_to_property_inspector(serde_json::json!({
            "event": "status",
            "path": path.to_string_lossy(),
            "state": state,
            "devices": devices,
        }))
        .await
}

/// The latest reading of one status file, kept until the file changes.
struct Cached {
    modified: Option<SystemTime>,
    reading: Reading,
}

fn view_for<'a>(reading: &'a Reading, settings: &'a ButtonSettings) -> View<'a> {
    match reading {
        Reading::Missing => View::Message {
            line1: "Status file",
            line2: "is off",
        },
        Reading::Unreadable => View::Message {
            line1: "Can't read",
            line2: "status file",
        },
        Reading::Ok(file) if !file.running => View::Message {
            line1: "HaloBattery",
            line2: "not running",
        },
        Reading::Ok(file) => match file.find(&settings.device, &settings.device_name) {
            Some(device) => View::Device {
                device,
                show_name: settings.show_name,
                stale: file
                    .age_seconds()
                    .is_some_and(|age| age > STALE_AFTER_SECONDS),
            },
            None if settings.device.is_empty() && settings.device_name.is_empty() => {
                View::Message {
                    line1: "No devices",
                    line2: "found",
                }
            }
            None => View::DeviceGone {
                name: &settings.device_name,
                show_name: settings.show_name,
            },
        },
    }
}

/// Re-reads the status file when it changes and updates every visible button.
async fn refresh_loop() {
    let mut cache: HashMap<PathBuf, Cached> = HashMap::new();
    loop {
        let buttons: Vec<(String, ButtonSettings)> = BUTTONS
            .lock()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        // Drop cached files no button uses any more.
        let paths: Vec<PathBuf> = buttons
            .iter()
            .map(|(_, s)| status::resolve_path(&s.status_path))
            .collect();
        cache.retain(|p, _| paths.contains(p));

        for ((id, settings), path) in buttons.iter().zip(paths.iter()) {
            let modified = status::modified(path);
            let stale_cache = cache
                .get(path)
                .is_none_or(|c| c.modified != modified || modified.is_none());
            if stale_cache {
                cache.insert(
                    path.clone(),
                    Cached {
                        modified,
                        reading: status::read(path),
                    },
                );
            }
            let image = render::data_url(&view_for(&cache[path].reading, settings));

            let changed = LAST_IMAGE.lock().unwrap().get(id) != Some(&image);
            if changed && let Some(instance) = get_instance(id.clone()).await {
                match instance.set_image(Some(image.clone()), None).await {
                    Ok(()) => {
                        LAST_IMAGE.lock().unwrap().insert(id.clone(), image);
                    }
                    Err(error) => log::error!("Failed to set image: {error}"),
                }
            }
        }

        // Check again in a second, or sooner if something changed.
        let _ = tokio::time::timeout(Duration::from_secs(1), WAKE.notified()).await;
    }
}

#[tokio::main]
async fn main() -> OpenActionResult<()> {
    {
        use simplelog::*;
        if let Err(error) = TermLogger::init(
            LevelFilter::Info,
            Config::default(),
            TerminalMode::Stdout,
            ColorChoice::Never,
        ) {
            eprintln!("Logger initialization failed: {error}");
        }
    }
    log::info!(
        "OpenDeck HaloBattery starting; default status file: {}",
        status::default_path().display()
    );

    register_action(BatteryAction).await;
    tokio::spawn(refresh_loop());

    run(std::env::args().collect()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use status::{Device, StatusFile};

    #[test]
    fn settings_default_and_camel_case() {
        let s: ButtonSettings = serde_json::from_str("{}").unwrap();
        assert!(s.show_name);
        let s: ButtonSettings =
            serde_json::from_str(r#"{"device":"k","deviceName":"N","showName":false}"#).unwrap();
        assert_eq!(s.device_name, "N");
        assert!(!s.show_name);
    }

    #[test]
    fn views() {
        let settings = ButtonSettings::default();
        assert!(matches!(
            view_for(&Reading::Missing, &settings),
            View::Message {
                line2: "is off",
                ..
            }
        ));
        let file = StatusFile {
            running: true,
            updated_unix: None,
            devices: vec![Device {
                key: "a".into(),
                name: "A".into(),
                level: Some(50),
                online: true,
                ..Default::default()
            }],
        };
        let reading = Reading::Ok(file);
        assert!(matches!(view_for(&reading, &settings), View::Device { .. }));
        let gone = ButtonSettings {
            device: "b".into(),
            device_name: "B".into(),
            ..Default::default()
        };
        assert!(matches!(
            view_for(&reading, &gone),
            View::DeviceGone { name: "B", .. }
        ));
    }
}
