# `em` has to resolve against the font size the element inherits, which is only known
# once the parent is computed: `font-size: 1.06em` was using the 13px default.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/stylesheet.rs"), [
    (
        """    pub fn style_for_with(
        &self,
        ancestors: &[NodeFacts],
        facts: &NodeFacts,
        inherited: &std::collections::HashMap<String, String>,
    ) -> Style {""",
        """    pub fn style_for_with(
        &self,
        ancestors: &[NodeFacts],
        facts: &NodeFacts,
        inherited: &std::collections::HashMap<String, String>,
    ) -> Style {
        self.style_for_inheriting(ancestors, facts, inherited, 0.0)
    }

    /// Same, with the font size the element inherits: `em` and percentages resolve
    /// against it, which is what the browser does.
    pub fn style_for_inheriting(
        &self,
        ancestors: &[NodeFacts],
        facts: &NodeFacts,
        inherited: &std::collections::HashMap<String, String>,
        base_font: f32,
    ) -> Style {""",
    ),
    (
        """        let mut style = Style::default();
        style.vars = inherited.clone();
        let mut applied = 0;""",
        """        let mut style = Style::default();
        style.vars = inherited.clone();
        if base_font > 0.5 {
            style.font_size = base_font;
        }
        let mut applied = 0;""",
    ),
])

patch(Path("src/layout.rs"), [
    (
        "    let mut effective = sheet.style_for_with(ancestors, &facts, &parent_style.vars);",
        "    let mut effective =\n        sheet.style_for_inheriting(ancestors, &facts, &parent_style.vars, parent_style.font_size);",
    ),
])

print("em contra el tamaño heredado")
