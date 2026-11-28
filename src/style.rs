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
    /// inline-flex / inline-grid: a flex container that shrinks to its content.
    InlineFlex,
    None,
    Table,
    TableRow,
    TableCell,
    Inline,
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
    /// A row whose items share a baseline; their margins count in the line's height.
    Baseline,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Auto,
    Px(f32),
    Percent(f32),
    Vw(f32),
    Vh(f32),
    Vmin(f32),
    Vmax(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Position {
    Relative,
    Absolute,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Track {
    Px(f32),
    Fr(f32),
    Percent(f32),
    Auto,
    /// `minmax(280px, 1fr)`: at least a pixel size, at most a share of the row.
    MinMax {
        min_px: f32,
        max_px: Option<f32>,
        max_fr: Option<f32>,
    },
    /// `repeat(auto-fit, minmax(...))`: as many columns as the viewport fits.
    AutoFit { min_px: f32, max_fr: f32 },
    /// Same, but `auto-fill` keeps the empty tracks.
    AutoFill { min_px: f32, max_fr: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}


thread_local! {
    /// Viewport for vw/vh while a stylesheet declaration is resolved.
    pub static VIEWPORT: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

/// The frame a `fixed` background is painted against.
pub fn viewport_width() -> f32 {
    VIEWPORT.with(|cell| cell.get()).0.max(1.0)
}

pub fn viewport_height() -> f32 {
    VIEWPORT.with(|cell| cell.get()).1.max(1.0)
}

/// The root font size: `1rem` is 16px unless the root says otherwise.
const ROOT_FONT: f32 = 16.0;

/// A CSS length as pixels. `em` resolves against `font_basis`, which is the font size
/// of the element the declaration lands on.
pub fn resolve_px(value: &str, font_basis: f32) -> Option<f32> {
    let value = value.trim().trim_end_matches("!important").trim();
    if value.is_empty() || value == "auto" || value == "normal" || value == "none" {
        return None;
    }

    // clamp(min, preferred, max) and friends.
    for (name, arity) in [("clamp(", 3usize), ("min(", 2), ("max(", 2)] {
        if let Some(inner) = value.strip_prefix(name).and_then(|rest| rest.strip_suffix(')')) {
            let parts: Vec<Option<f32>> = inner
                .split(',')
                .map(|part| resolve_px(part, font_basis).or_else(|| sum_terms(part, font_basis)))
                .collect();
            if parts.len() < arity || parts.iter().any(|part| part.is_none()) {
                return parts.into_iter().flatten().next();
            }
            let values: Vec<f32> = parts.into_iter().flatten().collect();
            return Some(match name {
                "clamp(" => values[1].clamp(values[0], values[2]),
                "min(" => values.iter().copied().fold(f32::INFINITY, f32::min),
                _ => values.iter().copied().fold(f32::NEG_INFINITY, f32::max),
            });
        }
    }

    // calc(a + b) with a single operator.
    if let Some(inner) = value.strip_prefix("calc(").and_then(|rest| rest.strip_suffix(')')) {
        for operator in ['+', '-', '*', '/'] {
            if let Some((left, right)) = inner.split_once(operator) {
                let left = resolve_px(left, font_basis);
                let right = resolve_px(right, font_basis);
                if let (Some(left), Some(right)) = (left, right) {
                    return Some(match operator {
                        '+' => left + right,
                        '-' => left - right,
                        '*' => left * right,
                        _ => {
                            if right.abs() < f32::EPSILON {
                                left
                            } else {
                                left / right
                            }
                        }
                    });
                }
            }
        }
        return resolve_px(inner, font_basis);
    }

    let viewport = VIEWPORT.with(|cell| cell.get());
    if let Some(number) = value.strip_suffix("px") {
        return number.trim().parse().ok();
    }
    if let Some(number) = value.strip_suffix("rem") {
        return number.trim().parse::<f32>().ok().map(|n| n * ROOT_FONT);
    }
    if let Some(number) = value.strip_suffix("em") {
        return number.trim().parse::<f32>().ok().map(|n| n * font_basis);
    }
    if let Some(number) = value.strip_suffix("vw") {
        return number.trim().parse::<f32>().ok().map(|n| n * viewport.0 / 100.0);
    }
    if let Some(number) = value.strip_suffix("vh") {
        return number.trim().parse::<f32>().ok().map(|n| n * viewport.1 / 100.0);
    }
    if let Some(number) = value.strip_suffix("vmin") {
        return number
            .trim()
            .parse::<f32>()
            .ok()
            .map(|n| n * viewport.0.min(viewport.1) / 100.0);
    }
    if let Some(number) = value.strip_suffix("vmax") {
        return number
            .trim()
            .parse::<f32>()
            .ok()
            .map(|n| n * viewport.0.max(viewport.1) / 100.0);
    }
    if let Some(number) = value.strip_suffix('%') {
        // A percentage with no basis is treated as the font size, which is what a
        // font-size percentage means.
        return number.trim().parse::<f32>().ok().map(|n| n * font_basis / 100.0);
    }
    value.parse::<f32>().ok()
}

/// Pixels for a declaration that only accepts lengths.

/// `a + b` or `a - b` between two lengths, which CSS allows inside clamp() and
/// friends without the calc() wrapper.
fn sum_terms(value: &str, font_basis: f32) -> Option<f32> {
    let value = value.trim();
    for operator in ['+', '-'] {
        for (index, character) in value.char_indices().skip(1) {
            if character != operator {
                continue;
            }
            let left = resolve_px(&value[..index], font_basis)?;
            let right = resolve_px(&value[index + 1..], font_basis)?;
            return Some(if operator == '+' { left + right } else { left - right });
        }
    }
    None
}

fn px_or(value: &str, fallback: f32, font_basis: f32) -> f32 {
    resolve_px(value, font_basis).unwrap_or(fallback)
}

/// The four values of a box shorthand, as the CSS rules read them.
fn box_values(value: &str, font_basis: f32) -> [f32; 4] {
    let parts: Vec<f32> = value
        .split_whitespace()
        .map(|part| resolve_px(part, font_basis).unwrap_or(0.0))
        .collect();
    match parts.len() {
        1 => [parts[0]; 4],
        2 => [parts[0], parts[1], parts[0], parts[1]],
        3 => [parts[0], parts[1], parts[2], parts[1]],
        4 => [parts[0], parts[1], parts[2], parts[3]],
        _ => [0.0; 4],
    }
}


/// One layer of a `background` declaration.
#[derive(Debug, Clone)]
pub enum BackgroundLayer {
    Linear {
        angle: f32,
        stops: Vec<(f32, tiny_skia::Color)>,
        /// `background-attachment: fixed` written on this layer.
        fixed: bool,
    },
    Radial {
        /// Centre as fractions of the box, (0.5, 0.5) by default.
        centre: (f32, f32),
        stops: Vec<(f32, tiny_skia::Color)>,
        /// `background-attachment: fixed` written on this layer.
        fixed: bool,
    },
    /// A conic gradient: (start angle in degrees, stops as angles in degrees).
    Conic {
        from: f32,
        stops: Vec<(f32, tiny_skia::Color)>,
    },
}

#[derive(Debug, Clone)]
pub struct Style {
    pub display: Display,
    pub direction: Direction,
    pub wrap: bool,
    pub justify: Align,
    pub align: Align,
    pub justify_items: Align,
    pub gap: f32,
    pub width: Length,
    pub height: Length,
    pub min_width: Length,
    pub max_width: Length,
    pub padding: [f32; 4],
    pub margin: [f32; 4],
    /// The `em` part of each side, resolved once the font size is final.
    pub margin_em: [f32; 4],
    pub padding_em: [f32; 4],
    /// letter-spacing when it is written in em: resolved with the final font size.
    pub letter_spacing_em: Option<f32>,
    /// Sides whose margin is `auto`, which is how a block centres itself.
    pub margin_auto: [bool; 4],
    pub border: f32,
    /// A width per side, when the page sets them one by one.
    pub border_side: [Option<f32>; 4],
    pub border_color: Color,
    pub background: Color,
    pub radius: f32,
    /// A percentage radius: 50% turns a square into a circle.
    pub radius_percent: Option<f32>,
    pub opacity: f32,
    pub content_box: bool,
    pub color: Color,
    pub font_size: f32,
    pub line_height: f32,
    /// When `line-height` is a unitless number it is a ratio of the font size, and can
    /// only be applied once the font size is final.
    pub line_height_ratio: Option<f32>,
    pub font_weight: u16,
    pub italic: bool,
    /// A sticky box stays where the flow puts it until the page scrolls.
    pub sticky: bool,
    /// Spacing added after every glyph, in pixels.
    pub letter_spacing: f32,
    /// `text-shadow`, one entry per layer: (x, y, blur, colour).
    pub text_shadow: Vec<(f32, f32, f32, Color)>,
    pub text_align: TextAlign,
    pub font_family: Option<String>,
    pub has_font_family: bool,
    pub uppercase: bool,
    pub z_index: i32,
    pub aspect_ratio: Option<f32>,
    pub clip: bool,
    /// A background gradient: (angle in degrees, stops).
    pub background_gradient: Option<Vec<(f32, tiny_skia::Color)>>,
    /// Angle of that gradient, in CSS degrees.
    pub gradient_angle: Option<f32>,
    /// A radial gradient: (colour stops) painted as a disc.
    pub radial_gradient: Option<Vec<(f32, tiny_skia::Color)>>,
    /// The background as a stack of layers, painted bottom first.
    pub background_layers: Vec<BackgroundLayer>,
    /// clip-path: polygon(...) as fractions of the box.
    pub clip_polygon: Option<Vec<(f32, f32)>>,
    /// box-shadow: inset — (blur, colour), painted inside the border.
    pub inset_shadow: Option<(f32, tiny_skia::Color)>,
    /// A drop shadow: (offset y, blur, colour).
    pub drop_shadow: Option<(f32, f32, tiny_skia::Color)>,
    /// inline-block / inline-flex: the box is as wide as its content.
    pub inline_box: bool,
    pub shrink_to_fit: bool,
    /// A repeating stripe pattern: (period in px, colours, horizontal).
    pub stripes: Option<(f32, Vec<(f32, tiny_skia::Color)>, bool)>,
    /// `background-attachment: fixed`: laid out in the viewport, not in the box.
    pub attachment_fixed: bool,
    pub grid_columns: Vec<Track>,
    pub table_columns: usize,
    /// Set by the inline-flow heuristic: children get their intrinsic size here.
    pub inline_row: bool,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub flex_basis: Length,
    pub has_flex: bool,
    /// Custom properties, inherited like text colour.
    pub vars: std::collections::HashMap<String, String>,
    pub position: Option<Position>,
    pub inset: [Option<Length>; 4],
    /// Text properties are inheritable: these flags say whether the element set
    /// them itself or must take the parent's value.
    pub has_width: bool,
    pub has_height: bool,
    pub has_padding: bool,
    pub has_margin: bool,
    pub has_background: bool,
    pub has_border: bool,
    pub has_display: bool,
    pub has_gap: bool,
    pub has_radius: bool,
    pub has_opacity: bool,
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
            justify_items: Align::Stretch,
            gap: 0.0,
            width: Length::Auto,
            height: Length::Auto,
            min_width: Length::Auto,
            max_width: Length::Auto,
            padding: [0.0; 4],
            margin: [0.0; 4],
            margin_em: [0.0; 4],
            padding_em: [0.0; 4],
            letter_spacing_em: None,
            margin_auto: [false; 4],
            border: 0.0,
            border_side: [None; 4],
            border_color: Color::TRANSPARENT,
            background: Color::TRANSPARENT,
            radius: 0.0,
            radius_percent: None,
            opacity: 1.0,
            content_box: true,
            color: Color::from_rgba8(232, 232, 244, 255),
            font_size: 13.0,
            line_height: 16.0,
            line_height_ratio: None,
            font_weight: 400,
            italic: false,
            sticky: false,
            letter_spacing: 0.0,
            text_shadow: Vec::new(),
            text_align: TextAlign::Left,
            font_family: None,
            has_font_family: false,
            uppercase: false,
            z_index: 0,
            aspect_ratio: None,
            clip: false,
            background_gradient: None,
            gradient_angle: None,
            radial_gradient: None,
            background_layers: Vec::new(),
            clip_polygon: None,
            inset_shadow: None,
            drop_shadow: None,
            inline_box: false,
            shrink_to_fit: false,
            stripes: None,
            attachment_fixed: false,
            grid_columns: Vec::new(),
            table_columns: 0,
            inline_row: false,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: Length::Auto,
            has_flex: false,
            vars: std::collections::HashMap::new(),
            position: None,
            inset: [None; 4],
            has_width: false,
            has_height: false,
            has_padding: false,
            has_margin: false,
            has_background: false,
            has_border: false,
            has_display: false,
            has_gap: false,
            has_radius: false,
            has_opacity: false,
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
///
/// Custom properties are collected first, so a `var()` in the same block resolves.
pub fn apply(style: &mut Style, declarations: &str) -> Vec<String> {
    let mut unknown = Vec::new();

    for declaration in declarations.split(';') {
        let declaration = declaration.trim();
        if let Some((name, value)) = declaration.split_once(':') {
            let name = name.trim();
            if let Some(variable) = name.strip_prefix("--") {
                style
                    .vars
                    .insert(format!("--{variable}"), value.trim().to_string());
            }
        }
    }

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
        let resolved = resolve_vars(value.trim(), &style.vars);
        // `!important` is a priority marker, not part of the value.
        let value = resolved
            .trim_end()
            .trim_end_matches("!important")
            .trim_end_matches("!IMPORTANT")
            .trim_end();
        let value = value.trim();
        if name.starts_with("--") {
            continue;
        }
        if name.starts_with("--") {
            continue;
        }
        match name.as_str() {
            "display" => {
                style.has_display = true;
                style.display = match value {
                    "flex" => Display::Flex,
                    "grid" => Display::Grid,
                    "none" => Display::None,
                    "table" | "inline-table" => Display::Table,
                    "table-row" | "table-header-group" | "table-body-group" => Display::TableRow,
                    "table-cell" => Display::TableCell,
                    "inline" => Display::Inline,
                    "inline-block" => {
                        style.inline_box = true;
                        Display::Inline
                    }
                    "inline-flex" | "inline-grid" => {
                        style.inline_box = true;
                        Display::InlineFlex
                    }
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
            "justify-items" => style.justify_items = align_of(value, Align::Stretch),
            "place-items" => {
                let mut parts = value.split_whitespace();
                let first = parts.next().unwrap_or("stretch");
                let second = parts.next().unwrap_or(first);
                style.align = align_of(first, Align::Stretch);
                style.justify_items = align_of(second, Align::Stretch);
            }
            "gap" => { style.gap = resolve_px(value, style.font_size).unwrap_or(0.0); style.has_gap = true; }
            "width" => { style.width = length(value); style.has_width = true; }
            "height" => { style.height = length(value); style.has_height = true; }
            "min-width" => style.min_width = length(value),
            "max-width" => style.max_width = length(value),
            "padding" => {
                style.padding = box_sides(value, style.font_size);
                style.padding_em = sides_em(value);
                style.has_padding = true;
            }
            "margin" => {
                style.margin = box_sides(value, style.font_size);
                style.margin_em = sides_em(value);
                let parts: Vec<&str> = value.split_whitespace().collect();
                let auto = |part: Option<&&str>| part.map(|part| part.trim() == "auto").unwrap_or(false);
                style.margin_auto = match parts.len() {
                    1 => [auto(parts.first()); 4],
                    2 => [auto(parts.first()), auto(parts.get(1)), auto(parts.first()), auto(parts.get(1))],
                    3 => [auto(parts.first()), auto(parts.get(1)), auto(parts.get(2)), auto(parts.get(1))],
                    4 => [auto(parts.first()), auto(parts.get(1)), auto(parts.get(2)), auto(parts.get(3))],
                    _ => [false; 4],
                };
                style.has_margin = true;
            }
            "margin-inline" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                style.margin_auto[1] = first.trim() == "auto";
                style.margin_auto[3] = second.trim() == "auto";
                if first.trim() != "auto" {
                    style.margin[1] = resolve_px(first, style.font_size).unwrap_or(0.0);
                }
                if second.trim() != "auto" {
                    style.margin[3] = resolve_px(second, style.font_size).unwrap_or(0.0);
                }
                style.has_margin = true;
            }
            "margin-block" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                if first.trim() != "auto" {
                    style.margin[0] = resolve_px(first, style.font_size).unwrap_or(0.0);
                }
                if second.trim() != "auto" {
                    style.margin[2] = resolve_px(second, style.font_size).unwrap_or(0.0);
                }
                style.has_margin = true;
            }
            "margin-left" | "margin-right" | "margin-top" | "margin-bottom" => {
                let side = match name.as_str() {
                    "margin-top" => 0,
                    "margin-right" => 1,
                    "margin-bottom" => 2,
                    _ => 3,
                };
                if value.trim() == "auto" {
                    style.margin_auto[side] = true;
                } else {
                    style.margin[side] = resolve_px(value, style.font_size).unwrap_or(0.0);
                }
                style.has_margin = true;
            }
            "padding-top" | "padding-right" | "padding-bottom" | "padding-left" => {
                // The longhands: a page uses them as often as the shorthand.
                let side: usize = match name.as_str() {
                    "padding-top" => 0,
                    "padding-right" => 1,
                    "padding-bottom" => 2,
                    _ => 3,
                };
                style.padding[side] = resolve_px(value, style.font_size).unwrap_or(0.0);
                style.has_padding = true;
            }
            "padding-inline" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                style.padding[1] = resolve_px(first, style.font_size).unwrap_or(0.0);
                style.padding[3] = resolve_px(second, style.font_size).unwrap_or(0.0);
                style.has_padding = true;
            }
            "padding-block" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                style.padding[0] = resolve_px(first, style.font_size).unwrap_or(0.0);
                style.padding[2] = resolve_px(second, style.font_size).unwrap_or(0.0);
                style.has_padding = true;
            }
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
                style.has_border = true;
            }
            "border-width" => style.border = px(value).unwrap_or(style.border),
            "border-top" | "border-right" | "border-bottom" | "border-left" => {
                let side: usize = match name.as_str() {
                    "border-top" => 0,
                    "border-right" => 1,
                    "border-bottom" => 2,
                    _ => 3,
                };
                let width = value
                    .split_whitespace()
                    .find_map(px)
                    .unwrap_or(0.0);
                style.border_side[side] = Some(width);
                if let Some(color) = value.split_whitespace().find_map(color_of) {
                    style.border_color = color;
                }
            }
            "border-color" => {
                if let Some(color) = color_of(value) {
                    style.border_color = color;
                } else {
                    unknown.push(format!("{name}:{value}"));
                }
            }
            "background-attachment" => {
                style.attachment_fixed = value.trim().eq_ignore_ascii_case("fixed");
            }
            "background-color" | "background" => {
                // `fixed` in the shorthand sets the attachment for the layer it belongs to;
                // the page's body uses it to pin its vignettes to the frame.
                if value
                    .split(|character: char| character.is_whitespace() || character == ',')
                    .any(|word| word == "fixed")
                {
                    style.attachment_fixed = true;
                }
                if let Some(stripes) = stripe_pattern(value) {
                    style.stripes = Some(stripes);
                    style.has_background = true;
                    style.background = tiny_skia::Color::TRANSPARENT;
                }
                // A multi-layer background is a stack of vignettes: painting one layer as a
                // full disc covers the page.
                let layers = value.matches("gradient(").count();
                // Every layer of the declaration, bottom last.
                if std::env::var_os("CORION_TRACE").is_some() && value.contains("radial-gradient") {
                    eprintln!("corion: layers value has var={} len={}", value.contains("var("), value.len());
                }
                let parsed_layers = background_layers_of(value);
                if std::env::var_os("CORION_TRACE").is_some() {
                    let grain = style.vars.get("--grain").map(|v| v.chars().take(30).collect::<String>());
                    eprintln!("corion: vars={} grain={:?}", style.vars.len(), grain);
                    eprintln!(
                        "corion: parsed layers = {} tail={:?}",
                        parsed_layers.len(),
                        value.rsplit(',').next().map(|last| last.trim())
                    );
                }
                if !parsed_layers.is_empty() {
                    style.background_layers = parsed_layers;
                    // The stack carries every gradient of the declaration: painting the
                    // flat paths as well would draw the same gradient twice.
                    if let Some(colour) = value
                        .rsplit(',')
                        .next()
                        .and_then(|last| color_of(last.trim()))
                    {
                        style.background = colour;
                    }
                    style.has_background = true;
                    continue;
                }
                if value.contains("radial-gradient") && layers == 1 {
                    if let Some(stops) = gradient_stops(value) {
                        if let Some(first) = stops.first() {
                            style.background = first.1;
                        }
                        style.radial_gradient = Some(stops);
                        style.has_background = true;
                        continue;
                    }
                }
                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.background_gradient = Some(stops);
                    style.gradient_angle = gradient_angle(value);
                    style.has_background = true;
                } else if let Some(color) = color_of(value) {
                    style.background = color;
                    style.has_background = true;
                } else {
                    unknown.push(format!("{name}:{value}"));
                }
            }
            "border-radius" => {
                style.has_radius = true;
                if let Some(percent) = value.trim().strip_suffix('%') {
                    style.radius_percent = Some(percent.trim().parse().unwrap_or(0.0));
                } else {
                    style.radius = px(value).unwrap_or(0.0);
                }
            }
            "opacity" => { style.opacity = value.parse::<f32>().unwrap_or(1.0).clamp(0.0, 1.0); style.has_opacity = true; }
            "color" => {
                if let Some(color) = color_of(value) {
                    style.color = color;
                    style.has_color = true;
                } else {
                    unknown.push(format!("{name}:{value}"));
                }
            }
            "font" => {
                // The shorthand: `inherit` clears the flags so the inherited font wins,
                // which is what a form control needs -- the browser's own defaults would
                // otherwise keep it in the system face.
                let raw = value.trim().to_string();
                if raw.contains("inherit") {
                    style.has_font_family = false;
                    style.has_font_size = false;
                    style.has_line_height = false;
                    style.has_font_weight = false;
                    style.font_family = None;
                }
                for word in raw.split_whitespace() {
                    match word {
                        "bold" => {
                            style.font_weight = 700;
                            style.has_font_weight = true;
                        }
                        "italic" => style.italic = true,
                        "normal" | "small-caps" | "inherit" => {}
                        other => {
                            if let Some(size) = resolve_px(other, style.font_size) {
                                style.font_size = size;
                                style.has_font_size = true;
                            } else if other.contains(',')
                                || other.chars().next().map(|c| c.is_alphabetic()).unwrap_or(false)
                            {
                                style.font_family = Some(other.to_string());
                                style.has_font_family = true;
                            }
                        }
                    }
                }
            }
            "font-size" => {
                style.font_size = px_or(value, style.font_size, style.font_size);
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
            "font-family" => {
                let list = value.trim().to_string();
                if !list.is_empty() {
                    style.font_family = Some(list);
                    style.has_font_family = true;
                }
            }
            "text-transform" => style.uppercase = value.eq_ignore_ascii_case("uppercase"),
            "text-align" => {
                style.text_align = match value {
                    "center" => TextAlign::Center,
                    "right" | "end" => TextAlign::Right,
                    _ => TextAlign::Left,
                };
                style.has_text_align = true;
            }
            "grid-template-columns" => style.grid_columns = tracks(value),
            "flex" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                // The keywords are not numbers: lex: none is 0 0 auto, and turning
                // it into basis 0 is what collapsed every logo.
                match parts.first().copied() {
                    Some("none") => {
                        style.flex_grow = 0.0;
                        style.flex_shrink = 0.0;
                        style.flex_basis = Length::Auto;
                        style.has_flex = true;
                        continue;
                    }
                    Some("auto") => {
                        style.flex_grow = 1.0;
                        style.flex_shrink = 1.0;
                        style.flex_basis = Length::Auto;
                        style.has_flex = true;
                        continue;
                    }
                    Some("initial") => {
                        style.flex_grow = 0.0;
                        style.flex_shrink = 1.0;
                        style.flex_basis = Length::Auto;
                        style.has_flex = true;
                        continue;
                    }
                    _ => {}
                }
                match parts.len() {
                    1 => {
                        let grow: f32 = parts[0].parse().unwrap_or(0.0);
                        style.flex_grow = grow;
                        style.flex_shrink = 1.0;
                        style.flex_basis = Length::Px(0.0);
                        style.has_flex = true;
                    }
                    2 => {
                        style.flex_grow = parts[0].parse().unwrap_or(0.0);
                        style.flex_shrink = parts[1].parse().unwrap_or(1.0);
                        style.flex_basis = Length::Px(0.0);
                        style.has_flex = true;
                    }
                    _ => {
                        style.flex_grow = parts[0].parse().unwrap_or(0.0);
                        style.flex_shrink = parts[1].parse().unwrap_or(1.0);
                        style.flex_basis = length(parts[2]);
                        style.has_flex = true;
                    }
                }
            }
            "flex-grow" => { style.flex_grow = value.parse().unwrap_or(0.0); style.has_flex = true; }
            "flex-shrink" => { style.flex_shrink = value.parse().unwrap_or(1.0); style.has_flex = true; }
            "position" => {
                style.position = match value.trim() {
                    "absolute" => Some(Position::Absolute),
                    // A sticky box stays in the flow; without scrolling it does not move.
                    "relative" => Some(Position::Relative),
            "sticky" => {
                // In flow and unmoved: 	op is where it sticks, not where it sits.
                style.sticky = true;
                Some(Position::Relative)
            }
                    "fixed" => Some(Position::Absolute),
                    "static" => None,
                    _ => Some(Position::Relative),
                }
            }
            "inset" => {
                let values: Vec<Length> = value
                    .split_whitespace()
                    .map(|part| length(part))
                    .collect();
                match values.len() {
                    1 => style.inset = [Some(values[0]); 4],
                    2 => style.inset = [Some(values[0]), Some(values[1]), Some(values[0]), Some(values[1])],
                    3 => style.inset = [Some(values[0]), Some(values[1]), Some(values[2]), Some(values[1])],
                    4 => {
                        style.inset = [
                            Some(values[0]),
                            Some(values[1]),
                            Some(values[2]),
                            Some(values[3]),
                        ]
                    }
                    _ => {}
                }
            }
            "top" => style.inset[0] = Some(length(value)),
            "right" => style.inset[1] = Some(length(value)),
            "bottom" => style.inset[2] = Some(length(value)),
            "left" => style.inset[3] = Some(length(value)),
            "z-index" => style.z_index = value.parse().unwrap_or(0),
            "aspect-ratio" => {
                if let Some((width, height)) = value.split_once('/') {
                    let width: f32 = width.trim().parse().unwrap_or(1.0);
                    let height: f32 = height.trim().parse().unwrap_or(1.0);
                    style.aspect_ratio = Some(width / height.max(0.001));
                } else if let Ok(ratio) = value.trim().parse::<f32>() {
                    style.aspect_ratio = Some(ratio);
                }
            }
            "box-shadow" => {
                if value.contains("inset") {
                    if let Some(shadow) = inset_shadow_of(value) {
                        style.inset_shadow = Some(shadow);
                    }
                } else if let Some(shadow) = drop_shadow_of(value) {
                    style.drop_shadow = Some(shadow);
                }
            }
            "clip-path" => {
                if let Some(points) = polygon_points(value) {
                    style.clip_polygon = Some(points);
                }
            }
            "background-image" | "background" if value.contains("radial-gradient") => {
                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.radial_gradient = Some(stops);
                    style.has_background = true;
                }
            }
            "overflow" | "overflow-x" | "overflow-y" => {
                style.clip = value.contains("hidden") || value.contains("auto") || value.contains("scroll");
            }
            "letter-spacing" => {
                let value = value.trim();
                if let Some(number) = value.strip_suffix("em").filter(|_| !value.ends_with("rem")) {
                    // Against the element's own font size, which may not be known yet.
                    style.letter_spacing_em = number.trim().parse::<f32>().ok();
                }
                style.letter_spacing = resolve_px(value, style.font_size).unwrap_or(0.0);
            }
            "text-shadow" => {
                // `x y blur colour`, and `none` for off. A list keeps its first one.
                // The colour carries commas: only a comma outside parentheses splits.
                let mut depth = 0i32;
                let mut end = value.len();
                for (index, character) in value.char_indices() {
                    match character {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        ',' if depth == 0 => {
                            end = index;
                            break;
                        }
                        _ => {}
                    }
                }
                let first = value[..end].trim();
                for layer in shadow_layers(value) {
                    let mut numbers = Vec::new();
                    let mut colour = None;
                    for piece in layer.split_whitespace() {
                        if let Some(found) = color_of(piece) {
                            colour = Some(found);
                        } else if let Ok(number) = piece.trim_end_matches("px").parse::<f32>() {
                            numbers.push(number);
                        }
                    }
                    if numbers.len() >= 2 {
                        style.text_shadow.push((
                            numbers[0],
                            numbers[1],
                            *numbers.get(2).unwrap_or(&0.0),
                            colour.unwrap_or(Color::from_rgba8(0, 0, 0, 128)),
                        ));
                    }
                }
            }
            "font-style" => {
                style.italic = value.contains("italic") || value.contains("oblique");
            }
            "line-height" => {
                if let Ok(number) = value.trim().parse::<f32>() {
                    // A bare number is a ratio of the element's font size.
                    style.line_height_ratio = Some(number);
                    style.line_height = (style.font_size * number).round();
                } else {
                    style.line_height = px(value).unwrap_or(style.line_height);
                }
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
        if let Some(ratio) = from.line_height_ratio {
            self.line_height_ratio = Some(ratio);
        }
        if from.has_line_height {
            self.line_height = from.line_height;
            self.has_line_height = true;
        }
        if from.italic {
            self.italic = true;
        }
        if from.letter_spacing.abs() > 0.001 {
            self.letter_spacing = from.letter_spacing;
        }
        if from.has_font_weight {
            self.font_weight = from.font_weight;
            self.has_font_weight = true;
        }
        if from.has_text_align {
            self.text_align = from.text_align;
            self.has_text_align = true;
        }
        if from.has_font_family {
            self.font_family = from.font_family.clone();
            self.has_font_family = true;
        }
        if from.uppercase {
            self.uppercase = true;
        }
        if from.z_index != 0 {
            self.z_index = from.z_index;
        }
        for (name, value) in &from.vars {
            self.vars.insert(name.clone(), value.clone());
        }
        if let Some(gradient) = &from.background_gradient {
            self.background_gradient = Some(gradient.clone());
        }
        if from.aspect_ratio.is_some() {
            self.aspect_ratio = from.aspect_ratio;
        }
        if from.clip {
            self.clip = true;
        }
        if !from.background_layers.is_empty() {
            self.background_layers = from.background_layers.clone();
        }
        if let Some(shadow) = from.inset_shadow {
            self.inset_shadow = Some(shadow);
        }
        if from.has_background {
            self.background = from.background;
            self.has_background = true;
        }
        if from.has_radius {
            self.radius = from.radius;
            self.has_radius = true;
        }
        if from.has_border {
            self.border = from.border;
            self.border_color = from.border_color;
            self.has_border = true;
        }
        if from.has_gap {
            self.gap = from.gap;
            self.has_gap = true;
        }
        if from.has_width {
            self.width = from.width;
            self.has_width = true;
        }
        if from.has_height {
            self.height = from.height;
            self.has_height = true;
        }
        if from.min_width != Length::Auto {
            self.min_width = from.min_width;
        }
        if from.max_width != Length::Auto {
            self.max_width = from.max_width;
        }
        if from.has_padding {
            self.padding = from.padding;
            self.has_padding = true;
        }
        if from.margin_auto.iter().any(|side| *side) {
            for side in 0..4 {
                if from.margin_auto[side] {
                    self.margin_auto[side] = true;
                }
            }
        }
        if from.has_margin {
            self.margin = from.margin;
            self.has_margin = true;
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
        if from.inline_box {
            self.inline_box = true;
        }
        if from.has_display {
            self.display = from.display;
            self.has_display = true;
        }
        if from.position.is_some() {
            self.position = from.position;
        }
        for (index, value) in from.inset.iter().enumerate() {
            if value.is_some() {
                self.inset[index] = *value;
            }
        }
        if from.wrap {
            self.wrap = true;
        }
        if from.has_opacity {
            self.opacity = from.opacity;
            self.has_opacity = true;
        }
        if from.has_flex {
            self.flex_grow = from.flex_grow;
            self.flex_shrink = from.flex_shrink;
            self.flex_basis = from.flex_basis;
            self.has_flex = true;
        }
        if from.table_columns > 0 {
            self.table_columns = from.table_columns;
        }
        if !from.grid_columns.is_empty() {
            self.grid_columns = from.grid_columns.clone();
        }
        if from.content_box {
            self.content_box = true;
        }
    }

    /// Take the parent's text properties where this element set none of its own.
    /// Line height is not inherited as a pixel value: the parent's `line-height:
    /// normal` means "recompute from my own font size", which is what CSS does.
    /// Custom properties inherit: a child sees every `--x` declared above it.
    pub fn inherit_vars_from(&mut self, parent: &Style) {
        for (name, value) in &parent.vars {
            self.vars.entry(name.clone()).or_insert_with(|| value.clone());
        }
    }

    pub fn inherit_text_from(&mut self, parent: &Style) {
        if !self.has_color {
            self.color = parent.color;
        }
        if !self.has_font_size {
            self.font_size = parent.font_size;
        }
        if !self.has_line_height {
            // line-height inherits as a ratio, so a body of 1.65 keeps its spacing in
            // every descendant instead of collapsing to the browser default.
            let ratio = if parent.font_size > 0.5 {
                parent.line_height / parent.font_size
            } else {
                1.25
            };
            self.line_height = (self.font_size * ratio.max(0.5)).round();
        }
        if !self.has_font_weight {
            self.font_weight = parent.font_weight;
        }
        if !self.has_text_align {
            self.text_align = parent.text_align;
        }
        if !self.has_font_family {
            self.font_family = parent.font_family.clone();
        }
        // These are inherited properties too: a meta line sets text-transform on the
        // paragraph and its <time>, <data> and <small> children have to follow.
        if parent.uppercase {
            self.uppercase = true;
        }
        if parent.italic {
            self.italic = true;
        }
        if self.letter_spacing.abs() < 0.001 {
            self.letter_spacing = parent.letter_spacing;
        }
        // A shadow is inherited too: the run inside the heading has to carry it.
        if self.text_shadow.is_empty() && !parent.text_shadow.is_empty() {
            self.text_shadow = parent.text_shadow.clone();
        }
    }



    /// The border width of each side: top, right, bottom, left.
    pub fn border_widths(&self) -> [f32; 4] {
        let mut widths = [self.border; 4];
        for side in 0..4 {
            if let Some(width) = self.border_side[side] {
                widths[side] = width;
            }
        }
        widths
    }

    /// Everything that can only be resolved once the font size is final.
    pub fn settle(&mut self) {
        if let Some(ratio) = self.line_height_ratio {
            self.line_height = (self.font_size * ratio).round().max(1.0);
        }
        if let Some(em) = self.letter_spacing_em {
            self.letter_spacing = em * self.font_size;
        }
        for side in 0..4 {
            if self.margin_em[side] != 0.0 {
                self.margin[side] = self.margin_em[side] * self.font_size;
            }
            if self.padding_em[side] != 0.0 {
                self.padding[side] = self.padding_em[side] * self.font_size;
            }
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
            family: self.font_family.clone(),
            italic: self.italic,
            letter_spacing: self.letter_spacing,
            shadows: self.text_shadow.clone(),
            uppercase: self.uppercase,
            background: None,
        }
    }
}


/// User-agent defaults for the form controls extensions actually use. Chromium's
/// numbers at the default 13px font, in the light scheme: an input's height and a
/// checkbox's 13x13 box are what make a card's layout line up.
#[allow(dead_code)]
pub fn ua_defaults(tag: &str, attrs: &[(String, String)]) -> Option<Style> {
    let attr = |name: &str| {
        attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    };
    let mut style = Style::default();
    match tag.to_ascii_lowercase().as_str() {
        "input" => {
            let kind = attr("type").unwrap_or("text").to_ascii_lowercase();
            if kind == "checkbox" || kind == "radio" {
                style.display = Display::Inline;
                style.width = Length::Px(13.0);
                style.height = Length::Px(13.0);
                style.margin = [3.0, 3.0, 3.0, 4.0];
                style.background = Color::from_rgba8(255, 255, 255, 255);
                style.border = 1.0;
                style.border_color = Color::from_rgba8(118, 118, 118, 255);
                style.radius = if kind == "radio" { 6.5 } else { 2.0 };
                return Some(style);
            }
            // Only the intrinsic height while there is no inline-block model: the
            // width belongs to the card's layout.
            style.display = Display::Block;
            style.height = Length::Px(21.0);
            style.padding = [1.0, 2.0, 1.0, 2.0];
            style.background = Color::from_rgba8(255, 255, 255, 255);
            style.border = 1.0;
            style.border_color = Color::from_rgba8(118, 118, 118, 255);
            style.color = Color::from_rgba8(0, 0, 0, 255);
            style.has_color = true;
            style.font_size = 13.0;
            style.has_font_size = true;
            Some(style)
        }
        "button" => {
            style.display = Display::Inline;
            style.height = Length::Px(21.0);
            style.padding = [1.0, 6.0, 1.0, 6.0];
            style.background = Color::from_rgba8(239, 239, 239, 255);
            style.border = 1.0;
            style.border_color = Color::from_rgba8(118, 118, 118, 255);
            style.radius = 2.0;
            style.color = Color::from_rgba8(0, 0, 0, 255);
            style.has_color = true;
            Some(style)
        }
        "textarea" => {
            style.display = Display::Inline;
            style.width = Length::Px(173.0);
            style.height = Length::Px(43.0);
            style.padding = [2.0, 2.0, 2.0, 2.0];
            style.background = Color::from_rgba8(255, 255, 255, 255);
            style.border = 1.0;
            style.border_color = Color::from_rgba8(118, 118, 118, 255);
            style.color = Color::from_rgba8(0, 0, 0, 255);
            style.has_color = true;
            Some(style)
        }
        _ => None,
    }
}

/// Replace `var(--x)` and `var(--x, fallback)` from the inherited properties.
fn resolve_vars(value: &str, vars: &std::collections::HashMap<String, String>) -> String {
    let mut result = value.to_string();
    let mut guard = 0;
    while let Some(start) = result.find("var(") {
        guard += 1;
        if guard > 20 {
            break;
        }
        let Some(close) = result[start..].find(')').map(|offset| start + offset) else {
            break;
        };
        let inner = result[start + 4..close].to_string();
        let (name, fallback) = match inner.split_once(',') {
            Some((name, fallback)) => (name.trim().to_string(), fallback.trim().to_string()),
            None => (inner.trim().to_string(), String::new()),
        };
        let replacement = vars
            .get(&name)
            .cloned()
            .unwrap_or(fallback);
        result.replace_range(start..=close, &replacement);
    }
    result
}


/// `linear-gradient(<angle>, #a 0%, #b 100%)` as (offset, colour) stops.

/// `polygon(50% 0, 100% 42%, 50% 100%, 0 42%)` as fractions of the box.
fn polygon_points(value: &str) -> Option<Vec<(f32, f32)>> {
    let inner = value.trim().strip_prefix("polygon(")?.strip_suffix(')')?;
    let mut points = Vec::new();
    for pair in inner.split(',') {
        let numbers: Vec<f32> = pair
            .split_whitespace()
            .filter_map(|part| {
                let part = part.trim();
                if let Some(percent) = part.strip_suffix('%') {
                    percent.parse::<f32>().ok().map(|value| value / 100.0)
                } else {
                    part.parse::<f32>().ok()
                }
            })
            .collect();
        if numbers.len() == 2 {
            points.push((numbers[0], numbers[1]));
        }
    }
    if points.len() >= 3 {
        Some(points)
    } else {
        None
    }
}


/// `repeating-linear-gradient(90deg, #a 0 3px, #b 3px 6px)` as (period, colours, horizontal).
fn stripe_pattern(value: &str) -> Option<(f32, Vec<(f32, tiny_skia::Color)>, bool)> {
    let inner = value.trim();
    let start = inner.find("repeating-linear-gradient(")? + "repeating-linear-gradient(".len();
    let body = &inner[start..inner.rfind(')')?];
    let mut horizontal = false;
    let mut stops: Vec<(f32, tiny_skia::Color)> = Vec::new();
    for part in body.split(',') {
        let part = part.trim();
        if part.ends_with("deg") || part.starts_with("to ") {
            horizontal = part.starts_with("90deg") || part == "to right" || part == "to left";
            continue;
        }
        let pieces: Vec<&str> = part.split_whitespace().collect();
        let Some(colour) = pieces.first().and_then(|value| color_of(value)) else {
            continue;
        };
        let mut offsets: Vec<f32> = pieces
            .iter()
            .skip(1)
            .filter_map(|piece| {
                if let Some(px) = piece.strip_suffix("px") {
                    px.trim().parse::<f32>().ok()
                } else if let Some(percent) = piece.strip_suffix('%') {
                    percent.trim().parse::<f32>().ok()
                } else {
                    None
                }
            })
            .collect();
        if offsets.is_empty() {
            offsets.push(stops.last().map(|(offset, _)| *offset).unwrap_or(0.0));
        }
        for offset in offsets {
            stops.push((offset, colour));
        }
    }
    if stops.len() < 2 {
        return None;
    }
    let period = stops.last().map(|(offset, _)| *offset).unwrap_or(0.0);
    if period <= 0.5 {
        return None;
    }
    // The offsets matter: a repeating gradient alternates at the stops it declares.
    Some((period, stops, horizontal))
}


/// The angle of a `linear-gradient(<angle>, ...)`: CSS degrees, 180 by default.

/// `inset 0 0 40px rgba(...)` as (blur, colour).

/// `0 10px 30px rgba(0,0,0,.6)` as (offset y, blur, colour).
fn drop_shadow_of(value: &str) -> Option<(f32, f32, tiny_skia::Color)> {
    let mut lengths: Vec<f32> = Vec::new();
    let mut colour = None;
    let mut depth = 0i32;
    let mut current = String::new();
    let mut parts: Vec<String> = Vec::new();
    for character in value.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth -= 1;
                current.push(character);
            }
            ' ' if depth == 0 => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(character),
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    for part in &parts {
        if let Some(colour_value) = color_of(part) {
            colour = Some(colour_value);
        } else if let Some(pixels) = px(part) {
            lengths.push(pixels);
        }
    }
    let colour = colour?;
    let blur = lengths.get(2).copied().or_else(|| lengths.get(1).copied())?;
    let offset_y = lengths.get(1).copied().unwrap_or(0.0);
    if blur <= 0.5 {
        return None;
    }
    Some((offset_y, blur, colour))
}

fn inset_shadow_of(value: &str) -> Option<(f32, tiny_skia::Color)> {
    let mut blur = None;
    let mut colour = None;
    for part in value.split(|c: char| c == ',' || c.is_whitespace()) {
        let part = part.trim();
        if part.is_empty() || part == "inset" {
            continue;
        }
        if let Some(pixels) = px(part) {
            blur = Some(blur.map(|value: f32| value.max(pixels)).unwrap_or(pixels));
        } else if let Some(colour_value) = color_of(part) {
            colour = Some(colour_value);
        }
    }
    match (blur, colour) {
        (Some(blur), Some(colour)) if blur > 0.5 => Some((blur, colour)),
        _ => None,
    }
}

fn gradient_angle(value: &str) -> Option<f32> {
    let inner = value.trim();
    let marker = if inner.contains("radial-gradient(") {
        "radial-gradient("
    } else {
        "linear-gradient("
    };
    let start = inner.find(marker)? + marker.len();
    let first = inner[start..].split(',').next()?.trim();
    if let Some(number) = first.strip_suffix("deg") {
        return number.trim().parse::<f32>().ok();
    }
    Some(match first {
        "to top" => 0.0,
        "to right" => 90.0,
        "to bottom" => 180.0,
        "to left" => 270.0,
        _ => 180.0,
    })
}


/// Split a `background` value into its layers and classify each one.
fn background_layers_of(value: &str) -> Vec<BackgroundLayer> {
    let mut layers = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for character in value.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth -= 1;
                current.push(character);
            }
            ',' if depth == 0 => {
                layers.push(std::mem::take(&mut current));
            }
            _ => current.push(character),
        }
    }
    if !current.trim().is_empty() {
        layers.push(current);
    }

    let mut out = Vec::new();
    for layer in layers {
        let layer = layer.trim();
        // The attachment is written on the layer it belongs to, not on the declaration.
        let fixed = layer
            .split(|character: char| character.is_whitespace() || character == ',')
            .any(|word| word == "fixed");
        if layer.contains("conic-gradient") {
            if let Some((from, stops)) = conic_stops(layer) {
                out.push(BackgroundLayer::Conic {
                    from,
                    stops,
                });
            }
        } else if layer.contains("radial-gradient") {
            if let Some(stops) = gradient_stops(layer) {
                out.push(BackgroundLayer::Radial {
                    centre: radial_centre(layer),
                    stops,
                    fixed,
                });
            }
        } else if layer.contains("linear-gradient") && !layer.contains("repeating") {
            if let Some(stops) = gradient_stops(layer) {
                out.push(BackgroundLayer::Linear {
                    angle: gradient_angle(layer).unwrap_or(180.0),
                    stops,
                    fixed,
                });
            }
        }
    }
    out
}


