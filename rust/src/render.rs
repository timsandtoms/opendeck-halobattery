//! Draws the button image as an SVG, sent to OpenDeck as a data URL.

use base64::Engine;

use crate::look::{
    AMBER, CenterText, ColorMode, GREEN, GREY, Look, NamePosition, RED, RingStyle, WHITE, valid,
};
use crate::status::Device;

const SIZE: f64 = 144.0;
const CX: f64 = SIZE / 2.0;
const FONT: &str = "'Segoe UI', 'Segoe UI Variable', Arial, sans-serif";
/// The inside radius the automatic text sizes were chosen for. Smaller rings get smaller text.
const TEXT_RADIUS: f64 = 38.5;

/// Everything the button can show. `name` is `None` when names are turned off.
pub enum View<'a> {
    Device {
        device: &'a Device,
        name: Option<&'a str>,
        stale: bool,
    },
    /// The device chosen for this button is not in the status file right now
    /// (switched off, or hidden in HaloBattery).
    DeviceGone { name: Option<&'a str> },
    /// Two short lines of text explaining a problem.
    Message { line1: &'a str, line2: &'a str },
}

pub fn data_url(view: &View, look: &Look) -> String {
    let svg = svg(view, look);
    format!(
        "data:image/svg+xml;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(svg)
    )
}

pub fn svg(view: &View, look: &Look) -> String {
    let background = valid(&look.background_color, "#000000");
    let body = match view {
        View::Device {
            device,
            name,
            stale,
        } => device_body(device, *name, *stale, look),
        View::DeviceGone { name } => {
            let shape = Shape::new(look, name.is_some());
            let mut s = shape.track(true);
            s += &shape.center_text(shape.text_y(name.is_some(), false), "--", GREY, 34.0);
            if let Some(name) = name {
                s += &shape.name_text(name, GREY);
            }
            s
        }
        View::Message { line1, line2 } => {
            // Always the plain ring, so the text is readable with any look.
            let plain = Look {
                track_color: look.track_color.clone(),
                background_color: look.background_color.clone(),
                ..Default::default()
            };
            let shape = Shape::new(&plain, false);
            let color = valid(&look.number_color, WHITE);
            let line = |y: f64, text: &str| shape.text(CX, y, 19.0, 600, color, &escape(text));
            shape.track(true) + &line(shape.cy - 3.0, line1) + &line(shape.cy + 19.0, line2)
        }
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" viewBox="0 0 {SIZE} {SIZE}"><rect width="{SIZE}" height="{SIZE}" fill="{background}"/>{body}</svg>"##
    )
}

