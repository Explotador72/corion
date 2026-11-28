# A radial-gradient background is a disc, not a linear gradient: the dial and the hub
# of the compass depend on it.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.background_gradient = Some(stops);
                    style.gradient_angle = gradient_angle(value);
                    style.has_background = true;
                } else if let Some(color) = color_of(value) {"""
new = """                if value.contains("radial-gradient") {
                    if let Some(stops) = gradient_stops(value) {
                        if let Some(first) = stops.first() {
                            style.background = first.1;
                        }
                        style.radial_gradient = Some(stops);
                        style.has_background = true;
                        continue;
                    }
                }
                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.background_gradient = Some(stops);
                    style.gradient_angle = gradient_angle(value);
                    style.has_background = true;
                } else if let Some(color) = color_of(value) {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: rama de background")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("radial en el shorthand")
