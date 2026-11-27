//! A live DOM: the arena the scripts mutate and the painter reads.
//!
//! Milestone 1 parsed markup into an immutable tree. A script needs the opposite:
//! create, append, select, set attributes and listen. This is that tree, keyed by
//! ids so JavaScript can hold an opaque handle instead of a borrow.

use std::collections::HashMap;

use crate::dom::{self, Node};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Element,
    Text,
}

#[derive(Debug, Clone)]
pub struct Element {
    pub kind: Kind,
    pub tag: String,
    pub attrs: HashMap<String, String>,
    pub text: String,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
}

impl Element {
    pub fn class_list(&self) -> Vec<&str> {
        self.attrs
            .get("class")
            .map(|value| value.split_whitespace().collect())
            .unwrap_or_default()
    }
}

pub fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[derive(Debug, Clone, Default)]
pub struct Document {
    nodes: Vec<Element>,
    /// Canvas operations, one list per canvas, in document order.
    pub canvas: Vec<Vec<crate::canvas::Op>>,
}

impl Document {
    pub fn new() -> Self {
        let mut document = Self { nodes: Vec::new(), canvas: Vec::new() };
        document.push(Element {
            kind: Kind::Element,
            tag: "#document".into(),
            attrs: HashMap::new(),
            text: String::new(),
            parent: None,
            children: Vec::new(),
        });
        document
    }

    /// Build a document from parsed markup: a body element holds the root nodes.
    pub fn from_markup(markup: &str) -> Result<Self, String> {
        let parsed = dom::parse(markup)?;
        let mut document = Self::new();
        let body = document.create("body");
        document.append(NodeId(0), body);
        for child in &parsed.children {
            document.append_parsed(body, child);
        }
        Ok(document)
    }

