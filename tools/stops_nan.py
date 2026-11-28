# Offsets that were not written are marked NaN and filled afterwards; written offsets
# are never touched, which is what a colour range (`#d8c290 58% 62%`) needs.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """        if offsets.is_empty() {
            offsets.push(stops.last().map(|(offset, _)| *offset).unwrap_or(0.0));
        }
        for offset in offsets {
            stops.push((offset, colour));
        }"""
new = """        if offsets.is_empty() {
            // A colour with no offset written spreads into the space it finds.
            stops.push((f32::NAN, colour));
        } else {
            for offset in offsets {
                stops.push((offset, colour));
            }
        }"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: recogida")
text = text.replace(old, new, 1)

start = text.find("    if let Some(first) = stops.first_mut() {")
end = text.find("    Some(stops)\n}", start)
if start < 0 or end < 0:
    raise SystemExit("NO ENCONTRADO: relleno")

filler = """    // Fill only the offsets that were not written.
    if let Some(first) = stops.first_mut() {
        if first.0.is_nan() {
            first.0 = 0.0;
        }
    }
    if let Some(last) = stops.last_mut() {
        if last.0.is_nan() {
            last.0 = 1.0;
        }
    }
    let mut index = 1;
    while index < stops.len() {
        if stops[index].0.is_nan() {
            let previous = stops[index - 1].0;
            let mut end = index + 1;
            while end < stops.len() && stops[end].0.is_nan() {
                end += 1;
            }
            let next = if end < stops.len() { stops[end].0 } else { 1.0 };
            let span = (end - index + 1) as f32;
            for step in 0..(end - index) {
                let fraction = (step + 1) as f32 / span;
                stops[index + step].0 = previous + (next - previous) * fraction;
            }
            index = end;
        } else {
            index += 1;
        }
    }
"""
text = text[:start] + filler + text[end:]
path.write_text(text, encoding="utf-8")
print("desplazamientos escritos intactos")
