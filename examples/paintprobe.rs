// Fill a box with an image the way the painter does, and report the result.
fn main() {
    let html = std::fs::read_to_string("tiny12.html").unwrap();
    let position = html.find("base64,").unwrap() + 7;
    let end = html[position..].find('"').unwrap() + position;
    let second = html[end..].find("base64,").unwrap() + end + 7;
    let second_end = html[second..].find('"').unwrap() + second;
    let bytes = corion::image::debug_base64(&html[second..second_end]).unwrap();
    let source = tiny_skia::Pixmap::decode_png(&bytes).unwrap();

    for mode in ["pattern", "draw_pixmap"] {
        let mut canvas = tiny_skia::Pixmap::new(120, 120).unwrap();
        canvas.fill(tiny_skia::Color::from_rgba8(16, 16, 16, 255));
        if mode == "pattern" {
            let transform = tiny_skia::Transform::from_scale(100.0 / 8.0, 100.0 / 8.0)
                .post_translate(10.0, 10.0);
            let pattern = tiny_skia::Pattern::new(
                source.as_ref(),
                tiny_skia::SpreadMode::Pad,
                tiny_skia::FilterQuality::Bilinear,
                1.0,
                transform,
            );
            let mut paint = tiny_skia::Paint::default();
            paint.shader = pattern;
            paint.anti_alias = true;
            let rect = tiny_skia::Rect::from_xywh(10.0, 10.0, 100.0, 100.0).unwrap();
            let path = tiny_skia::PathBuilder::from_rect(rect);
            canvas.fill_path(
                &path,
                &paint,
                tiny_skia::FillRule::Winding,
                tiny_skia::Transform::identity(),
                None,
            );
        } else {
            canvas.draw_pixmap(
                10,
                10,
                source.as_ref(),
                &tiny_skia::PixmapPaint::default(),
                tiny_skia::Transform::from_scale(12.5, 12.5),
                None,
            );
        }
        let data = canvas.data();
        let index = ((60 * canvas.width() + 60) * 4) as usize;
        println!("{mode}: ({}, {}, {}, {})", data[index], data[index + 1], data[index + 2], data[index + 3]);
    }
}