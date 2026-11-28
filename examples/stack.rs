// Corion on top, Chromium below, both at half size with a divider.
fn main() {
    let a = tiny_skia::Pixmap::decode_png(&std::fs::read("taberna.png").unwrap()).unwrap();
    let b = tiny_skia::Pixmap::decode_png(&std::fs::read("taberna.ref.png").unwrap()).unwrap();
    let width = 720u32;
    let height = 450u32;
    let mut out = tiny_skia::Pixmap::new(width, height * 2 + 8).unwrap();
    out.fill(tiny_skia::Color::from_rgba8(255, 0, 128, 255));
    let mut data = out.data().to_vec();
    let stride = (width * 4) as usize;
    for (source, offset_y) in [(&a, 0u32), (&b, height + 8)] {
        for row in 0..height {
            for column in 0..width {
                let sx = column * 2;
                let sy = row * 2;
                if sx >= source.width() || sy >= source.height() {
                    continue;
                }
                let index = ((sy * source.width() + sx) * 4) as usize;
                let target = (offset_y as usize + row as usize) * stride + (column * 4) as usize;
                data[target] = source.data()[index];
                data[target + 1] = source.data()[index + 1];
                data[target + 2] = source.data()[index + 2];
                data[target + 3] = 255;
            }
        }
    }
    let pixmap = tiny_skia::Pixmap::from_vec(data, tiny_skia::IntSize::from_wh(width, height * 2 + 8).unwrap()).unwrap();
    std::fs::write("comparacion.png", pixmap.encode_png().unwrap()).unwrap();
    println!("comparacion.png");
}