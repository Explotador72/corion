//! Style sheets: `<style>` blocks and the rules inside them.
//!
//! The selector subset: tag, `.class`, `#id`, compounds (`div.card.loaded`),
//! space-separated descendants and `:first-child` / `:last-child`. Specificity is
//! counted the way a reader expects (id beats class beats tag), inline always
//! wins, and anything else is reported instead of silently ignored.

use std::collections::{HashMap, HashSet};

use crate::dom::Node;
use crate::style::{self, Style};

/// The parts of an element a selector can look at, copied so ancestors do not
/// have to be borrowed for the whole recursion.
#[derive(Debug, Clone, Default)]
pub struct NodeFacts {
    pub tag: String,
    pub class: String,
    pub id: Option<String>,
    /// Position among its element siblings, for `:first-child` and friends.
    pub index: usize,
    pub siblings: usize,
    pub attrs: HashMap<String, String>,
}

impl NodeFacts {
    pub fn from_node(node: &Node) -> Self {
        Self {
            tag: node.tag.to_ascii_lowercase(),
            class: node.attr("class").unwrap_or("").to_string(),
            id: node.attr("id").map(|value| value.to_string()),
            index: 0,
            siblings: 1,
            attrs: node.attrs.iter().cloned().collect(),
        }
    }

    /// Match `tag.a.b#id:pseudo`: every piece present must agree.
    fn matches(&self, part: &str) -> bool {
        // :root is a selector, not a pseudo-class: it addresses the document root,
        // and that is where every custom property in the app is declared.
        if self.tag == "#root" && (part == "html" || part == "body" || part == ":root") {
            return true;
        }
        let (body, pseudo) = match part.find(':') {
            Some(position) => (&part[..position], Some(&part[position + 1..])),
            None => (part, None),
        };

        if body == "*" {
            return true;
        }
        if let Some(pseudo) = pseudo {
            // :not(...) is a negation of the selector inside it: :not(pre)>code is the
            // chip rule, and without it the code chunks lost their box.
            if let Some(inner) = pseudo
                .strip_prefix("not(")
                .and_then(|rest| rest.strip_suffix(')'))
            {
                return !self.matches(inner.trim());
            }
            let ok = match pseudo {
                "first-child" => self.index == 0,
                "last-child" => self.index + 1 == self.siblings,
                "hover" => false,
                _ => false,
            };
            if !ok {
                return false;
            }
        }

        // Attribute conditions on top of tag/class/id: input[type="checkbox"].
        let mut body = body.to_string();
        while let Some(open) = body.find('[') {
            let Some(close) = body[open..].find(']').map(|offset| open + offset) else { break };
            let condition = body[open + 1..close].trim().to_string();
            body.replace_range(open..=close, "");
            match condition.split_once('=') {
                Some((name, value)) => {
                    let value = value.trim().trim_matches('"').trim_matches('\'').to_string();
                    if self.attrs.get(&name.trim().to_ascii_lowercase()) != Some(&value) {
                        return false;
                    }
                }
                None => {
                    if !self.attrs.contains_key(&condition.to_ascii_lowercase()) {
                        return false;
                    }
                }
            }
        }
        let body = body.as_str();

        if body.is_empty() {
            return true;
        }

        let mut rest = body;
        // A leading piece without a marker is the tag.
        if let Some(position) = rest.find(['.', '#']) {
            let tag = &rest[..position];
            if !tag.is_empty() && self.tag != tag.to_ascii_lowercase() {
                return false;
            }
            rest = &rest[position..];
        } else if !body.is_empty() {
            return self.tag == body.to_ascii_lowercase();
        }

        // Then `.class` and `#id` tokens.
        let mut token = String::new();
        let mut flush = |token: &mut String| -> bool {
            if token.is_empty() {
                return true;
            }
            let ok = if let Some(name) = token.strip_prefix('.') {
                self.class.split_whitespace().any(|c| c == name)
            } else if let Some(name) = token.strip_prefix('#') {
                self.id.as_deref() == Some(name)
            } else {
                false
            };
            token.clear();
            ok
        };

        for character in rest.chars() {
            if character == '.' || character == '#' {
                if !flush(&mut token) {
                    return false;
                }
                token.push(character);
            } else {
                token.push(character);
            }
        }
        flush(&mut token)
    }
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub parts: Vec<String>,
    pub style: Style,
    pub order: usize,
    /// The text of the declarations, kept so variables resolve against inheritance.
    pub declarations: String,
}

