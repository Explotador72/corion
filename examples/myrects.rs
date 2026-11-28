// My side of the comparison: one line per element, in document order.
use corion::dom;
use corion::layout;
use corion::text::TextEngine;

fn main() {
    let path = std::env::args().nth(1).expect("page.html");
    let size = std::env::args().nth(2).unwrap_or_else(|| "1440x900".into());
    let (width, height) = size
        .split_once('x')
        .map(|(w, h)| (w.parse().unwrap_or(1440.0), h.parse().unwrap_or(900.0)))
        .unwrap_or((1440.0, 900.0));

    let markup = std::fs::read_to_string(&path).expect("read");
    let node = dom::parse(&markup).expect("parse");
    let mut engine = TextEngine::new();
    let laid_out = layout::layout(&node, width, height, &mut engine).expect("layout");
    for entry in laid_out.outline() {
        println!(
            "{}|{}|{:.1}|{:.1}|{:.1}|{:.1}|{:.2}|{:.2}|{}|{:.2}|{:.2}|{:.2}|{:.2}",
            entry.index,
            entry.label,
            entry.x,
            entry.y,
            entry.width,
            entry.height,
            entry.font_size,
            entry.line_height,
            entry.font_weight,
            entry.margin_top,
            entry.margin_bottom,
            entry.padding_top,
            entry.padding_left
        );
    }
}