# CSS lengths: rem, em, %, vw/vh and the min/max/clamp functions, resolved to pixels.
# The page writes its whole spacing and type scale in rem, so px-only parsing made
# every padding zero and every font size the inherited one.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

helper = '''
thread_local! {
    /// Viewport for vw/vh while a stylesheet declaration is resolved.
    pub static VIEWPORT: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

/// The root font size: `1rem` is 16px unless the root says otherwise.
const ROOT_FONT: f32 = 16.0;

/// A CSS length as pixels. `em` resolves against `font_basis`, which is the font size
/// of the element the declaration lands on.
pub fn resolve_px(value: &str, font_basis: f32) -> Option<f32> {
    let value = value.trim().trim_end_matches("!important").trim();
    if value.is_empty() || value == "auto" || value == "normal" || value == "none" {
        return None;
    }

    // clamp(min, preferred, max) and friends.
    for (name, arity) in [("clamp(", 3usize), ("min(", 2), ("max(", 2)] {
        if let Some(inner) = value.strip_prefix(name).and_then(|rest| rest.strip_suffix(')')) {
            let parts: Vec<Option<f32>> = inner
                .split(',')
                .map(|part| resolve_px(part, font_basis))
                .collect();
            if parts.len() < arity || parts.iter().any(|part| part.is_none()) {
                return parts.into_iter().flatten().next();
            }
            let values: Vec<f32> = parts.into_iter().flatten().collect();
            return Some(match name {
                "clamp(" => values[1].clamp(values[0], values[2]),
                "min(" => values.iter().copied().fold(f32::INFINITY, f32::min),
                _ => values.iter().copied().fold(f32::NEG_INFINITY, f32::max),
            });
        }
    }

    // calc(a + b) with a single operator.
    if let Some(inner) = value.strip_prefix("calc(").and_then(|rest| rest.strip_suffix(')')) {
        for operator in ['+', '-', '*', '/'] {
            if let Some((left, right)) = inner.split_once(operator) {
                let left = resolve_px(left, font_basis);
                let right = resolve_px(right, font_basis);
                if let (Some(left), Some(right)) = (left, right) {
                    return Some(match operator {
                        '+' => left + right,
                        '-' => left - right,
                        '*' => left * right,
                        _ => {
                            if right.abs() < f32::EPSILON {
                                left
                            } else {
                                left / right
                            }
                        }
                    });
                }
            }
        }
        return resolve_px(inner, font_basis);
    }

    let viewport = VIEWPORT.with(|cell| cell.get());
    if let Some(number) = value.strip_suffix("px") {
        return number.trim().parse().ok();
    }
    if let Some(number) = value.strip_suffix("rem") {
        return number.trim().parse::<f32>().ok().map(|n| n * ROOT_FONT);
    }
    if let Some(number) = value.strip_suffix("em") {
        return number.trim().parse::<f32>().ok().map(|n| n * font_basis);
    }
    if let Some(number) = value.strip_suffix("vw") {
        return number.trim().parse::<f32>().ok().map(|n| n * viewport.0 / 100.0);
    }
    if let Some(number) = value.strip_suffix("vh") {
        return number.trim().parse::<f32>().ok().map(|n| n * viewport.1 / 100.0);
    }
    if let Some(number) = value.strip_suffix("vmin") {
        return number
            .trim()
            .parse::<f32>()
            .ok()
            .map(|n| n * viewport.0.min(viewport.1) / 100.0);
    }
    if let Some(number) = value.strip_suffix("vmax") {
        return number
            .trim()
            .parse::<f32>()
            .ok()
            .map(|n| n * viewport.0.max(viewport.1) / 100.0);
    }
    if let Some(number) = value.strip_suffix('%') {
        // A percentage with no basis is treated as the font size, which is what a
        // font-size percentage means.
        return number.trim().parse::<f32>().ok().map(|n| n * font_basis / 100.0);
    }
    value.parse::<f32>().ok()
}

/// Pixels for a declaration that only accepts lengths.
fn px_or(value: &str, fallback: f32, font_basis: f32) -> f32 {
    resolve_px(value, font_basis).unwrap_or(fallback)
}

/// The four values of a box shorthand, as the CSS rules read them.
fn box_values(value: &str, font_basis: f32) -> [f32; 4] {
    let parts: Vec<f32> = value
        .split_whitespace()
        .map(|part| resolve_px(part, font_basis).unwrap_or(0.0))
        .collect();
    match parts.len() {
        1 => [parts[0]; 4],
        2 => [parts[0], parts[1], parts[0], parts[1]],
        3 => [parts[0], parts[1], parts[2], parts[1]],
        4 => [parts[0], parts[1], parts[2], parts[3]],
        _ => [0.0; 4],
    }
}

'''
if "fn resolve_px" not in text:
    text = text.replace("pub struct Style {", helper + "pub struct Style {", 1)

# font-size and line-height
text = text.replace(
    """            "font-size" => {
                style.font_size = px(value).unwrap_or(style.font_size);""",
    """            "font-size" => {
                style.font_size = px_or(value, style.font_size, style.font_size);""",
    1,
)

# padding / margin / gap and the rest of the box properties
replacements = [
    ('"padding" => style.padding = box_values(value),',
     '"padding" => style.padding = box_values_font(value, style.font_size),'),
    ('"margin" => style.margin = box_values(value),',
     '"margin" => style.margin = box_values_font(value, style.font_size),'),
    ('"gap" => style.gap = px(value).unwrap_or(0.0),',
     '"gap" => style.gap = px_or(value, 0.0, style.font_size),'),
]
for old, new in replacements:
    if old in text:
        text = text.replace(old, new, 1)

# `box_values` already takes the font basis; keep one name
text = text.replace("box_values_font(", "box_values(")

path.write_text(text, encoding="utf-8")
print("longitudes CSS resueltas")
