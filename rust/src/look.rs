//! How a button looks: the settings behind its colors, ring and text.

use serde::{Deserialize, Serialize};

pub const WHITE: &str = "#f4f4f5";
pub const GREY: &str = "#8e8e93";
pub const GREEN: &str = "#34c759";
pub const AMBER: &str = "#ffb340";
pub const RED: &str = "#ff453a";

/// What decides the color of the ring.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ColorMode {
    /// White, amber near HaloBattery's low-battery alert, red below it, green while charging.
    Status,
    /// Always the same color.
    Single,
    /// Changes with the battery level, between the empty, half and full colors.
    Level,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum RingStyle {
    /// A ring of even thickness.
    Ring,
    /// From the ring's inner edge out to the edges of the key.
    Outward,
    /// From the ring's outer edge in to the middle.
    Inward,
    /// Everything from the middle to the edges of the key.
    Both,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum CenterText {
    /// "42%"
    Percent,
    /// "42"
    Number,
    /// HaloBattery's estimate of the time left, or the percentage while there is none.
    Time,
    None,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum NamePosition {
    Above,
    Below,
    Inside,
}

/// Where a picture of the kind of device goes.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum IconPlace {
    None,
    /// In the center, with the center text below it.
    Center,
    /// Where the name would be, instead of the name.
    Name,
}

/// One color in `Level` mode. It applies from `at` percent down to the next lower level.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct ColorLevel {
    pub at: f64,
    pub color: String,
    /// Flash while the battery is in this level.
    pub flash: bool,
}

/// The settings a color preset holds. A button has one set, and can have more for single devices.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Colors {
    pub color_mode: ColorMode,
    /// The color in `Single` mode.
    pub color: String,
    /// In `Single` mode, still turn amber and red when the battery is low.
    pub warn_low: bool,
    /// The colors in `Level` mode, in any order.
    pub color_levels: Vec<ColorLevel>,
    /// The colors at 0, 50 and 100%, from before there was a list. Used while the list is empty.
    pub color_empty: String,
    pub color_half: String,
    pub color_full: String,
    /// Change color at each level instead of blending from one to the next.
    pub level_steps: bool,
    /// In `Level` mode, show the colors along the ring instead of using one color for all of it.
    pub gradient: bool,
    /// How long one flash takes, on and off together.
    pub flash_seconds: f64,
    /// Flash the whole ring instead of only its filled part.
    pub flash_whole: bool,
    /// Draw the text in the center / the name in the ring's current color.
    pub color_number: bool,
    pub color_name: bool,
    pub number_color: String,
    pub name_color: String,
    pub track_color: String,
    pub background_color: String,
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::Status,
            color: "#0a84ff".into(),
            warn_low: false,
            color_levels: vec![],
            color_empty: "#ff3b30".into(),
            color_half: "#ffd60a".into(),
            color_full: "#34c759".into(),
            level_steps: false,
            gradient: true,
            flash_seconds: 1.0,
            flash_whole: false,
            color_number: false,
            color_name: false,
            number_color: WHITE.into(),
            name_color: "#d1d1d6".into(),
            track_color: "#2c2c2e".into(),
            background_color: "#000000".into(),
        }
    }
}

/// The defaults draw the key exactly like version 1.0.0-beta.1, which had none of these settings.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Look {
    #[serde(flatten)]
    pub colors: Colors,

    pub ring_style: RingStyle,
    pub ring_width: f64,
    /// Degrees clockwise from the top. The same start and end make a full circle.
    pub start_angle: f64,
    pub end_angle: f64,
    /// Fill from start to end the other way round.
    pub counterclockwise: bool,

    pub center_text: CenterText,
    /// Font sizes in pixels on a 144 pixel key; 0 picks one that fits.
    pub number_size: f64,
    pub name_size: f64,
    pub name_position: NamePosition,
    /// In the styles that reach the edges, also fill the space behind a name above or below the ring.
    pub name_overlap: bool,
    pub icon: IconPlace,
    /// In pixels on a 144 pixel key; 0 picks one that fits.
    pub icon_size: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            colors: Colors::default(),
            ring_style: RingStyle::Ring,
            ring_width: 11.0,
            start_angle: 0.0,
            end_angle: 0.0,
            counterclockwise: false,
            center_text: CenterText::Percent,
            number_size: 0.0,
            name_size: 0.0,
            name_position: NamePosition::Below,
            name_overlap: false,
            icon: IconPlace::None,
            icon_size: 0.0,
        }
    }
}

impl Look {
    /// How many degrees the ring covers when full.
    pub fn sweep(&self) -> f64 {
        let clockwise = (self.end_angle - self.start_angle).rem_euclid(360.0);
        match (clockwise == 0.0, self.counterclockwise) {
            (true, _) => 360.0,
            (false, true) => 360.0 - clockwise,
            (false, false) => clockwise,
        }
    }
}

