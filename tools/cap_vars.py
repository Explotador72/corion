# The first-letter style is re-applied on top of the element: that resolves var() and
# makes `3.4em` relative to the paragraph's own font size.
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
        """pub struct FirstLetterRule {
    pub parts: Vec<String>,
    pub style: Style,
}""",
        """pub struct FirstLetterRule {
    pub parts: Vec<String>,
    pub style: Style,
    pub declarations: String,
}""",
    ),
    (
        """                        sheet.first_letters.push(FirstLetterRule {
                            parts,
                            style: rule_style,
                        });""",
        """                        sheet.first_letters.push(FirstLetterRule {
                            parts,
                            style: rule_style,
                            declarations: declarations.to_string(),
                        });""",
    ),
    (
        """    pub fn first_letter_for(&self, ancestors: &[NodeFacts], facts: &NodeFacts) -> Option<Style> {
        let mut found: Option<&FirstLetterRule> = None;
        for rule in &self.first_letters {
            if matches_rule_parts(&rule.parts, ancestors, facts) {
                found = Some(rule);
            }
        }
        found.map(|rule| rule.style.clone())
    }""",
        """    pub fn first_letter_for(
        &self,
        ancestors: &[NodeFacts],
        facts: &NodeFacts,
        base: &Style,
    ) -> Option<Style> {
        let mut found: Option<&FirstLetterRule> = None;
        for rule in &self.first_letters {
            if matches_rule_parts(&rule.parts, ancestors, facts) {
                found = Some(rule);
            }
        }
        found.map(|rule| {
            // Applied over the element so inherited variables and em sizes resolve.
            let mut style = base.clone();
            crate::style::apply(&mut style, &rule.declarations);
            style
        })
    }""",
    ),
])

patch(Path("src/layout.rs"), [
    (
        """        if let Some(cap_rule) = sheet.first_letter_for(ancestors, &facts) {
            if let Some(first) = own_text.chars().next() {
                let mut cap_style = cap_rule;
                // `em` inside ::first-letter is relative to the element's own size.
                let base = if effective.font_size > 0.5 { effective.font_size } else { 16.0 };
                cap_style.font_size = (cap_style.font_size * base / 13.0).max(base);
                cap_style.line_height = (cap_style.font_size * 0.9).round();""",
        """        if let Some(cap_style) = sheet.first_letter_for(ancestors, &facts, &effective) {
            if let Some(first) = own_text.chars().next() {
                let mut cap_style = cap_style;
                cap_style.line_height = (cap_style.font_size * 0.85).round();""",
    ),
    (
        """            if first_letter_size > 0.0 {
                let mut indented = styles.get(&leaf).cloned().unwrap_or_default();
                indented.margin[3] = first_letter_size;
                indented.has_margin = true;
                styles.insert(leaf, indented);
            }""",
        """            if first_letter_size > 0.0 {
                let mut indented = styles.get(&leaf).cloned().unwrap_or_default();
                indented.margin[3] = first_letter_size;
                indented.has_margin = true;
                indented.margin_auto[3] = false;
                styles.insert(leaf, indented);
            }""",
    ),
])

print("capitular con color")
