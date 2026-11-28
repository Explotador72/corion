# An absolutely positioned child with no insets is centred when its grid container
# asks for place-items: center — that is how the compass needle sits in its dial.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/style.rs"), [
    (
        "    pub justify_items: Align,",
        "    pub justify_items: Align,",
    ),
] if "pub justify_items: Align," in Path("src/style.rs").read_text(encoding="utf-8") else [
    (
        "    pub align: Align,",
        "    pub align: Align,\n    pub justify_items: Align,",
    ),
    (
        "            align: Align::Stretch,",
        "            align: Align::Stretch,\n            justify_items: Align::Stretch,",
    ),
    (
        '''            "align-items" => style.align = align_of(value, Align::Stretch),''',
        '''            "align-items" => style.align = align_of(value, Align::Stretch),
            "justify-items" => style.justify_items = align_of(value, Align::Stretch),
            "place-items" => {
                let mut parts = value.split_whitespace();
                let first = parts.next().unwrap_or("stretch");
                let second = parts.next().unwrap_or(first);
                style.align = align_of(first, Align::Stretch);
                style.justify_items = align_of(second, Align::Stretch);
            }''',
    ),
])

layout = Path("src/layout.rs")
text = layout.read_text(encoding="utf-8")

old_head = """    fn walk(&self, node: NodeId, dx: f32, dy: f32, out: &mut Vec<Box>) {
        self.walk_clipped(node, dx, dy, None, out);
    }

    fn walk_clipped(
        &self,
        node: NodeId,
        dx: f32,
        dy: f32,
        clip: Option<(f32, f32, f32, f32)>,
        out: &mut Vec<Box>,
    ) {"""
new_head = """    fn walk(&self, node: NodeId, dx: f32, dy: f32, out: &mut Vec<Box>) {
        self.walk_clipped(node, dx, dy, None, None, out);
    }

    fn walk_clipped(
        &self,
        node: NodeId,
        dx: f32,
        dy: f32,
        clip: Option<(f32, f32, f32, f32)>,
        centre_in: Option<(f32, f32, f32, f32)>,
        out: &mut Vec<Box>,
    ) {"""
if old_head not in text:
    print("NO ENCONTRADO: cabecera walk")
else:
    text = text.replace(old_head, new_head, 1)

old_xy = """        let x = dx + layout.location.x;
        let y = dy + layout.location.y;"""
new_xy = """        let mut x = dx + layout.location.x;
        let mut y = dy + layout.location.y;
        let style_now = self.styles.get(&node).cloned().unwrap_or_default();
        if style_now.position == Some(crate::style::Position::Absolute) {
            if let Some((parent_x, parent_y, parent_width, parent_height)) = centre_in {
                if style_now.inset[1].is_none() && style_now.inset[3].is_none() {
                    x = parent_x + (parent_width - layout.size.width) / 2.0;
                }
                if style_now.inset[0].is_none() && style_now.inset[2].is_none() {
                    y = parent_y + (parent_height - layout.size.height) / 2.0;
                }
            }
        }"""
if old_xy in text:
    text = text.replace(old_xy, new_xy, 1)
else:
    print("NO ENCONTRADO: coordenadas")

old_children = """        for child in self.tree.children(node).unwrap_or_default() {
            self.walk_clipped(child, x, y, clip, out);
        }"""
new_children = """        let centres = style.display == Display::Grid
            && style.align == crate::style::Align::Center
            && style.justify_items == crate::style::Align::Center;
        let centre = if centres {
            Some((x, y, layout.size.width, layout.size.height))
        } else {
            None
        };
        for child in self.tree.children(node).unwrap_or_default() {
            self.walk_clipped(child, x, y, clip, centre, out);
        }"""
if old_children in text:
    text = text.replace(old_children, new_children, 1)
else:
    print("NO ENCONTRADO: hijos")

layout.write_text(text, encoding="utf-8")
print("centrado de hijos absolutos")
