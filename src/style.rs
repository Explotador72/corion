//! Style declarations: the CSS subset Corion understands today.
//!
//! Supported: display (block/flex/grid), flex-direction, justify-content,
//! align-items, gap, width/height, padding, margin, background-color and
//! border-radius. Everything else is ignored and counted, so the caller can
//! see what the engine does not implement instead of guessing.

use tiny_skia::Color;

use crate::text::TextStyle;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Display {
    Block,
    Flex,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Align {
    Start,
    Center,
    End,
    Stretch,
    SpaceBetween,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Auto,
    Px(f32),
    Percent(f32),
}

#[derive(Debug, Clone)]
pub struct Style {
    pub display: Display,
    pub direction: Direction,
    pub justify: Align,
    pub align: Align,
    pub gap: f32,
    pub width: Length,
    pub height: Length,
    pub padding: [f32; 4],
    pub margin: [f32; 4],
    pub background: Color,
    pub radius: f32,
    pub color: Color,
    pub font_size: f32,
    pub line_height: f32,
    /// Text properties are inheritable: these flags say whether the element set
    /// them itself or must take the parent's value.
    pub has_color: bool,
    pub has_font_size: bool,
    pub has_line_height: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            display: Display::Block,
            direction: Direction::Row,
            justify: Align::Start,
            align: Align::Stretch,
            gap: 0.0,
            width: Length::Auto,
            height: Length::Auto,
            padding: [0.0; 4],
            margin: [0.0; 4],
            background: Color::TRANSPARENT,
            radius: 0.0,
            color: Color::from_rgba8(232, 232, 244, 255),
            font_size: 13.0,
            line_height: 16.0,
            has_color: false,
            has_font_size: false,
            has_line_height: false,
        }
    }
}

/// Parse `style="..."`; returns the style and the names it did not understand.
pub fn parse(declarations: &str) -> (Style, Vec<String>) {
    let mut style = Style::default();
    let unknown = apply(&mut style, declarations);
    (style, unknown)
}

