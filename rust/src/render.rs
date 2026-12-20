//! Draws the button image as an SVG, sent to OpenDeck as a data URL.

use base64::Engine;

use crate::status::Device;

const SIZE: f64 = 144.0;
const FONT: &str = "'Segoe UI', 'Segoe UI Variable', Arial, sans-serif";

const TRACK: &str = "#2c2c2e";
const WHITE: &str = "#f4f4f5";
const GREY: &str = "#8e8e93";
const GREEN: &str = "#34c759";
const AMBER: &str = "#ffb340";
const RED: &str = "#ff453a";

/// Everything the button can show.
pub enum View<'a> {
    Device {
        device: &'a Device,
        show_name: bool,
        stale: bool,
    },
    /// The device chosen for this button is not in the status file right now
    /// (switched off, or hidden in HaloBattery).
    DeviceGone { name: &'a str, show_name: bool },
    /// Two short lines of text explaining a problem.
    Message { line1: &'a str, line2: &'a str },
}

pub fn data_url(view: &View) -> String {
    let svg = svg(view);
    format!(
        "data:image/svg+xml;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(svg)
    )
}

pub fn svg(view: &View) -> String {
    let body = match view {
        View::Device {
            device,
            show_name,
            stale,
        } => device_body(device, *show_name, *stale),
        View::DeviceGone { name, show_name } => {
            let (cy, r) = ring_geometry(*show_name);
            let mut s = ring_track(cy, r, true);
            s += &center_text(cy, "--", GREY, 34.0);
            if *show_name {
                s += &name_text(name, GREY);
            }
            s
        }
        View::Message { line1, line2 } => {
            let (cy, r) = ring_geometry(false);
            let mut s = ring_track(cy, r, true);
            s += &format!(
                r#"<text x="72" y="{y1}" text-anchor="middle" font-family="{FONT}" font-size="19" font-weight="600" fill="{WHITE}">{l1}</text><text x="72" y="{y2}" text-anchor="middle" font-family="{FONT}" font-size="19" font-weight="600" fill="{WHITE}">{l2}</text>"#,
                y1 = cy - 3.0,
                y2 = cy + 19.0,
                l1 = escape(line1),
                l2 = escape(line2),
            );
            s
        }
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" viewBox="0 0 {SIZE} {SIZE}"><rect width="{SIZE}" height="{SIZE}" fill="#000000"/>{body}</svg>"##
    )
}

fn device_body(device: &Device, show_name: bool, stale: bool) -> String {
    let (cy, r) = ring_geometry(show_name);
    let low = device.low_alert_at.unwrap_or(15).clamp(0, 100);
    let level = device.level.filter(|l| (0..=100).contains(l));

    let color = if !device.online || stale {
        GREY
    } else if device.charging || device.full {
        GREEN
    } else {
        match level {
            Some(l) if l <= low => RED,
            Some(l) if l <= low + 10 => AMBER,
            _ => WHITE,
        }
    };

    let mut s = String::new();
    // Asleep devices (HaloBattery keeps their last level) and old readings are dimmed.
    let dim = device.asleep || stale || !device.online;
    if dim {
        s += r#"<g opacity="0.5">"#;
    }

    s += &ring_track(cy, r, false);
    let fraction = match (level, device.full) {
        (_, true) => 1.0,
        (Some(l), _) => l as f64 / 100.0,
        (None, _) => 0.0,
    };
    if fraction > 0.0 {
        let circumference = 2.0 * std::f64::consts::PI * r;
        let filled = circumference * fraction;
        s += &format!(
            r#"<circle cx="72" cy="{cy}" r="{r}" fill="none" stroke="{color}" stroke-width="11" stroke-linecap="round" stroke-dasharray="{filled:.2} {circumference:.2}" transform="rotate(-90 72 {cy})"/>"#
        );
    }

    let label = if !device.online {
        "--".to_owned()
    } else {
        match level {
            Some(l) => format!("{l}%"),
            None if device.full => "100%".to_owned(),
            None => String::new(),
        }
    };

    if device.charging && device.online {
        if label.is_empty() {
            s += &bolt(72.0, cy, 1.6, GREEN);
        } else {
            s += &bolt(72.0, cy - 25.0, 0.75, GREEN);
            s += &center_text(
                cy + 6.0,
                &label,
                WHITE,
                if label.len() > 3 { 30.0 } else { 34.0 },
            );
        }
    } else if label.is_empty() {
        s += &center_text(cy, "?", WHITE, 34.0);
    } else {
        s += &center_text(
            cy,
            &label,
            if device.online { WHITE } else { GREY },
            if label.len() > 3 { 32.0 } else { 36.0 },
        );
    }

    if device.asleep && device.online {
        // A small "z" in the corner marks a sleeping device.
        s += &format!(
            r#"<text x="{x}" y="{y}" text-anchor="middle" font-family="{FONT}" font-size="22" font-weight="700" fill="{WHITE}">z</text>"#,
            x = 128.0,
            y = 26.0,
        );
    }

    if show_name {
        s += &name_text(&device.name, if dim { GREY } else { "#d1d1d6" });
    }
    if dim {
        s += "</g>";
    }
    s
}

