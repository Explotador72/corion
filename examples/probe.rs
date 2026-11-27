// Probe: what style does the engine compute for a node in a dumped page?
//
//   cargo run --example probe -- audit/windows_autoruns.dom.html input
use corion::dom::{self, Node};
use corion::stylesheet::{NodeFacts, Stylesheet};

fn main() {
    let path = std::env::args().nth(1).expect("usage: probe <dom.html> <tag>");
    let tag = std::env::args().nth(2).unwrap_or_else(|| "input".into());
    let markup = std::fs::read_to_string(&path).expect("read");
    // Keep what is inside <body>: the page wrapper is not what the engine parses.
    let markup = match markup.find("<body") {
        Some(start) => match markup[start..].find('>') {
            Some(open) => {
                let rest = &markup[start + open + 1..];
                match rest.rfind("</body>") {
                    Some(end) => rest[..end].to_string(),
                    None => rest.to_string(),
                }
            }
            None => markup,
        },
        None => markup,
    };
    let document = dom::parse(&markup).expect("parse");
    let sheet = Stylesheet::from_document(&document);
    println!("rules={} unsupported={}", sheet.rules.len(), sheet.unsupported.len());
    for item in sheet.unsupported.iter().take(12) {
        println!("  unsupported: {item}");
    }

    let mut ancestors: Vec<NodeFacts> = Vec::new();
    walk(&document, &sheet, &mut ancestors, &tag);
}

fn walk(node: &Node, sheet: &Stylesheet, ancestors: &mut Vec<NodeFacts>, tag: &str) {
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case(tag) {
            let facts = NodeFacts::from_node(child);
            let style = sheet.style_for(ancestors, &facts);
            println!(
                "{}: display={:?} width={:?} height={:?} bg={:?} border={} font={} radius={} family={:?} family_set={} upper={}",
                child.tag,
                style.display,
                style.width,
                style.height,
                style.background,
                style.border,
                style.font_size,
                style.radius,
                style.font_family,
                style.has_font_family,
                style.uppercase
            );
            println!("   class={:?}", child.attr("class"));
            return;
        }
        ancestors.push(NodeFacts::from_node(child));
        walk(child, sheet, ancestors, tag);
        ancestors.pop();
    }
}
