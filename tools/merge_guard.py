# Merge a run of inline text only when no inline child changes its own look.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

old = """    let mut merged_text: Option<String> = None;
    if !visible.is_empty() && visible.iter().all(|child| is_text_flow(child)) {"""
new = """    let mut merged_text: Option<String> = None;
    // A child that carries its own colour, weight or background must keep its own box:
    // merging it into the parent would paint it like plain text.
    let mut plain_run = true;
    for (index, child) in visible.iter().enumerate() {
        if child.tag == "#text" {
            continue;
        }
        let child_facts = stylesheet::NodeFacts::from_node(child, index, visible.len());
        let child_style = sheet.style_for_with(ancestors, &child_facts, &effective.vars);
        if child_style.color != effective.color
            || child_style.has_background
            || child_style.weight != effective.weight
            || (child_style.font_size - effective.font_size).abs() > 0.01
        {
            plain_run = false;
            break;
        }
    }
    if plain_run && !visible.is_empty() && visible.iter().all(|child| is_text_flow(child)) {"""
if old not in text:
    print("NO ENCONTRADO: merge condition")
else:
    text = text.replace(old, new, 1)

path.write_text(text, encoding="utf-8")
print("fusion condicionada al estilo")
