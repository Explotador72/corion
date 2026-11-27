//! Style sheets: `<style>` blocks and the rules inside them.
//!
//! The selector subset matches the DOM subset: tag, `.class`, `#id` and
//! space-separated descendants. Specificity is counted the way a reader expects
//! (id beats class beats tag), inline always wins, and unsupported selectors are
//! reported instead of silently ignored.

use std::collections::HashSet;

use crate::dom::Node;
use crate::style::{self, Style};

/// The parts of an element a selector can look at, copied so ancestors do not
/// have to be borrowed for the whole recursion.
#[derive(Debug, Clone, Default)]
pub struct NodeFacts {
    pub tag: String,
    pub class: String,
    pub id: Option<String>,
}

impl NodeFacts {
    pub fn from_node(node: &Node) -> Self {
        Self {
            tag: node.tag.to_ascii_lowercase(),
            class: node.attr("class").unwrap_or("").to_string(),
            id: node.attr("id").map(|value| value.to_string()),
        }
    }

    fn matches(&self, part: &str) -> bool {
        if let Some(class) = part.strip_prefix('.') {
            return self.class.split_whitespace().any(|c| c == class);
        }
        if let Some(name) = part.strip_prefix('#') {
            return self.id.as_deref() == Some(name);
        }
        self.tag == part.to_ascii_lowercase()
    }
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub parts: Vec<String>,
    pub style: Style,
    pub order: usize,
}

impl Rule {
    fn specificity(&self) -> usize {
        self.parts
            .iter()
            .map(|part| {
                if part.starts_with('#') {
                    3
                } else if part.starts_with('.') {
                    2
                } else {
                    1
                }
            })
            .sum()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
    /// Selectors and declarations that cannot be applied, kept so the caller can
    /// say what it ignored.
    pub unsupported: Vec<String>,
}

impl Stylesheet {
    /// Collect every `<style>` element's text from a parsed document.
    pub fn from_document(node: &Node) -> Self {
        let mut css = String::new();
        collect_styles(node, &mut css);
        Self::parse(&css)
    }

    pub fn parse(css: &str) -> Self {
        let mut sheet = Stylesheet::default();
        let mut rest = css;

        while let Some(open) = rest.find('{') {
            let selector_text = &rest[..open];
            let Some(close) = rest[open..].find('}') else {
                sheet.unsupported.push(selector_text.trim().to_string());
                break;
            };
            let declarations = &rest[open + 1..open + close];
            rest = &rest[open + close + 1..];

            for selector in selector_text.split(',') {
                let selector = selector.trim();
                if selector.is_empty() {
                    continue;
                }
                let parts: Vec<String> = selector.split_whitespace().map(|p| p.to_string()).collect();
                if parts
                    .iter()
                    .any(|part| part.contains(':') || part.contains('>') || part.contains('['))
                {
                    sheet.unsupported.push(selector.to_string());
                    continue;
                }
                let (rule_style, unknown) = style::parse(declarations);
                for name in unknown {
                    sheet.unsupported.push(format!("{selector}: {name}"));
                }
                sheet.rules.push(Rule {
                    parts,
                    style: rule_style,
                    order: sheet.rules.len(),
                });
            }
        }

        sheet
    }

    /// The style a node gets from the sheet, ancestors included for descendants.
    pub fn style_for(&self, ancestors: &[NodeFacts], node: &Node) -> Style {
        let facts = NodeFacts::from_node(node);
        let mut matched: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|rule| matches_rule(rule, ancestors, &facts))
            .collect();
        matched.sort_by_key(|rule| (rule.specificity(), rule.order));

        let mut style = Style::default();
        for rule in matched {
            style.overlay(&rule.style);
        }
        style
    }
}

fn matches_rule(rule: &Rule, ancestors: &[NodeFacts], facts: &NodeFacts) -> bool {
    let Some(last) = rule.parts.last() else {
        return false;
    };
    if !facts.matches(last) {
        return false;
    }
    let mut remaining = rule.parts.len() - 1;
    if remaining == 0 {
        return true;
    }
    for ancestor in ancestors.iter().rev() {
        if remaining == 0 {
            break;
        }
        if ancestor.matches(&rule.parts[remaining - 1]) {
            remaining -= 1;
        }
    }
    remaining == 0
}

fn collect_styles(node: &Node, css: &mut String) {
    if node.tag.eq_ignore_ascii_case("style") {
        css.push_str(&node.text);
        for child in &node.children {
            css.push_str(&child.text);
        }
        return;
    }
    for child in &node.children {
        collect_styles(child, css);
    }
}

/// Tags that carry no layout, so they are skipped when building boxes.
pub fn is_layout_invisible(tag: &str) -> bool {
    let hidden: HashSet<&str> = ["style", "script", "head", "title", "meta", "link"]
        .into_iter()
        .collect();
    hidden.contains(tag.to_ascii_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::parse;

    #[test]
    fn parses_rules_and_reports_unsupported_selectors() {
        let sheet = Stylesheet::parse(
            ".card { background-color: #101020; }
             .card[data-x] { color: red; }
             div > span { color: blue; }",
        );
        assert_eq!(sheet.rules.len(), 1);
        assert_eq!(sheet.rules[0].parts, vec![".card".to_string()]);
        assert_eq!(sheet.unsupported.len(), 2);
    }

    #[test]
    fn a_descendant_selector_needs_the_ancestor() {
        let document = parse(r#"<div class="card"><span class="v">1</span></div>"#).unwrap();
        let sheet = Stylesheet::parse(".card .v { color: #ff0000; }");
        let card = &document.children[0];
        let span = &card.children[0];
        let ancestors = [NodeFacts::from_node(card)];
        let style = sheet.style_for(&ancestors, span);
        assert!(style.has_color);
        assert_eq!(style.color, tiny_skia::Color::from_rgba8(255, 0, 0, 255));
    }

    #[test]
    fn a_bare_span_does_not_match_the_descendant_rule() {
        let document = parse(r#"<span class="v">1</span>"#).unwrap();
        let sheet = Stylesheet::parse(".card .v { color: #ff0000; }");
        let span = &document.children[0];
        let style = sheet.style_for(&[], span);
        assert!(!style.has_color);
    }
}
