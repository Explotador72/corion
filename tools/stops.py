# A colour without an offset spreads between its neighbours; without this the last stop
# of `linear-gradient(160deg, a, b 55%, a)` landed on 55% and the card showed a band.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """    if stops.is_empty() {
        None
    } else {
        Some(stops)
    }
}"""
new = """    if stops.is_empty() {
        return None;
    }
    // Fill the offsets a colour does not declare: first at 0, last at 1, the rest
    // spread evenly between their neighbours.
    if let Some(first) = stops.first_mut() {
        first.0 = 0.0;
    }
    if let Some(last) = stops.last_mut() {
        last.0 = 1.0;
    }
    let mut index = 1;
    while index < stops.len() {
        if stops[index].0 <= stops[index - 1].0 && index + 1 < stops.len() {
            // Look for the next declared offset and spread the gap.
            let mut end = index + 1;
            while end < stops.len() && stops[end].0 <= stops[index - 1].0 {
                end += 1;
            }
            let span = end - index + 1;
            for step in 0..(end - index) {
                let fraction = (step + 1) as f32 / span as f32;
                stops[index + step].0 =
                    stops[index - 1].0 + (1.0 - stops[index - 1].0) * fraction;
            }
            index = end;
        } else {
            index += 1;
        }
    }
    Some(stops)
}"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: cierre de gradient_stops")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("paradas interpoladas")
