//! Inline SVG: the shapes a page actually draws, painted with tiny-skia.
//!
//! No CSS cascade inside SVG beyond presentation attributes and the inline `style`
//! attribute, no filters, no masks. That covers icons, logos and simple charts,
//! which is what an extension or a page puts in the document.

use std::collections::HashMap;

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

use crate::dom::Node;
use crate::text::{TextEngine, TextStyle};

#[derive(Debug, Clone, Copy)]
struct Viewport {
    /// Scale from user units to device pixels.
    sx: f32,
    sy: f32,
    /// Device position of the SVG origin.
    x: f32,
    y: f32,
}

impl Viewport {
    fn point(&self, ux: f32, uy: f32) -> (f32, f32) {
        (self.x + ux * self.sx, self.y + uy * self.sy)
    }
}

#[derive(Debug, Clone)]
struct Gradient {
    /// Stops as (offset, colour).
    stops: Vec<(f32, Color)>,
    /// The gradient axis, in fractions of the shape's box.
    from: (f32, f32),
    to: (f32, f32),
}

/// Paint an `<svg>` node into a box.
pub fn render(
    pixmap: &mut Pixmap,
    node: &Node,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    engine: &mut TextEngine,
) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let (vb_x, vb_y, vb_w, vb_h) = view_box(node).unwrap_or((0.0, 0.0, width, height));
    let scale_x = width / vb_w.max(0.1);
    let scale_y = height / vb_h.max(0.1);
    let scale = scale_x.min(scale_y);
    let viewport = Viewport {
        sx: scale,
        sy: scale,
        x: x - vb_x * scale + (width - vb_w * scale) / 2.0,
        y: y - vb_y * scale + (height - vb_h * scale) / 2.0,
    };

    let gradients = collect_gradients(node);
    walk(pixmap, node, viewport, &gradients, engine, 1.0);
}

fn walk(
    pixmap: &mut Pixmap,
    node: &Node,
    viewport: Viewport,
    gradients: &HashMap<String, Gradient>,
    engine: &mut TextEngine,
    opacity: f32,
) {
    for child in &node.children {
        let tag = child.tag.to_ascii_lowercase();
        let alpha = opacity * number_attr(child, "opacity").unwrap_or(1.0);
        match tag.as_str() {
            "g" | "svg" => walk(pixmap, child, viewport, gradients, engine, alpha),
            "defs" | "lineargradient" | "radialgradient" | "clippath" | "title" | "desc" | "style" => {}
            "rect" => shape(pixmap, child, viewport, gradients, alpha, |_| {
                let x = number_attr(child, "x").unwrap_or(0.0);
                let y = number_attr(child, "y").unwrap_or(0.0);
                let w = number_attr(child, "width").unwrap_or(0.0);
                let h = number_attr(child, "height").unwrap_or(0.0);
                let r = number_attr(child, "rx").or_else(|| number_attr(child, "ry")).unwrap_or(0.0);
                if w <= 0.0 || h <= 0.0 {
                    return None;
                }
                if r > 0.0 {
                    rounded_rect(x, y, w, h, r)
                } else {
                    let mut builder = PathBuilder::new();
                    builder.move_to(x, y);
                    builder.line_to(x + w, y);
                    builder.line_to(x + w, y + h);
                    builder.line_to(x, y + h);
                    builder.close();
                    builder.finish()
                }
            }),
            "circle" => shape(pixmap, child, viewport, gradients, alpha, |_| {
                let cx = number_attr(child, "cx").unwrap_or(0.0);
                let cy = number_attr(child, "cy").unwrap_or(0.0);
                let r = number_attr(child, "r").unwrap_or(0.0);
                if r <= 0.0 { None } else { PathBuilder::from_circle(cx, cy, r) }
            }),
            "ellipse" => shape(pixmap, child, viewport, gradients, alpha, |_| {
                let cx = number_attr(child, "cx").unwrap_or(0.0);
                let cy = number_attr(child, "cy").unwrap_or(0.0);
                let rx = number_attr(child, "rx").unwrap_or(0.0);
                let ry = number_attr(child, "ry").unwrap_or(0.0);
                if rx <= 0.0 || ry <= 0.0 {
                    return None;
                }
                let mut builder = PathBuilder::new();
                builder.push_circle(cx, cy, rx.min(ry));
                let _ = (rx, ry);
                builder.finish()
            }),
            "line" => shape(pixmap, child, viewport, gradients, alpha, |_| {
                let mut builder = PathBuilder::new();
                builder.move_to(number_attr(child, "x1").unwrap_or(0.0), number_attr(child, "y1").unwrap_or(0.0));
                builder.line_to(number_attr(child, "x2").unwrap_or(0.0), number_attr(child, "y2").unwrap_or(0.0));
                builder.finish()
            }),
            "polyline" | "polygon" => shape(pixmap, child, viewport, gradients, alpha, |_| {
                let points = points_of(child)?;
                let mut builder = PathBuilder::new();
                builder.move_to(points[0].0, points[0].1);
                for point in points.iter().skip(1) {
                    builder.line_to(point.0, point.1);
                }
                if tag == "polygon" {
                    builder.close();
                }
                builder.finish()
            }),
            "path" => shape(pixmap, child, viewport, gradients, alpha, |_| {
                let data = child.attr("d")?;
                parse_path(&data)
            }),
            "text" => text(pixmap, child, viewport, engine, alpha),
            _ => {}
        }
    }
}


