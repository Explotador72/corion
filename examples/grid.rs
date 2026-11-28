// Every real card as Corion (top) over Chromium (bottom), four pairs per row.
//
//   cargo run --example grid -- out.png 150 corion realref
use tiny_skia::{Color, Pixmap};

use corion::text::{TextEngine, TextStyle};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or_else(|| "grid.png".into());
    let cell_width: u32 = args.get(1).and_then(|value| value.parse().ok()).unwrap_or(150);
    let left_dir = args.get(2).cloned().unwrap_or_else(|| "corion".into());
    let right_dir = args.get(3).cloned().unwrap_or_else(|| "realref".into());

    let mut names: Vec<String> = std::fs::read_dir(&left_dir)
        .map(|entries| {
            entries
                .filter_map(|entry| {
                    let path = entry.ok()?.path();
                    let name = path.file_name()?.to_string_lossy().to_string();
                    name.strip_suffix(".png").map(|value| value.to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    if names.is_empty() {
        eprintln!("no cards in {left_dir}");
        return;
    }

    let columns = 6usize;
    let rows = names.len().div_ceil(columns);
    let cell_height = (cell_width as f32 * 262.0 / 262.0) as u32;
    let label = 16u32;
    let gap = 6u32;
    let width = columns as u32 * (cell_width * 2 + gap) + gap;
    let height = rows as u32 * (label + cell_height + gap) + gap;

    let mut canvas = Pixmap::new(width, height).expect("canvas");
    canvas.fill(Color::from_rgba8(9, 9, 16, 255));

    let mut engine = TextEngine::new();
    let style = TextStyle {
        italic: false, letter_spacing: 0.0, shadows: Vec::new(), font_size: 11.0,
        line_height: 13.0,
        color: Color::from_rgba8(232, 232, 244, 255),
        weight: 600,
        align: corion::style::TextAlign::Left,
        opacity: 1.0,
        family: None,
        background: None,
        uppercase: false,
    };

    for (index, name) in names.iter().enumerate() {
        let column = index % columns;
        let row = index / columns;
        let x = gap + column as u32 * (cell_width * 2 + gap);
        let y = gap + row as u32 * (label + cell_height + gap);

        engine.draw(&mut canvas, name, &style, x as f32, y as f32, (cell_width * 2) as f32, None);

        for (dir, target_x) in [(left_dir.clone(), x), (right_dir.clone(), x + cell_width)] {
            let path = format!("{dir}/{name}.png");
            let Some(source) = std::fs::read(&path)
                .ok()
                .and_then(|bytes| Pixmap::decode_png(&bytes).ok())
            else {
                continue;
            };
            scale_into(&mut canvas, &source, target_x, y + label, cell_width, cell_height);
        }

        for draw_y in y..y + label + cell_height {
            set(&mut canvas, x + cell_width - 1, draw_y, 30, 30, 50);
        }
    }

    canvas.save_png(&out).expect("write");
    println!("{out}: {width}x{height} ({rows} rows, {} cards)", names.len());
}

fn scale_into(canvas: &mut Pixmap, source: &Pixmap, x: u32, y: u32, width: u32, height: u32) {
    let sw = source.width() as f32;
    let sh = source.height() as f32;
    for target_y in 0..height {
        for target_x in 0..width {
            let source_x = ((target_x as f32 / width as f32 * sw) as u32).min(source.width() - 1);
            let source_y = ((target_y as f32 / height as f32 * sh) as u32).min(source.height() - 1);
            if let Some(pixel) = source.pixel(source_x, source_y) {
                let color = pixel.demultiply();
                set(canvas, x + target_x, y + target_y, color.red(), color.green(), color.blue());
            }
        }
    }
}

fn set(pixmap: &mut Pixmap, x: u32, y: u32, r: u8, g: u8, b: u8) {
    if x >= pixmap.width() || y >= pixmap.height() {
        return;
    }
    let index = (y as usize * pixmap.width() as usize) + x as usize;
    if let Some(pixel) = pixmap.pixels_mut().get_mut(index) {
        *pixel = tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, 255)
            .unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
    }
}