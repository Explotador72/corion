# minmax(a, b) where b is a length: `minmax(0,1fr)` and `minmax(240px,320px)` are not
# the same shape, and reading 320px as 320fr blew the page's two-column layout.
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
        "    MinMax { min_px: f32, max_fr: f32 },",
        "    MinMax {\n        min_px: f32,\n        max_px: Option<f32>,\n        max_fr: Option<f32>,\n    },",
    ),
    (
        """        if let Some((min_px, max_fr)) = min_max_of(token) {
            out.push(Track::MinMax { min_px, max_fr });
        }""",
        """        if let Some((min_px, max_px, max_fr)) = min_max_of(token) {
            out.push(Track::MinMax {
                min_px,
                max_px,
                max_fr,
            });
        }""",
    ),
    (
        """                    let (min_px, max_fr) = min_max_of(list).unwrap_or((280.0, 1.0));""",
        """                    let (min_px, _, max_fr) = min_max_of(list).unwrap_or((280.0, None, Some(1.0)));
                    let max_fr = max_fr.unwrap_or(1.0);""",
    ),
    (
        """fn min_max_of(value: &str) -> Option<(f32, f32)> {
    let inner = value.trim().strip_prefix("minmax(")?.strip_suffix(')')?;
    let (min, max) = inner.split_once(',')?;
    let min_px = px(min.trim()).unwrap_or(0.0);
    let max_fr = max
        .trim()
        .strip_suffix("fr")
        .and_then(|value| value.trim().parse::<f32>().ok())
        .or_else(|| px(max.trim()))
        .unwrap_or(1.0);
    Some((min_px, max_fr))
}""",
        """fn min_max_of(value: &str) -> Option<(f32, Option<f32>, Option<f32>)> {
    let inner = value.trim().strip_prefix("minmax(")?.strip_suffix(')')?;
    let (min, max) = inner.split_once(',')?;
    let min_px = resolve_px(min.trim(), ROOT_FONT).unwrap_or(0.0);
    let max = max.trim();
    let max_fr = max
        .strip_suffix("fr")
        .and_then(|value| value.trim().parse::<f32>().ok());
    let max_px = if max_fr.is_some() {
        None
    } else {
        resolve_px(max, ROOT_FONT)
    };
    Some((min_px, max_px, max_fr))
}""",
    ),
])

patch(Path("src/layout.rs"), [
    (
        """        Track::MinMax { min_px, max_fr } => single(
            MinTrackSizingFunction::length(min_px),
            MaxTrackSizingFunction::fr(max_fr.max(0.01)),
        ),""",
        """        Track::MinMax {
            min_px,
            max_px,
            max_fr,
        } => single(
            MinTrackSizingFunction::length(min_px),
            match (max_px, max_fr) {
                (Some(pixels), _) => MaxTrackSizingFunction::length(pixels),
                (None, Some(weight)) => MaxTrackSizingFunction::fr(weight.max(0.01)),
                _ => MaxTrackSizingFunction::auto(),
            },
        ),""",
    ),
])

print("minmax con longitudes")