/// The shader a `url(#id)` paint resolves to for one shape, or its first stop.
fn gradient_paint(
    gradients: &HashMap<String, Gradient>,
    value: &str,
    bounds: tiny_skia::Rect,
) -> Option<(Option<tiny_skia::Shader<'static>>, Color)> {
    let Some(gradient) = gradient_ref(value).and_then(|id| gradients.get(&id)) else {
        return None;
    };
    let first = gradient.stops.first().map(|(_, colour)| *colour)?;
    if gradient.stops.len() < 2 {
        return Some((None, first));
    }
    let start = tiny_skia::Point::from_xy(
        bounds.x() + bounds.width() * gradient.from.0,
        bounds.y() + bounds.height() * gradient.from.1,
    );
    let end = tiny_skia::Point::from_xy(
        bounds.x() + bounds.width() * gradient.to.0,
        bounds.y() + bounds.height() * gradient.to.1,
    );
    let shader = tiny_skia::LinearGradient::new(
        start,
        end,
        gradient
            .stops
            .iter()
            .map(|(offset, colour)| tiny_skia::GradientStop::new(*offset, *colour))
            .collect(),
        tiny_skia::SpreadMode::Pad,
        tiny_skia::Transform::identity(),
    );
    Some((shader, first))
}

fn shape<F>(
    pixmap: &mut Pixmap,
    node: &Node,
    viewport: Viewport,
    gradients: &HashMap<String, Gradient>,
    opacity: f32,
    build: F,
) where
    F: FnOnce(&Node) -> Option<tiny_skia::Path>,
{
    let Some(path) = build(node) else { return };
    let transform = Transform::from_scale(viewport.sx, viewport.sy)
        .post_translate(viewport.x, viewport.y);
    let Some(path) = path.transform(transform) else { return };

    let fill = node.attr("fill").map(|value| value.to_string()).or_else(|| {
        attr_or_style(node, "fill")
    });
    let stroke = node.attr("stroke").map(|value| value.to_string()).or_else(|| {
        attr_or_style(node, "stroke")
    });
    let stroke_width = number_attr(node, "stroke-width").unwrap_or_else(|| {
        style_number(node, "stroke-width").unwrap_or(1.0)
    }) * viewport.sx;

    if let Some(fill) = fill {
        if fill != "none" {
            // A gradient is approximated by its first stop: the engine has no shaders
            // inside shapes yet, and a flat colour keeps the logo readable.
            let gradiente = gradient_paint(gradients, &fill, path.bounds().clone());
            let base = match &gradiente {
                Some((_, first)) => Some(*first),
                None => color(&fill),
            };
            if let Some(base) = base {
                let alpha = opacity * number_attr(node, "fill-opacity").unwrap_or(1.0);
                let mut paint = Paint::default();
                paint.set_color(with_opacity(base, alpha));
                if let Some((Some(shader), _)) = &gradiente {
                    if alpha >= 0.999 {
                        paint.shader = shader.clone();
                    }
                }
                paint.anti_alias = true;
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
    }
    if let Some(stroke) = stroke {
        if stroke != "none" {
            // A stroke names a gradient the same way a fill does.
            let gradiente = gradient_paint(gradients, &stroke, path.bounds().clone());
            let color = match &gradiente {
                Some((_, first)) => Some(*first),
                None => color(&stroke),
            }
            .unwrap_or(Color::from_rgba8(0, 0, 0, 255));
            let mut paint = Paint::default();
            let alpha = opacity * number_attr(node, "stroke-opacity").unwrap_or(1.0);
            paint.set_color(with_opacity(color, alpha));
            if let Some((Some(shader), _)) = &gradiente {
                if alpha >= 0.999 {
                    paint.shader = shader.clone();
                }
            }
            paint.anti_alias = true;
            pixmap.stroke_path(
                &path,
                &paint,
                &tiny_skia::Stroke {
                    width: stroke_width.max(0.5),
                    line_cap: match attr_or_style(node, "stroke-linecap").as_deref() {
                        Some("round") => tiny_skia::LineCap::Round,
                        Some("square") => tiny_skia::LineCap::Square,
                        _ => tiny_skia::LineCap::Butt,
                    },
                    line_join: match attr_or_style(node, "stroke-linejoin").as_deref() {
                        Some("round") => tiny_skia::LineJoin::Round,
                        Some("bevel") => tiny_skia::LineJoin::Bevel,
                        _ => tiny_skia::LineJoin::Miter,
                    },
                    ..Default::default()
                },
                Transform::identity(),
                None,
            );
        }
    }
}

fn text(pixmap: &mut Pixmap, node: &Node, viewport: Viewport, engine: &mut TextEngine, opacity: f32) {
    let x = number_attr(node, "x").unwrap_or(0.0);
    let y = number_attr(node, "y").unwrap_or(0.0);
    let size = number_attr(node, "font-size")
        .or_else(|| style_number(node, "font-size"))
        .unwrap_or(12.0)
        * viewport.sx;
    let fill = node
        .attr("fill")
        .map(|value| value.to_string())
        .or_else(|| attr_or_style(node, "fill"))
        .unwrap_or_else(|| "#000".to_string());
    let color = color(&fill).unwrap_or(Color::from_rgba8(0, 0, 0, 255));
    let content = node.text.trim().to_string();
    if content.is_empty() {
        return;
    }
    let (dx, dy) = viewport.point(x, y);
    let style = TextStyle {
        font_size: size.max(1.0),
        line_height: size * 1.2,
        color: with_opacity(color, opacity),
        weight: 400,
        align: crate::style::TextAlign::Left,
        opacity,
        ..TextStyle::default()
    };
    engine.draw(pixmap, &content, &style, dx, dy - size, 10_000.0, None);
}

/// An attribute read as a number, with a default.
fn number_of(node: &Node, name: &str, fallback: f32) -> f32 {
    node.attr(name)
        .and_then(|value| value.trim_end_matches('%').parse::<f32>().ok())
        .unwrap_or(fallback)
}

fn collect_gradients(root: &Node) -> HashMap<String, Gradient> {
    let mut out = HashMap::new();
    collect_gradients_into(root, &mut out);
    out
}

fn collect_gradients_into(node: &Node, out: &mut HashMap<String, Gradient>) {
    for child in &node.children {
        let tag = child.tag.to_ascii_lowercase();
        if tag == "lineargradient" || tag == "radialgradient" {
            if let Some(id) = child.attr("id") {
                let mut stops = Vec::new();
                for stop in &child.children {
                    if !stop.tag.eq_ignore_ascii_case("stop") {
                        continue;
                    }
                    let offset = stop
                        .attr("offset")
                        .and_then(|value| value.trim_end_matches('%').parse::<f32>().ok())
                        .unwrap_or(0.0)
                        / 100.0;
                    let color_value = stop
                        .attr("stop-color")
                        .map(|value| value.to_string())
                        .or_else(|| style_of(stop, "stop-color"))
                        .unwrap_or_else(|| "#000".to_string());
                    if let Some(color) = color(&color_value) {
                        stops.push((offset, color));
                    }
                }
                out.insert(
                    id.to_string(),
                    Gradient {
                        stops,
                        from: (number_of(child, "x1", 0.0), number_of(child, "y1", 0.0)),
                        to: (number_of(child, "x2", 1.0), number_of(child, "y2", 0.0)),
                    },
                );
            }
        }
        collect_gradients_into(child, out);
    }
}

fn view_box(node: &Node) -> Option<(f32, f32, f32, f32)> {
    let raw = node.attr("viewBox")?;
    let parts: Vec<f32> = raw
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter_map(|part| part.parse().ok())
        .collect();
    if parts.len() == 4 {
        Some((parts[0], parts[1], parts[2], parts[3]))
    } else {
        None
    }
}

fn points_of(node: &Node) -> Option<Vec<(f32, f32)>> {
    let raw = node.attr("points")?;
    let numbers: Vec<f32> = raw
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter_map(|part| part.parse().ok())
        .collect();
    if numbers.len() < 4 {
        return None;
    }
    let mut out = Vec::new();
    for pair in numbers.chunks_exact(2) {
        out.push((pair[0], pair[1]));
    }
    Some(out)
}

fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut builder = PathBuilder::new();
    builder.move_to(x + r, y);
    builder.line_to(x + w - r, y);
    builder.quad_to(x + w, y, x + w, y + r);
    builder.line_to(x + w, y + h - r);
    builder.quad_to(x + w, y + h, x + w - r, y + h);
    builder.line_to(x + r, y + h);
    builder.quad_to(x, y + h, x, y + h - r);
    builder.line_to(x, y + r);
    builder.quad_to(x, y, x + r, y);
    builder.close();
    builder.finish()
}

fn attr_or_style(node: &Node, name: &str) -> Option<String> {
    node.attr(name).map(|value| value.to_string()).or_else(|| style_of(node, name))
}

fn style_of(node: &Node, name: &str) -> Option<String> {
    let style = node.attr("style")?;
    for declaration in style.split(';') {
        let (key, value) = declaration.split_once(':')?;
        if key.trim().eq_ignore_ascii_case(name) {
            return Some(value.trim().to_string());
        }
    }
    None
}

fn number_attr(node: &Node, name: &str) -> Option<f32> {
    attr_or_style(node, name).and_then(|value| {
        value
            .trim()
            .trim_end_matches("px")
            .trim()
            .parse::<f32>()
            .ok()
    })
}

fn style_number(node: &Node, name: &str) -> Option<f32> {
    style_of(node, name).and_then(|value| value.trim_end_matches("px").trim().parse().ok())
}

fn gradient_ref(value: &str) -> Option<String> {
    let inner = value.trim().strip_prefix("url(")?.strip_suffix(')')?;
    Some(inner.trim().trim_start_matches('#').to_string())
}

fn with_opacity(color: Color, factor: f32) -> Color {
    let c = color.to_color_u8();
    let alpha = (c.alpha() as f32 * factor.clamp(0.0, 1.0)) as u8;
    Color::from_rgba8(c.red(), c.green(), c.blue(), alpha)
}

/// The colours SVG pages use: hex, rgb(), plus the named ones that show up in logos.
fn color(value: &str) -> Option<Color> {
    let value = value.trim();
    if value.is_empty() || value == "none" || value == "currentColor" {
        return None;
    }
    if let Some(hex) = value.strip_prefix('#') {
        return match hex.len() {
            3 => {
                let expand = |c: char| u8::from_str_radix(&format!("{c}{c}"), 16).ok();
                let mut chars = hex.chars();
                Some(Color::from_rgba8(expand(chars.next()?)?, expand(chars.next()?)?, expand(chars.next()?)?, 255))
            }
            6 | 8 => {
                let channel = |from: usize| u8::from_str_radix(&hex[from..from + 2], 16).ok();
                let alpha = if hex.len() == 8 { channel(6)? } else { 255 };
                Some(Color::from_rgba8(channel(0)?, channel(2)?, channel(4)?, alpha))
            }
            _ => None,
        };
    }
    let lower = value.to_ascii_lowercase();
    let named = match lower.as_str() {
        "black" => Some((0, 0, 0)),
        "white" => Some((255, 255, 255)),
        "red" => Some((255, 0, 0)),
        "green" => Some((0, 128, 0)),
        "blue" => Some((0, 0, 255)),
        "yellow" => Some((255, 255, 0)),
        "orange" => Some((255, 165, 0)),
        "gray" | "grey" => Some((128, 128, 128)),
        _ => None,
    };
    if let Some((r, g, b)) = named {
        return Some(Color::from_rgba8(r, g, b, 255));
    }
    let inner = value.strip_prefix("rgb(").or_else(|| value.strip_prefix("rgba("))?.strip_suffix(')')?;
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    if parts.len() < 3 {
        return None;
    }
    let channel = |raw: &str| raw.parse::<u8>().ok();
    Some(Color::from_rgba8(channel(parts[0])?, channel(parts[1])?, channel(parts[2])?, 255))
}
/// The SVG path grammar the page uses: M L H V C S Q T Z, absolute and relative.
/// Arcs (A) are drawn as straight lines; a chart with rounded corners loses a
/// little and an icon survives.
fn parse_path(data: &str) -> Option<tiny_skia::Path> {
    let mut numbers: Vec<String> = Vec::new();
    let mut command = 'M';
    let mut builder = PathBuilder::new();
    let mut cursor = (0.0f32, 0.0f32);
    let mut start = (0.0f32, 0.0f32);
    let mut last_control: Option<(f32, f32)> = None;
    let mut started = false;

    let mut chars = data.chars().peekable();
    while let Some(character) = chars.peek().copied() {
        if character.is_ascii_alphabetic() {
            command = character;
            chars.next();
            numbers.clear();
            // Read the numbers that follow this command.
            let mut token = String::new();
            while let Some(&next) = chars.peek() {
                if next.is_ascii_alphabetic() && next != 'e' && next != 'E' {
                    break;
                }
                token.push(next);
                chars.next();
            }
            numbers.extend(scan_numbers(&token));
            apply_command(
                &mut builder, command, &numbers, &mut cursor, &mut start, &mut last_control, &mut started,
            );
            continue;
        }
        if !character.is_whitespace() && character != ',' {
            // Numbers without a letter repeat the previous command.
            let mut token = String::new();
            while let Some(&next) = chars.peek() {
                if next.is_ascii_alphabetic() && next != 'e' && next != 'E' {
                    break;
                }
                token.push(next);
                chars.next();
            }
            numbers.extend(scan_numbers(&token));
            apply_command(
                &mut builder, command, &numbers, &mut cursor, &mut start, &mut last_control, &mut started,
            );
            continue;
        }
        chars.next();
    }

    builder.finish()
}


/// The numbers of a path token, where a sign is itself a separator: `40-14` is two.
fn scan_numbers(token: &str) -> Vec<String> {
    let mut numbers = Vec::new();
    let mut current = String::new();
    let mut seen_digit = false;
    let mut seen_dot = false;
    for character in token.chars() {
        match character {
            ',' | ' ' | '\t' | '\n' | '\r' => {
                if !current.is_empty() {
                    numbers.push(std::mem::take(&mut current));
                }
                seen_digit = false;
                seen_dot = false;
            }
            '+' | '-' => {
                if !current.is_empty() && (seen_digit || seen_dot) {
                    numbers.push(std::mem::take(&mut current));
                }
                current.push(character);
                seen_digit = false;
                seen_dot = false;
            }
            '.' => {
                if seen_dot && !current.is_empty() {
                    numbers.push(std::mem::take(&mut current));
                }
                current.push(character);
                seen_dot = true;
            }
            other => {
                current.push(other);
                if other.is_ascii_digit() {
                    seen_digit = true;
                }
            }
        }
    }
    if !current.is_empty() {
        numbers.push(current);
    }
    numbers
}

fn value(numbers: &[String], index: usize) -> Option<f32> {
    numbers.get(index)?.parse().ok()
}

fn apply_command(
    builder: &mut PathBuilder,
    command: char,
    numbers: &[String],
    cursor: &mut (f32, f32),
    start: &mut (f32, f32),
    last_control: &mut Option<(f32, f32)>,
    started: &mut bool,
) {
    let relative = command.is_ascii_lowercase();
    let upper = command.to_ascii_uppercase();
    let mut index = 0;
    let mut step = 0;
    while step < 4096 {
        step += 1;
        let (mut x, mut y) = *cursor;
        match upper {
            'Z' => {
                builder.close();
                *cursor = *start;
                return;
            }
            'M' => {
                let (Some(a), Some(b)) = (value(numbers, index), value(numbers, index + 1)) else { return };
                x = if relative { x + a } else { a };
                y = if relative { y + b } else { b };
                if !*started {
                    builder.move_to(x, y);
                    *started = true;
                } else {
                    builder.move_to(x, y);
                }
                *start = (x, y);
                index += 2;
                *cursor = (x, y);
                // Additional pairs after a moveto are linetos.
                if index < numbers.len() {
                    let (Some(a), Some(b)) = (value(numbers, index), value(numbers, index + 1)) else { return };
                    let mut lx = if relative { x + a } else { a };
                    let mut ly = if relative { y + b } else { b };
                    while index < numbers.len() {
                        builder.line_to(lx, ly);
                        index += 2;
                        *cursor = (lx, ly);
                        if index + 1 < numbers.len() {
                            let (Some(na), Some(nb)) = (value(numbers, index), value(numbers, index + 1)) else { break };
                            lx = if relative { x + na } else { na };
                            ly = if relative { y + nb } else { nb };
                        }
                    }
                    return;
                }
                return;
            }
            'L' => {
                let (Some(a), Some(b)) = (value(numbers, index), value(numbers, index + 1)) else { return };
                x = if relative { x + a } else { a };
                y = if relative { y + b } else { b };
                builder.line_to(x, y);
                *cursor = (x, y);
                index += 2;
            }
            'H' => {
                let Some(a) = value(numbers, index) else { return };
                x = if relative { x + a } else { a };
                builder.line_to(x, y);
                *cursor = (x, y);
                index += 1;
            }
            'V' => {
                let Some(b) = value(numbers, index) else { return };
                y = if relative { y + b } else { b };
                builder.line_to(x, y);
                *cursor = (x, y);
                index += 1;
            }
            'C' => {
                let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)) = (
                    value(numbers, index),
                    value(numbers, index + 1),
                    value(numbers, index + 2),
                    value(numbers, index + 3),
                    value(numbers, index + 4),
                    value(numbers, index + 5),
                ) else { return };
                let (bx, by) = *cursor;
                let (c1, c2, end) = if relative {
                    ((bx + a, by + b), (bx + c, by + d), (bx + e, by + f))
                } else {
                    ((a, b), (c, d), (e, f))
                };
                builder.cubic_to(c1.0, c1.1, c2.0, c2.1, end.0, end.1);
                *cursor = end;
                *last_control = Some(c2);
                index += 6;
            }
            'Q' => {
                let (Some(a), Some(b), Some(c), Some(d)) = (
                    value(numbers, index),
                    value(numbers, index + 1),
                    value(numbers, index + 2),
                    value(numbers, index + 3),
                ) else { return };
                let (bx, by) = *cursor;
                let (control, end) = if relative {
                    ((bx + a, by + b), (bx + c, by + d))
                } else {
                    ((a, b), (c, d))
                };
                builder.quad_to(control.0, control.1, end.0, end.1);
                *cursor = end;
                *last_control = Some(control);
                index += 4;
            }
            'S' => {
                let (Some(a), Some(b), Some(c), Some(d)) = (
                    value(numbers, index),
                    value(numbers, index + 1),
                    value(numbers, index + 2),
                    value(numbers, index + 3),
                ) else { return };
                let (bx, by) = *cursor;
                let (c2, end) = if relative {
                    ((bx + a, by + b), (bx + c, by + d))
                } else {
                    ((a, b), (c, d))
                };
                let reflected = match *last_control {
                    Some((cx, cy)) => (2.0 * bx - cx, 2.0 * by - cy),
                    None => (bx, by),
                };
                builder.cubic_to(reflected.0, reflected.1, c2.0, c2.1, end.0, end.1);
                *cursor = end;
                *last_control = Some(c2);
                index += 4;
            }
            'T' => {
                let (Some(a), Some(b)) = (value(numbers, index), value(numbers, index + 1)) else { return };
                let (bx, by) = *cursor;
                let end = if relative { (bx + a, by + b) } else { (a, b) };
                let reflected = match *last_control {
                    Some((cx, cy)) => (2.0 * bx - cx, 2.0 * by - cy),
                    None => (bx, by),
                };
                builder.quad_to(reflected.0, reflected.1, end.0, end.1);
                *cursor = end;
                *last_control = Some(reflected);
                index += 2;
            }
            'A' => {
                // Arcs: a straight segment, which keeps the shape recognisable.
                let (Some(a), Some(b)) = (value(numbers, index + 5), value(numbers, index + 6)) else { return };
                x = if relative { x + a } else { a };
                y = if relative { y + b } else { b };
                builder.line_to(x, y);
                *cursor = (x, y);
                index += 7;
            }
            _ => return,
        }
        if index >= numbers.len() {
            return;
        }
    }
}
