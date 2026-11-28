# Collect the styled runs of a paragraph and paint them.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

# 1) build runs while merging
old = """    let mut merged_text: Option<String> = None;"""
new = """    let mut run_texts: Vec<(String, TextStyle)> = Vec::new();
    let mut merged_text: Option<String> = None;"""
if old not in text:
    print("NO ENCONTRADO: merge head")
else:
    text = text.replace(old, new, 1)

old_collect = """        let mut merged = String::new();
        for child in &visible {
            append_text(child, &mut merged);
        }
        if !merged.trim().is_empty() {
            merged_text = Some(merged.trim().to_string());
        }"""
new_collect = """        let mut merged = String::new();
        for child in &visible {
            append_text(child, &mut merged);
            collect_runs(child, sheet, ancestors, &effective, &mut run_texts);
        }
        if !merged.trim().is_empty() {
            merged_text = Some(merged.trim().to_string());
        }"""
if old_collect in text:
    text = text.replace(old_collect, new_collect, 1)
else:
    print("NO ENCONTRADO: merge body")

# 2) the text box keeps them
text = text.replace(
    """                    text: own_text.clone(),
                    style: effective.text_style(),
                    runs: Vec::new(),""",
    """                    text: own_text.clone(),
                    style: effective.text_style(),
                    runs: run_texts.clone(),""",
    1,
)

# 3) the collector
helper = '''
/// The styled runs of a paragraph: text nodes and inline elements with their own look.
fn collect_runs(
    node: &Node,
    sheet: &Stylesheet,
    ancestors: &[stylesheet::NodeFacts],
    parent: &Style,
    out: &mut Vec<(String, TextStyle)>,
) {
    if node.tag == "#text" {
        let text = node.text.trim();
        if !text.is_empty() {
            out.push((text.to_string(), parent.text_style()));
        }
        return;
    }
    let mut facts = stylesheet::NodeFacts::from_node(node);
    facts.index = 0;
    facts.siblings = 1;
    let mut style = sheet.style_for_with(ancestors, &facts, &parent.vars);
    style.inherit_text_from(parent);
    style.inherit_vars_from(parent);
    let mut owns_text = !node.text.trim().is_empty();
    for child in &node.children {
        if child.tag == "#text" && !child.text.trim().is_empty() {
            owns_text = true;
        }
    }
    if owns_text && node.children.is_empty() {
        out.push((node.text.trim().to_string(), style.text_style()));
        return;
    }
    for child in &node.children {
        collect_runs(child, sheet, ancestors, &style, out);
    }
}

'''
if "fn collect_runs" not in text:
    text = text.replace("fn is_text_container(", helper + "fn is_text_container(", 1)

path.write_text(text, encoding="utf-8")

# 4) paint the runs
paint = Path("src/paint.rs")
source = paint.read_text(encoding="utf-8")
old_draw = """            engine.draw(
                &mut pixmap,
                &text_box.text,
                &text_box.style,"""
new_draw = """            if text_box.runs.len() > 1 {
                let drawn = engine.draw_runs(
                    &mut pixmap,
                    &text_box.runs,
                    node.x + style.border + style.padding[3],
                    node.y + style.border + style.padding[0],
                    max_width,
                    node.clip,
                );
                let _ = drawn;
            } else {
            engine.draw(
                &mut pixmap,
                &text_box.text,
                &text_box.style,"""
if old_draw in source:
    source = source.replace(old_draw, new_draw, 1)
    source = source.replace(
        """                max_width,
                node.clip,
            );
        }""",
        """                max_width,
                node.clip,
            );
            }
        }""",
        1,
    )
    paint.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: pintado de texto")

print("tramos en linea")
