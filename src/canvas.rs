//! Canvas 2D: the operations the page recorded, replayed with tiny-skia.
//!
//! The glue turns every drawing call into a line of text; this replays it into the
//! canvas box once layout knows where that is. No filters, no paths effects, no
//! text metrics beyond a rough width: what a page draws to show a picture.

use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Transform};

use crate::text::{TextEngine, TextStyle};

const RECORD: char = '\u{001e}';
const FIELD: char = '\u{001f}';

#[derive(Debug, Clone)]
pub enum Op {
    Begin,
    Close,
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
    Arc(f32, f32, f32, f32, f32),
    Rect(f32, f32, f32, f32),
    Fill(Color, f32),
    Stroke(Color, f32, f32),
    FillRect(f32, f32, f32, f32, Color, f32),
    ClearRect(f32, f32, f32, f32),
    Text(String, f32, f32, Color, f32),
    Translate(f32, f32),
    Scale(f32, f32),
}

/// Parse the glue's records into per-canvas operation lists, in document order.
pub fn parse(records: &str) -> Vec<Vec<Op>> {
    if records.trim().is_empty() {
        return Vec::new();
    }
    let mut by_id: std::collections::BTreeMap<usize, Vec<Op>> = std::collections::BTreeMap::new();
    for record in records.split(RECORD) {
        let fields: Vec<&str> = record.split(FIELD).collect();
        if fields.len() < 7 {
            continue;
        }
        let Ok(id) = fields[0].parse::<usize>() else { continue };
        let name = fields[1];
        let args: Vec<f32> = fields[2]
            .split(',')
            .filter_map(|value| value.trim().parse::<f32>().ok())
            .collect();
        let fill = colour(fields[3]);
        let stroke = colour(fields[4]);
        let line = fields[5].parse::<f32>().unwrap_or(1.0);
        let alpha = fields[6].parse::<f32>().unwrap_or(1.0);

        let op = match name {
            "beginPath" => Op::Begin,
            "closePath" => Op::Close,
            "moveTo" => Op::Move(at(&args, 0), at(&args, 1)),
            "lineTo" => Op::Line(at(&args, 0), at(&args, 1)),
            "quadraticCurveTo" => Op::Quad(at(&args, 0), at(&args, 1), at(&args, 2), at(&args, 3)),
            "bezierCurveTo" => Op::Cubic(
                at(&args, 0),
                at(&args, 1),
                at(&args, 2),
                at(&args, 3),
                at(&args, 4),
                at(&args, 5),
            ),
            "arc" => Op::Arc(at(&args, 0), at(&args, 1), at(&args, 2), at(&args, 3), at(&args, 4)),
            "rect" => Op::Rect(at(&args, 0), at(&args, 1), at(&args, 2), at(&args, 3)),
            "fill" => Op::Fill(fill, alpha),
            "stroke" => Op::Stroke(stroke, alpha, line),
            "fillRect" => Op::FillRect(at(&args, 0), at(&args, 1), at(&args, 2), at(&args, 3), fill, alpha),
            "clearRect" => Op::ClearRect(at(&args, 0), at(&args, 1), at(&args, 2), at(&args, 3)),
            "fillText" => {
                let text = fields[2].split(',').next().unwrap_or("").to_string();
                Op::Text(text, at(&args, 1), at(&args, 2), fill, alpha)
            }
            "translate" => Op::Translate(at(&args, 0), at(&args, 1)),
            "scale" => Op::Scale(at(&args, 0), at(&args, 1)),
            _ => continue,
        };
        by_id.entry(id).or_default().push(op);
    }
    by_id.into_values().collect()
}

fn at(values: &[f32], index: usize) -> f32 {
    values.get(index).copied().unwrap_or(0.0)
}