/// The `at 20% 30%` of a radial gradient, as fractions. Defaults to the middle.

/// `conic-gradient(from 0deg, #a 0 2deg, #b 2deg 90deg)` as angles in degrees.
fn conic_stops(value: &str) -> Option<(f32, Vec<(f32, tiny_skia::Color)>)> {
    let inner = value.trim();
    let start = inner.find("conic-gradient(")? + "conic-gradient(".len();
    let body = &inner[start..inner.rfind(')')?];
    let mut from = 0.0;
    let mut stops: Vec<(f32, tiny_skia::Color)> = Vec::new();
    for part in body.split(',') {
        let part = part.trim();
        if let Some(rest) = part.strip_prefix("from ") {
            from = rest
                .trim_end_matches("deg")
                .trim()
                .parse::<f32>()
                .unwrap_or(0.0);
            continue;
        }
        let pieces: Vec<&str> = part.split_whitespace().collect();
        let Some(colour) = pieces.first().and_then(|value| color_of(value)) else {
            continue;
        };
        let mut angles: Vec<f32> = pieces
            .iter()
            .skip(1)
            .filter_map(|piece| {
                piece
                    .strip_suffix("deg")
                    .and_then(|value| value.trim().parse::<f32>().ok())
            })
            .collect();
        if angles.is_empty() {
            angles.push(stops.last().map(|(angle, _)| *angle).unwrap_or(0.0));
        }
        for angle in angles {
            stops.push((angle, colour));
        }
    }
    if stops.len() < 2 {
        return None;
    }
    Some((from, stops))
}

