//! OpenDeck HaloBattery - plugin backend for OpenDeck.
//!
//!   opendeck-halobattery -port <n> -pluginUUID <id> -registerEvent <name> -info <json>
//!
//! Shows a device's battery level on an OpenDeck button by reading the status
//! file that HaloBattery writes. HaloBattery does all the device detection;
//! this plugin only displays what it reports.

mod icons;
mod look;
mod pick;
mod render;
mod status;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime};

use openaction::*;
use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use icons::HaloBatteryIcons;
use look::{Colors, IconPlace, Look};
use pick::{DeviceMode, DeviceRef, Entry, Press, Show, Shown};
use render::View;
use status::{Reading, StatusFile};

const ACTION_UUID: &str = "com.github.timsandtoms.opendeck-halobattery.battery";

/// A reading older than this is shown dimmed, in case HaloBattery stopped
/// without saying so. Its quiet mode can poll as rarely as every 5 minutes.
const STALE_AFTER_SECONDS: i64 = 30 * 60;

/// The name a button shows for a device instead of HaloBattery's.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct CustomName {
    key: String,
    /// HaloBattery's name for the device, used if the key ever changes.
    name: String,
    text: String,
}

/// Colors for one device, on a button with more than one.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
struct DeviceColors {
    key: String,
    name: String,
    colors: Colors,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
struct ButtonSettings {
    /// Whether the button has one device (the next two fields), several (`devices`) or all.
    device_mode: DeviceMode,
    /// HaloBattery's key for the device; empty means "the first device".
    device: String,
    /// The device's name when it was picked, used if the key ever changes.
    device_name: String,
    devices: Vec<DeviceRef>,
    names: Vec<CustomName>,
    device_colors: Vec<DeviceColors>,
    show: Show,
    press: Press,
    /// How long each device is shown, or how long a press holds before `show` takes over again.
    seconds: f64,
    /// With more than one device, leave out those that are off or not reported.
    skip_offline: bool,
    show_name: bool,
    /// Optional path to status.json (or its folder), for portable HaloBattery.
    status_path: String,
    #[serde(flatten)]
    look: Look,
}

impl Default for ButtonSettings {
    fn default() -> Self {
        Self {
            device_mode: DeviceMode::One,
            device: String::new(),
            device_name: String::new(),
            devices: vec![],
            names: vec![],
            device_colors: vec![],
            show: Show::Cycle,
            press: Press::Next,
            seconds: 10.0,
            skip_offline: true,
            show_name: true,
            status_path: String::new(),
            look: Look::default(),
        }
    }
}

/// Settings of every visible button, by instance id.
static BUTTONS: LazyLock<Mutex<HashMap<String, ButtonSettings>>> = LazyLock::new(Default::default);
/// The image last sent to each button, so unchanged images are not resent.
static LAST_IMAGE: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
/// Buttons pressed since the refresh loop last looked.
static PRESSED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);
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
        instance: &Instance,
        _settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        // Pressing the button re-reads the file at once, and can switch to another device.
        PRESSED.lock().unwrap().insert(instance.instance_id.clone());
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
        Reading::Unreadable(_) => ("unreadable", vec![]),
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

/// The latest reading of one status file, kept until the file changes if it could be read.
struct Cached {
    modified: Option<SystemTime>,
    reading: Reading,
}

/// The entry saved for a device: by key, or by name if the entry's own key is no longer reported.
fn saved_for<'a, T>(
    entries: &'a [T],
    id: impl Fn(&T) -> (&str, &str),
    file: &StatusFile,
    device: &Entry,
) -> Option<&'a T> {
    entries.iter().find(|e| id(e).0 == device.key).or_else(|| {
        entries.iter().find(|e| {
            let (key, name) = id(e);
            !name.is_empty() && name == device.name && !file.devices.iter().any(|d| d.key == key)
        })
    })
}

/// The name to show for a device: the one typed in the settings panel, else HaloBattery's.
fn display_name<'a>(
    settings: &'a ButtonSettings,
    file: &StatusFile,
    device: &Entry<'a>,
) -> &'a str {
    saved_for(&settings.names, |n| (&n.key, &n.name), file, device)
        .map(|n| n.text.trim())
        .filter(|text| !text.is_empty())
        .unwrap_or(device.name)
}

