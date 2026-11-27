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
        let mut different = 0u64;
        let mut sum = 0f64;
        let mut composite = Pixmap::new(width * 3, height).expect("composite");
        composite.fill(Color::from_rgba8(0, 0, 0, 255));

        for y in 0..height {
            for x in 0..width {
                let a = left.pixel(x, y).expect("pixel").demultiply();
                let b = right.pixel(x, y).expect("pixel").demultiply();
                let delta = (a.red() as i32 - b.red() as i32)
                    .abs()
                    .max((a.green() as i32 - b.green() as i32).abs())
                    .max((a.blue() as i32 - b.blue() as i32).abs());
                sum += delta as f64;
                if delta > 24 {
                    different += 1;
                }
                set(&mut composite, x, y, a.red(), a.green(), a.blue());
                set(&mut composite, x + width, y, b.red(), b.green(), b.blue());
                let heat = (delta * 3).min(255) as u8;
                set(&mut composite, x + width * 2, y, heat, if delta > 24 { 0 } else { heat / 3 }, 0);
            }
        }

        let total_pixels = (width * height) as f64;
        let percent = different as f64 * 100.0 / total_pixels;
        let mean = sum / total_pixels;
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
