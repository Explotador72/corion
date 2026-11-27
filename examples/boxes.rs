// Dump the layout boxes for a small document: this is the debugging view for
// "the text overlaps" reports.

use corion::{dom, layout, text};

fn main() {
    let markup = std::env::args()
        .nth(1)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_else(|| r#"<div style="padding:10px"><span>a</span></div>"#.to_string());
    

    let document = dom::parse(&markup).expect("markup");
    let mut engine = text::TextEngine::new();
    let size = std::env::args().nth(2).unwrap_or_else(|| "420x220".into());
    let (width, height) = size
        .split_once('x')
        .map(|(w, h)| (w.parse().unwrap_or(420.0), h.parse().unwrap_or(220.0)))
        .unwrap_or((420.0, 220.0));
    let laid_out = layout::layout(&document, width, height, &mut engine).expect("layout");

    for node in laid_out.boxes() {
        let label = node
            .text
            .as_ref()
            .map(|text_box| format!("{:?}", text_box.text))
            .unwrap_or_else(|| "<container>".to_string());
        println!(
            "x={:7.1} y={:7.1} w={:7.1} h={:7.1}  {:<28} {}",
            node.x, node.y, node.width, node.height, node.label, label
        );
    }
}