fn radial_centre(value: &str) -> (f32, f32) {
    let Some(rest) = value.split(" at ").nth(1) else {
        return (0.5, 0.5);
    };
    let mut fractions = rest
        .split(|c: char| c == ',' || c == ')')
        .next()
        .unwrap_or("")
        .split_whitespace()
        .filter_map(|part| {
            part.trim_end_matches('%').parse::<f32>().ok().map(|number| number / 100.0)
        });
    let x = fractions.next().unwrap_or(0.5);
    let y = fractions.next().unwrap_or(0.5);
    (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
}

fn gradient_stops(value: &str) -> Option<Vec<(f32, tiny_skia::Color)>> {
    let inner = value.trim();
    let marker = if inner.contains("radial-gradient(") {
        "radial-gradient("
    } else {
        "linear-gradient("
    };
    let start = inner.find(marker)? + marker.len();
    let body = &inner[start..];
    let end = body.rfind(')')?;
    let body = &body[..end];
    let mut stops = Vec::new();
    // Commas inside a function call belong to the colour, not to the stop list.
    let mut parts: Vec<String> = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for character in body.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth -= 1;
                current.push(character);
            }
            ',' if depth == 0 => parts.push(std::mem::take(&mut current)),
            _ => current.push(character),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current);
    }
    for part in parts.iter().map(|part| part.as_str()) {
        let part = part.trim();
        if part.is_empty() || part.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            continue;
        }
        let mut pieces = part.split_whitespace();
        let Some(colour) = pieces.next().and_then(color_of) else { continue };
        let offset = pieces
            .next()
            .map(|value| value.trim_end_matches('%').parse::<f32>().unwrap_or(0.0) / 100.0)
            .unwrap_or(0.0);
        stops.push((offset, colour));
    }
    if stops.is_empty() {
        return None;
    }
    // Fill the offsets a colour does not declare: first at 0, last at 1, the rest
    // spread evenly between their neighbours.
    if let Some(first) = stops.first_mut() {
        first.0 = 0.0;
    }
    if let Some(last) = stops.last_mut() {
        last.0 = 1.0;
    }
    let mut index = 1;
    while index < stops.len() {
        if stops[index].0 <= stops[index - 1].0 && index + 1 < stops.len() {
            // Look for the next declared offset and spread the gap.
            let mut end = index + 1;
            while end < stops.len() && stops[end].0 <= stops[index - 1].0 {
                end += 1;
            }
            let span = end - index + 1;
            for step in 0..(end - index) {
                let fraction = (step + 1) as f32 / span as f32;
                stops[index + step].0 =
                    stops[index - 1].0 + (1.0 - stops[index - 1].0) * fraction;
            }
            index = end;
        } else {
            index += 1;
        }
    }
    Some(stops)
}

