# The section and row facts above every cell of a table, so `thead th` still matches the
# cell after the sections have been flattened away.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")
if "fn collect_cell_chains" in text:
    print("ya estaba")
    raise SystemExit(0)

helper = '''/// The section and row facts above every cell of a table.
fn collect_cell_chains<'a>(
    node: &'a Node,
    chain: &mut Vec<&'a Node>,
    map: &mut std::collections::HashMap<*const Node, Vec<stylesheet::NodeFacts>>,
) {
    for child in &node.children {
        let tag = child.tag.to_ascii_lowercase();
        if matches!(tag.as_str(), "colgroup" | "col") {
            continue;
        }
        if matches!(tag.as_str(), "thead" | "tbody" | "tfoot" | "tr") {
            chain.push(child);
            collect_cell_chains(child, chain, map);
            chain.pop();
        } else if matches!(tag.as_str(), "td" | "th" | "caption") {
            let facts: Vec<stylesheet::NodeFacts> = chain
                .iter()
                .map(|above| stylesheet::NodeFacts::from_node(above))
                .collect();
            map.insert(child as *const Node, facts);
        } else {
            collect_cell_chains(child, chain, map);
        }
    }
}

'''
text = text.replace("fn collect_rows", helper + "fn collect_rows", 1)
path.write_text(text, encoding="utf-8")
print("helper añadido")