/// The button's look, with the device's own colors if it has any.
fn look_for<'a>(settings: &'a ButtonSettings, file: &StatusFile, device: &Entry) -> Cow<'a, Look> {
    // A button with one device has only one set of colors.
    let own = match settings.device_mode {
        DeviceMode::One => None,
        _ => saved_for(&settings.device_colors, |c| (&c.key, &c.name), file, device),
    };
    match own {
        Some(own) => Cow::Owned(Look {
            colors: own.colors.clone(),
            ..settings.look.clone()
        }),
        None => Cow::Borrowed(&settings.look),
    }
}

fn message<'a>(line1: &'a str, line2: &'a str) -> View<'a> {
    View::Message { line1, line2 }
}

/// What a button shows now, and how it looks.
fn view_for<'a>(
    reading: &'a Reading,
    icons: Option<&'a HaloBatteryIcons>,
    settings: &'a ButtonSettings,
    pressed: bool,
    shown: &mut Option<Shown>,
    now: Instant,
) -> (View<'a>, Cow<'a, Look>) {
    let message = |line1, line2| (message(line1, line2), Cow::Borrowed(&settings.look));
    let file = match reading {
        Reading::Missing => return message("Status file", "is off"),
        Reading::Unreadable(_) => return message("Can't read", "status file"),
        Reading::Ok(file) if !file.running => return message("HaloBattery", "not running"),
        Reading::Ok(file) => file,
    };

    let entry = if settings.device_mode == DeviceMode::One {
        match file.find(&settings.device, &settings.device_name) {
            Some(device) => Entry::reported(device),
            None if settings.device.is_empty() && settings.device_name.is_empty() => {
                return message("No devices", "found");
            }
            None => Entry {
                key: &settings.device,
                name: &settings.device_name,
                device: None,
            },
        }
    } else {
        let mut entries = if settings.device_mode == DeviceMode::All {
            file.devices.iter().map(Entry::reported).collect()
        } else if settings.devices.is_empty() {
            return message("No devices", "chosen");
        } else {
            pick::selected(file, &settings.devices)
        };
        if entries.is_empty() {
            return message("No devices", "found");
        }
        if settings.skip_offline {
            entries = pick::skip_offline(entries);
        }
        let every = Duration::from_secs_f64(settings.seconds.clamp(2.0, 86400.0));
        let index = pick::choose(
            &entries,
            settings.show,
            settings.press,
            every,
            pressed,
            shown,
            now,
        );
        entries.swap_remove(index)
    };

    // An icon in place of the name still needs the name, for a device that isn't reported.
    let has_name = settings.show_name || settings.look.icon == IconPlace::Name;
    let name = has_name.then(|| display_name(settings, file, &entry));
    let look = look_for(settings, file, &entry);
    let view = match entry.device {
        Some(device) => View::Device {
            device,
            name,
            picture: icons.and_then(|icons| icons.get(&device.key)),
            filled: icons.is_some_and(|icons| icons.filled),
            stale: file
                .age_seconds()
                .is_some_and(|age| age > STALE_AFTER_SECONDS),
        },
        None => View::DeviceGone { name },
    };
    (view, look)
}

/// Whether a flash is in its first half, and how long until that changes.
fn flash_phase(elapsed: f64, seconds: f64) -> (bool, Duration) {
    let half = seconds / 2.0;
    let halves = (elapsed / half).floor();
    let left = (halves + 1.0) * half - elapsed;
    // A little extra, so the next look is not just before the change.
    let left = Duration::from_secs_f64(left.max(0.0)) + Duration::from_millis(5);
    (halves % 2.0 == 0.0, left)
}

