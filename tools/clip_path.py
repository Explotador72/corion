# clip-path: polygon(...) and radial-gradient backgrounds, which draw the compass
# needle and its hub.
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
        "    pub background_gradient: Option<Vec<(f32, tiny_skia::Color)>>,",
        "    pub background_gradient: Option<Vec<(f32, tiny_skia::Color)>>,\n    /// A radial gradient: (colour stops) painted as a disc.\n    pub radial_gradient: Option<Vec<(f32, tiny_skia::Color)>>,\n    /// clip-path: polygon(...) as fractions of the box.\n    pub clip_polygon: Option<Vec<(f32, f32)>>,",
    ),
    (
        "            background_gradient: None,",
        "            background_gradient: None,\n            radial_gradient: None,\n            clip_polygon: None,",
    ),
    (
        '''            "overflow" | "overflow-x" | "overflow-y" => {''',
        '''            "clip-path" => {
                if let Some(points) = polygon_points(value) {
                    style.clip_polygon = Some(points);
                }
            }
            "background-image" | "background" if value.contains("radial-gradient") => {
                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.radial_gradient = Some(stops);
                    style.has_background = true;
                }
            }
            "overflow" | "overflow-x" | "overflow-y" => {''',
    ),
])

text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// `polygon(50% 0, 100% 42%, 50% 100%, 0 42%)` as fractions of the box.
fn polygon_points(value: &str) -> Option<Vec<(f32, f32)>> {
    let inner = value.trim().strip_prefix("polygon(")?.strip_suffix(')')?;
    let mut points = Vec::new();
    for pair in inner.split(',') {
        let numbers: Vec<f32> = pair
            .split_whitespace()
            .filter_map(|part| {
                let part = part.trim();
                if let Some(percent) = part.strip_suffix('%') {
                    percent.parse::<f32>().ok().map(|value| value / 100.0)
                } else {
                    part.parse::<f32>().ok()
                }
            })
            .collect();
        if numbers.len() == 2 {
            points.push((numbers[0], numbers[1]));
        }
    }
    if points.len() >= 3 {
        Some(points)
    } else {
        None
    }
}
'''
if "fn polygon_points" not in text:
    text = text.replace("fn gradient_stops(", helper + "\nfn gradient_stops(", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

print("clip-path y radial")