/// A shadow list, split only on the commas that sit outside a colour.
fn shadow_layers(value: &str) -> Vec<String> {
    let mut layers = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for character in value.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth -= 1;
                current.push(character);
            }
            ',' if depth == 0 => layers.push(std::mem::take(&mut current)),
            _ => current.push(character),
        }
    }
    if !current.trim().is_empty() {
        layers.push(current);
    }
    layers
        .into_iter()
        .filter(|layer| !layer.trim().eq_ignore_ascii_case("none"))
        .collect()
}

fn align_of(value: &str, fallback: Align) -> Align {
    match value.trim() {
        "center" => Align::Center,
        "flex-end" | "end" => Align::End,
        "space-between" => Align::SpaceBetween,
        "flex-start" | "start" => Align::Start,
        "stretch" => Align::Stretch,
        "baseline" | "first baseline" | "last baseline" => Align::Baseline,
        _ => fallback,
    }
}

fn length(value: &str) -> Length {
    let value = value.trim();
    if value == "auto" {
        return Length::Auto;
    }
    // clamp(), min(), max() and calc() are evaluated with their real bounds, not by
    // taking the middle term: `clamp(44px,6vw,64px)` must give 64. Percentages inside
    // them depend on the container, which is not known here, so those keep the old path.
    let evaluated = value.starts_with("clamp(")
        || value.starts_with("min(")
        || value.starts_with("max(")
        || value.starts_with("calc(");
    if evaluated && !value.contains('%') {
        if let Some(pixels) = resolve_px(value, ROOT_FONT) {
            return Length::Px(pixels);
        }
    }
    if let Some(inner) = value.strip_prefix("clamp(").and_then(|rest| rest.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() == 3 {
            // Approximate: clamp against the middle value, which is what a static
            // render can honour without a layout pass.
            return length(parts[1]);
        }
    }
    if let Some(inner) = value.strip_prefix("min(").and_then(|rest| rest.strip_suffix(')')) {
        if let Some(first) = inner.split(',').next() {
            return length(first.trim());
        }
    }
    if let Some(inner) = value.strip_prefix("max(").and_then(|rest| rest.strip_suffix(')')) {
        if let Some(first) = inner.split(',').next() {
            return length(first.trim());
        }
    }
    for (suffix, unit) in [("vw", 0), ("vh", 1), ("vmin", 2), ("vmax", 3)] {
        if let Some(number) = value.strip_suffix(suffix) {
            if let Ok(parsed) = number.trim().parse::<f32>() {
                return match unit {
                    0 => Length::Vw(parsed),
                    1 => Length::Vh(parsed),
                    2 => Length::Vmin(parsed),
                    _ => Length::Vmax(parsed),
                };
            }
        }
    }
    if let Some(percent) = value.strip_suffix('%') {
        return percent.parse().map(Length::Percent).unwrap_or(Length::Auto);
    }
    px(value).map(Length::Px).unwrap_or(Length::Auto)
}

