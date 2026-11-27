# Wire the recorded canvas operations from the script host to the painter.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# 1) The document carries the operations its scripts recorded.
patch(Path("src/document.rs"), [
    (
        "#[derive(Debug, Clone, Default)]\npub struct Document {\n    nodes: Vec<Element>,\n}",
        "#[derive(Debug, Clone, Default)]\npub struct Document {\n    nodes: Vec<Element>,\n    /// Canvas operations, one list per canvas, in document order.\n    pub canvas: Vec<Vec<crate::canvas::Op>>,\n}",
    ),
])

# 2) The script host asks the glue for them after the page ran.
patch(Path("src/script.rs"), [
    (
        """            let document = Rc::try_unwrap(document)
                .map_err(|_| "document still borrowed".to_string())?
                .into_inner();
            Ok((document, logs.borrow().clone()))""",
        """            let mut document = Rc::try_unwrap(document)
                .map_err(|_| "document still borrowed".to_string())?
                .into_inner();
            Ok((document, logs.borrow().clone()))""",
    ),
])

# 3) Layout records where the canvases are, in build order.
patch(Path("src/layout.rs"), [
    (
        "    pub svgs: HashMap<NodeId, crate::dom::Node>,",
        "    pub svgs: HashMap<NodeId, crate::dom::Node>,\n    /// Canvas boxes, in document order: the painter pairs them with the recorded ops.\n    pub canvases: Vec<NodeId>,",
    ),
    (
        "    pub svg: Option<crate::dom::Node>,",
        "    pub svg: Option<crate::dom::Node>,\n    pub canvas: bool,",
    ),
    (
        "            svg: self.svgs.get(&node).cloned(),",
        "            svg: self.svgs.get(&node).cloned(),\n            canvas: self.canvases.contains(&node),",
    ),
    (
        "    let mut svgs: HashMap<NodeId, crate::dom::Node> = HashMap::new();",
        "    let mut svgs: HashMap<NodeId, crate::dom::Node> = HashMap::new();\n    let mut canvases: Vec<NodeId> = Vec::new();",
    ),
    (
        "        svgs,\n        unsupported: sheet.unsupported,",
        "        svgs,\n        canvases,\n        unsupported: sheet.unsupported,",
    ),
    (
        "    if let Some(svg) = svg_src {\n        svgs.insert(id, svg);\n    }",
        "    if let Some(svg) = svg_src {\n        svgs.insert(id, svg);\n    }\n    if node.tag.eq_ignore_ascii_case(\"canvas\") {\n        canvases.push(id);\n    }",
    ),
    (
        "    pub svgs: HashMap<NodeId, crate::dom::Node>,\n    resources:",
        "    pub svgs: HashMap<NodeId, crate::dom::Node>,\n    resources:",
    ),
])

# 4) render_with takes the canvas lists; render_file hands them over.
lib = Path("src/lib.rs")
text = lib.read_text(encoding="utf-8")
text = text.replace(
    """pub fn render_with(
    markup: &str,
    width: u32,
    height: u32,
    background: Color,
    mut resources: Resources,
) -> Result<Vec<u8>, String> {""",
    """pub fn render_with(
    markup: &str,
    width: u32,
    height: u32,
    background: Color,
    mut resources: Resources,
) -> Result<Vec<u8>, String> {
    render_with_canvas(markup, width, height, background, resources, Vec::new())
}

/// Same, with the operations a page's canvas recorded.
pub fn render_with_canvas(
    markup: &str,
    width: u32,
    height: u32,
    background: Color,
    mut resources: Resources,
    canvases: Vec<Vec<canvas::Op>>,
) -> Result<Vec<u8>, String> {""",
    1,
)
text = text.replace(
    "    let pixmap = paint::paint(&laid_out, width, height, background, &mut engine, &mut resources)?;",
    "    let pixmap = paint::paint(&laid_out, width, height, background, &mut engine, &mut resources, &canvases)?;",
    1,
)
text = text.replace(
    """    let markup = document.to_markup();
    render_with(&markup, width, height, Color::from_rgba8(0, 0, 0, 255), resources)""",
    """    let markup = document.to_markup();
    let canvases = document.canvas.clone();
    render_with_canvas(&markup, width, height, Color::from_rgba8(0, 0, 0, 255), resources, canvases)""",
    1,
)
lib.write_text(text, encoding="utf-8")

# 5) The painter replays them.
patch(Path("src/paint.rs"), [
    (
        "    engine: &mut TextEngine,\n    resources: &mut Resources,\n) -> Result<Pixmap, String> {",
        "    engine: &mut TextEngine,\n    resources: &mut Resources,\n    canvases: &[Vec<crate::canvas::Op>],\n) -> Result<Pixmap, String> {",
    ),
    (
        "    let mut boxes = layout.boxes();\n    boxes.sort_by_key(|node| node.style.z_index);",
        "    let mut boxes = layout.boxes();\n    boxes.sort_by_key(|node| node.style.z_index);\n    let mut drawn_canvas = 0usize;",
    ),
    (
        "        if let Some(svg) = &node.svg {",
        """        if node.canvas {
            if let Some(ops) = canvases.get(drawn_canvas) {
                crate::canvas::replay(&mut pixmap, ops, node.x, node.y, node.width, node.height, engine);
            }
            drawn_canvas += 1;
        }

        if let Some(svg) = &node.svg {""",
    ),
])

print("canvas conectado")
