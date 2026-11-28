# The three pieces of the body's background together, in one change:
#   1. a declared stop offset survives (`transparent 55%`),
#   2. `background-attachment: fixed` is read,
#   3. a fixed layer is laid out in the viewport (1440x900), not in the 5138px body.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:60]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/style.rs"), [
    # 1. the offset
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
    # 2. the attachment
    (
        "    pub stripes: Option<(f32, Vec<(f32, tiny_skia::Color)>, bool)>,",
        "    pub stripes: Option<(f32, Vec<(f32, tiny_skia::Color)>, bool)>,\n    /// `background-attachment: fixed`: laid out in the viewport, not in the box.\n    pub attachment_fixed: bool,",
    ),
    (
        "            stripes: None,",
        "            stripes: None,\n            attachment_fixed: false,",
    ),
    (
        '''            "background-color" | "background" => {''',
        '''            "background-attachment" => {
                style.attachment_fixed = value.trim().eq_ignore_ascii_case("fixed");
            }
            "background-color" | "background" => {
                if value.split_whitespace().any(|word| word == "fixed") {
                    style.attachment_fixed = true;
                }''',
    ),
    # the viewport helpers
    (
        "/// The root font size:",
        """/// The frame a fixed background is painted against.
pub fn viewport_width() -> f32 {
    VIEWPORT.with(|cell| cell.get()).0.max(1.0)
}

pub fn viewport_height() -> f32 {
    VIEWPORT.with(|cell| cell.get()).1.max(1.0)
}

/// The root font size:""",
    ),
])

# 3. the fixed geometry in the layer painter
patch(Path("src/paint.rs"), [
    (
        """                        let middle = tiny_skia::Point::from_xy(
                            node.x + node.width * centre.0,
                            node.y + node.height * centre.1,
                        );""",
        """                        // A fixed layer lives in the viewport's space.
                        let (space_width, space_height) = if style.attachment_fixed {
                            (crate::style::viewport_width(), crate::style::viewport_height())
                        } else {
                            (node.width, node.height)
                        };
                        let middle = tiny_skia::Point::from_xy(
                            node.x + space_width * centre.0,
                            node.y + space_height * centre.1,
                        );""",
    ),
    (
        """                        // CSS sizes a circle by its farthest corner from the centre.
                        let cx = node.width * centre.0;
                        let cy = node.height * centre.1;""",
        """                        // CSS sizes a circle by its farthest corner from the centre.
                        let cx = space_width * centre.0;
                        let cy = space_height * centre.1;""",
    ),
    (
        """                            (node.width, 0.0),
                            (0.0, node.height),
                            (node.width, node.height),""",
        """                            (space_width, 0.0),
                            (0.0, space_height),
                            (space_width, space_height),""",
    ),
])
print("las tres piezas")
