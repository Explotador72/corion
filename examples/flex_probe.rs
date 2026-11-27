// Minimal flex-row probe: why a padded text pill loses its width.
fn main() {
    let cases = [
        ("sin padding", r#"<div style="display:flex; justify-content:space-between; width:366px;"><span>Dir Sync</span><span>100%</span></div>"#),
        ("con padding", r#"<div style="display:flex; justify-content:space-between; width:366px;"><span>Dir Sync</span><span style="padding:2px 8px;">100%</span></div>"#),
        ("solo el pill", r#"<div style="display:flex; width:366px;"><span style="padding:2px 8px;">100%</span></div>"#),
    ];
    for (label, markup) in cases {
        let document = corion::dom::parse(markup).expect("markup");
        let mut engine = corion::text::TextEngine::new();
        let laid_out = corion::layout::layout(&document, 420.0, 120.0, &mut engine).expect("layout");
        println!("--- {label}");
        for node in laid_out.boxes() {
            let text = node
                .text
                .as_ref()
                .map(|text_box| text_box.text.clone())
                .unwrap_or_else(|| "<box>".to_string());
            println!("  x={:6.1} w={:6.1} h={:5.1} pad={:?} {}", node.x, node.width, node.height, node.style.padding, text);
        }
    }
}
