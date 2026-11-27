//! A tab-sized parse of the markup CoreFrame actually emits.
//!
//! This is not an HTML5 parser on purpose: the dashboard generates the markup,
//! so the grammar is known. Anything outside it is an error the caller can see,
//! not a silent best-effort.

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
    pub text: String,
}

impl Node {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn style(&self) -> String {
        self.attr("style").unwrap_or("").to_string()
    }
}

const VOID_ELEMENTS: [&str; 8] = ["img", "br", "hr", "input", "meta", "link", "source", "area"];

/// Elements that never have a closing tag.
pub fn is_void(tag: &str) -> bool {
    VOID_ELEMENTS.contains(&tag.to_ascii_lowercase().as_str())
}

pub fn parse(input: &str) -> Result<Node, String> {
    let mut stack: Vec<Node> = vec![Node {
        tag: "#root".into(),
        attrs: Vec::new(),
        children: Vec::new(),
        text: String::new(),
    }];
    let bytes: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == '<' {
            // Closing tag.
            if i + 1 < bytes.len() && bytes[i + 1] == '/' {
                let end = find(&bytes, i, '>').ok_or("unterminated closing tag")?;
                let name: String = bytes[i + 2..end].iter().collect();
                if is_void(name.trim()) {
                    i = end + 1;
                    continue;
                }
                let popped = stack.pop().ok_or("closing tag without open element")?;
                if popped.tag != name.trim() {
                    return Err(format!("expected </{}>, found </{}>", popped.tag, name.trim()));
                }
                stack.last_mut().unwrap().children.push(popped);
                i = end + 1;
                continue;
            }
            let end = find(&bytes, i, '>').ok_or("unterminated tag")?;
            let raw: String = bytes[i + 1..end].iter().collect();
            // <img ... /> is the same element as <img ...>: drop the self-closing slash.
            let raw = raw.trim_end().trim_end_matches('/').trim_end().to_string();
            let (tag, attrs) = parse_tag(&raw)?;
            // Void elements close themselves: <img src=...> is complete markup.
            if VOID_ELEMENTS.contains(&tag.as_str()) {
                stack.last_mut().unwrap().children.push(Node {
                    tag,
                    attrs,
                    children: Vec::new(),
                    text: String::new(),
                });
            } else {
                stack.push(Node {
                    tag,
                    attrs,
                    children: Vec::new(),
                    text: String::new(),
                });
            }
            i = end + 1;
            continue;
        }

        // Text runs until the next tag.
        let end = bytes[i..]
            .iter()
            .position(|c| *c == '<')
            .map(|offset| i + offset)
            .unwrap_or(bytes.len());
        let text: String = bytes[i..end].iter().collect();
        if !text.trim().is_empty() {
            stack.last_mut().unwrap().text.push_str(text.trim());
        }
        i = end;
    }

    if stack.len() != 1 {
        return Err(format!("{} element(s) left open", stack.len() - 1));
    }
    Ok(stack.pop().unwrap())
}

fn find(chars: &[char], from: usize, needle: char) -> Option<usize> {
    chars[from..].iter().position(|c| *c == needle).map(|p| from + p)
}

fn parse_tag(raw: &str) -> Result<(String, Vec<(String, String)>), String> {
    let raw = raw.trim();
    let mut parts = raw.splitn(2, char::is_whitespace);
    let tag = parts.next().unwrap_or("").to_string();
    if tag.is_empty() {
        return Err("empty tag".into());
    }
    let mut attrs = Vec::new();
    if let Some(rest) = parts.next() {
        let mut rest = rest.trim();
        while !rest.is_empty() {
            let eq = rest.find('=').ok_or("attribute without =")?;
            let name = rest[..eq].trim().to_string();
            let after = rest[eq + 1..].trim_start();
            let quote = after.chars().next().ok_or("attribute without value")?;
            if quote != '"' && quote != '\'' {
                return Err("unquoted attribute value".into());
            }
            let close = after[1..].find(quote).ok_or("unterminated attribute value")?;
            let value = after[1..1 + close].to_string();
            attrs.push((name, value));
            rest = after[2 + close..].trim();
        }
    }
    Ok((tag, attrs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_elements_and_attributes() {
        let node = parse(r#"<div style="display:flex"><span class="a">hi</span></div>"#).unwrap();
        assert_eq!(node.tag, "#root");
        assert_eq!(node.children[0].tag, "div");
        assert_eq!(node.children[0].attr("style"), Some("display:flex"));
        assert_eq!(node.children[0].children[0].tag, "span");
        assert_eq!(node.children[0].children[0].text, "hi");
    }

    #[test]
    fn rejects_an_unclosed_element() {
        assert!(parse("<div><span></div>").is_err());
    }
}
