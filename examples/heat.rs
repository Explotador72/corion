// Where the difference actually is: the page in a grid of cells, worst first.
fn main() {
    let a = tiny_skia::Pixmap::decode_png(&std::fs::read("taberna.png").unwrap()).unwrap();
    let b = tiny_skia::Pixmap::decode_png(&std::fs::read("taberna.ref.png").unwrap()).unwrap();
    let cell: u32 = std::env::args()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(72);

    let mut cells: Vec<(f64, u32, u32)> = Vec::new();
    let mut y = 0u32;
    while y < a.height() {
        let mut x = 0u32;
        while x < a.width() {
            let mut total = 0.0f64;
            let mut count = 0.0f64;
            let mut row = y;
            while row + 3 < (y + cell).min(a.height()) {
                let mut column = x;
                while column + 3 < (x + cell).min(a.width()) {
                    let mut sum_a = [0.0f64; 3];
                    let mut sum_b = [0.0f64; 3];
                    for dy in 0..4 {
                        for dx in 0..4 {
                            let index =
                                (((row + dy) * a.width() + column + dx) * 4) as usize;
                            for channel in 0..3 {
                                sum_a[channel] += a.data()[index + channel] as f64;
                                sum_b[channel] += b.data()[index + channel] as f64;
                            }
                        }
                    }
                    for channel in 0..3 {
                        total += (sum_a[channel] - sum_b[channel]).abs() / 16.0 / 255.0;
                    }
                    count += 3.0;
                    column += 4;
                }
                row += 4;
            }
            if count > 0.0 {
                cells.push((total / count, x, y));
            }
            x += cell;
        }
        y += cell;
    }
    cells.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    println!("worst {cell}px cells:");
    for (difference, x, y) in cells.iter().take(18) {
        println!("{:6.2}%  ({x},{y})", difference * 100.0);
    }
}
