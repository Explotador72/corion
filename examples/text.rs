// Big text, no layout around it: inspect glyph rasterization on its own.
fn main() {
    let markup = r#"<div style="padding:10px; background:#000000;">
        <div style="font-size:48px; color:#ffffff;">Dir Sync</div>
        <div style="font-size:24px; color:#00d4ff;">AL DIA 0123</div>
    </div>"#;
    let png = corion::render(markup, 460, 160).expect("render");
    std::fs::write("text.png", png).expect("write");
    println!("text.png");
}