/// Replay one canvas into its box.
pub fn replay(
    pixmap: &mut Pixmap,
    ops: &[Op],
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    engine: &mut TextEngine,
) {
    if ops.is_empty() || width <= 0.0 || height <= 0.0 {
        return;
    }
    let mut path: Option<PathBuilder> = None;
    let mut transform = (1.0f32, 1.0f32, x, y);
    let mut stack: Vec<(f32, f32, f32, f32)> = Vec::new();

    for op in ops {
        match op {
            Op::Begin => path = Some(PathBuilder::new()),
            Op::Close => {
                if let Some(builder) = path.as_mut() {
                    builder.close();
                }
            }
            Op::Move(px, py) => {
                let builder = path.get_or_insert_with(PathBuilder::new);
                builder.move_to(px * transform.0 + transform.2, py * transform.1 + transform.3);
            }
            Op::Line(px, py) => {
                let builder = path.get_or_insert_with(PathBuilder::new);
                builder.line_to(px * transform.0 + transform.2, py * transform.1 + transform.3);
            }
            Op::Quad(cx, cy, px, py) => {
                let builder = path.get_or_insert_with(PathBuilder::new);
                builder.quad_to(
                    cx * transform.0 + transform.2,
                    cy * transform.1 + transform.3,
                    px * transform.0 + transform.2,
                    py * transform.1 + transform.3,
                );
            }
            Op::Cubic(c1x, c1y, c2x, c2y, px, py) => {
                let builder = path.get_or_insert_with(PathBuilder::new);
                builder.cubic_to(
                    c1x * transform.0 + transform.2,
                    c1y * transform.1 + transform.3,
                    c2x * transform.0 + transform.2,
                    c2y * transform.1 + transform.3,
                    px * transform.0 + transform.2,
                    py * transform.1 + transform.3,
                );
            }
            Op::Arc(cx, cy, radius, start, end) => {
                if let Some(builder) = path.as_mut() {
                    let center_x = cx * transform.0 + transform.2;
                    let center_y = cy * transform.1 + transform.3;
                    let r = radius * transform.0;
                    let steps = 24;
                    for step in 0..=steps {
                        let angle = start + (end - start) * (step as f32 / steps as f32);
                        let px = center_x + r * angle.cos();
                        let py = center_y + r * angle.sin();
                        if step == 0 && !builder.is_empty() {
                            builder.line_to(px, py);
                        } else if step == 0 {
                            builder.move_to(px, py);
                        } else {
                            builder.line_to(px, py);
                        }
                    }
                }
            }
            Op::Rect(rx, ry, rw, rh) => {
                let builder = path.get_or_insert_with(PathBuilder::new);
                if let Some(rect) = tiny_skia::Rect::from_xywh(
                    rx * transform.0 + transform.2,
                    ry * transform.1 + transform.3,
                    rw * transform.0,
                    rh * transform.1,
                ) {
                    builder.push_rect(rect);
                }
            }
            Op::Fill(colour, alpha) => {
                if let Some(builder) = path.take() {
                    if let Some(sketch) = builder.finish() {
                        fill(pixmap, &sketch, *colour, *alpha);
                    }
                }
                path = Some(PathBuilder::new());
            }
            Op::Stroke(colour, alpha, width) => {
                if let Some(builder) = path.take() {
                    if let Some(sketch) = builder.finish() {
                        stroke(pixmap, &sketch, *colour, *alpha, *width);
                    }
                }
                path = Some(PathBuilder::new());
            }
            Op::FillRect(rx, ry, rw, rh, colour, alpha) => {
                if let Some(rect) = tiny_skia::Rect::from_xywh(
                    rx * transform.0 + transform.2,
                    ry * transform.1 + transform.3,
                    rw * transform.0,
                    rh * transform.1,
                ) {
                    let sketch = PathBuilder::from_rect(rect);
                    fill(pixmap, &sketch, *colour, *alpha);
                }
            }
            Op::ClearRect(_, _, _, _) => {}
            Op::Text(text, tx, ty, colour, alpha) => {
                let style = TextStyle {
                    font_size: 14.0,
                    line_height: 17.0,
                    color: with_alpha(*colour, *alpha),
                    weight: 400,
                    align: crate::style::TextAlign::Left,
                    opacity: *alpha,
                    ..TextStyle::default()
                };
                engine.draw(
                    pixmap,
                    text,
                    &style,
                    tx * transform.0 + transform.2,
                    ty * transform.1 + transform.3 - 14.0,
                    width,
                    None,
                );
            }
            Op::Translate(tx, ty) => {
                transform.2 += tx * transform.0;
                transform.3 += ty * transform.1;
            }
            Op::Scale(sx, sy) => {
                transform.0 *= sx;
                transform.1 *= sy;
            }
        }
        let _ = &stack;
    }
}

fn fill(pixmap: &mut Pixmap, path: &Path, colour: Color, alpha: f32) {
    let mut paint = Paint::default();
    paint.set_color(with_alpha(colour, alpha));
    paint.anti_alias = true;
    pixmap.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}

fn stroke(pixmap: &mut Pixmap, path: &Path, colour: Color, alpha: f32, width: f32) {
    let mut paint = Paint::default();
    paint.set_color(with_alpha(colour, alpha));
    paint.anti_alias = true;
    pixmap.stroke_path(
        path,
        &paint,
        &tiny_skia::Stroke { width: width.max(0.5), ..Default::default() },
        Transform::identity(),
        None,
    );
}

fn with_alpha(colour: Color, alpha: f32) -> Color {
    let c = colour.to_color_u8();
    Color::from_rgba8(c.red(), c.green(), c.blue(), (c.alpha() as f32 * alpha.clamp(0.0, 1.0)) as u8)
}

fn colour(value: &str) -> Color {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        let channel = |from: usize| u8::from_str_radix(&hex[from..from + 2], 16).unwrap_or(0);
        if hex.len() >= 6 {
            return Color::from_rgba8(channel(0), channel(2), channel(4), 255);
        }
        if hex.len() == 3 {
            let expand = |c: char| u8::from_str_radix(&format!("{c}{c}"), 16).unwrap_or(0);
            let mut chars = hex.chars();
            return Color::from_rgba8(
                expand(chars.next().unwrap_or('0')),
                expand(chars.next().unwrap_or('0')),
                expand(chars.next().unwrap_or('0')),
                255,
            );
        }
    }
    if let Some(inner) = value.strip_prefix("rgb(").or_else(|| value.strip_prefix("rgba(")) {
        let numbers: Vec<u8> = inner
            .trim_end_matches(')')
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        if numbers.len() >= 3 {
            return Color::from_rgba8(numbers[0], numbers[1], numbers[2], 255);
        }
    }
    match value.to_ascii_lowercase().as_str() {
        "white" => Color::from_rgba8(255, 255, 255, 255),
        "black" => Color::from_rgba8(0, 0, 0, 255),
        _ => Color::from_rgba8(128, 128, 128, 255),
    }
}