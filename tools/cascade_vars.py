# Resolve custom properties at cascade time, with the inherited values present.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# 1) A rule keeps its declarations, so they can be re-applied with the inherited vars.
patch(Path("src/stylesheet.rs"), [
    (
        """pub struct Rule {
    pub parts: Vec<String>,
    pub style: Style,
    pub order: usize,
}""",
        """pub struct Rule {
    pub parts: Vec<String>,
    pub style: Style,
    pub order: usize,
    /// The text of the declarations, kept so variables resolve against inheritance.
    pub declarations: String,
}""",
    ),
    (
        """                sheet.rules.push(Rule {
                    parts,
                    style: rule_style,
                    order: sheet.rules.len(),
                });""",
        """                sheet.rules.push(Rule {
                    parts,
                    style: rule_style,
                    order: sheet.rules.len(),
                    declarations: declarations.to_string(),
                });""",
    ),
    (
        """    /// The style a node gets from the sheet, ancestors included for descendants.
    pub fn style_for(&self, ancestors: &[NodeFacts], facts: &NodeFacts) -> Style {""",
        """    /// The style a node gets from the sheet, with the inherited custom properties
    /// already in place: `var()` is resolved while the cascade runs, not before.
    pub fn style_for_with(
        &self,
        ancestors: &[NodeFacts],
        facts: &NodeFacts,
        inherited: &std::collections::HashMap<String, String>,
    ) -> Style {
        let mut matched: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|rule| matches_rule(rule, ancestors, facts))
            .collect();
        matched.sort_by_key(|rule| (rule.specificity(), rule.order));

        let mut style = Style::default();
        style.vars = inherited.clone();
        for rule in matched {
            crate::style::apply(&mut style, &rule.declarations);
        }
        style
    }

    /// The style a node gets from the sheet, ancestors included for descendants.
    pub fn style_for(&self, ancestors: &[NodeFacts], facts: &NodeFacts) -> Style {""",
    ),
])

# 2) The layout passes the parent's variables down and no longer overlays a separately
#    parsed stylesheet.
patch(Path("src/layout.rs"), [
    (
        "    let mut effective = sheet.style_for(ancestors, &facts);",
        "    let mut effective = sheet.style_for_with(ancestors, &facts, &parent_style.vars);",
    ),
    (
        "    effective.inherit_vars_from(parent_style);\n    effective.inherit_text_from(parent_style);",
        "    effective.inherit_vars_from(parent_style);\n    effective.inherit_text_from(parent_style);",
    ),
    (
        """    let root_style = sheet.style_for(&[], &root_facts);""",
        """    let root_style = sheet.style_for_with(&[], &root_facts, &std::collections::HashMap::new());""",
    ),
])

print("variables en cascada")