/// Apply declarations on top of an existing style (stylesheets, inline overrides).
pub fn apply(style: &mut Style, declarations: &str) -> Vec<String> {
    let mut unknown = Vec::new();

    for declaration in declarations.split(';') {
        let declaration = declaration.trim();
        if declaration.is_empty() {
            continue;
        }
        let Some((name, value)) = declaration.split_once(':') else {
            unknown.push(declaration.to_string());
            continue;
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim();
        match name.as_str() {
            "display" => {
                style.display = match value {
                    "flex" => Display::Flex,
                    "grid" => Display::Grid,
                    _ => Display::Block,
                }
            }
            "flex-direction" => {
                style.direction = if value.starts_with("column") {
                    Direction::Column
                } else {
                    Direction::Row
                }
            }
            "justify-content" => style.justify = align_of(value, Align::Start),
            "align-items" => style.align = align_of(value, Align::Stretch),
            "gap" => style.gap = px(value).unwrap_or(0.0),
            "width" => style.width = length(value),
            "height" => style.height = length(value),
            "padding" => style.padding = box_sides(value),
            "margin" => style.margin = box_sides(value),
            "background-color" | "background" => {
                if let Some(color) = color_of(value) {
                    style.background = color;
                } else {
                    unknown.push(format!("{name}:{value}"));
                }
            }
            "border-radius" => style.radius = px(value).unwrap_or(0.0),
            "color" => {
                if let Some(color) = color_of(value) {
                    style.color = color;
                    style.has_color = true;
                } else {
                    unknown.push(format!("{name}:{value}"));
                }
            }
            "font-size" => {
                style.font_size = px(value).unwrap_or(style.font_size);
                style.has_font_size = true;
                if !style.has_line_height {
                    style.line_height = (style.font_size * 1.25).round();
                }
            }
            "line-height" => {
                style.line_height = if let Some(number) = value.parse::<f32>().ok() {
                    (style.font_size * number).round()
                } else {
                    px(value).unwrap_or(style.line_height)
                };
                style.has_line_height = true;
            }
            _ => unknown.push(name),
        }
    }

    unknown
}

impl Style {
    /// Copy the properties `from` actually declares over this style.
    pub fn overlay(&mut self, from: &Style) {
        if from.has_color {
            self.color = from.color;
            self.has_color = true;
        }
        if from.has_font_size {
            self.font_size = from.font_size;
            self.has_font_size = true;
        }
        if from.has_line_height {
            self.line_height = from.line_height;
            self.has_line_height = true;
        }
        if from.background.alpha() > 0.0 {
            self.background = from.background;
        }
        if from.radius > 0.0 {
            self.radius = from.radius;
        }
        if from.gap > 0.0 {
            self.gap = from.gap;
        }
        if from.width != Length::Auto {
            self.width = from.width;
        }
        if from.height != Length::Auto {
            self.height = from.height;
        }
        if from.padding != [0.0; 4] {
            self.padding = from.padding;
        }
        if from.margin != [0.0; 4] {
            self.margin = from.margin;
        }
        if from.justify != Align::Start {
            self.justify = from.justify;
        }
        if from.align != Align::Stretch {
            self.align = from.align;
        }
        if from.direction != Direction::Row {
            self.direction = from.direction;
        }
        if from.display != Display::Block {
            self.display = from.display;
        }
    }

    /// Take the parent's text properties where this element set none of its own.
    /// Line height is not inherited as a pixel value: the parent's `line-height:
    /// normal` means "recompute from my own font size", which is what CSS does.
    pub fn inherit_text_from(&mut self, parent: &Style) {
        if !self.has_color {
            self.color = parent.color;
        }
        if !self.has_font_size {
            self.font_size = parent.font_size;
        }
        if !self.has_line_height {
            self.line_height = (self.font_size * 1.25).round();
        }
    }

    pub fn text_style(&self) -> TextStyle {
        TextStyle {
            font_size: self.font_size,
            line_height: self.line_height,
            color: self.color,
        }
    }
}

fn align_of(value: &str, fallback: Align) -> Align {
    match value.trim() {
        "center" => Align::Center,
        "flex-end" | "end" => Align::End,
        "space-between" => Align::SpaceBetween,
        "flex-start" | "start" => Align::Start,
        "stretch" => Align::Stretch,
        _ => fallback,
    }
}

fn length(value: &str) -> Length {
    let value = value.trim();
    if value == "auto" {
        return Length::Auto;
    }
    if let Some(percent) = value.strip_suffix('%') {
        return percent.parse().map(Length::Percent).unwrap_or(Length::Auto);
    }
    px(value).map(Length::Px).unwrap_or(Length::Auto)
}

fn px(value: &str) -> Option<f32> {
    value.trim().trim_end_matches("px").trim().parse().ok()
}

/// `padding: 8px` fills all four sides; the four-value form is top, right, bottom, left.
fn box_sides(value: &str) -> [f32; 4] {
    let parts: Vec<f32> = value
        .split_whitespace()
        .filter_map(|part| px(part))
        .collect();
    match parts.len() {
        1 => [parts[0]; 4],
        2 => [parts[0], parts[1], parts[0], parts[1]],
        3 => [parts[0], parts[1], parts[2], parts[1]],
        4 => [parts[0], parts[1], parts[2], parts[3]],
        _ => [0.0; 4],
    }
}

fn color_of(value: &str) -> Option<Color> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        return match hex.len() {
            3 => {
                let expand = |c: char| u8::from_str_radix(&format!("{c}{c}"), 16).ok();
                let mut chars = hex.chars();
                Some(Color::from_rgba8(
                    expand(chars.next()?)?,
                    expand(chars.next()?)?,
                    expand(chars.next()?)?,
                    255,
                ))
            }
            6 | 8 => {
                let channel = |from: usize| u8::from_str_radix(&hex[from..from + 2], 16).ok();
                let alpha = if hex.len() == 8 { channel(6)? } else { 255 };
                Some(Color::from_rgba8(channel(0)?, channel(2)?, channel(4)?, alpha))
            }
            _ => None,
        };
    }
    let inner = value
        .strip_prefix("rgba(")
        .or_else(|| value.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inner.split(',').map(|p| p.trim()).collect();
    if parts.len() < 3 {
        return None;
    }
    let channel = |raw: &str| raw.parse::<u8>().ok();
    let alpha = parts
        .get(3)
        .map(|a| (a.parse::<f32>().unwrap_or(1.0) * 255.0) as u8)
        .unwrap_or(255);
    Some(Color::from_rgba8(
        channel(parts[0])?,
        channel(parts[1])?,
        channel(parts[2])?,
        alpha,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_supported_subset() {
        let (style, unknown) = parse(
            "display:flex; flex-direction:column; gap:8px; padding:4px 12px; width:50%; background:#101020;",
        );
        assert_eq!(style.display, Display::Flex);
        assert_eq!(style.direction, Direction::Column);
        assert_eq!(style.gap, 8.0);
        assert_eq!(style.padding, [4.0, 12.0, 4.0, 12.0]);
        assert_eq!(style.width, Length::Percent(50.0));
        assert!(unknown.is_empty());
    }

    #[test]
    fn reports_what_it_does_not_understand() {
        let (_, unknown) = parse("display:grid; filter:blur(2px);");
        assert_eq!(unknown, vec!["filter".to_string()]);
    }

    #[test]
    fn parses_colors() {
        assert_eq!(color_of("#fff").unwrap(), Color::from_rgba8(255, 255, 255, 255));
        assert_eq!(color_of("#102030").unwrap(), Color::from_rgba8(16, 32, 48, 255));
        assert_eq!(color_of("rgba(1,2,3,0.5)").unwrap(), Color::from_rgba8(1, 2, 3, 127));
    }
}
