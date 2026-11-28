# transform: translate(x, y) — percentages resolve against the box's own size, which
# is how a page lifts a ribbon over the card or centres a badge.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/style.rs"), [
    (
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,",
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,\n    /// transform: translate(x, y), as lengths.\n    pub translate: Option<(Length, Length)>,",
    ),
    (
        "            clip_polygon: None,",
        "            clip_polygon: None,\n            translate: None,",
    ),
    (
        '''            "clip-path" => {''',
        '''            "transform" => {
                if let Some(rest) = value.trim().strip_prefix("translate") {
                    let rest = rest.trim_start_matches(['X', 'Y']);
                    if let Some(inner) = rest.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
                        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
                        let first = length(parts.first().copied().unwrap_or("0"));
                        let second = if parts.len() > 1 {
                            length(parts[1])
                        } else {
                            Length::Px(0.0)
                        };
                        style.translate = Some((first, second));
                    }
                }
            }
            "clip-path" => {''',
    ),
])

patch(Path("src/layout.rs"), [
    (
        """        let mut x = dx + layout.location.x;
        let mut y = dy + layout.location.y;""",
        """        let mut x = dx + layout.location.x;
        let mut y = dy + layout.location.y;""",
    ),
    (
        """        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,""",
        """        // A translated box moves with its children: percentages are of its own size.
        if let Some((tx, ty)) = &style.translate {
            x += translate_px(tx, layout.size.width);
            y += translate_px(ty, layout.size.height);
        }
        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,""",
    ),
])

text = Path("src/layout.rs").read_text(encoding="utf-8")
helper = '''
/// A translate component in pixels, with percentages of the box itself.
fn translate_px(value: &Length, basis: f32) -> f32 {
    match *value {
        Length::Auto => 0.0,
        Length::Px(pixels) => pixels,
        Length::Percent(percent) => basis * percent / 100.0,
        other => length_px(other, basis),
    }
}

'''
if "fn translate_px" not in text:
    text = text.replace("fn intersect(", helper + "fn intersect(", 1)
    Path("src/layout.rs").write_text(text, encoding="utf-8")

print("translate")