    pub fn body(&self) -> NodeId {
        NodeId(0)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn get(&self, id: NodeId) -> Option<&Element> {
        self.nodes.get(id.0)
    }

    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut Element> {
        self.nodes.get_mut(id.0)
    }

    fn push(&mut self, element: Element) -> NodeId {
        self.nodes.push(element);
        NodeId(self.nodes.len() - 1)
    }

    fn append_parsed(&mut self, parent: NodeId, node: &Node) -> NodeId {
        if node.tag == "#root" {
            for child in &node.children {
                self.append_parsed(parent, child);
            }
            return parent;
        }
        // A text node stays text: serialising it as a tag would lose the page.
        if node.tag == "#text" {
            let id = self.push(Element {
                kind: Kind::Text,
                tag: "#text".into(),
                attrs: std::collections::HashMap::new(),
                text: node.text.clone(),
                parent: None,
                children: Vec::new(),
            });
            self.append(parent, id);
            return id;
        }
        let element = Element {
            kind: Kind::Element,
            tag: node.tag.clone(),
            attrs: node.attrs.iter().cloned().collect(),
            text: node.text.trim().to_string(),
            parent: None,
            children: Vec::new(),
        };
        let id = self.push(element);
        self.append(parent, id);
        for child in &node.children {
            self.append_parsed(id, child);
        }
        id
    }

    pub fn create(&mut self, tag: &str) -> NodeId {
        self.push(Element {
            kind: Kind::Element,
            tag: tag.to_ascii_lowercase(),
            attrs: HashMap::new(),
            text: String::new(),
            parent: None,
            children: Vec::new(),
        })
    }

    pub fn append(&mut self, parent: NodeId, child: NodeId) {
        if parent == child || self.is_ancestor(child, parent) {
            return;
        }
        let old_parent = self.get(child).and_then(|element| element.parent);
        if let Some(old) = old_parent {
            if let Some(old_element) = self.get_mut(old) {
                old_element.children.retain(|id| *id != child);
            }
        }
        if let Some(element) = self.get_mut(child) {
            element.parent = Some(parent);
        }
        if let Some(element) = self.get_mut(parent) {
            element.children.push(child);
        }
    }

    fn is_ancestor(&self, candidate: NodeId, of: NodeId) -> bool {
        let mut current = Some(of);
        while let Some(id) = current {
            if id == candidate {
                return true;
            }
            current = self.get(id).and_then(|element| element.parent);
        }
        false
    }

    pub fn remove(&mut self, id: NodeId) {
        let parent = self.get(id).and_then(|element| element.parent);
        if let Some(parent) = parent {
            if let Some(parent_element) = self.get_mut(parent) {
                parent_element.children.retain(|child| *child != id);
            }
        }
        // Detached, not truncated: ids are handles JavaScript is holding.
        if let Some(element) = self.get_mut(id) {
            element.parent = None;
            element.children.clear();
        }
    }

    pub fn set_attr(&mut self, id: NodeId, name: &str, value: &str) {
        if let Some(element) = self.get_mut(id) {
            element.attrs.insert(name.to_ascii_lowercase(), value.to_string());
        }
    }

    pub fn attr(&self, id: NodeId, name: &str) -> Option<String> {
        self.get(id)
            .and_then(|element| element.attrs.get(&name.to_ascii_lowercase()).cloned())
    }

    pub fn class_add(&mut self, id: NodeId, class: &str) -> bool {
        let Some(element) = self.get_mut(id) else {
            return false;
        };
        if element.class_list().iter().any(|c| *c == class) {
            return false;
        }
        let mut classes: Vec<String> = element.class_list().iter().map(|c| c.to_string()).collect();
        classes.push(class.to_string());
        element.attrs.insert("class".into(), classes.join(" "));
        true
    }

    pub fn class_remove(&mut self, id: NodeId, class: &str) -> bool {
        let Some(element) = self.get_mut(id) else {
            return false;
        };
        let before: Vec<String> = element.class_list().iter().map(|c| c.to_string()).collect();
        let after: Vec<String> = before.iter().filter(|c| c.as_str() != class).cloned().collect();
        let changed = after.len() != before.len();
        if changed {
            element.attrs.insert("class".into(), after.join(" "));
        }
        changed
    }

    pub fn class_contains(&self, id: NodeId, class: &str) -> bool {
        self.get(id)
            .map(|element| element.class_list().iter().any(|c| *c == class))
            .unwrap_or(false)
    }

    pub fn set_style_property(&mut self, id: NodeId, name: &str, value: &str) {
        let existing = self.attr(id, "style").unwrap_or_default();
        let prefix = format!("{name}:");
        let mut declarations: Vec<String> = existing
            .split(';')
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .filter(|part| !part.starts_with(&prefix))
            .collect();
        if !value.trim().is_empty() {
            declarations.push(format!("{name}: {value}"));
        }
        self.set_attr(id, "style", &declarations.join("; "));
    }

    pub fn text_of(&self, id: NodeId) -> String {
        let mut out = String::new();
        self.collect_text(id, &mut out);
        out
    }

    fn collect_text(&self, id: NodeId, out: &mut String) {
        let Some(element) = self.get(id) else {
            return;
        };
        if element.kind == Kind::Text {
            out.push_str(&element.text);
            return;
        }
        if !element.text.is_empty() {
            out.push_str(&element.text);
        }
        for child in element.children.clone() {
            self.collect_text(child, out);
        }
    }

    /// Replace a node's children with the children of `markup`.
    pub fn set_inner_html(&mut self, id: NodeId, markup: &str) -> Result<(), String> {
        let parsed = dom::parse(markup)?;
        if let Some(element) = self.get_mut(id) {
            element.children.clear();
            element.text.clear();
        }
        for child in &parsed.children {
            self.append_parsed(id, child);
        }
        Ok(())
    }

    /// Does a node match a single compound selector?
    pub fn matches_selector(&self, id: NodeId, selector: &str) -> bool {
        let parts: Vec<&str> = selector.split_whitespace().collect();
        match parts.len() {
            0 => false,
            1 => self.matches(id, parts[0]),
            _ => {
                // Descendant: the last part on the node, the rest somewhere above.
                if !self.matches(id, parts[parts.len() - 1]) {
                    return false;
                }
                let mut remaining = parts.len() - 1;
                let mut current = self.get(id).and_then(|element| element.parent);
                while let Some(node) = current {
                    if remaining == 0 {
                        break;
                    }
                    if self.matches(node, parts[remaining - 1]) {
                        remaining -= 1;
                    }
                    current = self.get(node).and_then(|element| element.parent);
                }
                remaining == 0
            }
        }
    }

    /// The node itself as markup, closing tag included.
    pub fn outer_html(&self, id: NodeId) -> String {
        let mut out = String::new();
        self.serialize(id, &mut out);
        out
    }

    /// Parse html and append (or prepend) its children to a node.
    pub fn append_html(&mut self, id: NodeId, html: &str, prepend: bool) -> Result<(), String> {
        let parsed = dom::parse(html)?;
        let before: Vec<NodeId> = self
            .get(id)
            .map(|element| element.children.clone())
            .unwrap_or_default();
        for child in &parsed.children {
            self.append_parsed(id, child);
        }
        if prepend {
            // Move the old children behind the new ones.
            let after: Vec<NodeId> = self
                .get(id)
                .map(|element| element.children.clone())
                .unwrap_or_default();
            let new: Vec<NodeId> = after.iter().filter(|child| !before.contains(child)).cloned().collect();
            let mut ordered: Vec<NodeId> = new.clone();
            ordered.extend(before.iter().cloned());
            if let Some(element) = self.get_mut(id) {
                element.children = ordered;
            }
        }
        Ok(())
    }

    /// Insert html before or after a node, inside its parent.
    pub fn insert_sibling_html(&mut self, id: NodeId, html: &str, after: bool) -> Result<(), String> {
        let parsed = dom::parse(html)?;
        let Some(parent) = self.get(id).and_then(|element| element.parent) else {
            return Ok(());
        };
        let position = self
            .get(parent)
            .and_then(|element| element.children.iter().position(|child| *child == id))
            .unwrap_or(0);
        let mut inserted = Vec::new();
        let mut holder = NodeId(0);
        for child in &parsed.children {
            // Parse under a detached holder so the tree stays consistent.
            let node = self.create("span");
            self.append(NodeId(0), node);
            holder = node;
            self.append_parsed(holder, child);
            inserted.push(node);
        }
        let _ = holder;
        if let Some(element) = self.get_mut(parent) {
            let mut index = if after { position + 1 } else { position };
            for node in inserted {
                element.children.insert(index.min(element.children.len()), node);
                index += 1;
            }
        }
        Ok(())
    }

    /// Serialize a node's children back to markup (innerHTML, and the render input).
    pub fn inner_html(&self, id: NodeId) -> String {
        let Some(element) = self.get(id) else {
            return String::new();
        };
        let mut out = String::new();
        for child in element.children.clone() {
            self.serialize(child, &mut out);
        }
        out
    }

    /// The document as markup, body children only.
    pub fn to_markup(&self) -> String {
        self.inner_html(self.body())
    }

    fn serialize(&self, id: NodeId, out: &mut String) {
        let Some(element) = self.get(id) else {
            return;
        };
        if element.kind == Kind::Text {
            // Inside <style> or <script> the text is code, not markup.
            let raw = element
                .parent
                .and_then(|parent| self.get(parent))
                .map(|parent| {
                    let tag = parent.tag.to_ascii_lowercase();
                    tag == "style" || tag == "script" || tag == "textarea"
                })
                .unwrap_or(false);
            if raw {
                out.push_str(&element.text);
            } else {
                out.push_str(&escape(&element.text));
            }
            return;
        }
        out.push('<');
        out.push_str(&element.tag);
        let mut attrs: Vec<(&String, &String)> = element.attrs.iter().collect();
        attrs.sort_by(|a, b| a.0.cmp(b.0));
        for (name, value) in attrs {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            out.push_str(&escape(value));
            out.push('"');
        }
        out.push('>');
        if !element.text.is_empty() {
            let tag = element.tag.to_ascii_lowercase();
            if tag == "style" || tag == "script" || tag == "textarea" {
                out.push_str(&element.text);
            } else {
                out.push_str(&escape(&element.text));
            }
        }
        for child in element.children.clone() {
            self.serialize(child, out);
        }
        // Void elements have no closing tag.
        if !crate::dom::is_void(&element.tag) {
            out.push_str("</");
            out.push_str(&element.tag);
            out.push('>');
        }
    }

    /// The tiny selector subset: `tag`, `.class`, `#id` and space-separated descendants.
    pub fn query(&self, selector: &str) -> Option<NodeId> {
        self.query_all(selector).first().copied()
    }

    pub fn query_all(&self, selector: &str) -> Vec<NodeId> {
        let parts: Vec<&str> = selector.split_whitespace().collect();
        if parts.is_empty() {
            return Vec::new();
        }
        let mut current: Vec<NodeId> = vec![self.body()];
        for (index, part) in parts.iter().enumerate() {
            let mut next = Vec::new();
            for id in &current {
                self.descendants_matching(*id, part, index == 0, &mut next);
            }
            current = next;
            if current.is_empty() {
                break;
            }
        }
        current
    }

    /// Query inside a subtree instead of the whole document.
    pub fn query_scope(&self, scope: NodeId, selector: &str) -> Option<NodeId> {
        let parts: Vec<&str> = selector.split_whitespace().collect();
        if parts.is_empty() {
            return None;
        }
        let mut current = vec![scope];
        for (index, part) in parts.iter().enumerate() {
            let mut next = Vec::new();
            for id in &current {
                self.descendants_matching(*id, part, index == 0, &mut next);
            }
            current = next;
            if current.is_empty() {
                return None;
            }
        }
        current.first().copied()
    }

    /// Is `id` inside `ancestor` (or equal to it)?
    pub fn is_within(&self, id: NodeId, ancestor: NodeId) -> bool {
        let mut current = Some(id);
        while let Some(node) = current {
            if node == ancestor {
                return true;
            }
            current = self.get(node).and_then(|element| element.parent);
        }
        false
    }

    fn descendants_matching(&self, id: NodeId, part: &str, include_self: bool, out: &mut Vec<NodeId>) {
        if include_self && self.matches(id, part) {
            out.push(id);
        }
        let Some(element) = self.get(id) else {
            return;
        };
        for child in element.children.clone() {
            if self.matches(child, part) {
                out.push(child);
            }
            self.descendants_matching(child, part, false, out);
        }
    }

    fn matches(&self, id: NodeId, part: &str) -> bool {
        let Some(element) = self.get(id) else {
            return false;
        };
        if element.kind != Kind::Element {
            return false;
        }

        // [attr], [attr=value], [attr="value"] on top of the tag/class/id part.
        let (base, conditions) = split_attributes(part);
        for (name, expected) in conditions {
            let actual = element.attrs.get(&name);
            match expected {
                None => {
                    if actual.is_none() {
                        return false;
                    }
                }
                Some(expected) => {
                    if actual.map(|value| value.as_str()) != Some(expected.as_str()) {
                        return false;
                    }
                }
            }
        }

        let base = base.trim();
        if !base.is_empty() {
            let mut tag = String::new();
            let mut classes: Vec<String> = Vec::new();
            let mut id: Option<String> = None;
            // Walk the selector: `tag`, `.class` and `#id` in any order.
            let mut buffer = String::new();
            let mut marker = '\0';
            for character in base.chars() {
                if character == '.' || character == '#' {
                    match marker {
                        '\0' => tag = buffer.clone(),
                        '.' => classes.push(buffer.clone()),
                        '#' => id = Some(buffer.clone()),
                        _ => {}
                    }
                    buffer.clear();
                    marker = character;
                } else {
                    buffer.push(character);
                }
            }
            match marker {
                '\0' => tag = buffer.clone(),
                '.' => classes.push(buffer.clone()),
                '#' => id = Some(buffer.clone()),
                _ => {}
            }

            if !tag.is_empty() && element.tag != tag.to_ascii_lowercase() {
                return false;
            }
            if let Some(id) = id {
                if element.attrs.get("id").map(|value| value.as_str()) != Some(id.as_str()) {
                    return false;
                }
            }
            for class in classes {
                if !class.is_empty() && !element.class_list().iter().any(|c| *c == class) {
                    return false;
                }
            }
        }
        true
    }
}


/// Split div.a[data-x="1"] into (div.a, [(data-x, Some(1))]).
fn split_attributes(part: &str) -> (String, Vec<(String, Option<String>)>) {
    let mut base = String::new();
    let mut conditions = Vec::new();
    let mut chars = part.chars().peekable();
    while let Some(character) = chars.next() {
        if character != '[' {
            base.push(character);
            continue;
        }
        let mut inside = String::new();
        for next in chars.by_ref() {
            if next == ']' {
                break;
            }
            inside.push(next);
        }
        let inside = inside.trim();
        match inside.find('=') {
            Some(position) => {
                let name = inside[..position].trim().to_ascii_lowercase();
                let value = inside[position + 1..]
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
                conditions.push((name, Some(value)));
            }
            None => conditions.push((inside.to_ascii_lowercase(), None)),
        }
    }
    (base, conditions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_from_markup_and_selects() {
        let document = Document::from_markup(
            r#"<div class="widget-extension ext-demo"><div class="widget-body">hi</div></div>"#,
        )
        .unwrap();
        let card = document.query(".ext-demo").expect("card");
        assert!(document.query(".ext-demo .widget-body").is_some());
        assert_eq!(document.text_of(card), "hi");
    }

    #[test]
    fn inner_html_replaces_children_and_round_trips() {
        let mut document = Document::from_markup(r#"<div class="w">old</div>"#).unwrap();
        let card = document.query(".w").unwrap();
        document
            .set_inner_html(card, r#"<span>new</span><b>!</b>"#)
            .unwrap();
        assert_eq!(document.text_of(card), "new!");
        assert!(document.inner_html(card).contains("<span>new</span>"));
    }

    #[test]
    fn classes_and_attributes_round_trip() {
        let mut document = Document::from_markup(r#"<div class="a b"></div>"#).unwrap();
        let card = document.query(".a").unwrap();
        assert!(document.class_contains(card, "b"));
        assert!(document.class_add(card, "c"));
        assert!(!document.class_add(card, "c"));
        assert!(document.class_remove(card, "a"));
        assert!(!document.class_contains(card, "a"));
        document.set_attr(card, "data-state", "loaded");
        assert_eq!(document.attr(card, "data-state").as_deref(), Some("loaded"));
    }

    #[test]
    fn style_properties_merge() {
        let mut document = Document::from_markup(r#"<div style="color: red"></div>"#).unwrap();
        let card = document.query("div").unwrap();
        document.set_style_property(card, "background-color", "#101020");
        let style = document.attr(card, "style").unwrap();
        assert!(style.contains("color: red"), "{style}");
        assert!(style.contains("background-color: #101020"), "{style}");
    }

    #[test]
    fn append_moves_instead_of_duplicating() {
        let mut document = Document::from_markup(r#"<div class="a"></div>"#).unwrap();
        let card = document.query(".a").unwrap();
        let other = document.create("span");
        document.append(card, other);
        document.append(card, other);
        assert_eq!(document.get(card).unwrap().children.len(), 1);
    }
}
