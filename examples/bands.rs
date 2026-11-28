// Difference by band and third: which block of the page is furthest from the reference.
fn main() {
    let a = std::env::args().nth(1).expect("a");
    let b = std::env::args().nth(2).expect("b");
    let left = tiny_skia::Pixmap::decode_png(&std::fs::read(&a).unwrap()).unwrap();
    let right = tiny_skia::Pixmap::decode_png(&std::fs::read(&b).unwrap()).unwrap();
    let width = left.width().min(right.width());
    let height = left.height().min(right.height());
    let band = 90u32;
    let step = 4u32;
    let third = width / 3;
    let mut y = 0u32;
    while y + step <= height {
        let bottom = (y + band).min(height);
        let mut cells = [0.0f64; 3];
        let mut counts = [0.0f64; 3];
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
                let cells_n = (step * step) as f64;
                let mut d = 0.0;
                for c in 0..3 {
                    d += (l[c] / cells_n - r[c] / cells_n).abs();
                }
                let index = ((x / third) as usize).min(2);
                cells[index] += d / 3.0 / 255.0;
                counts[index] += 1.0;
                x += step;
            }
            row += step;
        }
        println!(
            "y {:4}..{:4}   left {:5.2}%  mid {:5.2}%  right {:5.2}%",
            y,
            bottom,
            cells[0] / counts[0].max(1.0) * 100.0,
            cells[1] / counts[1].max(1.0) * 100.0,
            cells[2] / counts[2].max(1.0) * 100.0
        );
        y += band;
    }
}