// Parse a file and print the element tree shape: the diagnostic for "the page
// renders empty".
use corion::dom::{self, Node};

fn main() {
    let path = std::env::args().nth(1).expect("usage: dump <file.html>");
    let markup = std::fs::read_to_string(&path).expect("read");
    let root = match dom::parse(&markup) {
        Ok(root) => root,
        Err(error) => {
            println!("parse error: {error}");
            return;
        }
    };
    let mut tags: Vec<String> = Vec::new();
    walk(&root, &mut tags, 0);
    println!("{} entries:", tags.len());
    for tag in tags.iter().take(12) {
        println!("  {tag}");
    }
    println!("  ...");
    for tag in tags.iter().skip(tags.len().saturating_sub(12)) {
        println!("  {tag}");
    }
    let with_text = tags.iter().filter(|tag| tag.contains('[') && !tag.ends_with("[]")).count();
    let texts = tags.iter().filter(|tag| tag.contains("#text")).count();
    println!("with text: {with_text}, #text nodes: {texts}");
}

fn walk(node: &Node, out: &mut Vec<String>, depth: usize) {
    if node.tag != "#root" {
        let text = node.text.chars().take(24).collect::<String>().replace('\n', " ");
        out.push(format!("{}{} [{}]", "  ".repeat(depth), node.tag, text));
    }
    for child in &node.children {
        walk(child, out, depth + 1);
    }
}