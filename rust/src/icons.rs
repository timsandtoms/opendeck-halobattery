//! Device icons: Lucide's, which are in this program, and the ones picked in HaloBattery's online
//! icon search, which are read from its folder.
//!
//! HaloBattery documents `status.json` for other apps, but not the files read here. If they are
//! missing or change, devices get their Lucide icon.

use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

use base64::Engine;
use serde::Deserialize;

/// The unchanged files from the `lucide-static` package, version 1.17.0, the one HaloBattery uses.
/// See `icons/LICENSE`.
macro_rules! lucide_file {
    ($name:literal) => {
        include_str!(concat!("../icons/", $name, ".svg"))
    };
}

/// What happens to one shape of an icon in its filled version.
#[derive(Clone, Copy)]
enum Part {
    /// Filled, with its line around it.
    Solid,
    /// Stays a line.
    Line,
    /// A line cut out of the solid parts.
    Cut,
    /// A filled shape cut out of the solid parts.
    Hole,
}

/// The ear cups in Lucide's headphones, which are one line together with the band.
const EAR_CUPS: &str = r#"<path d="M3 14h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM21 14h-3a2 2 0 0 0-2 2v3a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2z"/>"#;

/// The file for one of HaloBattery's kinds of device, and what its shapes are when filled. Like in
/// HaloBattery, icons with only lines have no filled version.
fn lucide_icon(kind: &str) -> (&'static str, &'static [Part]) {
    use Part::*;
    match kind {
        "mouse" => (lucide_file!("mouse"), &[Solid, Cut]),
        "keyboard" => (
            lucide_file!("keyboard"),
            &[Cut, Cut, Cut, Cut, Cut, Cut, Cut, Cut, Solid],
        ),
        "headset" => (lucide_file!("headphones"), &[Line]),
        "microphone" => (lucide_file!("mic"), &[Line, Line, Solid]),
        "gamepad" | "dualshock" | "dualsense" => {
            (lucide_file!("gamepad-2"), &[Cut, Cut, Cut, Cut, Solid])
        }
        "speaker" => (lucide_file!("speaker"), &[Solid, Cut, Cut, Cut]),
        "webcam" => (lucide_file!("webcam"), &[Solid, Cut, Line, Line]),
        "health" => (lucide_file!("heart-pulse"), &[Solid, Cut]),
        "smart_home" => (lucide_file!("house"), &[Hole, Solid]),
        "watch" => (lucide_file!("watch"), &[Cut, Solid, Solid, Solid]),
        "display" => (lucide_file!("tv-minimal"), &[Line, Solid]),
        "phone" => (lucide_file!("smartphone"), &[Solid, Cut]),
        "tracker" => (lucide_file!("radar"), &[]),
        // Also for kinds a future HaloBattery adds.
        _ => (lucide_file!("bluetooth"), &[]),
    }
}

/// The shapes in a file, without `<svg ...>` and `</svg>`.
fn shapes(file: &'static str) -> &'static str {
    file.split_once("<svg")
        .and_then(|(_, rest)| rest.split_once('>'))
        .and_then(|(_, rest)| rest.rsplit_once("</svg>"))
        .map_or("", |(shapes, _)| shapes.trim())
}

/// The shapes of the icon for a kind of device, drawn in a 24 x 24 square with lines 2 wide.
pub fn lucide(kind: &str) -> &'static str {
    shapes(lucide_icon(kind).0)
}

/// The filled version of an icon, made from Lucide's shapes. All have lines 2 wide.
#[derive(Debug, Default, PartialEq)]
pub struct Filled {
    pub solid: String,
    pub lines: String,
    pub cuts: String,
    pub holes: String,
}

