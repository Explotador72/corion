// Row profile of ink in a region of two renders: where the text actually sits.
fn main() {
    let a = std::env::args().nth(1).expect("a");
    let b = std::env::args().nth(2).expect("b");
    let x: u32 = std::env::args().nth(3).and_then(|v| v.parse().ok()).unwrap_or(0);
    let y: u32 = std::env::args().nth(4).and_then(|v| v.parse().ok()).unwrap_or(0);
    let w: u32 = std::env::args().nth(5).and_then(|v| v.parse().ok()).unwrap_or(600);
    let h: u32 = std::env::args().nth(6).and_then(|v| v.parse().ok()).unwrap_or(80);
    let left = tiny_skia::Pixmap::decode_png(&std::fs::read(&a).unwrap()).unwrap();
    let right = tiny_skia::Pixmap::decode_png(&std::fs::read(&b).unwrap()).unwrap();
    for row in 0..h {
        let mut first = 0;
        let mut second = 0;
        for column in 0..w {
            let sx = x + column;
            let sy = y + row;
            if sx >= left.width() || sy >= left.height() {
                continue;
            }
            let i = ((sy * left.width() + sx) * 4) as usize;
            let j = ((sy * right.width() + sx) * 4) as usize;
            let light_left = left.data()[i] as u32 + left.data()[i + 1] as u32 + left.data()[i + 2] as u32;
            let light_right = right.data()[j] as u32 + right.data()[j + 1] as u32 + right.data()[j + 2] as u32;
            if light_left > 380 {
                first += 1;
            }
            if light_right > 380 {
                second += 1;
            }
        }
        println!("y {:4}  corion {:4}  chromium {:4}", y + row, first, second);
    }
}