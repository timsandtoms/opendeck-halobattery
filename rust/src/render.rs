//! Draws the button image as an SVG, sent to OpenDeck as a data URL.

use base64::Engine;

use crate::icons::{self, Picture, PictureKind};
use crate::look::{
    AMBER, CenterText, ColorMode, Colors, GREEN, GREY, IconPlace, Look, NamePosition, RED,
    RingStyle, WHITE, is_light, valid,
};
use crate::status::Device;

const SIZE: f64 = 144.0;
const CX: f64 = SIZE / 2.0;
const FONT: &str = "'Segoe UI', 'Segoe UI Variable', Arial, sans-serif";
/// The inside radius the automatic text sizes were chosen for. Smaller rings get smaller text.
const TEXT_RADIUS: f64 = 38.5;

/// How much bigger an icon in place of the name is than the letters of a name.
const ICON_EXTRA: f64 = 10.0;

/// Everything the button can show. `name` is `None` when names are turned off.
pub enum View<'a> {
    Device {
        device: &'a Device,
        name: Option<&'a str>,
        /// The icon picked for the device in HaloBattery, used instead of the one for its kind.
        picture: Option<&'a Picture>,
        /// Use the filled version of the icon for its kind.
        filled: bool,
        stale: bool,
    },
    /// The device chosen for this button is not in the status file right now
    /// (switched off, or hidden in HaloBattery).
    DeviceGone { name: Option<&'a str> },
    /// Two short lines of text explaining a problem.
    Message { line1: &'a str, line2: &'a str },
}

pub fn data_url(view: &View, look: &Look, lit: bool) -> String {
    let svg = svg(view, look, lit);
    format!(
        "data:image/svg+xml;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(svg)
    )
}

/// How long one flash takes, if the button is flashing now. Devices that are charging, asleep or
/// off don't flash.
pub fn flash_seconds(view: &View, look: &Look) -> Option<f64> {
    let View::Device {
        device,
        stale: false,
        ..
    } = view
    else {
        return None;
    };
    let quiet = device.charging || device.full || device.asleep || !device.online;
    let level = device.level.filter(|l| (0..=100).contains(l))?;
    (!quiet && look.colors.flashes(level as f64))
        // At most two flashes a second: fast flashing can be harmful, and slow for a deck to show.
        .then(|| look.colors.flash_seconds.clamp(0.5, 10.0))
}

/// `lit` is false in the second half of each flash.
pub fn svg(view: &View, look: &Look, lit: bool) -> String {
    let background = valid(&look.colors.background_color, "#000000");
    let body = match view {
        View::Device {
            device,
            name,
            picture,
            filled,
            stale,
        } => {
            let flash = flash_seconds(view, look).map(|_| lit);
            let icon = DeviceIcon {
                kind: &device.kind,
                picture: *picture,
                filled: *filled,
            };
            device_body(device, *name, icon, *stale, look, flash)
        }
        View::DeviceGone { name } => {
            // What kind of device it is isn't known now, so there is no icon.
            let shape = Shape::new(look, name.map_or(Caption::None, |_| Caption::Name));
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
                colors: Colors {
                    track_color: look.colors.track_color.clone(),
                    background_color: look.colors.background_color.clone(),
                    ..Default::default()
                },
                ..Default::default()
            };
            let shape = Shape::new(&plain, Caption::None);
            let color = valid(&look.colors.number_color, WHITE);
            let line = |y: f64, text: &str| shape.text(CX, y, 19.0, 600, color, &escape(text));
            shape.track(true) + &line(shape.cy - 3.0, line1) + &line(shape.cy + 19.0, line2)
        }
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" viewBox="0 0 {SIZE} {SIZE}"><rect width="{SIZE}" height="{SIZE}" fill="{background}"/>{body}</svg>"##
    )
}

