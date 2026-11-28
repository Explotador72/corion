// Gate 3: the difference between the two renders, element by element, for the elements a
// person notices -- inline code, keys, quotes, the compass, the chart, tables and cells.
//
// The boxes come from the browser (chromium-dom.json), so each crop is the region Chromium
// itself reports for that element.
use std::fs;

#[derive(Clone)]
struct Box_ {
    label: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

fn main() {
    let mine_path = std::env::args().nth(1).unwrap_or_else(|| "taberna.png".into());
    let ref_path = std::env::args().nth(2).unwrap_or_else(|| "taberna.ref.png".into());
    let dom_path = std::env::args().nth(3).unwrap_or_else(|| "chromium-dom.json".into());

    let left = tiny_skia::Pixmap::decode_png(&fs::read(&mine_path).expect("mine png")).expect("decode");
    let right = tiny_skia::Pixmap::decode_png(&fs::read(&ref_path).expect("ref png")).expect("decode");
    let dom = fs::read_to_string(&dom_path).expect("dom json");

    // The elements worth a number of their own.
    let wanted = [
        "code", "kbd", "samp", "pre", "blockquote", "figcaption", "table", "th", "summary",
    ];

    let mut boxes: Vec<Box_> = Vec::new();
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
        let named = wanted.contains(&tag.as_str()) || label == "svg.compass" || label == "svg.chart";
        if !named {
            continue;
        }
        boxes.push(Box_ {
            label,
            x: x.parse().unwrap_or(0.0),
            y: y.parse().unwrap_or(0.0),
            w: w.parse().unwrap_or(0.0),
            h: h.parse().unwrap_or(0.0),
        });
    }

    let mut worst = 0.0f64;
    let mut sum = 0.0f64;
    let mut counted = 0.0f64;
    println!("{:<24} {:>10} {:>7}", "element", "box", "diff");
    for item in &boxes {
        let x0 = item.x.max(0.0) as u32;
        let y0 = item.y.max(0.0) as u32;
        let x1 = ((item.x + item.w) as u32).min(left.width().min(right.width()));
        let y1 = ((item.y + item.h) as u32).min(left.height().min(right.height()));
        if x1 <= x0 + 2 || y1 <= y0 + 2 {
            continue;
        }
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
            continue;
        }
        let percent = total / blocks * 100.0;
        worst = worst.max(percent);
        sum += percent;
        counted += 1.0;
        println!(
            "{:<24} {:>10} {:>6.2}%",
            item.label,
            format!("{:.0}x{:.0}", item.w, item.h),
            percent
        );
    }
    if counted > 0.0 {
        println!("\n{} elements, mean {:.2}%, worst {:.2}%", counted, sum / counted, worst);
    }
}
