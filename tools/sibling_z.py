# z-index orders siblings, never a parent against its own children: the walk sorts the
# children of each box by their index and keeps the tree order everywhere else.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

old = """        for child in self.tree.children(node).unwrap_or_default() {
            self.walk_clipped(child, x, y, clip, child_parent, out);
        }"""
new = """        let mut children = self.tree.children(node).unwrap_or_default().to_vec();
        // Only positioned boxes take part, and only among their siblings.
        children.sort_by_key(|child| {
            self.styles
                .get(child)
                .map(|style| {
                    if style.position.is_some() {
                        style.z_index
                    } else {
                        0
                    }
                })
                .unwrap_or(0)
        });
        for child in children {
            self.walk_clipped(child, x, y, clip, child_parent, out);
        }"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: bucle de hijos")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("orden por hermanos")
