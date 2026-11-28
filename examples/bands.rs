// Difference by band: which part of the page is furthest from the reference.
fn main() {
    let a = std::env::args().nth(1).expect("a");
    let b = std::env::args().nth(2).expect("b");
    let left = tiny_skia::Pixmap::decode_png(&std::fs::read(&a).unwrap()).unwrap();
    let right = tiny_skia::Pixmap::decode_png(&std::fs::read(&b).unwrap()).unwrap();
    let width = left.width().min(right.width());
    let height = left.height().min(right.height());
    let band = 90u32;
    let step = 4u32;
    let mut y = 0u32;
    while y + step <= height {
        let mut total = 0.0f64;
        let mut blocks = 0.0f64;
        let bottom = (y + band).min(height);
        let mut row = y;
        while row + step <= bottom {
            let mut x = 0u32;
            while x + step <= width {
                let mut l = [0.0f64; 3];
                let mut r = [0.0f64; 3];
                for dy in 0..step {
                    for dx in 0..step {
                        let i = (((row + dy) * left.width() + (x + dx)) * 4) as usize;
                        let j = (((row + dy) * right.width() + (x + dx)) * 4) as usize;
                        for c in 0..3 {
                            l[c] += left.data()[i + c] as f64;
                            r[c] += right.data()[j + c] as f64;
                        }
                    }
                }
                let cells = (step * step) as f64;
                let mut d = 0.0;
                for c in 0..3 {
                    d += (l[c] / cells - r[c] / cells).abs();
                }
                total += d / 3.0 / 255.0;
                blocks += 1.0;
                x += step;
            }
            row += step;
        }
        println!("y {:4}..{:4}  {:5.2}%", y, bottom, total / blocks * 100.0);
        y += band;
    }
}