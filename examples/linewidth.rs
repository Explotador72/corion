// The rightmost ink in a band of rows: how far a line of text actually reaches.
fn main() {
    let file = |index: usize, fallback: &str| -> String {
        std::env::args().nth(index).unwrap_or_else(|| fallback.to_string())
    };
    let number = |index: usize, fallback: u32| -> u32 {
        std::env::args()
            .nth(index)
            .and_then(|value| value.parse().ok())
            .unwrap_or(fallback)
    };
    let left = number(1, 0);
    let top = number(2, 0);
    let width = number(3, 800);
    let height = number(4, 30);
    let a = tiny_skia::Pixmap::decode_png(&std::fs::read(file(5, "taberna.png")).unwrap()).unwrap();
    let b = tiny_skia::Pixmap::decode_png(&std::fs::read(file(6, "taberna.ref.png")).unwrap()).unwrap();

    let last_ink = |pixmap: &tiny_skia::Pixmap| -> Option<u32> {
        let data = pixmap.data();
        let column = (left + 2).min(pixmap.width() - 1);
        let index = ((top * pixmap.width() + column) * 4) as usize;
        let background = data[index] as i32 + data[index + 1] as i32 + data[index + 2] as i32;
        let mut last = None;
        for row in top..(top + height).min(pixmap.height()) {
            for column in left..(left + width).min(pixmap.width()) {
                let index = ((row * pixmap.width() + column) * 4) as usize;
                let brightness =
                    data[index] as i32 + data[index + 1] as i32 + data[index + 2] as i32;
                let _ = background;
                // Text here is cream on a dark card: a brightness test beats a delta.
                if brightness > 430 {
                    last = Some(column);
                }
            }
        }
        last
    };
    println!(
        "corion {:?} | chromium {:?}",
        last_ink(&a),
        last_ink(&b)
    );
}