/// Grid tracks: px, fr, percent, auto, minmax() and repeat(), including the
/// `auto-fit` / `auto-fill` form every card grid uses.
fn tracks(value: &str) -> Vec<Track> {
    let mut out = Vec::new();
    let mut rest = value.trim();

    if let Some(body) = rest.strip_prefix("repeat(") {
        if let Some(close) = body.find(')') {
            let inner = &body[..close];
            if let Some((count, list)) = inner.split_once(',') {
                let count = count.trim();
                if count.starts_with("auto-fit") || count.starts_with("auto-fill") {
                    let (min_px, _, max_fr) = min_max_of(list).unwrap_or((280.0, None, Some(1.0)));
                    let max_fr = max_fr.unwrap_or(1.0);
                    out.push(if count.starts_with("auto-fit") {
                        Track::AutoFit { min_px, max_fr }
                    } else {
                        Track::AutoFill { min_px, max_fr }
                    });
                    return out;
                }
                let times: usize = count.parse().unwrap_or(1);
                let single = tracks(list);
                for _ in 0..times.max(1) {
                    out.extend(single.iter().copied());
                }
                rest = body[close + 1..].trim();
            }
        }
    }

    for token in rest.split_whitespace() {
        if let Some((min_px, max_px, max_fr)) = min_max_of(token) {
            out.push(Track::MinMax {
                min_px,
                max_px,
                max_fr,
            });
        } else if let Some(fr) = token.strip_suffix("fr") {
            out.push(Track::Fr(fr.parse().unwrap_or(1.0)));
        } else if token == "auto" || token.starts_with("fit-content") {
            out.push(Track::Auto);
        } else if let Some(percent) = token.strip_suffix('%') {
            out.push(Track::Percent(percent.parse().unwrap_or(0.0)));
        } else if let Some(pixels) = px(token) {
            out.push(Track::Px(pixels));
        }
    }
    out
}

