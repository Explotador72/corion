# Clipping: each box knows the clip rect of its nearest clipping ancestor.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/layout.rs"), [
    (
        "    pub label: String,",
        "    pub label: String,\n    /// Clip rect inherited from the nearest ancestor with overflow hidden.\n    pub clip: Option<(f32, f32, f32, f32)>,",
    ),
    (
        "            label: self.labels.get(&node).cloned().unwrap_or_default(),",
        "            label: self.labels.get(&node).cloned().unwrap_or_default(),\n            clip: None,",
    ),
    (
        """    fn walk(&self, node: NodeId, dx: f32, dy: f32, out: &mut Vec<Box>) {
        let Ok(layout) = self.tree.layout(node) else {
            return;
        };
        let x = dx + layout.location.x;
        let y = dy + layout.location.y;
        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,
            style: self.styles.get(&node).cloned().unwrap_or_default(),
            text: self.texts.get(&node).cloned(),
            image: self.images.get(&node).cloned(),
            control: self.controls.get(&node).cloned(),
            svg: self.svgs.get(&node).cloned(),
            label: self.labels.get(&node).cloned().unwrap_or_default(),
            clip: None,
        });
        for child in self.tree.children(node).unwrap_or_default() {
            self.walk(child, x, y, out);
        }
    }""",
        """    fn walk(&self, node: NodeId, dx: f32, dy: f32, out: &mut Vec<Box>) {
        self.walk_clipped(node, dx, dy, None, out);
    }

    fn walk_clipped(
        &self,
        node: NodeId,
        dx: f32,
        dy: f32,
        clip: Option<(f32, f32, f32, f32)>,
        out: &mut Vec<Box>,
    ) {
        let Ok(layout) = self.tree.layout(node) else {
            return;
        };
        let x = dx + layout.location.x;
        let y = dy + layout.location.y;
        let style = self.styles.get(&node).cloned().unwrap_or_default();
        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,
            text: self.texts.get(&node).cloned(),
            image: self.images.get(&node).cloned(),
            control: self.controls.get(&node).cloned(),
            svg: self.svgs.get(&node).cloned(),
            label: self.labels.get(&node).cloned().unwrap_or_default(),
            clip,
            style: style.clone(),
        });
        // A box that hides its overflow becomes the clip of everything inside it.
        let clip = if style.clip {
            let own = (x, y, layout.size.width, layout.size.height);
            Some(match clip {
                Some(outer) => intersect(outer, own),
                None => own,
            })
        } else {
            clip
        };
        for child in self.tree.children(node).unwrap_or_default() {
            self.walk_clipped(child, x, y, clip, out);
        }
    }""",
    ),
])

text = Path("src/layout.rs").read_text(encoding="utf-8")
helper = '''
/// Overlap of two rectangles; a zero-size result clips everything out.
fn intersect(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let x = a.0.max(b.0);
    let y = a.1.max(b.1);
    let right = (a.0 + a.2).min(b.0 + b.2);
    let bottom = (a.1 + a.3).min(b.1 + b.3);
    (x, y, (right - x).max(0.0), (bottom - y).max(0.0))
}
'''
if "fn intersect" not in text:
    text = text.replace("fn to_taffy(style: &Style) -> taffy::Style {", helper + "\nfn to_taffy(style: &Style) -> taffy::Style {", 1)
    Path("src/layout.rs").write_text(text, encoding="utf-8")

print("recorte calculado")