/// The filled version of the icon for a kind of device, if it has one.
pub fn lucide_filled(kind: &str) -> Option<Filled> {
    let (file, parts) = lucide_icon(kind);
    if parts.is_empty() {
        return None;
    }
    let mut filled = Filled::default();
    if kind == "headset" {
        filled.solid += EAR_CUPS;
    }
    // Lucide's files have one shape on each line.
    for (shape, part) in shapes(file).lines().zip(parts) {
        let group = match part {
            Part::Solid => &mut filled.solid,
            Part::Line => &mut filled.lines,
            Part::Cut => &mut filled.cuts,
            Part::Hole => &mut filled.holes,
        };
        *group += shape.trim();
    }
    Some(filled)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PictureKind {
    /// White on black: how much of the text color each pixel gets.
    Mask,
    /// Has its own colors.
    Color,
    /// Two of them side by side: for a light background, then for a dark one.
    Pair,
}

/// An icon picked in HaloBattery.
#[derive(Debug, PartialEq)]
pub struct Picture {
    pub kind: PictureKind,
    pub data_url: String,
}

impl Picture {
    /// HaloBattery saves 1024 pixel tall PNG files, and doesn't use any over 2 MB.
    const MOST_BYTES: u64 = 2 * 1024 * 1024;

    fn load(path: &Path) -> Option<Self> {
        if std::fs::metadata(path).ok()?.len() > Self::MOST_BYTES {
            return None;
        }
        Self::from_png(&std::fs::read(path).ok()?)
    }

    fn from_png(png: &[u8]) -> Option<Self> {
        // A PNG starts with its signature and size, then its bit depth and color type.
        if !png.starts_with(b"\x89PNG\r\n\x1a\n") || png.get(12..16)? != b"IHDR" {
            return None;
        }
        let number = |at: usize| Some(u32::from_be_bytes(png.get(at..at + 4)?.try_into().ok()?));
        let kind = match (number(16)?, number(20)?, png.get(24)?, png.get(25)?) {
            (1024, 1024, 8, 0) => PictureKind::Mask,
            (1024, 1024, 8, 6) => PictureKind::Color,
            (2048, 1024, 8, 6) => PictureKind::Pair,
            _ => return None,
        };
        let data = base64::engine::general_purpose::STANDARD.encode(png);
        Some(Self {
            kind,
            data_url: format!("data:image/png;base64,{data}"),
        })
    }
}

/// The part of HaloBattery's `config.json` about icons.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Config {
    custom_icons: HashMap<String, serde_json::Value>,
    filled_icons: serde_json::Value,
}

/// The icon settings in one HaloBattery folder, and the icons picked there.
#[derive(Default)]
pub struct HaloBatteryIcons {
    /// When `config.json` was changed, if it could be read.
    modified: Option<SystemTime>,
    /// The name of the icon's folder, by device key.
    names: HashMap<String, String>,
    /// HaloBattery's icon style is "Filled". Only for the built-in icons, not for picked ones.
    pub filled: bool,
    pictures: HashMap<String, Picture>,
}

impl HaloBatteryIcons {
    /// Reads what changed in HaloBattery's folder.
    pub fn update(&mut self, folder: &Path) {
        let config = folder.join("config.json");
        let modified = std::fs::metadata(&config).and_then(|m| m.modified()).ok();
        if modified.is_none() {
            *self = Self::default();
        } else if modified != self.modified
            && let Some((names, filled)) = std::fs::read(&config).ok().and_then(|b| choices(&b))
        {
            self.modified = modified;
            self.names = names;
            self.filled = filled;
            self.pictures
                .retain(|name, _| self.names.values().any(|n| n == name));
        }
        // A picture never changes: another icon gets another name.
        for name in self.names.values() {
            if !self.pictures.contains_key(name) {
                let file = folder.join("iconify/assets").join(name).join("glyph.png");
                if let Some(picture) = Picture::load(&file) {
                    self.pictures.insert(name.clone(), picture);
                }
            }
        }
    }

    /// The icon picked for a device, if there is one and it could be read.
    pub fn get(&self, device_key: &str) -> Option<&Picture> {
        self.pictures.get(self.names.get(device_key)?)
    }
}

