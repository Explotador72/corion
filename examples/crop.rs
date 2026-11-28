// Crop the same region of two renders and stack them: Corion on top, Chromium below.
fn main() {
    let a = std::env::args().nth(1).expect("corion png");
    let b = std::env::args().nth(2).expect("reference png");
    let out = std::env::args().nth(3).unwrap_or_else(|| "crop.png".into());
    let x: u32 = std::env::args().nth(4).and_then(|v| v.parse().ok()).unwrap_or(0);
    let y: u32 = std::env::args().nth(5).and_then(|v| v.parse().ok()).unwrap_or(0);
    let w: u32 = std::env::args().nth(6).and_then(|v| v.parse().ok()).unwrap_or(720);
    let h: u32 = std::env::args().nth(7).and_then(|v| v.parse().ok()).unwrap_or(300);

    let left = tiny_skia::Pixmap::decode_png(&std::fs::read(&a).unwrap()).unwrap();
    let right = tiny_skia::Pixmap::decode_png(&std::fs::read(&b).unwrap()).unwrap();
    let mut canvas = tiny_skia::Pixmap::new(w, h * 2).unwrap();
    canvas.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 255));

    let mut out_data = canvas.data().to_vec();
    let stride = (w * 4) as usize;
    for (source, offset_y) in [(&left, 0u32), (&right, h)] {
        for row in 0..h {
            for column in 0..w {
                let sx = x + column;
                let sy = y + row;
                if sx >= source.width() || sy >= source.height() {
                    continue;
                }
                let index = ((sy * source.width() + sx) * 4) as usize;
                let target = (offset_y as usize + row as usize) * stride + (column * 4) as usize;
                out_data[target] = source.data()[index];
                out_data[target + 1] = source.data()[index + 1];
                out_data[target + 2] = source.data()[index + 2];
                out_data[target + 3] = 255;
            }
        }
    }
    std::fs::write(&out, tiny_skia::Pixmap::from_vec(
        out_data,
        tiny_skia::IntSize::from_wh(w, h * 2).unwrap(),
    ).unwrap().encode_png().unwrap()).unwrap();
    println!("{out}");
}