fn device_body(
    device: &Device,
    name: Option<&str>,
    icon: DeviceIcon,
    stale: bool,
    look: &Look,
    flash: Option<bool>,
) -> String {
    let caption = match (look.icon, name) {
        (IconPlace::Name, _) => Caption::Icon,
        (_, Some(_)) => Caption::Name,
        (_, None) => Caption::None,
    };
    let shape = Shape::new(look, caption);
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
    if flash == Some(true) && look.colors.flash_whole {
        s += &shape.fill(1.0, ring_color, false);
    } else if fraction > 0.0 && (flash != Some(false) || look.colors.flash_whole) {
        let blend = look.colors.color_mode == ColorMode::Level && look.colors.gradient && !grey;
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
    } else if look.colors.color_number && level_known {
        ring_color
    } else {
        valid(&look.colors.number_color, WHITE)
    };
    let bolt_color = if look.colors.color_mode == ColorMode::Status {
        GREEN
    } else {
        &color
    };

    let charging = device.charging && device.online;
    let has_name = caption != Caption::None;
    // The corners without a name are free for signs.
    let above = has_name && look.name_position == NamePosition::Above;
    // With an icon in the ring, there is no room in it for the bolt too.
    let icon_inside = caption == Caption::Icon && look.name_position == NamePosition::Inside;
    let corner_bolt = shape.bolt(16.0, if above { 126.0 } else { 18.0 }, 0.75, bolt_color);
    if look.icon == IconPlace::Center {
        let label = match (label.as_str(), charging) {
            _ if look.center_text == CenterText::None => "",
            ("", false) => "?",
            (label, _) => label,
        };
        let (icon_y, size, text_y) = shape.center_icon(has_name, !label.is_empty());
        s += &shape.icon(icon, icon_y, size, text_color);
        if !label.is_empty() {
            let size = if has_name && look.name_position == NamePosition::Inside {
                20.0
            } else {
                25.0
            };
            s += &shape.center_text(text_y, label, text_color, size);
        }
        if charging {
            s += &corner_bolt;
        }
    } else if charging && (label.is_empty() || look.center_text == CenterText::None) {
        let scale = if icon_inside { 1.1 } else { 1.6 } * shape.text_scale;
        s += &shape.bolt(CX, shape.text_y(has_name, false), scale, bolt_color);
    } else if charging && !icon_inside {
        let y = shape.text_y(has_name, true);
        s += &shape.bolt(
            CX,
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
        if charging {
            s += &corner_bolt;
        }
    }

    if device.asleep && device.online {
        // A small "z" marks a sleeping device.
        s += &shape.text(
            128.0,
            if above { 134.0 } else { 26.0 },
            22.0,
            700,
            valid(&look.colors.number_color, WHITE),
            "z",
        );
    }

    if has_name {
        let color = if look.colors.color_name && level_known && !grey {
            &color
        } else if dim {
            GREY
        } else {
            valid(&look.colors.name_color, WHITE)
        };
        s += &match (caption, name) {
            (Caption::Name, Some(name)) => shape.name_text(name, color),
            _ => shape.name_icon(icon, color),
        };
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
    match look.colors.color_mode {
        ColorMode::Status if plugged_in => GREEN.to_owned(),
        ColorMode::Status => warning.unwrap_or(WHITE).to_owned(),
        ColorMode::Single => warning
            .filter(|_| look.colors.warn_low)
            .unwrap_or(valid(&look.colors.color, WHITE))
            .to_owned(),
        ColorMode::Level if device.full => look.colors.level_color(100.0),
        ColorMode::Level => look.colors.level_color(level.unwrap_or(100) as f64),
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

/// What is above, below or at the bottom of the ring, where `name_position` says.
#[derive(Clone, Copy, PartialEq)]
enum Caption {
    None,
    Name,
    Icon,
}

/// What a device's icon is drawn from.
#[derive(Clone, Copy)]
struct DeviceIcon<'a> {
    kind: &'a str,
    picture: Option<&'a Picture>,
    filled: bool,
}

/// Where everything goes on the key, for one button's look.
struct Shape<'a> {
    look: &'a Look,
    cy: f64,
    /// The ring's outer and inner radius.
    outer: f64,
    inner: f64,
    /// The height that the styles reaching the edges fill, normally all but the name's.
    height: f64,
    name_size: f64,
    text_scale: f64,
}

impl<'a> Shape<'a> {
    fn new(look: &'a Look, caption: Caption) -> Self {
        let has_name = caption != Caption::None;
        let above = look.name_position == NamePosition::Above;
        let outside = has_name && look.name_position != NamePosition::Inside;
        let name_size = if caption == Caption::Icon {
            // An icon needs as much room as a name in letters this big.
            look.caption_icon_size() - ICON_EXTRA
        } else if look.name_size > 0.0 {
            look.name_size.clamp(8.0, 40.0)
        } else if outside {
            18.0
        } else {
            15.0
        };
        let to_edges = matches!(look.ring_style, RingStyle::Outward | RingStyle::Both);
        let (mut cy, outer, height) = if outside && !(to_edges && look.name_overlap) {
            // A name bigger than the usual 18 pixels pushes the ring up and makes it smaller.
            let extra = (name_size - 18.0).max(0.0);
            (60.0 - extra / 2.0, 49.5 - extra / 2.0, 114.0 - extra)
        } else {
            (72.0, 57.5, SIZE)
        };
        if to_edges {
            cy = height / 2.0;
        }
        if above {
            // The same, upside down.
            cy = SIZE - cy;
        }
        let inner = outer - look.ring_width.clamp(2.0, 30.0);
        let room = match look.ring_style {
            RingStyle::Inward | RingStyle::Both => outer,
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
        if matches!(self.look.ring_style, RingStyle::Outward | RingStyle::Both) {
            format!(
                r#"<clipPath id="key"><rect y="{}" width="{SIZE}" height="{}"/></clipPath><g clip-path="url(#key)">{group}</g>"#,
                if self.look.name_position == NamePosition::Above {
                    SIZE - self.height
                } else {
                    0.0
                },
                self.height
            )
        } else {
            group
        }
    }

    /// The unfilled ring. A dashed one means there is nothing to show.
    fn track(&self, dashed: bool) -> String {
        let color = valid(&self.look.colors.track_color, "#2c2c2e");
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
        // SVG has no gradient that follows a circle, so draw a piece for every few degrees. Each
        // goes on to the end, under the next ones, so there are no seams.
        let color_at = |angle: f64| self.look.colors.level_color(angle / sweep * 100.0);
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
            s += &self.piece(from, end, &color, false);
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
            RingStyle::Both => (0.0, SIZE),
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
        // Baseline offset that visually centers digits for these fonts.
        self.text(CX, y + size * 0.36, size, 700, color, &content)
    }

    fn name_text(&self, name: &str, color: &str) -> String {
        let (y, room, smallest) = if self.look.name_position == NamePosition::Below {
            (134.0, 138.0, 13.0)
        } else if self.look.name_position == NamePosition::Above {
            (5.0 + 0.76 * self.name_size, 138.0, 13.0)
        } else {
            // The width of the circle at the bottom of the text.
            let radius = if matches!(self.look.ring_style, RingStyle::Inward | RingStyle::Both) {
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

    /// Where an icon in the center goes, its size, and where the text below it goes.
    fn center_icon(&self, has_name: bool, has_text: bool) -> (f64, f64, f64) {
        let inside = has_name && self.look.name_position == NamePosition::Inside;
        let (icon, size, text) = match (has_text, inside) {
            (false, false) => (0.0, 48.0, 0.0),
            (false, true) => (-9.0, 38.0, 0.0),
            (true, false) => (-14.0, 32.0, 17.0),
            (true, true) => (-20.0, 24.0, 3.0),
        };
        let size = if self.look.icon_size > 0.0 {
            self.look.icon_size.clamp(8.0, 100.0)
        } else {
            size * self.text_scale
        };
        (
            self.cy + icon * self.text_scale,
            size,
            self.cy + text * self.text_scale,
        )
    }

    /// The icon where the name would be.
    fn name_icon(&self, icon: DeviceIcon, color: &str) -> String {
        let size = self.look.caption_icon_size();
        let y = match self.look.name_position {
            NamePosition::Below => SIZE - 3.0 - size / 2.0,
            NamePosition::Above => 3.0 + size / 2.0,
            NamePosition::Inside => self.cy + 22.0 * self.text_scale,
        };
        self.icon(icon, y, size, color)
    }

    /// A device's icon centered on `y`: the picture if it has one, else the icon for its kind.
    fn icon(&self, icon: DeviceIcon, y: f64, size: f64, color: &str) -> String {
        if let Some(picture) = icon.picture {
            return self.picture(picture, y, size, color);
        }
        let scale = size / 24.0;
        let filled = icons::lucide_filled(icon.kind).filter(|_| icon.filled);
        let shapes = icons::lucide(icon.kind);
        let outline = if self.look.ring_style == RingStyle::Ring {
            String::new()
        } else {
            let background = valid(&self.look.colors.background_color, "#000000");
            // Also behind a filled icon, so what is cut out of it doesn't show the ring.
            let solid = filled.as_ref().map_or("", |f| &f.solid);
            format!(
                r#"<g stroke="{background}" stroke-width="{:.2}">{shapes}<g fill="{background}">{solid}</g></g>"#,
                2.0 + 5.0 / scale
            )
        };
        let content = match filled {
            None => format!(r#"<g stroke="{color}" stroke-width="2">{shapes}</g>"#),
            Some(icons::Filled {
                solid,
                lines,
                cuts,
                holes,
            }) => format!(
                r##"<mask id="icon" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24"><g stroke="#fff" stroke-width="2"><g fill="#fff">{solid}</g>{lines}</g><g stroke="#000" stroke-width="2">{cuts}</g><g fill="#000">{holes}</g></mask><rect width="24" height="24" fill="{color}" mask="url(#icon)"/>"##
            ),
        };
        format!(
            r#"<g transform="translate({CX} {y:.1}) scale({scale:.3}) translate(-12 -12)" fill="none" stroke-linecap="round" stroke-linejoin="round">{outline}{content}</g>"#
        )
    }

    /// An icon from HaloBattery's online search.
    fn picture(&self, picture: &Picture, y: f64, size: f64, color: &str) -> String {
        let background = valid(&self.look.colors.background_color, "#000000");
        // HaloBattery leaves more room around its pictures than Lucide does.
        let size = size * 1.2;
        let (left, top) = (CX - size / 2.0, y - size / 2.0);
        let place = format!(r#"x="{left:.1}" y="{top:.1}" width="{size:.1}" height="{size:.1}""#);
        let url = &picture.data_url;
        let image = match picture.kind {
            PictureKind::Mask => format!(
                r#"<mask id="icon"><image {place} href="{url}"/></mask><rect {place} fill="{color}" mask="url(#icon)"/>"#
            ),
            PictureKind::Color => format!(r#"<image {place} href="{url}"/>"#),
            PictureKind::Pair => format!(
                r#"<svg {place} viewBox="{} 0 1024 1024"><image width="2048" height="1024" href="{url}"/></svg>"#,
                if is_light(background) { 0 } else { 1024 }
            ),
        };
        if self.look.ring_style == RingStyle::Ring {
            return image;
        }
        format!(
            r##"<filter id="outline"><feMorphology in="SourceAlpha" operator="dilate" radius="2.5"/><feComposite in2="SourceAlpha" operator="over" result="wide"/><feFlood flood-color="{background}"/><feComposite in2="wide" operator="in"/><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter><g filter="url(#outline)">{image}</g>"##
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
                valid(&self.look.colors.background_color, "#000000")
            )
        };
        format!(
            r#"<text x="{x}" y="{y:.1}" text-anchor="middle" font-family="{FONT}" font-size="{size}" font-weight="{weight}" fill="{color}"{outline}>{content}</text>"#
        )
    }

    /// A lightning bolt centered on (`x`, `y`); `scale` 1.0 is about 30 px tall.
    fn bolt(&self, x: f64, y: f64, scale: f64, color: &str) -> String {
        let outline = if self.look.ring_style == RingStyle::Ring {
            String::new()
        } else {
            format!(
                r#" stroke="{}" stroke-width="{:.1}" stroke-linejoin="round" paint-order="stroke""#,
                valid(&self.look.colors.background_color, "#000000"),
                5.0 / scale
            )
        };
        format!(
            r#"<path transform="translate({x} {y:.1}) scale({scale:.3}) translate(-10 -15)" d="M12 0 L1 17 H9 L7 30 L19 12 H11 Z" fill="{color}"{outline}/>"#
        )
    }
}

impl Look {
    /// The size of an icon in place of the name.
    fn caption_icon_size(&self) -> f64 {
        match self.name_position {
            _ if self.icon_size > 0.0 => self.icon_size.clamp(12.0, 50.0),
            NamePosition::Inside => 24.0,
            _ => 28.0,
        }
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
    use crate::look::ColorLevel;

    fn mouse(level: i64) -> Device {
        Device {
            name: "G Pro Wireless".into(),
            level: Some(level),
            online: true,
            low_alert_at: Some(15),
            kind: "mouse".into(),
            ..Default::default()
        }
    }

    fn draw(device: &Device, look: &Look) -> String {
        svg(
            &View::Device {
                device,
                name: Some(&device.name),
                picture: None,
                filled: false,
                stale: false,
            },
            look,
            true,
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
    fn name_above_mirrors_below() {
        let mut look = Look {
            ring_style: RingStyle::Outward,
            name_position: NamePosition::Above,
            ..Default::default()
        };
        let above = Shape::new(&look, Caption::Name);
        assert_eq!((above.cy, above.height), (SIZE - 57.0, 114.0));
        // Without a name, the position doesn't matter.
        assert_eq!(Shape::new(&look, Caption::None).cy, 72.0);
        look.ring_style = RingStyle::Ring;
        assert_eq!(Shape::new(&look, Caption::Name).cy, SIZE - 60.0);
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
            colors: Colors {
                color_mode: ColorMode::Single,
                color: "#123456".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(color(&mouse(9), &single), "#123456");
        single.colors.warn_low = true;
        assert_eq!(color(&mouse(9), &single), RED);
        assert_eq!(color(&charging, &single), "#123456");
    }

    #[test]
    fn flashes() {
        let mut look = Look {
            colors: Colors {
                color_mode: ColorMode::Level,
                gradient: false,
                flash_seconds: 0.01,
                color_levels: vec![
                    ColorLevel {
                        at: 100.0,
                        color: "#00ff00".into(),
                        flash: false,
                    },
                    ColorLevel {
                        at: 5.0,
                        color: "#ff0000".into(),
                        flash: true,
                    },
                ],
                ..Default::default()
            },
            ..Default::default()
        };
        fn view(device: &Device) -> View<'_> {
            View::Device {
                device,
                name: None,
                picture: None,
                filled: false,
                stale: false,
            }
        }
        let low = mouse(5);
        assert_eq!(flash_seconds(&view(&low), &look), Some(0.5));
        assert_eq!(flash_seconds(&view(&mouse(6)), &look), None);
        let charging = Device {
            charging: true,
            ..mouse(5)
        };
        assert_eq!(flash_seconds(&view(&charging), &look), None);

        let red = |look: &Look, lit| svg(&view(&low), look, lit).contains("#ff0000");
        assert!(red(&look, true) && !red(&look, false));
        // Flashing the whole ring goes back to the normal picture in between.
        look.colors.flash_whole = true;
        assert!(red(&look, true) && red(&look, false));
        assert_ne!(
            svg(&view(&low), &look, true),
            svg(&view(&low), &look, false)
        );
        // A button that isn't flashing doesn't change.
        let other = mouse(50);
        assert_eq!(
            svg(&view(&other), &look, true),
            svg(&view(&other), &look, false)
        );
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

    #[test]
    fn icons_and_pictures() {
        let device = Device {
            kind: "keyboard".into(),
            ..mouse(42)
        };
        let keyboard = icons::lucide("keyboard");
        let mut look = Look::default();
        assert!(!draw(&device, &look).contains(keyboard));

        look.icon = IconPlace::Center;
        let center = draw(&device, &look);
        assert!(center.contains(keyboard) && center.contains(">42<tspan"));
        assert!(center.contains(">G Pro Wireless<"));
        look.center_text = CenterText::None;
        assert!(!draw(&device, &look).contains(">42"));

        look.icon = IconPlace::Name;
        let place = draw(&device, &look);
        assert!(place.contains(keyboard) && !place.contains("G Pro Wireless"));
        // A bigger icon makes the ring smaller, like a bigger name.
        let outer = |look: &Look| Shape::new(look, Caption::Icon).outer;
        let automatic = outer(&look);
        assert_eq!(automatic, 49.5);
        look.icon_size = 40.0;
        assert!(outer(&look) < automatic);
        // Without the device's kind, its name says more than an icon.
        let gone = View::DeviceGone { name: Some("Gone") };
        assert!(svg(&gone, &look, true).contains(">Gone<"));

        let filled = |kind: &str| {
            let device = Device {
                kind: kind.into(),
                ..mouse(42)
            };
            let view = View::Device {
                device: &device,
                name: None,
                picture: None,
                filled: true,
                stale: false,
            };
            svg(&view, &look, true)
        };
        assert!(filled("keyboard").contains("<mask"));
        // Only lines, so it stays the same.
        assert!(!filled("bluetooth").contains("<mask"));

        let picture = |kind, look: &Look| {
            let picture = Picture {
                kind,
                data_url: "data:image/png;base64,AAAA".into(),
            };
            let view = View::Device {
                device: &device,
                name: None,
                picture: Some(&picture),
                filled: false,
                stale: false,
            };
            svg(&view, look, true)
        };
        let mask = picture(PictureKind::Mask, &look);
        assert!(mask.contains("base64,AAAA") && !mask.contains(keyboard));
        assert!(mask.contains(r##"fill="#d1d1d6" mask="url(#icon)""##));
        assert!(picture(PictureKind::Pair, &look).contains(r#"viewBox="1024 0"#));
        look.colors.background_color = "#f2f2f7".into();
        assert!(picture(PictureKind::Pair, &look).contains(r#"viewBox="0 0 1024"#));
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
            std::fs::write(dir.join(format!("{file}.svg")), svg(&view, look, true)).unwrap();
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
            colors: Colors {
                color_mode: ColorMode::Level,
                ..Default::default()
            },
            ..Default::default()
        };
        // Changes color at 20, 15, 10 and 5%.
        let steps = Colors {
            level_steps: true,
            color_levels: [
                (100.0, "#34c759"),
                (20.0, "#ffd60a"),
                (15.0, "#ff9500"),
                (10.0, "#ff3b30"),
            ]
            .map(|(at, color)| ColorLevel {
                at,
                color: color.into(),
                flash: false,
            })
            .to_vec(),
            ..level.colors.clone()
        };
        let looks = [
            ("level", level.clone()),
            (
                "gauge",
                Look {
                    start_angle: 225.0,
                    end_angle: 135.0,
                    colors: Colors {
                        color_number: true,
                        ..level.colors.clone()
                    },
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
                    colors: Colors {
                        color_mode: ColorMode::Single,
                        color_number: true,
                        color_name: true,
                        ..Default::default()
                    },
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
                "both",
                Look {
                    ring_style: RingStyle::Both,
                    ..level.clone()
                },
            ),
            (
                "both-overlap",
                Look {
                    ring_style: RingStyle::Both,
                    name_overlap: true,
                    ..level.clone()
                },
            ),
            (
                "outward-overlap",
                Look {
                    ring_style: RingStyle::Outward,
                    name_overlap: true,
                    ..level.clone()
                },
            ),
            (
                "above",
                Look {
                    name_position: NamePosition::Above,
                    ..level.clone()
                },
            ),
            (
                "outward-above",
                Look {
                    name_position: NamePosition::Above,
                    ring_style: RingStyle::Outward,
                    ..level.clone()
                },
            ),
            (
                "both-above",
                Look {
                    name_position: NamePosition::Above,
                    ring_style: RingStyle::Both,
                    name_overlap: true,
                    ..level.clone()
                },
            ),
            (
                "big-above",
                Look {
                    name_position: NamePosition::Above,
                    name_size: 30.0,
                    ..level.clone()
                },
            ),
            (
                "icon",
                Look {
                    icon: IconPlace::Center,
                    ..level.clone()
                },
            ),
            (
                "icon-only",
                Look {
                    icon: IconPlace::Center,
                    center_text: CenterText::None,
                    ..level.clone()
                },
            ),
            (
                "icon-above",
                Look {
                    icon: IconPlace::Name,
                    name_position: NamePosition::Above,
                    ..level.clone()
                },
            ),
            (
                "icon-inside",
                Look {
                    icon: IconPlace::Name,
                    name_position: NamePosition::Inside,
                    ..level.clone()
                },
            ),
            (
                "icon-name-inside",
                Look {
                    icon: IconPlace::Center,
                    name_position: NamePosition::Inside,
                    ..level.clone()
                },
            ),
            (
                "steps",
                Look {
                    colors: steps.clone(),
                    ..Default::default()
                },
            ),
            (
                "light",
                Look {
                    colors: Colors {
                        color_full: "#248a3d".into(),
                        color_half: "#e0a800".into(),
                        color_empty: "#d70015".into(),
                        number_color: "#1c1c1e".into(),
                        name_color: "#3a3a3c".into(),
                        track_color: "#d1d1d6".into(),
                        background_color: "#f2f2f7".into(),
                        ..level.colors.clone()
                    },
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
                picture: None,
                filled: false,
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
                picture: None,
                filled: false,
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
        // One of each icon, in both places.
        let kinds = [
            "mouse",
            "headset",
            "keyboard",
            "gamepad",
            "microphone",
            "speaker",
            "webcam",
            "phone",
            "watch",
            "health",
            "smart_home",
            "display",
            "tracker",
            "bluetooth",
        ];
        for kind in kinds {
            let device = Device {
                kind: kind.into(),
                ..mouse(76)
            };
            for (place, icon) in [("center", IconPlace::Center), ("name", IconPlace::Name)] {
                let look = Look {
                    icon,
                    ..level.clone()
                };
                for (style, filled) in [("", false), ("filled-", true)] {
                    let view = View::Device {
                        device: &device,
                        name: Some(&device.name),
                        picture: None,
                        filled,
                        stale: false,
                    };
                    write(&format!("icon-{style}{place}-{kind}"), view, &look);
                }
            }
        }
        let message = View::Message {
            line1: "Status file",
            line2: "is off",
        };
        write("message", message, &look);
    }
}
