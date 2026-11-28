// Compare my element boxes with Chromium's, aligning the two document-order lists by
// label: the browser lists inline content (strong, code, mark, cite) that the engine
// merges into its parent, so the lists are not one to one.
use std::fs;

#[derive(Clone)]
struct Rect {
    label: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

fn main() {
    let mine = fs::read_to_string("mine.txt").expect("mine.txt");
    let theirs = fs::read_to_string("chromium-dom.json").expect("chromium-dom.json");

    let mut theirs_rects: Vec<Rect> = Vec::new();
    for object in theirs.split('{').skip(1) {
        let field = |name: &str| -> Option<String> {
            let start = object.find(&format!("\"{name}\":"))? + name.len() + 3;
            let rest = &object[start..];
            let end = rest.find([',', '}'])?;
            Some(rest[..end].trim().trim_matches('"').to_string())
        };
        if let (Some(tag), Some(cls), Some(x), Some(y), Some(w), Some(h)) = (
            field("tag"),
            field("cls"),
            field("x"),
            field("y"),
            field("w"),
            field("h"),
        ) {
            let label = if cls.is_empty() {
                tag
            } else {
                format!("{tag}.{}", cls.split_whitespace().next().unwrap_or(""))
            };
            theirs_rects.push(Rect {
                label,
                x: x.parse().unwrap_or(0.0),
                y: y.parse().unwrap_or(0.0),
                w: w.parse().unwrap_or(0.0),
                h: h.parse().unwrap_or(0.0),
            });
        }
    }

    let mine_rects: Vec<Rect> = mine
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() < 6 {
                return None;
            }
            Some(Rect {
                label: parts[1].to_string(),
                x: parts[2].parse().ok()?,
                y: parts[3].parse().ok()?,
                w: parts[4].parse().ok()?,
                h: parts[5].parse().ok()?,
            })
        })
        .collect();

    let mut worst: Vec<(f64, String)> = Vec::new();
    let mut matched = 0usize;
    let mut cursor = 0usize;
    for mine_rect in &mine_rects {
        let mut found: Option<usize> = None;
        for (offset, candidate) in theirs_rects.iter().enumerate().skip(cursor) {
            if candidate.label == mine_rect.label {
                found = Some(offset);
                break;
            }
            if offset > cursor + 40 {
                break;
            }
        }
        let Some(position) = found else { continue };
        cursor = position + 1;
        matched += 1;
        let other = &theirs_rects[position];
        let delta = (mine_rect.x - other.x)
            .abs()
            .max((mine_rect.y - other.y).abs())
            .max((mine_rect.w - other.w).abs())
            .max((mine_rect.h - other.h).abs());
        // Only what the capture shows: the first screen.
        if other.y > 900.0 {
            continue;
        }
        if delta > 1.0 {
            worst.push((
                delta,
                format!(
                    "{}: mine ({:.0},{:.0} {:.0}x{:.0}) vs ({:.0},{:.0} {:.0}x{:.0})",
                    mine_rect.label,
                    mine_rect.x,
                    mine_rect.y,
                    mine_rect.w,
                    mine_rect.h,
                    other.x,
                    other.y,
                    other.w,
                    other.h
                ),
            ));
        }
    }

    worst.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    println!(
        "matched {matched} of {} elements; {} off by more than 1px",
        mine_rects.len(),
        worst.len()
    );
    for (delta, line) in worst.iter().take(30) {
        println!("{delta:6.1}px {line}");
    }
}
