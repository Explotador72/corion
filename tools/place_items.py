# place-items and justify-items, without touching position: the sticky rewrite was
# what moved the sidebar out of its column.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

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

anchor = '            "align-items" => style.align = align_of(value, Align::Stretch),'
addition = '''            "align-items" => style.align = align_of(value, Align::Stretch),
            "justify-items" => style.justify_items = align_of(value, Align::Stretch),
            "place-items" => {
                let mut parts = value.split_whitespace();
                let first = parts.next().unwrap_or("stretch");
                let second = parts.next().unwrap_or(first);
                style.align = align_of(first, Align::Stretch);
                style.justify_items = align_of(second, Align::Stretch);
            }'''
if anchor in text:
    text = text.replace(anchor, addition, 1)
else:
    print("NO ENCONTRADO: align-items")

path.write_text(text, encoding="utf-8")
print("place-items")
