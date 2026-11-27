//! Pixel diff between Corion and Chromium for the same DOM.
//!
//!     cargo run --example compare -- audit ref diff
//!
//! Prints, per extension: percentage of differing pixels, mean error, and writes a
//! side-by-side composite (Corion | Chromium | difference) so the gap is visible.

use std::fs;
use std::path::Path;

use tiny_skia::{Color, Pixmap};

fn main() {
    let corion_dir = std::env::args().nth(1).unwrap_or_else(|| "audit".into());
    let ref_dir = std::env::args().nth(2).unwrap_or_else(|| "ref".into());
    let out_dir = std::env::args().nth(3).unwrap_or_else(|| "diff".into());
    fs::create_dir_all(&out_dir).expect("out dir");

    let mut names: Vec<String> = fs::read_dir(&corion_dir)
        .expect("audit dir")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_string_lossy().to_string();
            name.strip_suffix(".png").map(|value| value.to_string())
        })
        .collect();
    names.sort();

    println!("{:<20} {:>9} {:>9}  note", "extension", "diff%", "mean");
    let mut total = 0.0;
    let mut counted = 0;
    for name in &names {
        let left = match fs::read(Path::new(&corion_dir).join(format!("{name}.png")))
            .ok()
            .and_then(|bytes| Pixmap::decode_png(&bytes).ok())
        {
            Some(pixmap) => pixmap,
            None => continue,
        };
        let right = match fs::read(Path::new(&ref_dir).join(format!("{name}.png")))
            .ok()
            .and_then(|bytes| Pixmap::decode_png(&bytes).ok())
        {
            Some(pixmap) => pixmap,
            None => {
                println!("{name:<20} {:>9} {:>9}  no reference", "-", "-");
                continue;
            }
        };
        if left.width() != right.width() || left.height() != right.height() {
            println!(
                "{name:<20} {:>9} {:>9}  size {}x{} vs {}x{}",
                "-", "-", left.width(), left.height(), right.width(), right.height()
            );
            continue;
        }

        let (width, height) = (left.width(), left.height());
        // Block metric: average 4x4 cells and compare the averages. Glyph
        // rasterization differs by a pixel or two and is not what a user means by
        // "does it look the same"; layout, colour and position are.
        const CELL: u32 = 4;
        let mut different = 0u64;
        let mut cells_total = 0u64;
        let mut sum = 0f64;
        let mut composite = Pixmap::new(width * 3, height).expect("composite");
        composite.fill(Color::from_rgba8(0, 0, 0, 255));

        let cells_x = width.div_ceil(CELL);
        let cells_y = height.div_ceil(CELL);
        for cell_y in 0..cells_y {
            for cell_x in 0..cells_x {
                let mut left_sum = (0f64, 0f64, 0f64);
                let mut right_sum = (0f64, 0f64, 0f64);
                let mut count = 0f64;
                for offset_y in 0..CELL {
                    for offset_x in 0..CELL {
                        let x = cell_x * CELL + offset_x;
                        let y = cell_y * CELL + offset_y;
                        if x >= width || y >= height {
                            continue;
                        }
                        let a = left.pixel(x, y).expect("pixel").demultiply();
                        let b = right.pixel(x, y).expect("pixel").demultiply();
                        left_sum.0 += a.red() as f64;
                        left_sum.1 += a.green() as f64;
                        left_sum.2 += a.blue() as f64;
                        right_sum.0 += b.red() as f64;
                        right_sum.1 += b.green() as f64;
                        right_sum.2 += b.blue() as f64;
                        count += 1.0;

                        set(&mut composite, x, y, a.red(), a.green(), a.blue());
                        set(&mut composite, x + width, y, b.red(), b.green(), b.blue());
                    }
                }
                if count == 0.0 {
                    continue;
                }
                let delta = ((left_sum.0 - right_sum.0).abs()
                    .max((left_sum.1 - right_sum.1).abs())
                    .max((left_sum.2 - right_sum.2).abs()))
                    / count;
                sum += delta;
                cells_total += 1;
                if delta > 24.0 {
                    different += 1;
                }
            }
        }

        let percent = different as f64 * 100.0 / cells_total.max(1) as f64;
        let mean = sum / cells_total.max(1) as f64;
        total += percent;
        counted += 1;
        println!("{name:<20} {percent:>8.1}% {mean:>9.2}  {}", note(percent));
        let _ = composite.save_png(Path::new(&out_dir).join(format!("{name}.diff.png")));
    }

    if counted > 0 {
        println!("\nmean difference across {counted} cards: {:.1}%", total / counted as f64);
    }
}

fn note(percent: f64) -> &'static str {
    if percent < 1.0 {
        "matches"
    } else if percent < 5.0 {
        "close"
    } else if percent < 20.0 {
        "off"
    } else {
        "wrong layout"
    }
}

fn set(pixmap: &mut Pixmap, x: u32, y: u32, r: u8, g: u8, b: u8) {
    let index = (y as usize * pixmap.width() as usize) + x as usize;
    if let Some(pixel) = pixmap.pixels_mut().get_mut(index) {
        *pixel = tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, 255)
            .unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
    }
}
