// Decode the two data URIs of tiny12.html and print the pixels tiny-skia sees.
fn main() {
    let html = std::fs::read_to_string("tiny12.html").unwrap();
    let mut start = 0;
    let mut index = 0;
    while let Some(position) = html[start..].find("base64,") {
        let begin = start + position + "base64,".len();
        let end = html[begin..].find('"').unwrap() + begin;
        index += 1;
        let payload = &html[begin..end];
        let bytes = corion::image::debug_base64(payload).expect("base64");
        match tiny_skia::Pixmap::decode_png(&bytes) {
            Ok(pixmap) => {
                let data = pixmap.data();
                println!(
                    "image {index}: {}x{} pixel0 = ({}, {}, {}, {})",
                    pixmap.width(),
                    pixmap.height(),
                    data[0],
                    data[1],
                    data[2],
                    data[3]
                );
            }
            Err(error) => println!("image {index}: decode error {error:?}"),
        }
        start = end;
    }
}