# User-agent default margins: a page that does not reset them still lays out like a
# browser (headings, paragraphs, lists, figures, blockquotes).
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

anchor = "    effective.inherit_vars_from(parent_style);\n    effective.inherit_text_from(parent_style);"
if anchor not in text:
    raise SystemExit("NO ENCONTRADO: herencia")

addition = anchor + """

    // Chromium's own defaults, applied only where the page says nothing.
    if !effective.has_margin {
        let em = effective.font_size.max(1.0);
        let (top, right, bottom, left) = match node.tag.to_ascii_lowercase().as_str() {
            "h1" => (0.67 * em, 0.0, 0.67 * em, 0.0),
            "h2" => (0.83 * em, 0.0, 0.83 * em, 0.0),
            "h3" => (1.0 * em, 0.0, 1.0 * em, 0.0),
            "h4" => (1.33 * em, 0.0, 1.33 * em, 0.0),
            "h5" => (1.67 * em, 0.0, 1.67 * em, 0.0),
            "h6" => (2.33 * em, 0.0, 2.33 * em, 0.0),
            "p" | "pre" | "dl" => (1.0 * em, 0.0, 1.0 * em, 0.0),
            "ul" | "ol" | "menu" => (1.0 * em, 0.0, 1.0 * em, 0.0),
            "blockquote" | "figure" => (1.0 * em, 40.0, 1.0 * em, 40.0),
            "hr" => (0.5 * em, 0.0, 0.5 * em, 0.0),
            _ => (0.0, 0.0, 0.0, 0.0),
        };
        if top != 0.0 || right != 0.0 || bottom != 0.0 || left != 0.0 {
            effective.margin = [top, right, bottom, left];
            effective.has_margin = true;
        }
    }
    // A list indents its items.
    if !effective.has_padding && matches!(node.tag.to_ascii_lowercase().as_str(), "ul" | "ol" | "menu")
    {
        effective.padding[3] = 40.0;
        effective.has_padding = true;
    }"""

text = text.replace(anchor, addition, 1)
path.write_text(text, encoding="utf-8")
print("margenes del navegador")