fn device_body(device: &Device, name: Option<&str>, stale: bool, look: &Look) -> String {
    let shape = Shape::new(look, name.is_some());
    let level = device.level.filter(|l| (0..=100).contains(l));
    let fraction = match (level, device.full) {
        (_, true) => 1.0,
        (Some(l), _) => l as f64 / 100.0,
        (None, _) => 0.0,
    };

    // The color for this battery level, before greying out devices that are off.
    let level_known = level.is_some() || device.full;
    let color = current_color(device, level, look);
    let grey = !device.online || stale;
    let ring_color = if grey { GREY } else { &color };

    let mut s = String::new();
    // Asleep devices (HaloBattery keeps their last level) and old readings are dimmed.
    let dim = device.asleep || stale || !device.online;
    if dim {
        s += r#"<g opacity="0.5">"#;
    }

    s += &shape.track(false);
    if fraction > 0.0 {
        let blend = look.color_mode == ColorMode::Level && look.gradient && !grey;
        s += &shape.fill(fraction, ring_color, blend);
    }

    let number = level.or(device.full.then_some(100));
    let label = match (device.online, number) {
        (false, _) => "--".to_owned(),
        (true, None) => String::new(),
        (true, Some(l)) => match (look.center_text, device.seconds_left) {
            (CenterText::Number, _) => l.to_string(),
            (CenterText::Time, Some(seconds)) => time_left(seconds),
            _ => format!("{l}%"),
        },
    };
    let text_color = if !device.online {
        GREY
    } else if look.color_number && level_known {
        ring_color
    } else {
        valid(&look.number_color, WHITE)
    };
    let bolt_color = if look.color_mode == ColorMode::Status {
        GREEN
    } else {
        &color
    };

    let charging = device.charging && device.online;
    let has_name = name.is_some();
    if charging && (label.is_empty() || look.center_text == CenterText::None) {
        let scale = 1.6 * shape.text_scale;
        s += &shape.bolt(shape.text_y(has_name, false), scale, bolt_color);
    } else if charging {
        let y = shape.text_y(has_name, true);
        s += &shape.bolt(
            y - 31.0 * shape.text_scale,
            0.75 * shape.text_scale,
            bolt_color,
        );
        let size = if label.len() > 3 { 30.0 } else { 34.0 };
        s += &shape.center_text(y, &label, text_color, size);
    } else if look.center_text != CenterText::None {
        let (label, size) = match label.len() {
            0 => ("?", 34.0),
            1..=3 => (label.as_str(), 36.0),
            _ => (label.as_str(), 32.0),
        };
        s += &shape.center_text(shape.text_y(has_name, false), label, text_color, size);
    }

    if device.asleep && device.online {
        // A small "z" in the corner marks a sleeping device.
        s += &shape.text(
            128.0,
            26.0,
            22.0,
            700,
            valid(&look.number_color, WHITE),
            "z",
        );
    }

    if let Some(name) = name {
        let color = if look.color_name && level_known && !grey {
            &color
        } else if dim {
            GREY
        } else {
            valid(&look.name_color, WHITE)
        };
        s += &shape.name_text(name, color);
    }
    if dim {
        s += "</g>";
    }
    s
}

fn current_color(device: &Device, level: Option<i64>, look: &Look) -> String {
    let low = device.low_alert_at.unwrap_or(15).clamp(0, 100);
    let plugged_in = device.charging || device.full;
    let warning = match level {
        Some(l) if !plugged_in && l <= low => Some(RED),
        Some(l) if !plugged_in && l <= low + 10 => Some(AMBER),
        _ => None,
    };
    match look.color_mode {
        ColorMode::Status if plugged_in => GREEN.to_owned(),
        ColorMode::Status => warning.unwrap_or(WHITE).to_owned(),
        ColorMode::Single => warning
            .filter(|_| look.warn_low)
            .unwrap_or(valid(&look.color, WHITE))
            .to_owned(),
        ColorMode::Level if device.full => look.level_color(100.0),
        ColorMode::Level => look.level_color(level.unwrap_or(100) as f64),
    }
}

/// "3d", "5h" or "45m"
fn time_left(seconds: i64) -> String {
    let minutes = seconds.max(0) / 60;
    match minutes {
        0..60 => format!("{minutes}m"),
        60..2880 => format!("{}h", minutes / 60),
        _ => format!("{}d", minutes / 1440),
    }
}

/// Where everything goes on the key, for one button's look.
struct Shape<'a> {
    look: &'a Look,
    cy: f64,
    /// The ring's outer and inner radius.
    outer: f64,
    inner: f64,
    /// The height left above the name, which the outward style fills.
    height: f64,
    name_size: f64,
    text_scale: f64,
}

impl<'a> Shape<'a> {
    fn new(look: &'a Look, has_name: bool) -> Self {
        let below = has_name && look.name_position == NamePosition::Below;
        let name_size = if look.name_size > 0.0 {
            look.name_size.clamp(8.0, 40.0)
        } else if below {
            18.0
        } else {
            15.0
        };
        let (mut cy, outer, height) = if below {
            // A name bigger than the usual 18 pixels pushes the ring up and makes it smaller.
            let extra = (name_size - 18.0).max(0.0);
            (60.0 - extra / 2.0, 49.5 - extra / 2.0, 114.0 - extra)
        } else {
            (72.0, 57.5, SIZE)
        };
        if look.ring_style == RingStyle::Outward {
            cy = height / 2.0;
        }
        let inner = outer - look.ring_width.clamp(2.0, 30.0);
        let room = match look.ring_style {
            RingStyle::Inward => outer,
            _ => inner,
        };
        Self {
            look,
            cy,
            outer,
            inner,
            height,
            name_size,
            text_scale: (room / TEXT_RADIUS).min(1.0),
        }
    }

