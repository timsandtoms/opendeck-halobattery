//! Chooses which device a button shows, for buttons with more than one.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::status::{Device, StatusFile};

/// Which devices a button has.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum DeviceMode {
    One,
    Several,
    All,
}

/// Which of its devices the button shows.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Show {
    /// Each in turn.
    Cycle,
    /// The one with the lowest percentage.
    Lowest,
    /// The one HaloBattery expects to run out first.
    Soonest,
    /// The same one until the button is pressed.
    Manual,
}

/// What pressing the button does, besides re-reading the status file.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Press {
    Next,
    Lowest,
    Soonest,
    Refresh,
}

/// A device picked in the settings panel.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct DeviceRef {
    pub key: String,
    pub name: String,
}

/// One of a button's devices. `device` is `None` while HaloBattery doesn't report it.
#[derive(Clone, Debug)]
pub struct Entry<'a> {
    pub key: &'a str,
    pub name: &'a str,
    pub device: Option<&'a Device>,
}

impl<'a> Entry<'a> {
    pub fn reported(device: &'a Device) -> Self {
        Self {
            key: &device.key,
            name: &device.name,
            device: Some(device),
        }
    }

    fn online(&self) -> bool {
        self.device.is_some_and(|d| d.online)
    }
}

/// The device a button is showing, and since when.
#[derive(Clone, Debug)]
pub struct Shown {
    pub key: String,
    pub since: Instant,
    /// Shown because of a press, so `Lowest` and `Soonest` wait before taking over again.
    pub held: bool,
}

/// The devices picked for a button, in the order they were picked.
pub fn selected<'a>(file: &'a StatusFile, picked: &'a [DeviceRef]) -> Vec<Entry<'a>> {
    let mut entries: Vec<Entry> = Vec::new();
    for wanted in picked {
        // A device whose key changed is found by its name, unless that is another picked device.
        let device = file
            .devices
            .iter()
            .find(|d| d.key == wanted.key)
            .or_else(|| {
                file.devices.iter().find(|d| {
                    !wanted.name.is_empty()
                        && d.name == wanted.name
                        && !picked.iter().any(|p| p.key == d.key)
                })
            });
        let entry = match device {
            Some(device) => Entry::reported(device),
            None => Entry {
                key: &wanted.key,
                name: &wanted.name,
                device: None,
            },
        };
        if !entries.iter().any(|e| e.key == entry.key) {
            entries.push(entry);
        }
    }
    entries
}

/// Leaves out devices that are off or not reported, unless that would leave none.
pub fn skip_offline(entries: Vec<Entry>) -> Vec<Entry> {
    if entries.iter().any(Entry::online) {
        entries.into_iter().filter(Entry::online).collect()
    } else {
        entries
    }
}

fn lowest(entries: &[Entry]) -> usize {
    let level = |e: &Entry| e.device.filter(|d| d.online).and_then(|d| d.level);
    (0..entries.len())
        .filter(|&i| level(&entries[i]).is_some())
        .min_by_key(|&i| level(&entries[i]))
        .unwrap_or(0)
}

/// HaloBattery has no estimate for a device that is charging or that it hasn't watched for long
/// enough. When no device has one, this is the lowest percentage instead.
fn soonest(entries: &[Entry]) -> usize {
    let left = |e: &Entry| e.device.filter(|d| d.online).and_then(|d| d.seconds_left);
    (0..entries.len())
        .filter(|&i| left(&entries[i]).is_some())
        .min_by_key(|&i| left(&entries[i]))
        .unwrap_or_else(|| lowest(entries))
}

