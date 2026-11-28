# Build the cap before the text leaf so the leaf can be indented from the start
# (taffy reads the style at node creation, not from our map).
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

cap_start = text.find("        // A paragraph with a ::first-letter rule starts under a drop cap.")
cap_end = text.find("        if let Ok(leaf) = tree.new_leaf(leaf_style) {", cap_start)
leaf_start = text.find("        let mut first_letter_size = 0.0f32;")
if cap_start < 0 or cap_end < 0 or leaf_start < 0:
    raise SystemExit("no se encontraron los bloques")

cap_block = text[cap_start:cap_end]
text = text[:cap_start] + text[cap_end:]
text = text.replace("        let mut first_letter_size = 0.0f32;\n", "", 1)
text = text.replace(cap_block, "", 1)

cap_block = cap_block.replace(
    "        // A paragraph with a ::first-letter rule starts under a drop cap.",
    "        // A paragraph with a ::first-letter rule starts under a drop cap.",
)
cap_block = cap_block.replace(
    "        let mut first_letter_size = 0.0f32;\n",
    "        let mut first_letter_size = 0.0f32;\n",
)

anchor = "        // A paragraph with a ::first-letter rule starts under a drop cap."
position = text.find(anchor)
if position < 0:
    anchor = "        let leaf_style = taffy::Style {"
    position = text.find(anchor)
text = text[:position] + cap_block + text[position:]

if "let mut first_letter_size" not in text:
    text = text.replace(
        "        // A paragraph with a ::first-letter rule starts under a drop cap.",
        "        let mut first_letter_size = 0.0f32;\n        // A paragraph with a ::first-letter rule starts under a drop cap.",
        1,
    )

path.write_text(text, encoding="utf-8")
print("capitular antes de la hoja")
