# Re-apply the two round-4 layout changes on top of the restored build:
# keep empty unpositioned pseudo boxes out of the flow, and merge a run of inline
# formatting into a single wrapping text leaf.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

# 1) pseudo boxes that are empty and in flow steal a grid cell
old_pseudo = """    for pseudo in sheet.pseudos_for(ancestors, &facts.clone()) {
        let box_id = build_pseudo(tree, styles, texts, &pseudo.style, &pseudo.content);"""
new_pseudo = """    for pseudo in sheet.pseudos_for(ancestors, &facts.clone()) {
        // An empty pseudo element that is not positioned is decoration with nothing in
        // it: keeping it makes a grid or a flex row lose a cell.
        if pseudo.content.is_empty() && pseudo.style.position.is_none() {
            continue;
        }
        let box_id = build_pseudo(tree, styles, texts, &pseudo.style, &pseudo.content);"""
if old_pseudo not in text:
    print("NO ENCONTRADO: pseudo")
else:
    text = text.replace(old_pseudo, new_pseudo, 1)

# 2) merge the inline run before building the children
old_visible = """    let mut children = Vec::new();
    for (child_index, child) in visible.iter().enumerate() {"""
new_visible = """    // A run of inline formatting (text, <strong>, <code>, <a>) becomes one text leaf:
    // as separate flex items the paragraph overflows its card, and as one run it wraps
    // at the container width the way the browser wraps it.
    let mut merged_text: Option<String> = None;
    if !visible.is_empty() && visible.iter().all(|child| is_text_flow(child)) {
        let mut merged = String::new();
        for child in &visible {
            append_text(child, &mut merged);
        }
        if !merged.trim().is_empty() {
            merged_text = Some(merged.trim().to_string());
        }
    }
    let visible: Vec<&Node> = if merged_text.is_some() {
        Vec::new()
    } else {
        visible
    };
    let own_text = match &merged_text {
        Some(merged) => merged.clone(),
        None => node.text.trim().to_string(),
    };

    let mut children = Vec::new();
    for (child_index, child) in visible.iter().enumerate() {"""
if old_visible not in text:
    print("NO ENCONTRADO: children loop")
else:
    text = text.replace(old_visible, new_visible, 1)

# 3) the text leaf uses the merged run
old_text = """    let has_element_children = !visible.is_empty();
    if !has_element_children && !node.text.trim().is_empty() {"""
new_text = """    let has_element_children = !visible.is_empty();
    if !has_element_children && !own_text.is_empty() {"""
if old_text not in text:
    print("NO ENCONTRADO: text condition")
else:
    text = text.replace(old_text, new_text, 1)

text = text.replace(
    """                    text: node.text.trim().to_string(),
                    style: effective.text_style(),""",
    """                    text: own_text.clone(),
                    style: effective.text_style(),""",
    1,
)

# 4) helpers
helper = '''
/// Elements that flow inside a line of text without breaking it.
const TEXT_FLOW_TAGS: [&str; 14] = [
    "strong", "em", "b", "i", "code", "span", "small", "u", "s", "a", "mark", "sub", "sup",
    "abbr",
];

fn is_text_flow(node: &Node) -> bool {
    let tag = node.tag.to_ascii_lowercase();
    if tag == "#text" {
        return true;
    }
    if !TEXT_FLOW_TAGS.contains(&tag.as_str()) {
        return false;
    }
    node.children
        .iter()
        .all(|child| is_text_flow(child) || stylesheet::is_layout_invisible(&child.tag))
}

/// The words of a subtree, in order, with the spaces a line needs between runs.
fn append_text(node: &Node, out: &mut String) {
    if node.tag == "#text" {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        out.push_str(node.text.trim());
        return;
    }
    if !node.text.trim().is_empty() {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        out.push_str(node.text.trim());
    }
    for child in &node.children {
        append_text(child, out);
    }
}

'''
if "fn is_text_flow" not in text:
    text = text.replace("fn build_pseudo(", helper + "fn build_pseudo(", 1)

path.write_text(text, encoding="utf-8")
print("layout parcheado")