/// `minmax(280px, 1fr)` as (minimum in pixels, maximum in fractions).
fn min_max_of(value: &str) -> Option<(f32, Option<f32>, Option<f32>)> {
    let inner = value.trim().strip_prefix("minmax(")?.strip_suffix(')')?;
    let (min, max) = inner.split_once(',')?;
    let min_px = resolve_px(min.trim(), ROOT_FONT).unwrap_or(0.0);
    let max = max.trim();
    let max_fr = max
        .strip_suffix("fr")
        .and_then(|value| value.trim().parse::<f32>().ok());
    let max_px = if max_fr.is_some() {
        None
    } else {
        resolve_px(max, ROOT_FONT)
    };
    Some((min_px, max_px, max_fr))
}

fn px(value: &str) -> Option<f32> {
    let value = value.trim();
    if let Some(inner) = value.strip_prefix("calc(").and_then(|rest| rest.strip_suffix(')')) {
        return calc(inner);
    }
    if let Some(rem) = value.strip_suffix("rem") {
        return rem.trim().parse::<f32>().ok().map(|number| number * 16.0);
    }
    if let Some(em) = value.strip_suffix("em") {
        return em.trim().parse::<f32>().ok().map(|number| number * 13.0);
    }
    value.trim_end_matches("px").trim().parse().ok()
}

