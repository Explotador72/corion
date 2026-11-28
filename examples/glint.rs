// tiny-skia on its own: the masthead's glint, with the exact points and stops the engine
// builds for it. If this writes nothing, the shader parameters are the problem; if it does,
// the problem is in the engine's painting.
fn main() {
    for (width, height) in [(1440.0_f32, 128.0_f32), (1440.0, 131.0)] {
        let mut pixmap = tiny_skia::Pixmap::new(width as u32, height as u32).unwrap();
        pixmap.fill(tiny_skia::Color::from_rgba8(18, 14, 10, 255));
        let angle = 115.0_f32.to_radians();
        let (sin, cos) = angle.sin_cos();
        let half = (width * sin).abs() / 2.0 + (height * cos).abs() / 2.0;
        let centre = (width / 2.0, height / 2.0);
        let from = tiny_skia::Point::from_xy(centre.0 - sin * half, centre.1 + cos * half);
        let to = tiny_skia::Point::from_xy(centre.0 + sin * half, centre.1 - cos * half);
        let stops = vec![
            tiny_skia::GradientStop::new(0.0, tiny_skia::Color::from_rgba8(0, 0, 0, 0)),
            tiny_skia::GradientStop::new(0.48, tiny_skia::Color::from_rgba8(255, 225, 170, 25)),
            tiny_skia::GradientStop::new(1.0, tiny_skia::Color::from_rgba8(0, 0, 0, 0)),
        ];
        let mut paint = tiny_skia::Paint::default();
        paint.anti_alias = true;
        match tiny_skia::LinearGradient::new(
            from,
            to,
            stops,
            tiny_skia::SpreadMode::Pad,
            tiny_skia::Transform::identity(),
        ) {
            Some(shader) => paint.shader = shader,
            None => {
                println!("{width}x{height}: shader None");
                continue;
            }
        }
        let path = tiny_skia::PathBuilder::from_rect(
            tiny_skia::Rect::from_xywh(0.0, 0.0, width, height).unwrap(),
        );
        pixmap.fill_path(
            &path,
            &paint,
            tiny_skia::FillRule::Winding,
            tiny_skia::Transform::identity(),
            None,
        );
        let data = pixmap.data();
        let index = ((64 * pixmap.width() + 700) * 4) as usize;
        println!(
            "{width}x{height}: ({}, {}, {}) from ({:.0},{:.0}) to ({:.0},{:.0})",
            data[index],
            data[index + 1],
            data[index + 2],
            from.x,
            from.y,
            to.x,
            to.y
        );
    }
}
