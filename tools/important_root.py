# !important, the universal selector, html/body rules and the root style they set.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:60]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


style = Path("src/style.rs")
patch(style, [
    # `!important` is a priority, not part of the value: strip it so `display: none
    # !important` still reads as `none`.
    (
        """        let name = name.trim().to_ascii_lowercase();
        let value = resolve_vars(value.trim(), &style.vars);
        let value = value.as_str();""",
        """        let name = name.trim().to_ascii_lowercase();
        let resolved = resolve_vars(value.trim(), &style.vars);
        // `!important` is a priority marker, not part of the value.
        let value = resolved
            .trim_end()
            .trim_end_matches("!important")
            .trim_end_matches("!IMPORTANT")
            .trim_end();
        let value = value.trim();
        if name.starts_with("--") {
            continue;
        }""",
    ),
])

sheet = Path("src/stylesheet.rs")
patch(sheet, [
    # Universal selector and the document roots.
    (
        """        if let Some(pseudo) = pseudo {
            let ok = match pseudo {
                "first-child" => self.index == 0,""",
        """        if body == "*" {
            return true;
        }
        if let Some(pseudo) = pseudo {
            let ok = match pseudo {
                "first-child" => self.index == 0,""",
    ),
    # `html` and `body` both address the root of what the engine lays out.
    (
        """    fn matches(&self, part: &str) -> bool {
        let (body, pseudo) = match part.find(':') {""",
        """    fn matches(&self, part: &str) -> bool {
        if self.tag == "#root" && (part == "html" || part == "body" || part == ":root") {
            return true;
        }
        let (body, pseudo) = match part.find(':') {""",
    ),
])

layout = Path("src/layout.rs")
patch(layout, [
    # The root takes the sheet's html/body rules, and its font size is what children
    # inherit; without this every card used the engine's 13px default.
    (
        """    let mut ancestors: Vec<stylesheet::NodeFacts> = Vec::new();
    let root_style = Style::default();""",
        """    let mut ancestors: Vec<stylesheet::NodeFacts> = Vec::new();
    let root_facts = stylesheet::NodeFacts {
        tag: \"#root\".into(),
        class: String::new(),
        id: None,
        index: 0,
        siblings: 1,
        attrs: std::collections::HashMap::new(),
    };
    let root_style = sheet.style_for(&[], &root_facts);""",
    ),
])

print("parche aplicado")
