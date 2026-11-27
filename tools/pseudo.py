# ::before / ::after with content, as synthesized boxes.
from pathlib import Path

sheet = Path("src/stylesheet.rs")
text = sheet.read_text(encoding="utf-8")

# Pseudo rules live beside the normal ones.
text = text.replace(
    '''#[derive(Debug, Clone, Default)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,''',
    '''/// A `::before` / `::after` rule: a box that exists only because CSS says so.
#[derive(Debug, Clone)]
pub struct PseudoRule {
    pub parts: Vec<String>,
    pub style: Style,
    pub content: String,
    pub after: bool,
    pub order: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
    pub pseudos: Vec<PseudoRule>,''',
    1,
)

# Split a pseudo selector out before the normal path.
text = text.replace(
    '''                let mut unsupported_pseudo = false;''',
    '''                // `::before` / `::after` carry a `content` value and become boxes.
                if let Some(marker) = selector.find("::") {
                    let pseudo = selector[marker + 2..].trim().to_string();
                    let after = pseudo.starts_with("after");
                    if pseudo.starts_with("before") || after {
                        let parts: Vec<String> = selector[..marker]
                            .split_whitespace()
                            .map(|part| part.to_string())
                            .collect();
                        let content = content_of(declarations).unwrap_or_default();
                        let (mut rule_style, _unknown) = style::parse(declarations);
                        rule_style.display = style::Display::Inline;
                        sheet.pseudos.push(PseudoRule {
                            parts,
                            style: rule_style,
                            content,
                            after,
                            order: sheet.pseudos.len(),
                        });
                        continue;
                    }
                }

                let mut unsupported_pseudo = false;''',
    1,
)

# The content value, with quotes stripped.
text = text.replace(
    "fn collect_styles(node: &Node, css: &mut String) {",
    '''/// `content: "★"` or `content: ''`: the text a pseudo box carries.
fn content_of(declarations: &str) -> Option<String> {
    for declaration in declarations.split(';') {
        let (name, value) = declaration.split_once(':')?;
        if name.trim().eq_ignore_ascii_case("content") {
            let value = value.trim();
            let value = value.trim_matches('"').trim_matches('\\'');
            if value.eq_ignore_ascii_case("none") || value.is_empty() {
                return Some(String::new());
            }
            return Some(value.to_string());
        }
    }
    None
}

fn collect_styles(node: &Node, css: &mut String) {''',
    1,
)

# Matching entry point for the layout pass.
text = text.replace(
    '''    /// The style a node gets from the sheet, ancestors included for descendants.''',
    '''    /// Pseudo boxes a node generates, in order.
    pub fn pseudos_for(&self, ancestors: &[NodeFacts], facts: &NodeFacts) -> Vec<PseudoRule> {
        let mut matched: Vec<PseudoRule> = self
            .pseudos
            .iter()
            .filter(|rule| {
                let mut rule_as = Rule {
                    parts: rule.parts.clone(),
                    style: rule.style.clone(),
                    order: rule.order,
                };
                rule_as.parts = rule.parts.clone();
                let _ = &mut rule_as;
                matches_rule_parts(&rule.parts, ancestors, facts)
            })
            .cloned()
            .collect();
        matched.sort_by_key(|rule| rule.order);
        matched
    }

    /// The style a node gets from the sheet, ancestors included for descendants.''',
    1,
)

# Factor the matcher so pseudo rules can use it.
text = text.replace(
    '''fn matches_rule(rule: &Rule, ancestors: &[NodeFacts], facts: &NodeFacts) -> bool {
    let Some(last) = rule.parts.last() else {
        return false;
    };''',
    '''fn matches_rule(rule: &Rule, ancestors: &[NodeFacts], facts: &NodeFacts) -> bool {
    matches_rule_parts(&rule.parts, ancestors, facts)
}

fn matches_rule_parts(parts: &[String], ancestors: &[NodeFacts], facts: &NodeFacts) -> bool {
    let Some(last) = parts.last() else {
        return false;
    };''',
    1,
)
text = text.replace(
    '''    if !facts.matches(last) {
        return false;
    }
    let mut remaining = rule.parts.len() - 1;
    for ancestor in ancestors.iter().rev() {
        if remaining == 0 {
            break;
        }
        if ancestor.matches(&rule.parts[remaining - 1]) {
            remaining -= 1;
        }
    }
    remaining == 0
}''',
    '''    if !facts.matches(last) {
        return false;
    }
    let mut remaining = parts.len() - 1;
    for ancestor in ancestors.iter().rev() {
        if remaining == 0 {
            break;
        }
        if ancestor.matches(&parts[remaining - 1]) {
            remaining -= 1;
        }
    }
    remaining == 0
}''',
    1,
)

sheet.write_text(text, encoding="utf-8")

layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
source = source.replace(
    '''    let taffy_style = to_taffy(&effective);
    let id = if children.is_empty() {''',
    '''    // Pseudo boxes: a `::before` goes first, a `::after` last.
    for pseudo in sheet.pseudos_for(ancestors, &facts) {
        let box_id = build_pseudo(tree, styles, texts, &pseudo.style, &pseudo.content);
        if pseudo.after {
            children.push(box_id);
        } else {
            children.insert(0, box_id);
        }
    }

    let taffy_style = to_taffy(&effective);
    let id = if children.is_empty() {''',
    1,
)
source += '''

/// A generated box: no DOM node, only a style and optional text.
fn build_pseudo(
    tree: &mut TaffyTree<()>,
    styles: &mut HashMap<NodeId, Style>,
    texts: &mut HashMap<NodeId, TextBox>,
    style: &Style,
    content: &str,
) -> NodeId {
    let id = tree
        .new_leaf(to_taffy(style))
        .expect("pseudo leaf");
    styles.insert(id, style.clone());
    if !content.is_empty() {
        texts.insert(
            id,
            TextBox {
                text: content.to_string(),
                style: style.text_style(),
                padding: style.padding,
                border: style.border,
            },
        );
    }
    id
}
'''
layout.write_text(source, encoding="utf-8")
print("pseudo-elementos en curso")