/// `calc(100% - 8px)` is not a pixel number; only pure sums of lengths resolve here.
fn calc(expression: &str) -> Option<f32> {
    let expression = expression.trim();
    let mut total = 0.0;
    let mut sign = 1.0;
    let mut token = String::new();
    let mut depth = 0;
    for character in expression.chars() {
        match character {
            '(' => { depth += 1; token.push(character); continue; }
            ')' => { depth -= 1; token.push(character); continue; }
            '+' if depth == 0 => {
                total += sign * length_token(&token)?;
                token.clear();
                sign = 1.0;
                continue;
            }
            '-' if depth == 0 && !token.trim().is_empty() => {
                total += sign * length_token(&token)?;
                token.clear();
                sign = -1.0;
                continue;
            }
            other => token.push(other),
        }
    }
    total += sign * length_token(&token)?;
    Some(total)
}

fn length_token(token: &str) -> Option<f32> {
    let token = token.trim();
    if token.is_empty() {
        return Some(0.0);
    }
    px(token)
}


/// The `em` multiplier of each side of a shorthand, 0 for the pixel terms.
fn sides_em(value: &str) -> [f32; 4] {
    let parts: Vec<f32> = value
        .split_whitespace()
        .map(|term| {
            if term.ends_with("em") && !term.ends_with("rem") {
                term.trim_end_matches("em")
                    .trim()
                    .parse::<f32>()
                    .unwrap_or(0.0)
            } else {
                0.0
            }
        })
        .collect();
    match parts.len() {
        1 => [parts[0]; 4],
        2 => [parts[0], parts[1], parts[0], parts[1]],
        3 => [parts[0], parts[1], parts[2], parts[1]],
        4 => [parts[0], parts[1], parts[2], parts[3]],
        _ => [0.0; 4],
    }
}

/// `padding: 8px` fills all four sides; the four-value form is top, right, bottom, left.
fn box_sides(value: &str, font_basis: f32) -> [f32; 4] {
    // `em` in a margin or a padding is the element's own font size.
    let parts: Vec<f32> = box_values(value, font_basis).to_vec();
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
    if value.eq_ignore_ascii_case("transparent") {
        return Some(Color::from_rgba8(0, 0, 0, 0));
    }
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
    fn min_with_a_variable() {
        let mut style = Style::default();
        style.vars.insert("--maxw".into(), "1180px".into());
        apply(&mut style, "width: min(var(--maxw), 100% - 2.5rem)");
        assert_eq!(style.width, Length::Px(1180.0), "got {:?}", style.width);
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