/// Ring centre and radius: higher and smaller when the name is shown below it.
fn ring_geometry(show_name: bool) -> (f64, f64) {
    if show_name {
        (60.0, 44.0)
    } else {
        (72.0, 52.0)
    }
}

fn ring_track(cy: f64, r: f64, dashed: bool) -> String {
    let dash = if dashed {
        r#" stroke-dasharray="6 7""#
    } else {
        ""
    };
    format!(
        r#"<circle cx="72" cy="{cy}" r="{r}" fill="none" stroke="{TRACK}" stroke-width="11"{dash}/>"#
    )
}

fn center_text(cy: f64, text: &str, color: &str, size: f64) -> String {
    // Baseline offset that visually centres digits for these fonts.
    let y = cy + size * 0.36;
    // A smaller percent sign keeps "100%" inside the ring.
    let content = match text.strip_suffix('%') {
        Some(number) => format!(
            r#"{}<tspan font-size="{:.1}">%</tspan>"#,
            escape(number),
            size * 0.6
        ),
        None => escape(text),
    };
    format!(
        r#"<text x="72" y="{y:.1}" text-anchor="middle" font-family="{FONT}" font-size="{size}" font-weight="700" fill="{color}">{content}</text>"#
    )
}

fn name_text(name: &str, color: &str) -> String {
    format!(
        r#"<text x="72" y="134" text-anchor="middle" font-family="{FONT}" font-size="18" font-weight="600" fill="{color}">{}</text>"#,
        escape(&shorten(name, 13))
    )
}

/// A lightning bolt centred on (cx, cy); `scale` 1.0 is about 30 px tall.
fn bolt(cx: f64, cy: f64, scale: f64, color: &str) -> String {
    format!(
        r#"<path transform="translate({cx} {cy}) scale({scale}) translate(-10 -15)" d="M12 0 L1 17 H9 L7 30 L19 12 H11 Z" fill="{color}"/>"#
    )
}

fn shorten(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let mut s: String = text
            .chars()
            .take(max - 1)
            .collect::<String>()
            .trim_end()
            .to_owned();
        s.push('…');
        s
    }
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

    #[test]
    fn shortens_long_names() {
        assert_eq!(shorten("Mouse", 13), "Mouse");
        assert_eq!(shorten("A very long device name", 13), "A very long…");
    }

    #[test]
    fn escapes_names() {
        let device = Device {
            name: "<Tom & Jerry>".into(),
            level: Some(50),
            online: true,
            ..Default::default()
        };
        let svg = svg(&View::Device {
            device: &device,
            show_name: true,
            stale: false,
        });
        assert!(svg.contains("&lt;Tom &amp; Jerry&gt;"));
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
        let base = Device {
            name: "G Pro Wireless".into(),
            online: true,
            low_alert_at: Some(15),
            ..Default::default()
        };
        let samples: Vec<(&str, Device, bool)> = vec![
            (
                "normal",
                Device {
                    level: Some(76),
                    ..base.clone()
                },
                true,
            ),
            (
                "amber",
                Device {
                    level: Some(22),
                    ..base.clone()
                },
                true,
            ),
            (
                "low",
                Device {
                    level: Some(9),
                    ..base.clone()
                },
                true,
            ),
            (
                "charging",
                Device {
                    level: Some(54),
                    charging: true,
                    ..base.clone()
                },
                true,
            ),
            (
                "charging-unknown",
                Device {
                    level: None,
                    charging: true,
                    ..base.clone()
                },
                true,
            ),
            (
                "full",
                Device {
                    level: Some(100),
                    full: true,
                    ..base.clone()
                },
                true,
            ),
            (
                "asleep",
                Device {
                    level: Some(61),
                    asleep: true,
                    ..base.clone()
                },
                true,
            ),
            (
                "offline",
                Device {
                    level: None,
                    online: false,
                    ..base.clone()
                },
                true,
            ),
            (
                "no-name",
                Device {
                    level: Some(76),
                    ..base.clone()
                },
                false,
            ),
        ];
        for (file, device, show_name) in &samples {
            let svg = svg(&View::Device {
                device,
                show_name: *show_name,
                stale: false,
            });
            std::fs::write(dir.join(format!("{file}.svg")), svg).unwrap();
        }
        std::fs::write(
            dir.join("gone.svg"),
            svg(&View::DeviceGone {
                name: "Headset",
                show_name: true,
            }),
        )
        .unwrap();
        std::fs::write(
            dir.join("message.svg"),
            svg(&View::Message {
                line1: "Status file",
                line2: "is off",
            }),
        )
        .unwrap();
    }
}