    /// Puts shapes drawn around (0, 0), with angle 0 to the right, in their place on the key.
    fn place(&self, content: &str) -> String {
        let flip = if self.look.counterclockwise { -1 } else { 1 };
        let group = format!(
            r#"<g transform="translate({CX} {}) rotate({}) scale(1 {flip})">{content}</g>"#,
            self.cy,
            self.look.start_angle - 90.0,
        );
        if self.look.ring_style == RingStyle::Outward {
            format!(
                r#"<clipPath id="key"><rect width="{SIZE}" height="{}"/></clipPath><g clip-path="url(#key)">{group}</g>"#,
                self.height
            )
        } else {
            group
        }
    }

    /// The unfilled ring. A dashed one means there is nothing to show.
    fn track(&self, dashed: bool) -> String {
        let color = valid(&self.look.track_color, "#2c2c2e");
        let sweep = self.look.sweep();
        if dashed && self.look.ring_style == RingStyle::Ring {
            let r = (self.outer + self.inner) / 2.0;
            let width = self.outer - self.inner;
            return self.place(&format!(
                r#"<path d="{}" fill="none" stroke="{color}" stroke-width="{width}" stroke-dasharray="6 7"/>"#,
                arc(r, 0.0, sweep, true)
            ));
        }
        self.place(&self.piece(0.0, sweep, color, true))
    }

    /// The part of the ring for the battery level, from 0 to 1.
    fn fill(&self, fraction: f64, color: &str, blend: bool) -> String {
        let sweep = self.look.sweep();
        let end = sweep * fraction;
        if !blend {
            return self.place(&self.piece(0.0, end, color, true));
        }
        // SVG has no gradient that follows a circle, so draw short pieces. Each reaches a little
        // under the next one, which hides the seams.
        let color_at = |angle: f64| self.look.level_color(angle / sweep * 100.0);
        let steps = (end / 3.0).ceil().max(1.0);
        let mut s = String::new();
        if self.look.ring_style == RingStyle::Ring {
            s += &self.dot(0.0, &color_at(0.0));
            s += &self.dot(end, &color_at(end));
        }
        for i in 0..steps as usize {
            let from = end * i as f64 / steps;
            let to = end * (i + 1) as f64 / steps;
            let color = color_at((from + to) / 2.0);
            s += &self.piece(from, (to + 0.8).min(end), &color, false);
        }
        self.place(&s)
    }

