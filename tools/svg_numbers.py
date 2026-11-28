# SVG writes numbers without separators when a sign divides them: `l40-14`, `c0-2 2-4 4-4`.
# The tokenizer split only on commas and spaces, so those paths lost points.
from pathlib import Path

path = Path("src/svg.rs")
text = path.read_text(encoding="utf-8")

scanner = '''
/// The numbers of a path token, where a sign is itself a separator: `40-14` is two.
fn scan_numbers(token: &str) -> Vec<String> {
    let mut numbers = Vec::new();
    let mut current = String::new();
    let mut seen_digit = false;
    let mut seen_dot = false;
    for character in token.chars() {
        match character {
            ',' | ' ' | '\\t' | '\\n' | '\\r' => {
                if !current.is_empty() {
                    numbers.push(std::mem::take(&mut current));
                }
                seen_digit = false;
                seen_dot = false;
            }
            '+' | '-' => {
                if !current.is_empty() && (seen_digit || seen_dot) {
                    numbers.push(std::mem::take(&mut current));
                }
                current.push(character);
                seen_digit = false;
                seen_dot = false;
            }
            '.' => {
                if seen_dot && !current.is_empty() {
                    numbers.push(std::mem::take(&mut current));
                }
                current.push(character);
                seen_dot = true;
            }
            other => {
                current.push(other);
                if other.is_ascii_digit() {
                    seen_digit = true;
                }
            }
        }
    }
    if !current.is_empty() {
        numbers.push(current);
    }
    numbers
}

'''
if "fn scan_numbers" not in text:
    text = text.replace("fn value(numbers: &[String], index: usize) -> Option<f32> {", scanner + "fn value(numbers: &[String], index: usize) -> Option<f32> {", 1)

old = """            numbers.extend(
                token
                    .split(|c: char| c == ',' || c.is_whitespace())
                    .filter(|part| !part.is_empty())
                    .map(|part| part.to_string()),
            );"""
count = text.count(old)
text = text.replace(old, "            numbers.extend(scan_numbers(&token));")
path.write_text(text, encoding="utf-8")
print(f"separador de numeros ({count} sitios)")
