//! Painting: boxes become pixels.
//!
//! Rounded rectangles through tiny-skia, in painter's order (parents before
//! children). Text, borders and images are not here yet; the milestone table in
//! docs/ENGINE.md says when each lands and why.

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

use crate::layout::Layout;

/// Cubic control-point factor for a quarter circle of radius 1.
const KAPPA: f32 = 0.552_284_8;

pub fn paint(layout: &Layout, width: u32, height: u32, background: Color) -> Result<Pixmap, String> {
    let mut pixmap = Pixmap::new(width, height).ok_or("cannot allocate the frame buffer")?;
    pixmap.fill(background);

    for node in layout.boxes() {
        let style = &node.style;
        if style.background.alpha() == 0.0 || node.width <= 0.0 || node.height <= 0.0 {
            continue;
        }
        let mut paint = Paint::default();
        paint.set_color(style.background);
        paint.anti_alias = true;

        let path = rounded_rect(node.x, node.y, node.width, node.height, style.radius);
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    Ok(pixmap)
}

/// A rect path, with quarter-circle corners when the radius is meaningful.
fn rounded_rect(x: f32, y: f32, width: f32, height: f32, radius: f32) -> tiny_skia::Path {
    let raw_radius = radius.clamp(0.0, width.min(height) / 2.0);
    let mut builder = PathBuilder::new();

    if raw_radius < 0.5 {
        builder.move_to(x, y);
        builder.line_to(x + width, y);
        builder.line_to(x + width, y + height);
        builder.line_to(x, y + height);
        builder.close();
        return builder.finish().unwrap_or_else(|| PathBuilder::new().finish().unwrap());
    }

    let r = raw_radius;
    let k = r * KAPPA;
    builder.move_to(x + r, y);
    builder.line_to(x + width - r, y);
    builder.cubic_to(x + width - r + k, y, x + width, y + r - k, x + width, y + r);
    builder.line_to(x + width, y + height - r);
    builder.cubic_to(x + width, y + height - r + k, x + width - r + k, y + height, x + width - r, y + height);
    builder.line_to(x + r, y + height);
    builder.cubic_to(x + r - k, y + height, x, y + height - r + k, x, y + height - r);
    builder.line_to(x, y + r);
    builder.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    builder.close();
    builder.finish().unwrap_or_else(|| PathBuilder::new().finish().unwrap())
}