/// Re-reads the status file when it changes and updates every visible button.
async fn refresh_loop() {
    let mut cache: HashMap<PathBuf, Cached> = HashMap::new();
    // HaloBattery's icon settings and picked icons, by status file, for buttons that show an icon.
    let mut icons: HashMap<PathBuf, HaloBatteryIcons> = HashMap::new();
    // Kept while a button is off screen, so it still shows the same device when you come back.
    let mut shown: HashMap<String, Option<Shown>> = HashMap::new();
    let started = Instant::now();
    loop {
        // Check again in a second, or sooner for a button that is flashing.
        let mut wait = Duration::from_secs(1);
        let pressed = std::mem::take(&mut *PRESSED.lock().unwrap());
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

        let with_icons: HashSet<&PathBuf> = buttons
            .iter()
            .zip(&paths)
            .filter(|((_, s), _)| s.look.icon != IconPlace::None)
            .map(|(_, path)| path)
            .collect();
        icons.retain(|p, _| with_icons.contains(p));
        for path in with_icons {
            // HaloBattery keeps them in the same folder.
            if let Some(folder) = path.parent() {
                icons.entry(path.clone()).or_default().update(folder);
            }
        }

        for ((id, settings), path) in buttons.iter().zip(paths.iter()) {
            let modified = status::modified(path);
            // Try again while the file can't be read, even if it doesn't change.
            let keep = cache.get(path).is_some_and(|c| {
                c.modified == modified
                    && modified.is_some()
                    && !matches!(c.reading, Reading::Unreadable(_))
            });
            if !keep {
                let reading = status::read(path);
                if let Reading::Unreadable(reason) = &reading {
                    // Once for each problem, not every second.
                    let known = cache.get(path).is_some_and(
                        |c| matches!(&c.reading, Reading::Unreadable(old) if old == reason),
                    );
                    if !known {
                        log::warn!("Could not read {}: {reason}", path.display());
                    }
                }
                cache.insert(path.clone(), Cached { modified, reading });
            }
            let (view, look) = view_for(
                &cache[path].reading,
                icons.get(path),
                settings,
                pressed.contains(id),
                shown.entry(id.clone()).or_default(),
                Instant::now(),
            );
            // Every flash counts from the same moment, so buttons flash together.
            let lit = render::flash_seconds(&view, &look).is_none_or(|seconds| {
                let (lit, left) = flash_phase(started.elapsed().as_secs_f64(), seconds);
                wait = wait.min(left);
                lit
            });
            let image = render::data_url(&view, &look, lit);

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

        // Stop waiting if something changed.
        let _ = tokio::time::timeout(wait, WAKE.notified()).await;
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
    use status::Device;

    #[test]
    fn settings_default_and_camel_case() {
        let s: ButtonSettings = serde_json::from_str("{}").unwrap();
        assert!(s.show_name);
        let s: ButtonSettings =
            serde_json::from_str(r#"{"device":"k","deviceName":"N","showName":false}"#).unwrap();
        assert_eq!(s.device_name, "N");
        assert!(!s.show_name);
    }

    /// Buttons saved by version 1.0.0-beta.1 must keep working and keep their look.
    #[test]
    fn old_settings_keep_their_look() {
        let s: ButtonSettings = serde_json::from_str(
            r#"{"device":"k","deviceName":"N","showName":true,"statusPath":""}"#,
        )
        .unwrap();
        assert_eq!(s.look, Look::default());
        assert_eq!(s.device_mode, DeviceMode::One);
    }

    /// The settings panel's names and values, as it sends them.
    #[test]
    fn reads_every_setting() {
        let s: ButtonSettings = serde_json::from_str(
            r##"{"deviceMode":"several","devices":[{"key":"a","name":"A"}],
                "names":[{"key":"a","name":"A","text":"Mouse"}],"show":"soonest","press":"lowest",
                "seconds":5,"skipOffline":false,"colorMode":"level","color":"#112233","warnLow":true,
                "colorEmpty":"#000001","colorHalf":"#000002","colorFull":"#000003","gradient":false,
                "colorNumber":true,"colorName":true,"numberColor":"#000004","nameColor":"#000005",
                "trackColor":"#000006","backgroundColor":"#000007",
                "colorLevels":[{"at":5,"color":"#000008","flash":true}],"levelSteps":true,
                "flashSeconds":2,"flashWhole":true,"nameOverlap":true,
                "deviceColors":[{"key":"a","name":"A","colors":{"color":"#000009"}}],
               "ringStyle":"outward","ringWidth":14,
                "startAngle":225,"endAngle":135,"counterclockwise":true,"centerText":"number",
                "numberSize":40,"nameSize":20,"namePosition":"inside",
                "icon":"center","iconSize":30}"##,
        )
        .unwrap();
        let expected = ButtonSettings {
            device_mode: DeviceMode::Several,
            devices: vec![DeviceRef {
                key: "a".into(),
                name: "A".into(),
            }],
            names: vec![CustomName {
                key: "a".into(),
                name: "A".into(),
                text: "Mouse".into(),
            }],
            device_colors: vec![DeviceColors {
                key: "a".into(),
                name: "A".into(),
                colors: Colors {
                    color: "#000009".into(),
                    ..Default::default()
                },
            }],
            show: Show::Soonest,
            press: Press::Lowest,
            seconds: 5.0,
            skip_offline: false,
            look: Look {
                colors: Colors {
                    color_mode: look::ColorMode::Level,
                    color: "#112233".into(),
                    warn_low: true,
                    color_empty: "#000001".into(),
                    color_half: "#000002".into(),
                    color_full: "#000003".into(),
                    gradient: false,
                    color_number: true,
                    color_name: true,
                    number_color: "#000004".into(),
                    name_color: "#000005".into(),
                    track_color: "#000006".into(),
                    background_color: "#000007".into(),
                    color_levels: vec![look::ColorLevel {
                        at: 5.0,
                        color: "#000008".into(),
                        flash: true,
                    }],
                    level_steps: true,
                    flash_seconds: 2.0,
                    flash_whole: true,
                },
                ring_style: look::RingStyle::Outward,
                ring_width: 14.0,
                start_angle: 225.0,
                end_angle: 135.0,
                counterclockwise: true,
                center_text: look::CenterText::Number,
                number_size: 40.0,
                name_size: 20.0,
                name_position: look::NamePosition::Inside,
                name_overlap: true,
                icon: IconPlace::Center,
                icon_size: 30.0,
            },
            ..Default::default()
        };
        assert_eq!(s, expected);
    }

    fn view<'a>(reading: &'a Reading, settings: &'a ButtonSettings) -> View<'a> {
        view_for(reading, None, settings, false, &mut None, Instant::now()).0
    }

    #[test]
    fn flash_phases() {
        let (lit, left) = flash_phase(10.25, 1.0);
        assert!(lit && (200..=260).contains(&left.as_millis()));
        assert!(!flash_phase(10.75, 1.0).0);
    }

    #[test]
    fn views() {
        let settings = ButtonSettings::default();
        assert!(matches!(
            view(&Reading::Missing, &settings),
            View::Message {
                line2: "is off",
                ..
            }
        ));
        let device = |key: &str, name: &str, level| Device {
            key: key.into(),
            name: name.into(),
            level: Some(level),
            online: true,
            ..Default::default()
        };
        let reading = Reading::Ok(StatusFile {
            running: true,
            updated_unix: None,
            devices: vec![device("a", "A", 50), device("b", "B", 10)],
        });
        let name_of = |settings: &ButtonSettings| match view(&reading, settings) {
            View::Device { name, .. } => name.map(str::to_owned),
            _ => panic!("no device"),
        };
        assert_eq!(name_of(&settings).unwrap(), "A");
        let gone = ButtonSettings {
            device: "c".into(),
            device_name: "C".into(),
            ..Default::default()
        };
        assert!(matches!(
            view(&reading, &gone),
            View::DeviceGone { name: Some("C") }
        ));

        let mut all = ButtonSettings {
            device_mode: DeviceMode::All,
            show: Show::Lowest,
            names: vec![CustomName {
                key: "old key".into(),
                name: "B".into(),
                text: " Mouse ".into(),
            }],
            ..Default::default()
        };
        assert_eq!(name_of(&all).unwrap(), "Mouse");

        all.device_colors = vec![DeviceColors {
            key: "b".into(),
            colors: Colors {
                color: "#123456".into(),
                ..Default::default()
            },
            ..Default::default()
        }];
        let color = |settings: &ButtonSettings| {
            let (_, look) = view_for(&reading, None, settings, false, &mut None, Instant::now());
            look.colors.color.clone()
        };
        assert_eq!(color(&all), "#123456");
        all.show = Show::Cycle;
        assert_eq!(color(&all), Colors::default().color);
        all.show = Show::Lowest;

        all.show_name = false;
        assert_eq!(name_of(&all), None);
        all.look.icon = IconPlace::Name;
        assert_eq!(name_of(&all).unwrap(), "Mouse");
        all.device_mode = DeviceMode::Several;
        assert!(matches!(
            view(&reading, &all),
            View::Message {
                line2: "chosen",
                ..
            }
        ));
    }
}
