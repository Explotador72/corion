//! Style declarations: the CSS subset Corion understands today.
//!
//! Everything not listed here is ignored and counted, so the caller can see what
//! the engine does not implement instead of guessing.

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct Style {
    pub display: Display,
    pub direction: Direction,
    pub wrap: bool,
    pub justify: Align,
    pub align: Align,
    pub gap: f32,
    pub width: Length,
    pub height: Length,
    pub min_width: Length,
    pub max_width: Length,
    pub padding: [f32; 4],
    pub margin: [f32; 4],
    pub border: f32,
    pub border_color: Color,
    pub background: Color,
    pub radius: f32,
    pub opacity: f32,
    pub content_box: bool,
    pub color: Color,
    pub font_size: f32,
    pub line_height: f32,
    pub font_weight: u16,
    pub text_align: TextAlign,
    /// Text properties are inheritable: these flags say whether the element set
    /// them itself or must take the parent's value.
    pub has_color: bool,
    pub has_font_size: bool,
    pub has_line_height: bool,
    pub has_font_weight: bool,
    pub has_text_align: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            display: Display::Block,
            direction: Direction::Row,
            wrap: false,
            justify: Align::Start,
            align: Align::Stretch,
            gap: 0.0,
            width: Length::Auto,
            height: Length::Auto,
            min_width: Length::Auto,
            max_width: Length::Auto,
            padding: [0.0; 4],
            margin: [0.0; 4],
            border: 0.0,
            border_color: Color::TRANSPARENT,
            background: Color::TRANSPARENT,
            radius: 0.0,
            opacity: 1.0,
            content_box: true,
            color: Color::from_rgba8(232, 232, 244, 255),
            font_size: 13.0,
            line_height: 16.0,
            font_weight: 400,
            text_align: TextAlign::Left,
            has_color: false,
            has_font_size: false,
            has_line_height: false,
            has_font_weight: false,
            has_text_align: false,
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
                    "none" => Display::Block, // hidden nodes are not modelled yet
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
            "flex-wrap" => style.wrap = value.starts_with("wrap") && !value.starts_with("wrap-reverse") || value == "wrap",
            "justify-content" => style.justify = align_of(value, Align::Start),
            "align-items" => style.align = align_of(value, Align::Stretch),
            "gap" => style.gap = px(value).unwrap_or(0.0),
            "width" => style.width = length(value),
            "height" => style.height = length(value),
            "min-width" => style.min_width = length(value),
            "max-width" => style.max_width = length(value),
            "padding" => style.padding = box_sides(value),
            "margin" => style.margin = box_sides(value),
            "box-sizing" => style.content_box = value.starts_with("content"),
            "border" => {
                // `1px solid #26264a`: the width and the colour, style keyword ignored.
                let parts: Vec<&str> = value.split_whitespace().collect();
                let mut width = style.border;
                let mut color = style.border_color;
                for part in parts {
                    if let Some(color_value) = color_of(part) {
                        color = color_value;
                    } else if let Some(value) = px(part) {
                        width = value;
                    }
                }
                style.border = width;
                style.border_color = color;
            }
            "border-width" => style.border = px(value).unwrap_or(style.border),
            "border-color" => {
                if let Some(color) = color_of(value) {
                    style.border_color = color;
                } else {
                    unknown.push(format!("{name}:{value}"));
                }
            }
            "background-color" | "background" => {
                if let Some(color) = color_of(value) {
                    style.background = color;
                } else {
                    unknown.push(format!("{name}:{value}"));
                }
            }
            "border-radius" => style.radius = px(value).unwrap_or(0.0),
            "opacity" => style.opacity = value.parse::<f32>().unwrap_or(1.0).clamp(0.0, 1.0),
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
            "font-weight" => {
                style.font_weight = match value {
                    "bold" | "bolder" => 700,
                    "normal" | "lighter" => 400,
                    other => other.parse().unwrap_or(400),
                };
                style.has_font_weight = true;
            }
            "text-align" => {
                style.text_align = match value {
                    "center" => TextAlign::Center,
                    "right" | "end" => TextAlign::Right,
                    _ => TextAlign::Left,
                };
                style.has_text_align = true;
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
        if from.has_font_weight {
            self.font_weight = from.font_weight;
            self.has_font_weight = true;
        }
        if from.has_text_align {
            self.text_align = from.text_align;
            self.has_text_align = true;
        }
        if from.background.alpha() > 0.0 {
            self.background = from.background;
        }
        if from.radius > 0.0 {
            self.radius = from.radius;
        }
        if from.border > 0.0 {
            self.border = from.border;
            self.border_color = from.border_color;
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
        if from.min_width != Length::Auto {
            self.min_width = from.min_width;
        }
        if from.max_width != Length::Auto {
            self.max_width = from.max_width;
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
        if from.wrap {
            self.wrap = true;
        }
        if from.opacity < 1.0 {
            self.opacity = from.opacity;
        }
        if from.content_box {
            self.content_box = true;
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
        if !self.has_font_weight {
            self.font_weight = parent.font_weight;
        }
        if !self.has_text_align {
            self.text_align = parent.text_align;
        }
    }

    pub fn text_style(&self) -> TextStyle {
        TextStyle {
            font_size: self.font_size,
            line_height: self.line_height,
            color: self.color,
            weight: self.font_weight,
            align: self.text_align,
            opacity: self.opacity,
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

    #[test]
    fn parses_borders_and_weights() {
        let (style, _) = parse("border: 1px solid #26264a; font-weight: 600; text-align: center;");
        assert_eq!(style.border, 1.0);
        assert_eq!(style.border_color, Color::from_rgba8(0x26, 0x26, 0x4a, 255));
        assert_eq!(style.font_weight, 600);
        assert_eq!(style.text_align, TextAlign::Center);
    }
}
