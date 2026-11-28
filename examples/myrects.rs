// My side of the comparison: one line per element, in document order -- after the page's
// own scripts have run, exactly as the browser's DOM walk sees it.
use corion::document::Document;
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
    let mut document = Document::from_markup(&markup).expect("parse");

    // The same pass `corion shot` makes: a page that fills its content from JavaScript
    // would otherwise be measured before it has any.
    let mut scripts: Vec<String> = Vec::new();
    for index in 0..document.len() {
        if let Some(element) = document.get(corion::document::NodeId(index)) {
            if element.tag.eq_ignore_ascii_case("script") && !element.text.trim().is_empty() {
                scripts.push(element.text.clone());
            }
        }
    }
    for source in scripts {
        let fetch: corion::script::FetchFn =
            Box::new(|_method, url, _body| Err(format!("no network: {url}")));
        let current = std::mem::take(&mut document);
        match corion::script::run(&source, current, fetch) {
            Ok(next) => document = next,
            Err(error) => eprintln!("corion: script failed: {error}"),
        }
    }

    let markup = document.to_markup();
    let node = corion::dom::parse(&markup).expect("parse after scripts");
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