/// The names of the picked icons by device key, and whether the built-in icons are filled.
fn choices(config: &[u8]) -> Option<(HashMap<String, String>, bool)> {
    let config = config.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(config);
    let config: Config = serde_json::from_slice(config).ok()?;
    let names = config.custom_icons.into_iter().filter_map(|(key, name)| {
        let name = name.as_str()?;
        // Always 64 hexadecimal digits, so never a path to somewhere else.
        let valid = name.len() == 64 && name.bytes().all(|b| b.is_ascii_hexdigit());
        valid.then(|| (key, name.to_owned()))
    });
    Some((names.collect(), config.filled_icons == true))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HaloBattery's kinds, except Bluetooth: `PictogramIds` in its SettingsParityCatalog.cs.
    const KINDS: [&str; 13] = [
        "mouse",
        "keyboard",
        "microphone",
        "speaker",
        "webcam",
        "health",
        "smart_home",
        "watch",
        "display",
        "tracker",
        "phone",
        "headset",
        "gamepad",
    ];

    /// The start of a PNG file, which is all that is checked.
    fn png(width: u32, height: u32, color_type: u8) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(width.to_be_bytes());
        png.extend(height.to_be_bytes());
        png.extend([8, color_type, 0, 0, 0]);
        png
    }

    #[test]
    fn every_kind_has_an_icon() {
        let other = lucide("bluetooth");
        for kind in KINDS {
            let shapes = lucide(kind);
            assert!(shapes.starts_with('<') && shapes.ends_with("/>"), "{kind}");
            assert!(!shapes.contains("svg") && shapes != other, "{kind}");
        }
        assert_eq!(lucide("dualsense"), lucide("gamepad"));
        assert_eq!(lucide("something new"), other);
    }

    #[test]
    fn filled_icons_use_every_shape() {
        for kind in KINDS {
            let (file, parts) = lucide_icon(kind);
            if kind == "tracker" {
                assert_eq!(lucide_filled(kind), None);
                continue;
            }
            assert_eq!(shapes(file).lines().count(), parts.len(), "{kind}");
            assert!(!lucide_filled(kind).unwrap().solid.is_empty(), "{kind}");
        }
        assert_eq!(lucide_filled("bluetooth"), None);
    }

    #[test]
    fn recognizes_pictures() {
        let kind = |png: &[u8]| Picture::from_png(png).map(|p| p.kind);
        assert_eq!(kind(&png(1024, 1024, 0)), Some(PictureKind::Mask));
        assert_eq!(kind(&png(1024, 1024, 6)), Some(PictureKind::Color));
        assert_eq!(kind(&png(2048, 1024, 6)), Some(PictureKind::Pair));
        assert_eq!(kind(&png(512, 512, 6)), None);
        assert_eq!(kind(&png(1024, 1024, 6)[..25]), None);
        assert_eq!(kind(b"<svg/>"), None);
    }

    #[test]
    fn reads_picked_icons() {
        let folder = std::env::temp_dir().join(format!("halobattery-icons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let mut icons = HaloBatteryIcons::default();
        icons.update(&folder);
        assert_eq!(icons.get("a"), None);

        let (good, missing) = ("0a".repeat(32), "0b".repeat(32));
        let config = format!(
            r#"{{"low": 20, "custom_icons": {{"a": "{good}", "b": "{missing}", "c": "../../x", "d": 5}}}}"#
        );
        std::fs::write(folder.join("config.json"), config).unwrap();
        let asset = folder.join("iconify").join("assets").join(&good);
        std::fs::create_dir_all(&asset).unwrap();
        std::fs::write(asset.join("glyph.png"), png(1024, 1024, 6)).unwrap();
        icons.update(&folder);
        assert_eq!(icons.get("a").unwrap().kind, PictureKind::Color);
        for key in ["b", "c", "d", "e"] {
            assert_eq!(icons.get(key), None);
        }

        // A picture that turns up later is found without a change to config.json.
        let asset = folder.join("iconify").join("assets").join(&missing);
        std::fs::create_dir_all(&asset).unwrap();
        std::fs::write(asset.join("glyph.png"), png(1024, 1024, 0)).unwrap();
        icons.update(&folder);
        assert_eq!(icons.get("b").unwrap().kind, PictureKind::Mask);

        std::fs::remove_file(folder.join("config.json")).unwrap();
        icons.update(&folder);
        assert_eq!(icons.get("a"), None);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn ignores_a_damaged_config() {
        assert!(choices(b"{").is_none());
        assert!(choices(br#"{"custom_icons": []}"#).is_none());
        assert_eq!(choices(b"{}"), Some((HashMap::new(), false)));
        let filled = |config: &[u8]| choices(config).unwrap().1;
        assert!(filled(br#"{"filled_icons": true}"#));
        assert!(!filled(br#"{"filled_icons": "yes"}"#));
    }
}
