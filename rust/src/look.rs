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
    Below,
    Inside,
}

/// The defaults draw the key exactly like version 1.0.0, which had none of these settings.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Look {
    pub color_mode: ColorMode,
    /// The color in `Single` mode.
    pub color: String,
    /// In `Single` mode, still turn amber and red when the battery is low.
    pub warn_low: bool,
    /// The colors in `Level` mode.
    pub color_empty: String,
    pub color_half: String,
    pub color_full: String,
    /// In `Level` mode, blend the colors along the ring instead of using one color for all of it.
    pub gradient: bool,
    /// Draw the text in the center / the name in the ring's current color.
    pub color_number: bool,
    pub color_name: bool,
    pub number_color: String,
    pub name_color: String,
    pub track_color: String,
    pub background_color: String,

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
}

impl Default for Look {
    fn default() -> Self {
        Self {
            color_mode: ColorMode::Status,
            color: "#0a84ff".into(),
            warn_low: false,
            color_empty: "#ff3b30".into(),
            color_half: "#ffd60a".into(),
            color_full: "#34c759".into(),
            gradient: true,
            color_number: false,
            color_name: false,
            number_color: WHITE.into(),
            name_color: "#d1d1d6".into(),
            track_color: "#2c2c2e".into(),
            background_color: "#000000".into(),
            ring_style: RingStyle::Ring,
            ring_width: 11.0,
            start_angle: 0.0,
            end_angle: 0.0,
            counterclockwise: false,
            center_text: CenterText::Percent,
            number_size: 0.0,
            name_size: 0.0,
            name_position: NamePosition::Below,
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

    /// The `Level` mode color for a battery level from 0 to 100.
    pub fn level_color(&self, level: f64) -> String {
        let defaults = Look::default();
        let empty = rgb(&self.color_empty).or(rgb(&defaults.color_empty));
        let half = rgb(&self.color_half).or(rgb(&defaults.color_half));
        let full = rgb(&self.color_full).or(rgb(&defaults.color_full));
        let level = level.clamp(0.0, 100.0);
        let (from, to, t) = if level < 50.0 {
            (empty, half, level / 50.0)
        } else {
            (half, full, (level - 50.0) / 50.0)
        };
        let (from, to) = (from.unwrap_or_default(), to.unwrap_or_default());
        let mix = |i: usize| (from[i] + (to[i] - from[i]) * t).round() as u8;
        format!("#{:02x}{:02x}{:02x}", mix(0), mix(1), mix(2))
    }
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
    fn level_colors_blend() {
        let look = Look {
            color_empty: "#ff0000".into(),
            color_half: "#ffff00".into(),
            color_full: "#00ff00".into(),
            ..Default::default()
        };
        assert_eq!(look.level_color(0.0), "#ff0000");
        assert_eq!(look.level_color(25.0), "#ff8000");
        assert_eq!(look.level_color(50.0), "#ffff00");
        assert_eq!(look.level_color(100.0), "#00ff00");
        assert_eq!(look.level_color(250.0), "#00ff00");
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