    /// One piece of the ring between two angles, in the button's ring style.
    fn piece(&self, from: f64, to: f64, color: &str, round_ends: bool) -> String {
        if self.look.ring_style == RingStyle::Ring {
            let cap = if round_ends { "round" } else { "butt" };
            return format!(
                r#"<path d="{}" fill="none" stroke="{color}" stroke-width="{}" stroke-linecap="{cap}"/>"#,
                arc((self.outer + self.inner) / 2.0, from, to, true),
                self.outer - self.inner,
            );
        }
        let (inner, outer) = match self.look.ring_style {
            // Past the corners; the part outside the key is cut off.
            RingStyle::Outward => (self.inner, SIZE),
            _ => (0.0, self.outer),
        };
        let full_circle = to - from >= 360.0;
        let mut d = arc(outer, from, to, true);
        if inner > 0.0 {
            if full_circle {
                d += "Z";
            }
            d += &arc(inner, to, from, full_circle);
        } else if !full_circle {
            d += "L0 0";
        }
        format!(r#"<path d="{d}Z" fill="{color}" fill-rule="evenodd"/>"#)
    }

    /// A round end for a ring drawn in pieces.
    fn dot(&self, angle: f64, color: &str) -> String {
        let (x, y) = point((self.outer + self.inner) / 2.0, angle);
        let r = (self.outer - self.inner) / 2.0;
        format!(r#"<circle cx="{x:.2}" cy="{y:.2}" r="{r}" fill="{color}"/>"#)
    }

    /// The middle of the text in the center, which moves up for a name and down for a bolt.
    fn text_y(&self, has_name: bool, bolt: bool) -> f64 {
        let inside = has_name && self.look.name_position == NamePosition::Inside;
        let offset = match (inside, bolt) {
            (false, false) => 0.0,
            (false, true) => 6.0,
            (true, false) => -8.0,
            (true, true) => -1.0,
        };
        self.cy + offset * self.text_scale
    }

    /// `automatic` is the size to use when the button has no size of its own.
    fn center_text(&self, y: f64, text: &str, color: &str, automatic: f64) -> String {
        let size = if self.look.number_size > 0.0 {
            self.look.number_size.clamp(8.0, 80.0)
        } else {
            (automatic * self.text_scale).round()
        };
        // A smaller percent sign keeps "100%" inside the ring.
        let content = match text.strip_suffix('%') {
            Some(number) => format!(
                r#"{}<tspan font-size="{:.1}">%</tspan>"#,
                escape(number),
                size * 0.6
            ),
            None => escape(text),
        };
        // Baseline offset that visually centres digits for these fonts.
        self.text(CX, y + size * 0.36, size, 700, color, &content)
    }

    fn name_text(&self, name: &str, color: &str) -> String {
        let (y, room, smallest) = if self.look.name_position == NamePosition::Below {
            (134.0, 138.0, 13.0)
        } else {
            // The width of the circle at the bottom of the text.
            let radius = if self.look.ring_style == RingStyle::Inward {
                self.outer
            } else {
                self.inner
            };
            let down = 25.0 * self.text_scale;
            let half = (radius * radius - down * down).max(0.0).sqrt();
            (self.cy + down, 2.0 * half - 2.0, 10.0)
        };
        let mut size = self.name_size;
        if self.look.name_size <= 0.0 {
            // Automatic: make a long name smaller before cutting it off.
            size = (room / text_width(name.trim())).clamp(smallest, size);
        }
        let name = shorten(name, room / size);
        self.text(
            CX,
            y,
            (size * 10.0).floor() / 10.0,
            600,
            color,
            &escape(&name),
        )
    }

    /// Text centered on `x`. `content` must already be escaped.
    fn text(&self, x: f64, y: f64, size: f64, weight: u32, color: &str, content: &str) -> String {
        // On top of a filled area, an outline keeps text readable in any color.
        let outline = if self.look.ring_style == RingStyle::Ring {
            String::new()
        } else {
            format!(
                r#" stroke="{}" stroke-width="5" stroke-linejoin="round" paint-order="stroke""#,
                valid(&self.look.background_color, "#000000")
            )
        };
        format!(
            r#"<text x="{x}" y="{y:.1}" text-anchor="middle" font-family="{FONT}" font-size="{size}" font-weight="{weight}" fill="{color}"{outline}>{content}</text>"#
        )
    }

    /// A lightning bolt centered on `y`; `scale` 1.0 is about 30 px tall.
    fn bolt(&self, y: f64, scale: f64, color: &str) -> String {
        let outline = if self.look.ring_style == RingStyle::Ring {
            String::new()
        } else {
            format!(
                r#" stroke="{}" stroke-width="{:.1}" stroke-linejoin="round" paint-order="stroke""#,
                valid(&self.look.background_color, "#000000"),
                5.0 / scale
            )
        };
        format!(
            r#"<path transform="translate({CX} {y:.1}) scale({scale:.3}) translate(-10 -15)" d="M12 0 L1 17 H9 L7 30 L19 12 H11 Z" fill="{color}"{outline}/>"#
        )
    }
}

fn point(r: f64, degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (r * cos, r * sin)
}

/// Path commands for an arc around (0, 0). `start` moves to its first point instead of drawing a
/// line there.
fn arc(r: f64, from: f64, to: f64, start: bool) -> String {
    let (x, y) = point(r, from);
    let mut d = format!("{}{x:.2} {y:.2}", if start { "M" } else { "L" });
    // One arc command can't draw a full circle, so use steps of at most a third.
    let steps = ((to - from).abs() / 120.0).ceil().max(1.0);
    let direction = u8::from(to > from);
    for i in 1..=steps as usize {
        let (x, y) = point(r, from + (to - from) * i as f64 / steps);
        d += &format!("A{r} {r} 0 0 {direction} {x:.2} {y:.2}");
    }
    d
}

/// The approximate width of semibold text at font size 1. The plugin can't measure text, so this
/// leans towards too wide.
fn text_width(text: &str) -> f64 {
    text.chars()
        .map(|c| match c {
            ' ' | 'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' => 0.3,
            'f' | 'r' | 't' | '-' | '(' | ')' | '/' => 0.4,
            'm' | 'M' | '@' | '%' | '…' => 0.9,
            'w' | 'O' | 'Q' | 'G' | 'D' | 'N' | 'H' | 'U' => 0.76,
            'W' => 1.0,
            'A'..='Z' => 0.66,
            c if c.is_ascii() => 0.6,
            // Accented letters, Greek and Cyrillic.
            '\u{80}'..='\u{52f}' => 0.7,
            // Mostly Chinese, Japanese, Korean and emoji.
            _ => 1.05,
        })
        .sum::<f64>()
        .max(0.1)
}

/// Cuts off text wider than `width` (at font size 1).
fn shorten(text: &str, width: f64) -> String {
    let text = text.trim();
    // Allow for rounding when the size was chosen to fit exactly.
    if text_width(text) <= width + 0.01 {
        return text.to_owned();
    }
    let mut short = String::new();
    for c in text.chars() {
        short.push(c);
        if text_width(&short) + text_width("…") > width {
            short.pop();
            break;
        }
    }
    format!("{}…", short.trim_end())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mouse(level: i64) -> Device {
        Device {
            name: "G Pro Wireless".into(),
            level: Some(level),
            online: true,
            low_alert_at: Some(15),
            ..Default::default()
        }
    }

    fn draw(device: &Device, look: &Look) -> String {
        svg(
            &View::Device {
                device,
                name: Some(&device.name),
                stale: false,
            },
            look,
        )
    }

    #[test]
    fn shortens_long_names() {
        assert_eq!(shorten("Mouse", 7.7), "Mouse");
        assert_eq!(shorten(" G Pro Wireless ", 7.7), "G Pro Wireless");
        assert_eq!(shorten("A very long device name", 7.7), "A very long d…");
        assert_eq!(shorten("無線マウスとキーボード", 5.0), "無線マ…");
    }

    #[test]
    fn long_names_shrink_unless_a_size_is_set() {
        let device = Device {
            name: "HyperX Cloud III Wireless".into(),
            ..mouse(50)
        };
        let auto = draw(&device, &Look::default());
        assert!(auto.contains("font-size=\"13\"") && !auto.contains("font-size=\"18\""));
        let look = Look {
            name_size: 24.0,
            ..Default::default()
        };
        assert!(draw(&device, &look).contains("font-size=\"24\""));
    }

    #[test]
    fn escapes_names() {
        let device = Device {
            name: "<Tom & Jerry>".into(),
            ..mouse(50)
        };
        assert!(draw(&device, &Look::default()).contains("&lt;Tom &amp; Jerry&gt;"));
    }

    #[test]
    fn colors() {
        let color = |device: &Device, look: &Look| current_color(device, device.level, look);
        let status = Look::default();
        assert_eq!(color(&mouse(80), &status), WHITE);
        assert_eq!(color(&mouse(22), &status), AMBER);
        assert_eq!(color(&mouse(9), &status), RED);
        let charging = Device {
            charging: true,
            ..mouse(9)
        };
        assert_eq!(color(&charging, &status), GREEN);

        let mut single = Look {
            color_mode: ColorMode::Single,
            color: "#123456".into(),
            ..Default::default()
        };
        assert_eq!(color(&mouse(9), &single), "#123456");
        single.warn_low = true;
        assert_eq!(color(&mouse(9), &single), RED);
        assert_eq!(color(&charging, &single), "#123456");
    }

    #[test]
    fn center_texts() {
        let text = |center_text| {
            let device = Device {
                seconds_left: Some(5 * 3600 + 1800),
                ..mouse(42)
            };
            let look = Look {
                center_text,
                ..Default::default()
            };
            draw(&device, &look)
        };
        assert!(text(CenterText::Percent).contains(">42<tspan"));
        assert!(text(CenterText::Number).contains(">42</text>"));
        assert!(text(CenterText::Time).contains(">5h</text>"));
        assert!(!text(CenterText::None).contains(">42"));
        assert_eq!(time_left(59 * 60), "59m");
        assert_eq!(time_left(3 * 86400), "3d");
    }

    /// Writes sample button images to `target/previews` for a visual check:
    /// `cargo test write_previews -- --ignored`
    #[test]
    #[ignore]
    fn write_previews() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("previews");
        std::fs::create_dir_all(&dir).unwrap();
        let write = |file: &str, view: View, look: &Look| {
            std::fs::write(dir.join(format!("{file}.svg")), svg(&view, look)).unwrap();
        };

        let look = Look::default();
        let states = [
            ("normal", mouse(76)),
            ("amber", mouse(22)),
            ("low", mouse(9)),
            (
                "charging",
                Device {
                    charging: true,
                    ..mouse(54)
                },
            ),
            (
                "charging-unknown",
                Device {
                    level: None,
                    charging: true,
                    ..mouse(0)
                },
            ),
            (
                "full",
                Device {
                    full: true,
                    ..mouse(100)
                },
            ),
            (
                "asleep",
                Device {
                    asleep: true,
                    ..mouse(61)
                },
            ),
            (
                "offline",
                Device {
                    level: None,
                    online: false,
                    ..mouse(0)
                },
            ),
        ];
        let level = Look {
            color_mode: ColorMode::Level,
            ..Default::default()
        };
        let looks = [
            ("level", level.clone()),
            (
                "gauge",
                Look {
                    start_angle: 225.0,
                    end_angle: 135.0,
                    color_number: true,
                    ..level.clone()
                },
            ),
            (
                "outward",
                Look {
                    ring_style: RingStyle::Outward,
                    ..level.clone()
                },
            ),
            (
                "inward",
                Look {
                    ring_style: RingStyle::Inward,
                    ..level.clone()
                },
            ),
            (
                "single",
                Look {
                    color_mode: ColorMode::Single,
                    color_number: true,
                    color_name: true,
                    center_text: CenterText::Number,
                    ..Default::default()
                },
            ),
            (
                "inside",
                Look {
                    name_position: NamePosition::Inside,
                    ..level.clone()
                },
            ),
            (
                "outward-inside",
                Look {
                    name_position: NamePosition::Inside,
                    ring_style: RingStyle::Outward,
                    start_angle: 180.0,
                    end_angle: 180.0,
                    counterclockwise: true,
                    ..level.clone()
                },
            ),
            (
                "light",
                Look {
                    color_full: "#248a3d".into(),
                    color_half: "#e0a800".into(),
                    color_empty: "#d70015".into(),
                    number_color: "#1c1c1e".into(),
                    name_color: "#3a3a3c".into(),
                    track_color: "#d1d1d6".into(),
                    background_color: "#f2f2f7".into(),
                    ..level.clone()
                },
            ),
            (
                "big-name",
                Look {
                    name_size: 28.0,
                    ring_width: 20.0,
                    ..level.clone()
                },
            ),
        ];
        for (file, device) in &states {
            let view = |name| View::Device {
                device,
                name,
                stale: false,
            };
            write(file, view(Some(&device.name)), &look);
            for (style, look) in &looks {
                write(&format!("{style}-{file}"), view(Some(&device.name)), look);
            }
        }
        for (style, look) in [("normal", &look)]
            .into_iter()
            .chain(looks.iter().map(|(n, l)| (*n, l)))
        {
            let device = mouse(76);
            let view = View::Device {
                device: &device,
                name: None,
                stale: false,
            };
            write(&format!("{style}-no-name"), view, look);
            write(
                &format!("{style}-gone"),
                View::DeviceGone {
                    name: Some("Headset"),
                },
                look,
            );
        }
        let message = View::Message {
            line1: "Status file",
            line2: "is off",
        };
        write("message", message, &look);
    }
}
