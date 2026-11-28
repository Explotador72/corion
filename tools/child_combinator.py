# The child combinator `>` is a combinator, not a descendant gap: `.field>label` has to
# match only a label whose parent is the field. The parser kept `>` glued to the token, so
# the selector matched nothing and every rule using it was dropped.
from pathlib import Path

path = Path("src/stylesheet.rs")
text = path.read_text(encoding="utf-8")

helper = '''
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

'''
if "fn selector_parts" not in text:
    text = text.replace("fn matches_rule_parts(", helper + "fn matches_rule_parts(", 1)

# every place that split a selector on whitespace
text = text.replace(
    """                        let parts: Vec<String> = selector[..marker]
                            .split_whitespace()
                            .map(|part| part.to_string())
                            .collect();""",
    """                        let parts = selector_parts(&selector[..marker]);""",
)
text = text.replace(
    """let parts: Vec<String> = selector.split_whitespace().map(|p| p.to_string()).collect();""",
    """let parts = selector_parts(selector);""",
)

# the matcher: a `>` part forces the immediate parent
old_match = """fn matches_rule_parts(parts: &[String], ancestors: &[NodeFacts], facts: &NodeFacts) -> bool {
    let Some(last) = parts.last() else {
        return false;
    };
    if !facts.matches(last) {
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
}"""
new_match = """fn matches_rule_parts(parts: &[String], ancestors: &[NodeFacts], facts: &NodeFacts) -> bool {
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
}"""
if old_match not in text:
    raise SystemExit("NO ENCONTRADO: el comparador")
text = text.replace(old_match, new_match, 1)
path.write_text(text, encoding="utf-8")
print("combinatorio hijo")
