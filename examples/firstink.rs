// The first row with real ink in a region, for both renders: where a line of text starts.
fn first_ink(pixmap: &tiny_skia::Pixmap, x: u32, y: u32, width: u32, height: u32) -> Option<u32> {
    // The background is whatever sits just left of the region, inside the same block.
    let background = {
        let data = pixmap.data();
        let column = x.saturating_sub(3).min(pixmap.width() - 1);
        let index = ((y * pixmap.width() + column) * 4) as usize;
        data[index] as i32 + data[index + 1] as i32 + data[index + 2] as i32
    };
    for row in y..(y + height).min(pixmap.height()) {
        let mut count = 0;
        for column in x..(x + width).min(pixmap.width()) {
            let index = ((row * pixmap.width() + column) * 4) as usize;
            let data = pixmap.data();
            let brightness = data[index] as i32 + data[index + 1] as i32 + data[index + 2] as i32;
            if (brightness - background).abs() > 120 {
                count += 1;
            }
        }
        if count >= 6 {
            return Some(row);
        }
    }
    None
}

fn main() {
    let file = |index: usize, fallback: &str| -> String {
        std::env::args().nth(index).unwrap_or_else(|| fallback.to_string())
    };
    let a = tiny_skia::Pixmap::decode_png(&std::fs::read(file(5, "taberna.png")).unwrap()).unwrap();
    let b = tiny_skia::Pixmap::decode_png(&std::fs::read(file(6, "taberna.ref.png")).unwrap()).unwrap();
    let argument = |index: usize, fallback: u32| -> u32 {
        std::env::args()
            .nth(index)
            .and_then(|value| value.parse().ok())
            .unwrap_or(fallback)
    };
    let (x, y, width, height) = (
        argument(1, 161),
        argument(2, 240),
        argument(3, 300),
        argument(4, 40),
    );
    println!(
        "corion {:?} | chromium {:?}",
        first_ink(&a, x, y, width, height),
        first_ink(&b, x, y, width, height)
    );
}
