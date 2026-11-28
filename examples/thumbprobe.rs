fn main() {
    let payload = std::fs::read_to_string("thumb.b64").unwrap();
    let bytes = corion::image::debug_base64(payload.trim()).expect("base64");
    let pixmap = tiny_skia::Pixmap::decode_png(&bytes).expect("png");
    let data = pixmap.data();
    let mut counts = std::collections::HashMap::new();
    for pixel in data.chunks_exact(4) {
        let key = (pixel[0] / 32, pixel[1] / 32, pixel[2] / 32, pixel[3] / 32);
        *counts.entry(key).or_insert(0usize) += 1;
    }
    let mut top: Vec<_> = counts.into_iter().collect();
    top.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    println!("size {}x{}", pixmap.width(), pixmap.height());
    for ((r, g, b, a), count) in top.iter().take(4) {
        println!("bucket rgb({}..{},{}..{},{}..{}) a{} x{}", r*32, r*32+31, g*32, g*32+31, b*32, b*32+31, a*32, count);
    }
}