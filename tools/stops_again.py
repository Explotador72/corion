# The declared stop offset has to survive: `transparent 55%` was reading as 1.0, so the
# vignette's falloff stretched to the farthest corner instead of ending at 55% of it.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """        let offset = pieces
            .next()
            .map(|value| value.trim_end_matches('%').parse::<f32>().unwrap_or(0.0) / 100.0)
            .unwrap_or(0.0);"""
new = """        // A stop that declares no offset is filled in later; NaN marks it.
        let offset = pieces
            .next()
            .and_then(|value| value.trim_end_matches('%').parse::<f32>().ok())
            .map(|percent| percent / 100.0)
            .unwrap_or(f32::NAN);"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: desplazamiento de parada")
text = text.replace(old, new, 1)

old_fill = """    if let Some(first) = stops.first_mut() {
        first.0 = 0.0;
    }
    if let Some(last) = stops.last_mut() {
        last.0 = 1.0;
    }"""
new_fill = """    if let Some(first) = stops.first_mut() {
        if first.0.is_nan() {
            first.0 = 0.0;
        }
    }
    if let Some(last) = stops.last_mut() {
        if last.0.is_nan() {
            last.0 = 1.0;
        }
    }
    // Whatever still has no offset sits halfway between its neighbours.
    for index in 0..stops.len() {
        if stops[index].0.is_nan() {
            let before = stops[..index]
                .iter()
                .rev()
                .find(|(offset, _)| !offset.is_nan())
                .map(|(offset, _)| *offset)
                .unwrap_or(0.0);
            let after = stops[index + 1..]
                .iter()
                .find(|(offset, _)| !offset.is_nan())
                .map(|(offset, _)| *offset)
                .unwrap_or(1.0);
            stops[index].0 = (before + after) / 2.0;
        }
    }"""
if old_fill not in text:
    raise SystemExit("NO ENCONTRADO: relleno de paradas")
text = text.replace(old_fill, new_fill, 1)
path.write_text(text, encoding="utf-8")
print("paradas con su desplazamiento")
