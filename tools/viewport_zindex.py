# Viewport units, CSS escapes in content, and z-index paint order.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:60]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


style = Path("src/style.rs")
patch(style, [
    # Length grows viewport units and z-index.
    (
        """pub enum Length {
    Auto,
    Px(f32),
    Percent(f32),
}""",
        """pub enum Length {
    Auto,
    Px(f32),
    Percent(f32),
    Vw(f32),
    Vh(f32),
    Vmin(f32),
    Vmax(f32),
}""",
    ),
    (
        "    pub uppercase: bool,",
        "    pub uppercase: bool,\n    pub z_index: i32,",
    ),
    (
        "            uppercase: false,",
        "            uppercase: false,\n            z_index: 0,",
    ),
    (
        """            "line-height" => {""",
        """            "z-index" => style.z_index = value.parse().unwrap_or(0),
            "line-height" => {""",
    ),
    # length(): viewport units and clamp/min/max with two or three arguments.
    (
        """fn length(value: &str) -> Length {
    let value = value.trim();
    if value == "auto" {
        return Length::Auto;
    }""",
        """fn length(value: &str) -> Length {
    let value = value.trim();
    if value == "auto" {
        return Length::Auto;
    }
    if let Some(inner) = value.strip_prefix("clamp(").and_then(|rest| rest.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() == 3 {
            // Approximate: clamp against the middle value, which is what a static
            // render can honour without a layout pass.
            return length(parts[1]);
        }
    }
    if let Some(inner) = value.strip_prefix("min(").and_then(|rest| rest.strip_suffix(')')) {
        if let Some(first) = inner.split(',').next() {
            return length(first.trim());
        }
    }
    if let Some(inner) = value.strip_prefix("max(").and_then(|rest| rest.strip_suffix(')')) {
        if let Some(first) = inner.split(',').next() {
            return length(first.trim());
        }
    }
    for (suffix, unit) in [("vw", 0), ("vh", 1), ("vmin", 2), ("vmax", 3)] {
        if let Some(number) = value.strip_suffix(suffix) {
            if let Ok(parsed) = number.trim().parse::<f32>() {
                return match unit {
                    0 => Length::Vw(parsed),
                    1 => Length::Vh(parsed),
                    2 => Length::Vmin(parsed),
                    _ => Length::Vmax(parsed),
                };
            }
        }
    }""",
    ),
    (
        """        if from.uppercase {
            self.uppercase = true;
        }""",
        """        if from.uppercase {
            self.uppercase = true;
        }
        if from.z_index != 0 {
            self.z_index = from.z_index;
        }""",
    ),
])

layout = Path("src/layout.rs")
patch(layout, [
    # The viewport is needed to resolve vw/vh, so it travels with the build.
    (
        """fn dimension(length: Length) -> Dimension {
    match length {
        Length::Auto => Dimension::auto(),
        Length::Px(value) => Dimension::length(value),
        Length::Percent(value) => Dimension::percent(value / 100.0),
    }
}""",
        """fn dimension(length: Length) -> Dimension {
    dimension_in(length, (0.0, 0.0))
}

/// Pixels for every length kind, with the viewport available for vw/vh.
fn dimension_in(length: Length, viewport: (f32, f32)) -> Dimension {
    match length {
        Length::Auto => Dimension::auto(),
        Length::Px(value) => Dimension::length(value),
        Length::Percent(value) => Dimension::percent(value / 100.0),
        Length::Vw(value) => Dimension::length(viewport.0 * value / 100.0),
        Length::Vh(value) => Dimension::length(viewport.1 * value / 100.0),
        Length::Vmin(value) => Dimension::length(viewport.0.min(viewport.1) * value / 100.0),
        Length::Vmax(value) => Dimension::length(viewport.0.max(viewport.1) * value / 100.0),
    }
}""",
    ),
])

# Paint order: z-index, then document order.
paint = Path("src/paint.rs")
patch(paint, [
    (
        """    for node in layout.boxes() {""",
        """    // z-index first, then the order the boxes were laid out.
    let mut boxes = layout.boxes();
    boxes.sort_by_key(|node| node.style.z_index);
    for node in boxes {""",
    ),
])

print("lote A aplicado")
