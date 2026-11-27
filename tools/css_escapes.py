# Decode CSS escapes in `content` values: "\201C" is a quote, not four characters.
from pathlib import Path

path = Path("src/stylesheet.rs")
text = path.read_text(encoding="utf-8")

old = """            let content = content_of(declarations)
                .map(|text| crate::dom::decode_entities(&text))
                .unwrap_or_default();"""
new = """            let content = content_of(declarations)
                .map(|text| crate::dom::decode_entities(&decode_css_escapes(&text)))
                .unwrap_or_default();"""
if old not in text:
    print("NO ENCONTRADO: bloque de content")
else:
    text = text.replace(old, new, 1)

helper = r'''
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
'''
if "fn decode_css_escapes" not in text:
    text = text.replace("fn content_of(", helper + "\nfn content_of(", 1)

path.write_text(text, encoding="utf-8")
print("escapes decodificados")