/// The index of the device to show now, which is also stored in `shown`. `entries` can't be empty.
pub fn choose(
    entries: &[Entry],
    show: Show,
    press: Press,
    every: Duration,
    pressed: bool,
    shown: &mut Option<Shown>,
    now: Instant,
) -> usize {
    let current = shown
        .as_ref()
        .and_then(|s| entries.iter().position(|e| e.key == s.key));
    let next = |i: usize| (i + 1) % entries.len();
    // The refresh loop wakes about once a second, so don't miss a turn by a few milliseconds.
    let waited = shown.as_ref().is_some_and(|s| {
        now.saturating_duration_since(s.since) + Duration::from_millis(200) >= every
    });
    let held = current.is_some() && shown.as_ref().is_some_and(|s| s.held);

    let by_press = match (pressed, press) {
        (false, _) | (_, Press::Refresh) => None,
        (_, Press::Next) => Some(current.map_or(0, next)),
        (_, Press::Lowest) => Some(lowest(entries)),
        (_, Press::Soonest) => Some(soonest(entries)),
    };
    if let Some(index) = by_press {
        *shown = Some(Shown {
            key: entries[index].key.to_owned(),
            since: now,
            held: true,
        });
        return index;
    }

    let (index, held) = match (show, current) {
        (Show::Cycle, Some(i)) => (if waited { next(i) } else { i }, false),
        (Show::Manual, Some(i)) => (i, false),
        (Show::Lowest | Show::Soonest, Some(i)) if held && !waited => (i, true),
        (Show::Lowest, _) => (lowest(entries), false),
        (Show::Soonest, _) => (soonest(entries), false),
        (Show::Manual, None) if press == Press::Lowest => (lowest(entries), false),
        (Show::Manual, None) if press == Press::Soonest => (soonest(entries), false),
        (Show::Cycle | Show::Manual, None) => (0, false),
    };
    let restart = current != Some(index) || (show == Show::Cycle && waited);
    *shown = Some(Shown {
        key: entries[index].key.to_owned(),
        since: match shown {
            Some(s) if !restart => s.since,
            _ => now,
        },
        held,
    });
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY: Duration = Duration::from_secs(10);

    fn device(key: &str, level: Option<i64>, seconds_left: Option<i64>) -> Device {
        Device {
            key: key.into(),
            name: format!("Name {key}"),
            level,
            seconds_left,
            online: true,
            ..Default::default()
        }
    }

    fn devices() -> Vec<Device> {
        vec![
            device("a", Some(80), Some(3600)),
            device("b", Some(20), Some(90000)),
            device("c", None, None),
        ]
    }

    /// Runs `choose` over (seconds, pressed) steps and returns the keys it showed.
    fn run(show: Show, press: Press, steps: &[(u64, bool)]) -> String {
        let devices = devices();
        let entries: Vec<Entry> = devices.iter().map(Entry::reported).collect();
        let start = Instant::now();
        let mut shown = None;
        steps
            .iter()
            .map(|&(at, pressed)| {
                let now = start + Duration::from_secs(at);
                entries[choose(&entries, show, press, EVERY, pressed, &mut shown, now)].key
            })
            .collect()
    }

    #[test]
    fn cycles() {
        let steps = [
            (0, false),
            (9, false),
            (10, false),
            (19, false),
            (20, false),
            (30, false),
        ];
        assert_eq!(run(Show::Cycle, Press::Next, &steps), "aabbca");
        // A press moves on at once and restarts the wait.
        let steps = [(0, false), (5, true), (10, false), (15, false)];
        assert_eq!(run(Show::Cycle, Press::Next, &steps), "abbc");
    }

    #[test]
    fn follows_lowest_and_returns_after_a_press() {
        let steps = [(0, false), (1, true), (5, true), (14, false), (15, false)];
        assert_eq!(run(Show::Lowest, Press::Next, &steps), "bcaab");
        assert_eq!(run(Show::Soonest, Press::Lowest, &steps), "abbba");
        assert_eq!(run(Show::Soonest, Press::Refresh, &steps), "aaaaa");
    }

    #[test]
    fn manual_waits_for_a_press() {
        let steps = [
            (0, false),
            (99, false),
            (100, true),
            (300, false),
            (301, true),
            (302, true),
        ];
        assert_eq!(run(Show::Manual, Press::Next, &steps), "aabbca");
        assert_eq!(run(Show::Manual, Press::Lowest, &steps[..2]), "bb");
    }

    #[test]
    fn soonest_falls_back_to_lowest() {
        let devices = [device("a", Some(80), None), device("b", Some(20), None)];
        let entries: Vec<Entry> = devices.iter().map(Entry::reported).collect();
        assert_eq!(soonest(&entries), 1);
    }

    #[test]
    fn selects_by_key_then_name() {
        let file = StatusFile {
            devices: devices(),
            ..Default::default()
        };
        let pick = |key: &str, name: &str| DeviceRef {
            key: key.into(),
            name: name.into(),
        };
        // "old" changed its key, "gone" isn't reported, and "x" has the name of another picked device.
        let picked = [
            pick("c", "Name c"),
            pick("old", "Name a"),
            pick("gone", "Gone"),
            pick("x", "Name c"),
        ];
        let entries = selected(&file, &picked);
        let keys: Vec<_> = entries.iter().map(|e| e.key).collect();
        assert_eq!(keys, ["c", "a", "gone", "x"]);
        assert!(entries[1].device.is_some() && entries[3].device.is_none());
        assert_eq!(skip_offline(entries).len(), 2);
        assert_eq!(skip_offline(selected(&file, &picked[2..3])).len(), 1);
    }
}
