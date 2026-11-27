# Grid tracks: minmax(), repeat(auto-fit|auto-fill, ...) and the plain forms.
from pathlib import Path

style = Path("src/style.rs")
text = style.read_text(encoding="utf-8")

text = text.replace(
    """pub enum Track {
    Px(f32),
    Fr(f32),
    Percent(f32),
    Auto,
}""",
    """pub enum Track {
    Px(f32),
    Fr(f32),
    Percent(f32),
    Auto,
    /// `minmax(<px>, <fr>)`: at least a pixel size, at most a share of the row.
    MinMax { min_px: f32, max_fr: f32 },
    /// `repeat(auto-fit, minmax(<px>, 1fr))`: as many columns as fit the viewport.
    AutoFit { min_px: f32, max_fr: f32 },
    /// Same, but auto-fill keeps empty tracks.
    AutoFill { min_px: f32, max_fr: f32 },
}""",
)

old_tracks = text[text.index("/// Grid tracks: px, fr, percent, auto, and repeat(n, ...)."):text.index("fn px(value: &str) -> Option<f32> {")]
new_tracks = """/// Grid tracks: px, fr, percent, auto, minmax() and repeat(), including the
/// `auto-fit`/`auto-fill` form every card grid uses.
fn tracks(value: &str) -> Vec<Track> {
    let mut out = Vec::new();
    let mut rest = value.trim();

    if let Some(body) = rest.strip_prefix("repeat(") {
        if let Some(close) = body.find(')') {
            let inner = &body[..close];
            if let Some((count, list)) = inner.split_once(',') {
                let count = count.trim();
                let min_max = min_max_of(list);
                if count.starts_with("auto-fit") || count.starts_with("auto-fill") {
                    let auto_fit = count.starts_with("auto-fit");
                    let (min_px, max_fr) = min_max.unwrap_or((Track::Px(280.0), 1.0));
                    let min_px = match min_px {
                        Track::Px(value) => value,
                        _ => 280.0,
                    };
                    out.push(if auto_fit {
                        Track::AutoFit { min_px, max_fr }
                    } else {
                        Track::AutoFill { min_px, max_fr }
                    });
                    return out;
                }
                let times: usize = count.parse().unwrap_or(1);
                let single = tracks(list);
                for _ in 0..times.max(1) {
                    out.extend(single.iter().copied());
                }
                rest = body[close + 1..].trim();
            }
        }
    }

    for token in rest.split_whitespace() {
        if let Some((min, max)) = min_max_of(token) {
            let min_px = match min {
                Track::Px(value) => value,
                _ => 0.0,
            };
            let max_fr = match max {
                Track::Fr(value) => value,
                _ => 1.0,
            };
            out.push(Track::MinMax { min_px, max_fr });
        } else if let Some(fr) = token.strip_suffix("fr") {
            out.push(Track::Fr(fr.parse().unwrap_or(1.0)));
        } else if token == "auto" || token.starts_with("fit-content") {
            out.push(Track::Auto);
        } else if let Some(percent) = token.strip_suffix('%') {
            out.push(Track::Percent(percent.parse().unwrap_or(0.0)));
        } else if let Some(pixels) = px(token) {
            out.push(Track::Px(pixels));
        }
    }
    out
}

/// `minmax(280px, 1fr)` as (min track, max share).
fn min_max_of(value: &str) -> Option<(Track, f32)> {
    let inner = value.trim().strip_prefix("minmax(")?.strip_suffix(')')?;
    let (min, max) = inner.split_once(',')?;
    let min = min.trim();
    let max = max.trim();
    let min_track = match px(min) {
        Some(pixels) => Track::Px(pixels),
        None => Track::Auto,
    };
    let max_fr = max
        .strip_suffix("fr")
        .and_then(|value| value.trim().parse::<f32>().ok())
        .or_else(|| px(max))
        .unwrap_or(1.0);
    Some((min_track, max_fr))
}

"""
text = text.replace(old_tracks, new_tracks)
style.write_text(text, encoding="utf-8")

layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
old_track = source[source.index("fn track(value: &Track) -> GridTemplateComponent<String> {"):source.index("fn inset(value: Option<f32>) -> LengthPercentageAuto {")]
new_track = """fn track(value: &Track) -> GridTemplateComponent<String> {
    let single = |min: MinTrackSizingFunction, max: MaxTrackSizingFunction| {
        GridTemplateComponent::Single(MinMax { min, max })
    };
    match *value {
        Track::Px(pixels) => single(
            MinTrackSizingFunction::length(pixels),
            MaxTrackSizingFunction::length(pixels),
        ),
        Track::Fr(weight) => single(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::fr(weight),
        ),
        Track::Percent(percent) => single(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::percent(percent / 100.0),
        ),
        Track::Auto => single(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::auto(),
        ),
        Track::MinMax { min_px, max_fr } => single(
            MinTrackSizingFunction::length(min_px),
            MaxTrackSizingFunction::fr(max_fr.max(0.01)),
        ),
        Track::AutoFit { min_px, max_fr } => {
            let width = VIEWPORT.with(|cell| cell.get()).0.max(1.0);
            let count = (width / min_px.max(1.0)).floor().max(1.0) as usize;
            GridTemplateComponent::Repeat(taffy::GridTemplateRepetition::Count(
                count.min(12),
                Box::new(MinMax {
                    min: MinTrackSizingFunction::length(min_px),
                    max: MaxTrackSizingFunction::fr(max_fr.max(0.01)),
                }),
            ))
        }
        Track::AutoFill { min_px, max_fr } => {
            let width = VIEWPORT.with(|cell| cell.get()).0.max(1.0);
            let count = (width / min_px.max(1.0)).floor().max(1.0) as usize;
            GridTemplateComponent::Repeat(taffy::GridTemplateRepetition::Count(
                count.min(12),
                Box::new(MinMax {
                    min: MinTrackSizingFunction::length(min_px),
                    max: MaxTrackSizingFunction::fr(max_fr.max(0.01)),
                }),
            ))
        }
    }
}

"""
source = source.replace(old_track, new_track)
layout.write_text(source, encoding="utf-8")
print("tracks con minmax y repeat(auto-fit)")
