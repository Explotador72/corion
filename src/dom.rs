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

const VOID_ELEMENTS: [&str; 15] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param",
    "source", "track", "wbr", "keygen",
];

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
            // Declarations (<!doctype ...>) and comments are skipped whole.
            if bytes[i..].starts_with(&['<', '!', '-', '-']) {
                let mut cursor = i;
                while cursor + 3 < bytes.len() && !bytes[cursor..].starts_with(&['-', '-', '>']) {
                    cursor += 1;
                }
                i = (cursor + 3).min(bytes.len());
                continue;
            }
            if bytes[i..].starts_with(&['<', '!']) {
                i = find(&bytes, i, '>').map(|position| position + 1).unwrap_or(bytes.len());
                continue;
            }
            // Comments are skipped whole.
            if bytes[i..].starts_with(&['<', '!', '-', '-']) {
                let mut cursor = i;
                while cursor + 3 < bytes.len() && !bytes[cursor..].starts_with(&['-', '-', '>']) {
                    cursor += 1;
                }
                i = (cursor + 3).min(bytes.len());
                continue;
            }
            // Closing tag.
            if i + 1 < bytes.len() && bytes[i + 1] == '/' {
                let end = find(&bytes, i, '>').ok_or("unterminated closing tag")?;
                let name: String = bytes[i + 2..end].iter().collect();
                if is_void(name.trim()) {
                    i = end + 1;
                    continue;
                }
                let mut popped = stack.pop().ok_or("closing tag without open element")?;
                // Text that arrived before the first child stays in front of it.
                if !popped.text.is_empty() && !popped.children.is_empty() {
                    let text = std::mem::take(&mut popped.text);
                    popped.children.insert(
                        0,
                        Node {
                            tag: "#text".into(),
                            attrs: Vec::new(),
                            children: Vec::new(),
                            text,
                        },
                    );
                }
                if popped.tag != name.trim() {
                    return Err(format!("expected </{}>, found </{}>", popped.tag, name.trim()));
                }
                if popped.children.len() == 1 && popped.children[0].tag == "#text" {
                    popped.text = popped.children[0].text.clone();
                    popped.children.clear();
                }
                stack.last_mut().unwrap().children.push(popped);
                i = end + 1;
                continue;
            }
            // A `>` inside a quoted attribute is not the end of the tag.
            let end = tag_end(&bytes, i + 1).ok_or("unterminated tag")?;
            let raw: String = bytes[i + 1..end].iter().collect();
            // <path ... /> closes itself, exactly like a void element.
            let self_closing = raw.trim_end().ends_with('/');
            let raw = raw.trim_end().trim_end_matches('/').trim_end().to_string();
            let (tag, attrs) = parse_tag(&raw)?;
            // Void elements close themselves: <img src=...> is complete markup.
            if self_closing || VOID_ELEMENTS.contains(&tag.as_str()) {
                stack.last_mut().unwrap().children.push(Node {
                    tag,
                    attrs,
                    children: Vec::new(),
                    text: String::new(),
                });
            } else if tag.eq_ignore_ascii_case("script") || tag.eq_ignore_ascii_case("style") {
                // Raw text: a < inside JavaScript is not a tag.
                let closing: Vec<char> = format!("</{}", tag.to_ascii_lowercase()).chars().collect();
                let body = &bytes[end + 1..];
                let mut stop = body.len();
                let mut cursor = 0;
                while cursor + closing.len() <= body.len() {
                    let matches = closing
                        .iter()
                        .enumerate()
                        .all(|(offset, expected)| body[cursor + offset].to_ascii_lowercase() == *expected);
                    if matches {
                        stop = cursor;
                        break;
                    }
                    cursor += 1;
                }
                let text: String = body[..stop].iter().collect();
                stack.last_mut().unwrap().children.push(Node {
                    tag,
                    attrs,
                    children: Vec::new(),
                    text,
                });
                let after = end + 1 + stop;
                i = if after < bytes.len() {
                    find(&bytes, after, '>').map(|position| position + 1).unwrap_or(bytes.len())
                } else {
                    bytes.len()
                };
                continue;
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
            let clean = decode_entities(text.trim());
            // Mixed content: text between child elements becomes its own node, so a
            // paragraph with a <strong> in it keeps both halves.
            let parent = stack.last_mut().unwrap();
            if parent.children.is_empty() {
                parent.text.push_str(&clean);
            } else {
                parent.children.push(Node {
                    tag: "#text".into(),
                    attrs: Vec::new(),
                    children: Vec::new(),
                    text: clean,
                });
            }
        }
        i = end;
    }

    if stack.len() != 1 {
        let open: Vec<String> = stack.iter().skip(1).map(|node| node.tag.clone()).collect();
        return Err(format!("{} element(s) left open: {}", open.len(), open.join(", ")));
    }
    Ok(stack.pop().unwrap())
}


/// End of a tag, ignoring > inside quoted attribute values.
fn tag_end(chars: &[char], from: usize) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut index = from;
    while index < chars.len() {
        let character = chars[index];
        match quote {
            Some(open) if character == open => quote = None,
            Some(_) => {}
            None if character == '"' || character == '\'' => quote = Some(character),
            None if character == '>' => return Some(index),
            None => {}
        }
        index += 1;
    }
    None
}

fn find(chars: &[char], from: usize, needle: char) -> Option<usize> {
    chars[from..].iter().position(|c| *c == needle).map(|p| from + p)
}

/// The entities a page's text actually uses: `&quot;`, `&amp;`, numeric codes.
pub fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let entity_end = after.find(';').filter(|end| *end <= 10);
        let Some(end) = entity_end else {
            out.push('&');
            rest = &after[1..];
            continue;
        };
        let entity = &after[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            "mdash" | "ndash" => Some('-'),
            "hellip" => Some('.'),
            "middot" => Some('.'),
            "laquo" | "raquo" => Some('\''),
            other if other.starts_with("#x") || other.starts_with("#X") => {
                u32::from_str_radix(&other[2..], 16).ok().and_then(char::from_u32)
            }
            other if other.starts_with('#') => {
                other[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        match decoded {
            Some(character) => {
                out.push(character);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn parse_tag(raw: &str) -> Result<(String, Vec<(String, String)>), String> {    let raw = raw.trim();
    let mut parts = raw.splitn(2, char::is_whitespace);
    let tag = parts.next().unwrap_or("").to_string();
    if tag.is_empty() {
        return Err("empty tag".into());
    }

    let mut attrs = Vec::new();
    let Some(rest) = parts.next() else {
        return Ok((tag, attrs));
    };

    let chars: Vec<char> = rest.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        // Attribute name runs to whitespace or '='.
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '=' {
            i += 1;
        }
        let name: String = chars[start..i].iter().collect();
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() || chars[i] != '=' {
            // Boolean attribute: `disabled`, `hidden`, `checked`.
            if !name.is_empty() {
                attrs.push((name, String::new()));
            }
            continue;
        }
        i += 1; // '='
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            return Err("attribute without value".into());
        }
        let value = if chars[i] == '"' || chars[i] == '\'' {
            let quote = chars[i];
            i += 1;
            let start = i;
            while i < chars.len() && chars[i] != quote {
                i += 1;
            }
            if i >= chars.len() {
                return Err("unterminated attribute value".into());
            }
            let value: String = chars[start..i].iter().collect();
            i += 1;
            value
        } else {
            let start = i;
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
            chars[start..i].iter().collect()
        };
        if !name.is_empty() {
            attrs.push((name, value));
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
