# ::first-letter: the drop cap of the lede, as a box at the start of its paragraph
# and a text indented beside it.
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
        "pub struct PseudoRule {",
        "pub struct FirstLetterRule {\n    pub parts: Vec<String>,\n    pub style: Style,\n}\n\npub struct PseudoRule {",
    ),
    (
        "pub struct Stylesheet {",
        "pub struct Stylesheet {\n    pub first_letters: Vec<FirstLetterRule>,",
    ),
    (
        "                    if pseudo.starts_with(\"before\") || after {",
        "                    if pseudo.starts_with(\"first-letter\") {\n                        let parts: Vec<String> = selector[..marker]\n                            .split_whitespace()\n                            .map(|part| part.to_string())\n                            .collect();\n                        let (rule_style, _unknown) = style::parse(declarations);\n                        sheet.first_letters.push(FirstLetterRule {\n                            parts,\n                            style: rule_style,\n                        });\n                        continue;\n                    }\n                    if pseudo.starts_with(\"before\") || after {",
    ),
])

# a way to ask for it
text = Path("src/stylesheet.rs").read_text(encoding="utf-8")
helper = '''
    /// The style of the first letter for an element, if a rule asks for one.
    pub fn first_letter_for(&self, ancestors: &[NodeFacts], facts: &NodeFacts) -> Option<Style> {
        let mut found: Option<&FirstLetterRule> = None;
        for rule in &self.first_letters {
            if matches_rule_parts(&rule.parts, ancestors, facts) {
                found = Some(rule);
            }
        }
        found.map(|rule| rule.style.clone())
    }
'''
if "fn first_letter_for" not in text:
    text = text.replace("    /// The style a node gets from the sheet, with the inherited custom properties", helper + "\n    /// The style a node gets from the sheet, with the inherited custom properties", 1)
    Path("src/stylesheet.rs").write_text(text, encoding="utf-8")

print("reglas ::first-letter")
