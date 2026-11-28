// Stack the diff composites into one image with a label per row.
//
//   cargo run --example montage -- out.png dirsync diff/dirsync.diff.png ...
use tiny_skia::{Color, Pixmap};

use corion::text::{TextEngine, TextStyle};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or_else(|| "montage.png".into());
    let mut rows: Vec<(String, Pixmap)> = Vec::new();
    let mut index = 1;
    while index + 1 < args.len() {
        let label = args[index].clone();
        let path = args[index + 1].clone();
        index += 2;
        match std::fs::read(&path).ok().and_then(|bytes| Pixmap::decode_png(&bytes).ok()) {
            Some(pixmap) => rows.push((label, pixmap)),
            None => eprintln!("missing {path}"),
        }
    }
    if rows.is_empty() {
        eprintln!("nothing to montage");
        return;
    }

    let width = rows.iter().map(|(_, pixmap)| pixmap.width()).max().unwrap_or(0);
    let label_height = 22u32;
    let total: u32 = rows
        .iter()
        .map(|(_, pixmap)| pixmap.height() + label_height)
        .sum();

    let mut canvas = Pixmap::new(width, total).expect("canvas");
    canvas.fill(Color::from_rgba8(9, 9, 16, 255));

    let mut engine = TextEngine::new();
    let style = TextStyle {
        italic: false, letter_spacing: 0.0, shadows: Vec::new(), font_size: 13.0,
        line_height: 16.0,
        color: Color::from_rgba8(232, 232, 244, 255),
        weight: 600,
        align: corion::style::TextAlign::Left,
        opacity: 1.0,
        family: None,
        background: None,
        uppercase: false,
    };

    let mut y = 0u32;
    for (label, pixmap) in &rows {
        // Label strip, then the row itself.
        let mut strip = Pixmap::new(width, label_height).expect("strip");
        strip.fill(Color::from_rgba8(20, 20, 34, 255));
        engine.draw(&mut strip, label, &style, 8.0, 3.0, width as f32 - 16.0, None);
        blit(&mut canvas, &strip, 0, y);
        y += label_height;
        blit(&mut canvas, pixmap, 0, y);
        y += pixmap.height();
    }

    canvas.save_png(&out).expect("write");
    println!("{out}: {width}x{total}");
}

fn blit(canvas: &mut Pixmap, source: &Pixmap, x: u32, y: u32) {
    for row in 0..source.height() {
        for column in 0..source.width() {
            let Some(pixel) = source.pixel(column, row) else { continue };
            let target_x = x + column;
            let target_y = y + row;
            if target_x < canvas.width() && target_y < canvas.height() {
                let index = (target_y as usize * canvas.width() as usize) + target_x as usize;
                if let Some(target) = canvas.pixels_mut().get_mut(index) {
                    *target = pixel;
                }
            }
        }
    }
}
