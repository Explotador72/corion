// Gate 3: the difference between the two renders, element by element, for the elements a
// person notices -- inline code, keys, quotes, the compass, the chart, tables and cells.
//
// Each element is measured twice: inside the box the browser reports, and inside my own
// box. The gap between the two numbers separates "misplaced" from "badly painted".
use std::fs;

#[derive(Clone)]
struct Boxy {
    label: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// 4x4 block average between two crops of the same region: glyph hinting does not dominate.
fn crop_diff(
    left: &tiny_skia::Pixmap,
    right: &tiny_skia::Pixmap,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
) -> f64 {
    let step = 4u32;
    let mut total = 0.0f64;
    let mut blocks = 0.0f64;
    let mut y = y0;
    while y + step <= y1 {
        let mut x = x0;
        while x + step <= x1 {
            let mut left_sum = [0.0f64; 3];
            let mut right_sum = [0.0f64; 3];
            for dy in 0..step {
                for dx in 0..step {
                    let index = (((y + dy) * left.width() + (x + dx)) * 4) as usize;
                    let other = (((y + dy) * right.width() + (x + dx)) * 4) as usize;
                    for channel in 0..3 {
                        left_sum[channel] += left.data()[index + channel] as f64;
                        right_sum[channel] += right.data()[other + channel] as f64;
                    }
                }
            }
            let cells = (step * step) as f64;
            let mut difference = 0.0;
            for channel in 0..3 {
                difference += (left_sum[channel] / cells - right_sum[channel] / cells).abs();
            }
            total += difference / 3.0 / 255.0;
            blocks += 1.0;
            x += step;
        }
        y += step;
    }
    if blocks == 0.0 {
        0.0
    } else {
        total / blocks * 100.0
    }
}

fn main() {
    let mine_path = std::env::args().nth(1).unwrap_or_else(|| "taberna.png".into());
    let ref_path = std::env::args().nth(2).unwrap_or_else(|| "taberna.ref.png".into());
    let dom_path = std::env::args().nth(3).unwrap_or_else(|| "chromium-dom.json".into());

    let left =
        tiny_skia::Pixmap::decode_png(&fs::read(&mine_path).expect("mine png")).expect("decode");
    let right =
        tiny_skia::Pixmap::decode_png(&fs::read(&ref_path).expect("ref png")).expect("decode");
    let dom = fs::read_to_string(&dom_path).expect("dom json");

    let wanted = [
        "code", "kbd", "samp", "pre", "blockquote", "figcaption", "table", "th", "summary",
    ];

    let mut targets: Vec<Boxy> = Vec::new();
    for object in dom.split('{').skip(1) {
        let field = |name: &str| -> Option<String> {
            let start = object.find(&format!("\"{name}\":"))? + name.len() + 3;
            let rest = &object[start..];
            let end = rest.find([',', '}'])?;
            Some(rest[..end].trim().trim_matches('"').to_string())
        };
        let (Some(tag), Some(cls), Some(x), Some(y), Some(w), Some(h)) = (
            field("tag"),
            field("cls"),
            field("x"),
            field("y"),
            field("w"),
            field("h"),
        ) else {
            continue;
        };
        let label = if cls.is_empty() {
            tag.clone()
        } else {
            format!("{}.{}", tag, cls.split_whitespace().next().unwrap_or(""))
        };
        let named =
            wanted.contains(&tag.as_str()) || label == "svg.compass" || label == "svg.chart";
        if !named {
            continue;
        }
        targets.push(Boxy {
            label,
            x: x.parse().unwrap_or(0.0),
            y: y.parse().unwrap_or(0.0),
            w: w.parse().unwrap_or(0.0),
            h: h.parse().unwrap_or(0.0),
        });
    }

    // My boxes, so the same element can be measured at both positions.
    let mut mine_boxes: Vec<Boxy> = Vec::new();
    if let Ok(text) = fs::read_to_string("mine.txt") {
        for line in text.lines() {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() < 6 {
                continue;
            }
            mine_boxes.push(Boxy {
                label: parts[1].to_string(),
                x: parts[2].trim().parse().unwrap_or(0.0),
                y: parts[3].trim().parse().unwrap_or(0.0),
                w: parts[4].trim().parse().unwrap_or(0.0),
                h: parts[5].trim().parse().unwrap_or(0.0),
            });
        }
    }

    let clip = |item: &Boxy| -> Option<(u32, u32, u32, u32)> {
        let x0 = item.x.max(0.0) as u32;
        let y0 = item.y.max(0.0) as u32;
        let x1 = ((item.x + item.w) as u32).min(left.width().min(right.width()));
        let y1 = ((item.y + item.h) as u32).min(left.height().min(right.height()));
        if x1 <= x0 + 2 || y1 <= y0 + 2 {
            None
        } else {
            Some((x0, y0, x1, y1))
        }
    };

    println!(
        "{:<22} {:>10} {:>11} {:>9} {:>7}",
        "element", "box", "at-capture", "at-mine", "delta"
    );
    let mut worst = 0.0f64;
    let mut sum = 0.0f64;
    let mut counted = 0.0f64;
    for item in &targets {
        let Some((x0, y0, x1, y1)) = clip(item) else {
            continue;
        };
        let at_capture = crop_diff(&left, &right, x0, y0, x1, y1);
        let nearest = mine_boxes
            .iter()
            .filter(|candidate| candidate.label == item.label)
            .min_by(|a, b| {
                (a.y - item.y)
                    .abs()
                    .partial_cmp(&(b.y - item.y).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        let at_mine = nearest
            .and_then(clip)
            .map(|(mx0, my0, mx1, my1)| crop_diff(&left, &right, mx0, my0, mx1, my1));
        worst = worst.max(at_capture);
        sum += at_capture;
        counted += 1.0;
        println!(
            "{:<22} {:>10} {:>10.2}% {:>9} {:>+7.2}",
            item.label,
            format!("{:.0}x{:.0}", item.w, item.h),
            at_capture,
            at_mine
                .map(|value| format!("{value:.2}%"))
                .unwrap_or_else(|| "-".into()),
            at_mine.map(|value| value - at_capture).unwrap_or(0.0)
        );
    }
    if counted > 0.0 {
        println!(
            "\n{} elements, mean {:.2}%, worst {:.2}%",
            counted,
            sum / counted,
            worst
        );
    }
}
