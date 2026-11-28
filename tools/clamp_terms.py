# Inside clamp()/min()/max() the terms may be bare arithmetic (`0.55vw + 13px`), which
# resolve_px alone does not evaluate: the body font size fell back to the clamp minimum.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """            let parts: Vec<Option<f32>> = inner
                .split(',')
                .map(|part| resolve_px(part, font_basis))
                .collect();"""
new = """            let parts: Vec<Option<f32>> = inner
                .split(',')
                .map(|part| resolve_px(part, font_basis).or_else(|| sum_terms(part, font_basis)))
                .collect();"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: terminos del clamp")
text = text.replace(old, new, 1)

helper = '''
/// `a + b` or `a - b` between two lengths, which CSS allows inside clamp() and
/// friends without the calc() wrapper.
fn sum_terms(value: &str, font_basis: f32) -> Option<f32> {
    let value = value.trim();
    for operator in ['+', '-'] {
        for (index, character) in value.char_indices().skip(1) {
            if character != operator {
                continue;
            }
            let left = resolve_px(&value[..index], font_basis)?;
            let right = resolve_px(&value[index + 1..], font_basis)?;
            return Some(if operator == '+' { left + right } else { left - right });
        }
    }
    None
}

'''
if "fn sum_terms" not in text:
    text = text.replace("fn px_or(", helper + "fn px_or(", 1)

path.write_text(text, encoding="utf-8")
print("clamp con suma de terminos")
