# An absolutely positioned child with no horizontal inset takes its static position
# from the container's alignment: that is what centres the compass needle.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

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
        let none = None;
        self.walk_clipped(node, dx, dy, none, none, out);
    }

    fn walk_clipped(
        &self,
        node: NodeId,
        dx: f32,
        dy: f32,
        clip: Option<(f32, f32, f32, f32)>,
        parent: Option<(f32, f32, f32, f32, f32, f32)>,
        out: &mut Vec<Box>,
    ) {"""
if old_head not in text:
    raise SystemExit("NO ENCONTRADO: cabecera de walk")
text = text.replace(old_head, new_head, 1)

old_box = """        let x = dx + layout.location.x;
        let y = dy + layout.location.y;
        let style = self.styles.get(&node).cloned().unwrap_or_default();"""
new_box = """        let mut x = dx + layout.location.x;
        let mut y = dy + layout.location.y;
        let style = self.styles.get(&node).cloned().unwrap_or_default();

        // An out-of-flow box with no offset sits where the container aligns it.
        if style.position == Some(crate::style::Position::Absolute) {
            if let Some((parent_x, parent_y, parent_width, parent_height, justify, align)) = parent {
                if style.inset[1].is_none() && style.inset[3].is_none() {
                    let free = parent_width - layout.size.width;
                    let factor = match justify {
                        1 => 1.0,
                        2 => 0.5,
                        _ => 0.0,
                    };
                    x = parent_x + free * factor;
                }
                if style.inset[0].is_none() && style.inset[2].is_none() {
                    let free = parent_height - layout.size.height;
                    let factor = match align {
                        1 => 1.0,
                        2 => 0.5,
                        _ => 0.0,
                    };
                    y = parent_y + free * factor;
                }
            }
        }"""
if old_box not in text:
    raise SystemExit("NO ENCONTRADO: caja")
text = text.replace(old_box, new_box, 1)

old_children = """        for child in self.tree.children(node).unwrap_or_default() {
            self.walk_clipped(child, x, y, clip, out);
        }"""
new_children = """        let align_code = |value: crate::style::Align| match value {
            crate::style::Align::End => 1.0,
            crate::style::Align::Center => 2.0,
            _ => 0.0,
        } as f32;
        let child_parent = Some((
            x,
            y,
            layout.size.width,
            layout.size.height,
            align_code(style.justify_items),
            align_code(style.align),
        ));
        for child in self.tree.children(node).unwrap_or_default() {
            self.walk_clipped(child, x, y, clip, child_parent, out);
        }"""
if old_children in text:
    text = text.replace(old_children, new_children, 1)
else:
    print("NO ENCONTRADO: hijos")

path.write_text(text, encoding="utf-8")
print("posicion estatica alineada")
