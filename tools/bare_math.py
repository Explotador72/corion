# Bare arithmetic inside clamp/min/max: `clamp(15px, .55vw + 13px, 17px)` is legal CSS
# and the page's body font size is written that way.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """    let viewport = VIEWPORT.with(|cell| cell.get());
    if let Some(number) = value.strip_suffix("px") {"""
new = """    // `a + b`, `a - b`, `a * b`, `a / b` without a calc() wrapper.
    for operator in ['+', '-', '*', '/'] {
        if let Some(position) = value
            .char_indices()
            .skip(1)
            .find(|(_, character)| *character == operator)
            .map(|(index, _)| index)
        {
            let left = &value[..position];
            let right = &value[position + 1..];
            if let (Some(left), Some(right)) = (resolve_px(left, font_basis), resolve_px(right, font_basis)) {
                return Some(match operator {
                    '+' => left + right,
                    '-' => left - right,
                    '*' => left * right,
                    _ => {
                        if right.abs() < f32::EPSILON {
                            left
                        } else {
                            left / right
                        }
                    }
                });
            }
        }
    }

    let viewport = VIEWPORT.with(|cell| cell.get());
    if let Some(number) = value.strip_suffix("px") {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: inicio de unidades")
text = text.replace(old, new, 1)

path.write_text(text, encoding="utf-8")
print("aritmetica suelta")
