# place-items / place-content, justify-items and sticky positioning.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

# 1) justify_items field
text = text.replace(
    "    pub align: Align,",
    "    pub align: Align,\n    pub justify_items: Align,",
    1,
)
text = text.replace(
    "            align: Align::Stretch,",
    "            align: Align::Stretch,\n            justify_items: Align::Stretch,",
    1,
)

# 2) properties: place-items, place-content, justify-items, align-self/justify-self
anchor = '            "align-items" => style.align = align_of(value, Align::Stretch),'
addition = '''            "align-items" => style.align = align_of(value, Align::Stretch),
            "justify-items" => style.justify_items = align_of(value, Align::Stretch),
            "place-items" => {
                let mut parts = value.split_whitespace();
                let first = parts.next().unwrap_or("stretch");
                let second = parts.next().unwrap_or(first);
                style.align = align_of(first, Align::Stretch);
                style.justify_items = align_of(second, Align::Stretch);
            }
            "place-content" => {
                let mut parts = value.split_whitespace();
                let first = parts.next().unwrap_or("start");
                style.align_content = align_of(first, Align::Start);
                style.justify = align_of(parts.next().unwrap_or(first), Align::Start);
            }
            "align-self" => style.align_self = Some(align_of(value, Align::Stretch)),
            "justify-self" => style.justify_self = Some(align_of(value, Align::Stretch)),'''
if anchor in text:
    text = text.replace(anchor, addition, 1)
else:
    print("NO ENCONTRADO: align-items")

# 3) the new fields
text = text.replace(
    "    pub justify_items: Align,",
    "    pub justify_items: Align,\n    pub align_content: Align,\n    pub align_self: Option<Align>,\n    pub justify_self: Option<Align>,",
    1,
)
text = text.replace(
    "            justify_items: Align::Stretch,",
    "            justify_items: Align::Stretch,\n            align_content: Align::Stretch,\n            align_self: None,\n            justify_self: None,",
    1,
)

# 4) sticky is a relative box for a still frame
old_position = text[text.find('            "position" => {'):]
old_position = old_position[: old_position.find("            }") + 14]
new_position = '''            "position" => {
                style.position = match value.trim() {
                    "absolute" | "fixed" => Some(Position::Absolute),
                    // A sticky box is relative to the frame we paint: no offset.
                    "relative" | "sticky" => Some(Position::Relative),
                    _ => None,
                };
            }
'''
text = text.replace(old_position, new_position, 1)

path.write_text(text, encoding="utf-8")
print("alineacion y sticky")