impl Colors {
    /// The levels from low to high.
    fn levels(&self) -> Vec<ColorLevel> {
        let mut levels = self.color_levels.clone();
        if levels.is_empty() {
            let level = |at: f64, color: &str| ColorLevel {
                at,
                color: color.to_owned(),
                flash: false,
            };
            levels = vec![
                level(0.0, &self.color_empty),
                level(50.0, &self.color_half),
                level(100.0, &self.color_full),
            ];
        }
        levels.sort_by(|a, b| a.at.total_cmp(&b.at));
        levels
    }

    /// The index of the level a battery is in: the lowest one that is not below it.
    fn current(levels: &[ColorLevel], battery: f64) -> usize {
        let above = levels.iter().position(|l| l.at >= battery);
        above.unwrap_or(levels.len() - 1)
    }

    /// The `Level` mode color for a battery level from 0 to 100.
    pub fn level_color(&self, battery: f64) -> String {
        let levels = self.levels();
        let index = Self::current(&levels, battery);
        let upper = &levels[index];
        let to = rgb(&upper.color).unwrap_or(DAMAGED);
        // Nothing to blend with below the lowest level or above the highest.
        if self.level_steps || index == 0 || upper.at <= battery {
            return hex(to);
        }
        let lower = &levels[index - 1];
        let from = rgb(&lower.color).unwrap_or(DAMAGED);
        let t = (battery - lower.at) / (upper.at - lower.at);
        hex([0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * t))
    }

    /// Whether the ring flashes at a battery level.
    pub fn flashes(&self, battery: f64) -> bool {
        let levels = self.levels();
        self.color_mode == ColorMode::Level && levels[Self::current(&levels, battery)].flash
    }
}

/// Stands in for a level color that isn't valid.
const DAMAGED: [f64; 3] = [142.0, 142.0, 147.0];

fn hex(color: [f64; 3]) -> String {
    let [r, g, b] = color.map(|part| part.round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// `color` if it is a "#rrggbb" color, else `fallback`. Everything drawn goes through this, so a
/// damaged setting can't break the picture.
pub fn valid<'a>(color: &'a str, fallback: &'a str) -> &'a str {
    if rgb(color).is_some() {
        color
    } else {
        fallback
    }
}

/// Whether dark text is easier to read on a color than light text.
pub fn is_light(color: &str) -> bool {
    let [r, g, b] = rgb(color).unwrap_or(DAMAGED);
    0.299 * r + 0.587 * g + 0.114 * b > 150.0
}

fn rgb(color: &str) -> Option<[f64; 3]> {
    let hex = color.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    Some([16, 8, 0].map(|shift| f64::from((value >> shift) & 0xff)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_colors_blend() {
        let colors = Colors {
            color_empty: "#ff0000".into(),
            color_half: "#ffff00".into(),
            color_full: "#00ff00".into(),
            ..Default::default()
        };
        assert_eq!(colors.level_color(0.0), "#ff0000");
        assert_eq!(colors.level_color(25.0), "#ff8000");
        assert_eq!(colors.level_color(50.0), "#ffff00");
        assert_eq!(colors.level_color(100.0), "#00ff00");
        assert_eq!(colors.level_color(250.0), "#00ff00");
    }

    #[test]
    fn levels_blend_step_and_flash() {
        let level = |at, color: &str, flash| ColorLevel {
            at,
            color: color.into(),
            flash,
        };
        let mut colors = Colors {
            color_mode: ColorMode::Level,
            color_levels: vec![
                level(20.0, "#ffff00", false),
                level(90.0, "#00ff00", false),
                level(5.0, "#ff0000", true),
            ],
            ..Default::default()
        };
        assert_eq!(colors.level_color(95.0), "#00ff00");
        assert_eq!(colors.level_color(55.0), "#80ff00");
        assert_eq!(colors.level_color(12.5), "#ff8000");
        assert_eq!(colors.level_color(2.0), "#ff0000");
        colors.level_steps = true;
        assert_eq!(colors.level_color(21.0), "#00ff00");
        assert_eq!(colors.level_color(20.0), "#ffff00");
        assert_eq!(colors.level_color(6.0), "#ffff00");
        assert_eq!(colors.level_color(5.0), "#ff0000");
        assert!(colors.flashes(5.0) && colors.flashes(0.0) && !colors.flashes(6.0));
        colors.color_mode = ColorMode::Single;
        assert!(!colors.flashes(5.0));
    }

    #[test]
    fn rejects_bad_colors() {
        assert_eq!(valid("#12aBef", WHITE), "#12aBef");
        for bad in ["", "red", "#fff", "#12345g", "#\"/><x", "#ééé"] {
            assert_eq!(valid(bad, WHITE), WHITE);
        }
    }

    #[test]
    fn sweeps() {
        let sweep = |start_angle, end_angle, counterclockwise| {
            Look {
                start_angle,
                end_angle,
                counterclockwise,
                ..Default::default()
            }
            .sweep()
        };
        assert_eq!(sweep(0.0, 0.0, false), 360.0);
        assert_eq!(sweep(0.0, 360.0, true), 360.0);
        assert_eq!(sweep(225.0, 135.0, false), 270.0);
        assert_eq!(sweep(135.0, 225.0, true), 270.0);
        assert_eq!(sweep(270.0, 90.0, false), 180.0);
    }
}
