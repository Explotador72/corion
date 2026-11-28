fn main() {
    let a = std::env::args().nth(1).expect("png");
    let x: u32 = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(0);
    let y: u32 = std::env::args().nth(3).and_then(|v| v.parse().ok()).unwrap_or(0);
    let pixmap = tiny_skia::Pixmap::decode_png(&std::fs::read(&a).unwrap()).unwrap();
    let index = ((y * pixmap.width() + x) * 4) as usize;
    let data = pixmap.data();
    println!("{}: rgb({}, {}, {})", a, data[index], data[index + 1], data[index + 2]);
}