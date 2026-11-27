// Dump the layout boxes for a small document: this is the debugging view for
// "the text overlaps" reports.

use corion::{dom, layout, text};

fn main() {
    let markup = r#"
<div style="padding:10px; background:#000000;">
  <div style="display:flex; gap:8px; align-items:center;">
    <span style="font-size:22px; color:#00d4ff;">AL DIA</span>
    <span style="font-size:12px; color:#8d8dab;">2 carpetas, 0 conflictos</span>
  </div>
</div>
"#;

    let document = dom::parse(markup).expect("markup");
    let mut engine = text::TextEngine::new();
    let laid_out = layout::layout(&document, 420.0, 220.0, &mut engine).expect("layout");

    for node in laid_out.boxes() {
        let label = node
            .text
            .as_ref()
            .map(|text_box| format!("{:?}", text_box.text))
            .unwrap_or_else(|| "<container>".to_string());
        println!(
            "x={:7.1} y={:7.1} w={:7.1} h={:7.1}  {}",
            node.x, node.y, node.width, node.height, label
        );
    }
}
