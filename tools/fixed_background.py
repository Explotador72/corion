# The page's vignettes sit on a body 5169px tall, but a `background-attachment: fixed`
# layer is painted in the viewport's space. This applies the three pieces together: the
# declared stop offsets, the farthest-corner radius and the fixed geometry.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:60]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# ── 1. a stop that declares no offset is marked, not forced ──────────────────
patch(Path("src/style.rs"), [
    (
        """        let offset = pieces
            .next()
            .map(|value| value.trim_end_matches('%').parse::<f32>().unwrap_or(0.0) / 100.0)
            .unwrap_or(0.0);""",
        """        // A stop that declares no offset is filled in later; NaN marks it.
        let offset = pieces
            .next()
            .and_then(|value| value.trim_end_matches('%').parse::<f32>().ok())
            .map(|percent| percent / 100.0)
            .unwrap_or(f32::NAN);""",
    ),
    (
        """    if let Some(first) = stops.first_mut() {
        first.0 = 0.0;
    }
    if let Some(last) = stops.last_mut() {
        last.0 = 1.0;
    }""",
        """    if let Some(first) = stops.first_mut() {
        if first.0.is_nan() {
            first.0 = 0.0;
        }
    }
    if let Some(last) = stops.last_mut() {
        if last.0.is_nan() {
            last.0 = 1.0;
        }
    }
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
    }""",
    ),
])

# ── 2 and 3. fixed geometry, farthest corner, declared centre ────────────────
patch(Path("src/style.rs"), [
    (
        "    pub radial_origin: (f32, f32),",
        "    pub radial_origin: (f32, f32),",
    ),
])

paint = Path("src/paint.rs")
text = paint.read_text(encoding="utf-8")
old = """                        let middle = tiny_skia::Point::from_xy(
                            node.x + node.width * centre.0,
                            node.y + node.height * centre.1,
                        );"""
new = """                        // A `fixed` background is painted in the viewport's space, not
                        // in the element's: the page's vignettes are declared over a body
                        // 5169px tall and the browser lays them out over the 900px frame.
                        let (space_width, space_height) = if style.attachment_fixed {
                            (crate::style::viewport_width(), crate::style::viewport_height())
                        } else {
                            (node.width, node.height)
                        };
                        let middle = tiny_skia::Point::from_xy(
                            node.x + space_width * centre.0,
                            node.y + space_height * centre.1,
                        );"""
if old in text:
    text = text.replace(old, new, 1)
    paint.write_text(text, encoding="utf-8")
    print("geometria fija en las capas")
else:
    print("NO ENCONTRADO: capa radial")

# the radius of that layer must use the same space
text = paint.read_text(encoding="utf-8")
old_radius = """                        // CSS sizes a circle by its farthest corner from the centre.
                        let cx = node.width * centre.0;
                        let cy = node.height * centre.1;"""
new_radius = """                        // CSS sizes a circle by its farthest corner from the centre.
                        let cx = space_width * centre.0;
                        let cy = space_height * centre.1;"""
if old_radius in text:
    text = text.replace(old_radius, new_radius, 1)
    paint.write_text(text, encoding="utf-8")
    print("radio en el mismo espacio")
else:
    print("NO ENCONTRADO: radio de la capa")
