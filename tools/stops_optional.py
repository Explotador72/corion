# A stop keeps whether its offset was written: `#d8c290 58% 62%` is a range with two
# explicit offsets, not a gap to spread.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

# 1) collect offsets as Option<f32>
old_collect = """        let mut offsets: Vec<f32> = pieces
            .iter()
            .skip(1)
            .filter_map(|piece| {
                if let Some(px) = piece.strip_suffix("px") {
                    px.trim().parse::<f32>().ok()
                } else if let Some(percent) = piece.strip_suffix('%') {
                    percent.trim().parse::<f32>().ok().map(|value| value / 100.0)
                } else {
                    None
                }
            })
            .collect();
        if offsets.is_empty() {
            offsets.push(stops.last().map(|(offset, _)| *offset).unwrap_or(0.0));
        }
        for offset in offsets {
            stops.push((offset, colour));
        }"""
new_collect = """        let mut offsets: Vec<Option<f32>> = pieces
            .iter()
            .skip(1)
            .filter_map(|piece| {
                if piece.ends_with("px") || piece.ends_with('%') {
                    Some(if let Some(px) = piece.strip_suffix("px") {
                        px.trim().parse::<f32>().ok()
                    } else {
                        piece
                            .strip_suffix('%')
                            .and_then(|percent| percent.trim().parse::<f32>().ok())
                            .map(|value| value / 100.0)
                    })
                } else {
                    None
                }
            })
            .collect();
        if offsets.is_empty() {
            // No offset written: it takes the space it finds.
            stops.push((None, colour));
        } else {
            for offset in offsets.drain(..) {
                stops.push((offset, colour));
            }
        }"""
if old_collect not in text:
    print("NO ENCONTRADO: recogida de desplazamientos")

text = text.replace(old_collect, new_collect, 1)
path.write_text(text, encoding="utf-8")
print("desplazamientos opcionales")
