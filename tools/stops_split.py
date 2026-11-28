# Split the stops of a gradient with parenthesis awareness: rgba(255,255,255,.45) has
# commas inside, and naive splitting destroyed the stop.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """    let mut stops = Vec::new();
    for part in body.split(',') {"""
new = """    let mut stops = Vec::new();
    // Commas inside a function call belong to the colour, not to the stop list.
    let mut parts: Vec<String> = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for character in body.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth -= 1;
                current.push(character);
            }
            ',' if depth == 0 => parts.push(std::mem::take(&mut current)),
            _ => current.push(character),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current);
    }
    for part in parts.iter().map(|part| part.as_str()) {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: bucle de paradas")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("paradas con parentesis")
