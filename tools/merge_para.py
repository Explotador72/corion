# Merge only inside paragraph-like containers: a div keeps its styled children as
# their own boxes (the green-span test does exactly that), a paragraph flows.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

start = text.find("    let mut merged_text: Option<String> = None;")
end = text.find("    let visible: Vec<&Node> = if merged_text.is_some() {", start)
if start < 0 or end < 0:
    raise SystemExit("bloque de fusion no encontrado")

new_block = """    let mut merged_text: Option<String> = None;
    if is_text_container(&node.tag)
        && !visible.is_empty()
        && visible.iter().all(|child| is_text_flow(child))
    {
        let mut merged = String::new();
        for child in &visible {
            append_text(child, &mut merged);
        }
        if !merged.trim().is_empty() {
            merged_text = Some(merged.trim().to_string());
        }
    }
"""
text = text[:start] + new_block + text[end:]

helper = '''
/// Tags whose content is a run of text: inside them the runs are merged so the words
/// wrap as a paragraph, which is what a browser paints.
fn is_text_container(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "p" | "li" | "blockquote" | "figcaption" | "dd" | "dt" | "td" | "th" | "summary"
            | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "label" | "button" | "a" | "cite"
            | "caption" | "legend" | "option" | "small" | "strong" | "em"
    )
}

'''
if "fn is_text_container" not in text:
    text = text.replace("fn is_text_flow(", helper + "fn is_text_flow(", 1)

path.write_text(text, encoding="utf-8")
print("fusion limitada a parrafos")
