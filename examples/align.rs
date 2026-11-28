// Best alignment of a region: which (dx, dy) makes Corion closest to Chromium.
fn main() {
    let a = tiny_skia::Pixmap::decode_png(&std::fs::read("taberna.png").unwrap()).unwrap();
    let b = tiny_skia::Pixmap::decode_png(&std::fs::read("taberna.ref.png").unwrap()).unwrap();
    let x: u32 = std::env::args().nth(1).and_then(|v| v.parse().ok()).unwrap_or(160);
    let y: u32 = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(182);
    let w: u32 = std::env::args().nth(3).and_then(|v| v.parse().ok()).unwrap_or(620);
    let h: u32 = std::env::args().nth(4).and_then(|v| v.parse().ok()).unwrap_or(90);

    let mut best = (0i32, 0i32, f64::MAX);
    for dy in -4i32..=4 {
        for dx in -4i32..=4 {
            let mut total = 0.0f64;
            let mut count = 0.0f64;
            let mut row = 0u32;
            while row + 1 < h {
                let mut column = 0u32;
                while column + 1 < w {
                    let ax = x + column;
                    let ay = y + row;
                    let bx = (ax as i32 + dx) as u32;
                    let by = (ay as i32 + dy) as u32;
                    if ax >= a.width() || ay >= a.height() || bx >= b.width() || by >= b.height() {
                        column += 2;
                        continue;
                    }
                    let i = ((ay * a.width() + ax) * 4) as usize;
                    let j = ((by * b.width() + bx) * 4) as usize;
                    let mut difference = 0.0f64;
                    for channel in 0..3 {
                        difference += (a.data()[i + channel] as f64 - b.data()[j + channel] as f64).abs();
                    }
                    total += difference / 3.0 / 255.0;
                    count += 1.0;
                    column += 2;
                }
                row += 2;
            }
            let score = total / count.max(1.0);
            if score < best.2 {
                best = (dx, dy, score);
            }
        }
    }
    println!("region ({x},{y}) {w}x{h}: best offset dx={} dy={} -> {:.2}%", best.0, best.1, best.2 * 100.0);
}