// What does the engine paint for one tile of msd_deck, and what does the capture have?
fn main() {
    for name in ["corion/msd_deck.png", "realref/msd_deck.png"] {
        match std::fs::read(name).ok().and_then(|bytes| tiny_skia::Pixmap::decode_png(&bytes).ok()) {
            Some(pixmap) => {
                let data = pixmap.data();
                let index = ((70 * pixmap.width() + 120) * 4) as usize;
                println!("{name}: ({}, {}, {}, {})", data[index], data[index + 1], data[index + 2], data[index + 3]);
            }
            None => println!("{name}: no se pudo leer"),
        }
    }
}