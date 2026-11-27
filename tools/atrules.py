# At-rules must be skipped before the block end is measured: `@keyframes spin{to{...}}`
# has a nested brace, and cutting at the first `}` left the rest of the stylesheet
# misaligned, which is why whole rule groups after it were never seen.
from pathlib import Path

path = Path("src/stylesheet.rs")
text = path.read_text(encoding="utf-8")

old = """        while let Some(open) = rest.find('{') {
            let selector_text = &rest[..open];
            let Some(close) = rest[open..].find('}') else {
                sheet.unsupported.push(selector_text.trim().to_string());
                break;
            };"""
new = """        while let Some(open) = rest.find('{') {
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
            };"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: cabecera del bucle")
text = text.replace(old, new, 1)

# the old, dead at-rule block is now unreachable
old_dead = """            // At-rules (@media, @supports, @font-face, @keyframes) are skipped whole,
            // with their nested braces, instead of being read as broken rules.
            if selector_text.trim_start().starts_with('@') {
                let mut rest_chars = rest.chars();
                let mut depth = 0i32;
                while let Some(character) = rest_chars.next() {
                    match character {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth <= 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                continue;
            }

"""
if old_dead in text:
    text = text.replace(old_dead, "", 1)

path.write_text(text, encoding="utf-8")
print("at-rules saltadas correctamente")
