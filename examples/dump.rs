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
    println!("{} elements, first 40:", tags.len());
    for tag in tags.iter().take(40) {
        println!("  {tag}");
    }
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