impl Rule {
    fn specificity(&self) -> usize {
        self.parts
            .iter()
            .map(|part| {
                part.matches('#').count() * 3
                    + part.matches('.').count() * 2
                    + usize::from(!part.starts_with(['.', '#']))
            })
            .sum()
    }
}

/// A `::before` / `::after` rule: a box that exists only because CSS says so.
#[derive(Debug, Clone)]
pub struct FirstLetterRule {
    pub parts: Vec<String>,
    pub style: Style,
    pub declarations: String,
}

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
    pub first_letters: Vec<FirstLetterRule>,
    pub rules: Vec<Rule>,
    pub pseudos: Vec<PseudoRule>,
    /// Selectors and declarations that cannot be applied, kept so the caller can
    /// say what it ignored.
    pub unsupported: Vec<String>,
}

const SUPPORTED_PSEUDOS: [&str; 4] = ["first-child", "last-child", "hover", "root"];

impl Stylesheet {
    /// Collect every `<style>` element's text from a parsed document.
    pub fn from_document(node: &Node) -> Self {
        let mut css = String::new();
        collect_styles(node, &mut css);
        Self::parse(&css)
    }

    pub fn parse(css: &str) -> Self {
        let mut sheet = Stylesheet::default();
        // Comments are removed first: one containing a brace would swallow the rules
        // that follow it.
        let cleaned = strip_comments(css);
        let mut rest = cleaned.as_str();

        while let Some(open) = rest.find('{') {
            let selector_text = &rest[..open];

            // An at-rule block is measured with its braces balanced, then skipped whole.
            if selector_text.trim_start().starts_with('@') {
                let mut depth = 0i32;
                let mut end = rest.len();
                for (offset, character) in rest[open..].char_indices() {
                    match character {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                end = open + offset + 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                rest = &rest[end.min(rest.len())..];
                continue;
            }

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
                // Attribute selectors and the child combinator are matched; the sibling
                // combinators are not, so those rules are set aside rather than applied
                // to the wrong element.
                if selector.contains('+') || selector.contains('~') {
                    sheet.unsupported.push(selector.to_string());
                    continue;
                }
                // `::before` / `::after` carry a `content` value and become boxes.
                if let Some(marker) = selector.find("::") {
                    let pseudo = selector[marker + 2..].trim().to_string();
                    let after = pseudo.starts_with("after");
                    if pseudo.starts_with("first-letter") {
                        let parts = selector_parts(&selector[..marker]);
                        let (rule_style, _unknown) = style::parse(declarations);
                        sheet.first_letters.push(FirstLetterRule {
                            parts,
                            style: rule_style,
                            declarations: declarations.to_string(),
                        });
                        continue;
                    }
                    if pseudo.starts_with("before") || after {
                        let parts = selector_parts(&selector[..marker]);
                        let content = content_of(declarations)
                .map(|text| crate::dom::decode_entities(&decode_css_escapes(&text)))
                .unwrap_or_default();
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

                let mut unsupported_pseudo = false;
                if let Some(position) = selector.find(':') {
                    let name = &selector[position + 1..];
                    let name = name.split_whitespace().next().unwrap_or(name);
                    // :not(...) is matched by the negation in NodeFacts::matches, so it
                    // is supported even though it is not in the list.
                    if !SUPPORTED_PSEUDOS.contains(&name) && !name.starts_with("not(") {
                        unsupported_pseudo = true;
                    }
                }
                if unsupported_pseudo {
                    sheet.unsupported.push(selector.to_string());
                    continue;
                }

                let parts = selector_parts(selector);
                let (rule_style, unknown) = style::parse(declarations);
                for name in unknown {
                    sheet.unsupported.push(format!("{selector}: {name}"));
                }
                sheet.rules.push(Rule {
                    parts,
                    style: rule_style,
                    order: sheet.rules.len(),
                    declarations: declarations.to_string(),
                });
            }
        }

        sheet
    }

    /// Pseudo boxes a node generates, in order.
    pub fn pseudos_for(&self, ancestors: &[NodeFacts], facts: &NodeFacts) -> Vec<PseudoRule> {
        let mut matched: Vec<PseudoRule> = self
            .pseudos
            .iter()
            .filter(|rule| {
                let mut rule_as = Rule {
                    parts: rule.parts.clone(),
                    style: rule.style.clone(),
                    order: rule.order,
                    declarations: rule.content.clone(),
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


    /// The style of the first letter for an element, if a rule asks for one.
    pub fn first_letter_for(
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
    }

    /// The style a node gets from the sheet, with the inherited custom properties
    /// already in place: `var()` is resolved while the cascade runs, not before.
    pub fn style_for_with(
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
    ) -> Style {
        let mut matched: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|rule| matches_rule(rule, ancestors, facts))
            .collect();
        matched.sort_by_key(|rule| (rule.specificity(), rule.order));

        let mut style = Style::default();
        style.vars = inherited.clone();
        if base_font > 0.5 {
            style.font_size = base_font;
        }
        for rule in matched {
            crate::style::apply(&mut style, &rule.declarations);
        }
        style
    }

    /// The style a node gets from the sheet, ancestors included for descendants.
    pub fn style_for(&self, ancestors: &[NodeFacts], facts: &NodeFacts) -> Style {
        let mut matched: Vec<&Rule> = self
            .rules
            .iter()
            .filter(|rule| matches_rule(rule, ancestors, facts))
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
    matches_rule_parts(&rule.parts, ancestors, facts)
}


/// A selector's parts, with `>` kept as its own part so the matcher can see the
/// difference between `a b` and `a>b`.
fn selector_parts(selector: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, parts: &mut Vec<String>| {
        if !current.is_empty() {
            parts.push(std::mem::take(current));
        }
    };
    for character in selector.chars() {
        match character {
            '>' => {
                flush(&mut current, &mut parts);
                parts.push(">".to_string());
            }
            other if other.is_whitespace() => {
                flush(&mut current, &mut parts);
            }
            other => current.push(other),
        }
    }
    flush(&mut current, &mut parts);
    parts
}

fn matches_rule_parts(parts: &[String], ancestors: &[NodeFacts], facts: &NodeFacts) -> bool {
    // The selector reads left to right, the walk goes up: `remaining` is how many parts
    // are still to be found above the element.
    let mut remaining = parts.len();
    if remaining == 0 || parts[remaining - 1] == ">" {
        return false;
    }
    if !facts.matches(&parts[remaining - 1]) {
        return false;
    }
    remaining -= 1;
    let mut index = ancestors.len();
    while remaining > 0 {
        let part = &parts[remaining - 1];
        let adjacent = part == ">";
        let name = if adjacent {
            if remaining < 2 {
                return false;
            }
            remaining -= 1;
            &parts[remaining - 1]
        } else {
            part
        };
        let mut found = false;
        while index > 0 {
            index -= 1;
            if ancestors[index].matches(name) {
                found = true;
                break;
            }
            // `a>b` only looks at the parent; a space may climb.
            if adjacent {
                break;
            }
        }
        if !found {
            return false;
        }
        remaining -= 1;
    }
    remaining == 0
}

/// `content: "★"` or `content: ''`: the text a pseudo box carries.

/// CSS escapes: `\201C` (hex), `\"`, `\\`. A stylesheet writes its quote marks that
/// way, and painting them raw puts backslashes on the page.
fn decode_css_escapes(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '\\' {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        index += 1;
        if index >= chars.len() {
            break;
        }
        let mut hex = String::new();
        while index < chars.len() && hex.len() < 6 && chars[index].is_ascii_hexdigit() {
            hex.push(chars[index]);
            index += 1;
        }
        if hex.is_empty() {
            out.push(chars[index]);
            index += 1;
        } else if let Some(character) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
            out.push(character);
        }
    }
    out
}

fn content_of(declarations: &str) -> Option<String> {
    for declaration in declarations.split(';') {
        let (name, value) = declaration.split_once(':')?;
        if name.trim().eq_ignore_ascii_case("content") {
            let value = value.trim();
            let value = value.trim_matches('"').trim_matches('\'');
            if value.eq_ignore_ascii_case("none") || value.is_empty() {
                return Some(String::new());
            }
            return Some(value.to_string());
        }
    }
    None
}


/// Remove /* ... */ blocks, which a stylesheet puts anywhere, including inside a
/// declaration or a selector.
fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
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
    // A `<template>` is inert: a script clones its content, it is never laid out where
    // it sits. Rendering it put a phantom crew list inside the page.
    let hidden: HashSet<&str> = ["style", "script", "head", "title", "meta", "link", "template"]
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
             div > span { color: blue; }
             .card:nth-child(2) { color: green; }",
        );
        // The plain rule and the attribute one are kept; the child combinator and the
        // unknown pseudo-class are reported instead of being misread.
        assert!(sheet.rules.len() >= 2, "kept: {}", sheet.rules.len());
        assert_eq!(sheet.rules[0].parts, vec![".card".to_string()]);
        assert!(sheet
            .rules
            .iter()
            .any(|rule| rule.parts == vec![".card[data-x]".to_string()]));
        assert!(sheet
            .unsupported
            .iter()
            .any(|selector| selector.contains('>')));
    }

    #[test]
    fn a_descendant_selector_needs_the_ancestor() {
        let document = parse(r#"<div class="card"><span class="v">1</span></div>"#).unwrap();
        let sheet = Stylesheet::parse(".card .v { color: #ff0000; }");
        let card = &document.children[0];
        let span = &card.children[0];
        let ancestors = [NodeFacts::from_node(card)];
        let style = sheet.style_for(&ancestors, &NodeFacts::from_node(span));
        assert!(style.has_color);
        assert_eq!(style.color, tiny_skia::Color::from_rgba8(255, 0, 0, 255));
    }

    #[test]
    fn a_bare_span_does_not_match_the_descendant_rule() {
        let document = parse(r#"<span class="v">1</span>"#).unwrap();
        let sheet = Stylesheet::parse(".card .v { color: #ff0000; }");
        let span = &document.children[0];
        let style = sheet.style_for(&[], &NodeFacts::from_node(span));
        assert!(!style.has_color);
    }

    #[test]
    fn compounds_need_every_piece() {
        let document = parse(r#"<div class="card clicked" id="main"></div>"#).unwrap();
        let sheet = Stylesheet::parse(
            "div.card { color: #ff0000; }
             .card.loaded { color: #00ff00; }
             #main.card { background-color: #0000ff; }",
        );
        let card = &document.children[0];
        let style = sheet.style_for(&[], &NodeFacts::from_node(card));
        assert_eq!(style.color, tiny_skia::Color::from_rgba8(255, 0, 0, 255));
        assert_eq!(style.background, tiny_skia::Color::from_rgba8(0, 0, 255, 255));
    }

    #[test]
    fn first_child_only_matches_the_first() {
        let sheet = Stylesheet::parse("li:first-child { color: #ff0000; }");
        let mut facts = NodeFacts::from_node(&parse("<li></li>").unwrap().children[0].clone());
        facts.siblings = 3;
        facts.index = 0;
        assert!(sheet.style_for(&[], &facts).has_color);
        facts.index = 1;
        assert!(!sheet.style_for(&[], &facts).has_color);
    }
}
