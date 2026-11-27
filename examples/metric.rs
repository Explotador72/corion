// Distance between two renders: 4x4 block average, so glyph hinting does not dominate.
fn main() {
    let a = std::env::args().nth(1).expect("first png");
    let b = std::env::args().nth(2).expect("second png");
    let left = tiny_skia::Pixmap::decode_png(&std::fs::read(&a).expect("read")).expect("decode");
    let right = tiny_skia::Pixmap::decode_png(&std::fs::read(&b).expect("read")).expect("decode");
    let width = left.width().min(right.width());
    let height = left.height().min(right.height());
    let step = 4u32;
    let mut total = 0.0f64;
    let mut blocks = 0.0f64;
    let mut y = 0u32;
    while y + step <= height {
        let mut x = 0u32;
        while x + step <= width {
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
    println!("{:.2}%", total / blocks * 100.0);
}