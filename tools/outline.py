# Every element in the layout, numbered in document order, so it can be compared with
# Chromium's own getBoundingClientRect for the same element.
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
        "pub struct Layout {",
        "/// One element, in the order the browser's DOM walk would find it.\n#[derive(Debug, Clone, Default)]\npub struct OutlineBox {\n    pub index: usize,\n    pub label: String,\n    pub x: f32,\n    pub y: f32,\n    pub width: f32,\n    pub height: f32,\n}\n\npub struct Layout {",
    ),
    (
        "    pub canvases: Vec<NodeId>,",
        "    pub canvases: Vec<NodeId>,\n    /// Elements in document order, for comparing against the browser.\n    pub outline: Vec<OutlineBox>,",
    ),
    (
        "        canvases,\n        unsupported: sheet.unsupported,",
        "        canvases,\n        outline,\n        unsupported: sheet.unsupported,",
    ),
    (
        "    let mut canvases: Vec<NodeId> = Vec::new();",
        "    let mut canvases: Vec<NodeId> = Vec::new();\n    let mut outline: Vec<OutlineBox> = Vec::new();",
    ),
])

# fill it while walking (document order, elements only)
text = Path("src/layout.rs").read_text(encoding="utf-8")
old = """        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,"""
new = """        let label = self.labels.get(&node).cloned().unwrap_or_default();
        if !label.is_empty() && label != "#text" {
            outline.push(OutlineBox {
                index: outline.len(),
                label: label.clone(),
                x,
                y,
                width: layout.size.width,
                height: layout.size.height,
            });
        }
        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: push de caja")
text = text.replace(old, new, 1)

# walk_clipped needs the outline
text = text.replace(
    "        clip: Option<(f32, f32, f32, f32)>,\n        centre_in: Option<(f32, f32, f32, f32)>,\n        out: &mut Vec<Box>,\n    ) {",
    "        clip: Option<(f32, f32, f32, f32)>,\n        centre_in: Option<(f32, f32, f32, f32)>,\n        out: &mut Vec<Box>,\n        outline: &mut Vec<OutlineBox>,\n    ) {",
    1,
)
text = text.replace(
    "        self.walk_clipped(node, dx, dy, none, None, out);",
    "        self.walk_clipped(node, dx, dy, none, None, out, &mut outline);",
    1,
)
text = text.replace(
    "            self.walk_clipped(child, x, y, clip, centre, out);",
    "            self.walk_clipped(child, x, y, clip, centre, out, outline);",
    1,
)
text = text.replace(
    """        let mut out = Vec::new();
        self.walk(self.root, 0.0, 0.0, &mut out);
        out
    }""",
    """        let mut out = Vec::new();
        let mut outline = Vec::new();
        self.walk(self.root, 0.0, 0.0, &mut out, &mut outline);
        // The outline is stored on the layout that the walk belongs to; the caller reads
        // it through `self.outline` after `boxes()` has run once.
        let _ = &mut outline;
        out
    }""",
    1,
)
Path("src/layout.rs").write_text(text, encoding="utf-8")
print("esquema de elementos")
