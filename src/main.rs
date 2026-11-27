//! Command line entry point.
//!
//!     corion render --out demo.png --size 640x360
//!     corion render --in page.html --out page.png --size 1280x720
//!
//! With no `--in` it renders the built-in fixture, which exists so the engine can
//! be exercised (and diffed) without a dashboard.

const DEFAULT_MARKUP: &str = r#"
<div style="display:flex; flex-direction:column; gap:12px; padding:16px; background:#0d0d1a;">
  <div style="display:flex; gap:12px; height:80px;">
    <div style="width:120px; background:#00d4ff; border-radius:8px;"></div>
    <div style="width:120px; background:#26d97f; border-radius:8px;"></div>
    <div style="width:120px; background:#ff3355; border-radius:24px;"></div>
  </div>
  <div style="display:flex; gap:12px; justify-content:center; height:60px; background:#14142a; border-radius:10px;">
    <div style="width:40px; background:#00d4ff; border-radius:6px;"></div>
    <div style="width:40px; background:#00d4ff; border-radius:6px;"></div>
  </div>
</div>
"#;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("render") {
        usage();
        std::process::exit(2);
    }

    let mut input: Option<String> = None;
    let mut output = "corion.png".to_string();
    let mut width = 640u32;
    let mut height = 360u32;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--in" => {
                input = args.get(i + 1).cloned();
                i += 2;
            }
            "--out" => {
                if let Some(value) = args.get(i + 1) {
                    output = value.clone();
                }
                i += 2;
            }
            "--size" => {
                if let Some(value) = args.get(i + 1) {
                    if let Some((w, h)) = value.split_once('x') {
                        width = w.parse().unwrap_or(width);
                        height = h.parse().unwrap_or(height);
                    }
                }
                i += 2;
            }
            other => {
                eprintln!("corion: unknown argument {other}");
                usage();
                std::process::exit(2);
            }
        }
    }

    let markup = match input {
        Some(path) => match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("corion: cannot read {path}: {err}");
                std::process::exit(1);
            }
        },
        None => DEFAULT_MARKUP.to_string(),
    };

    match corion::render(&markup, width, height) {
        Ok(png) => match std::fs::write(&output, png) {
            Ok(()) => println!("corion: {width}x{height} -> {output}"),
            Err(err) => {
                eprintln!("corion: cannot write {output}: {err}");
                std::process::exit(1);
            }
        },
        Err(err) => {
            eprintln!("corion: {err}");
            std::process::exit(1);
        }
    }
}

fn usage() {
    eprintln!("usage: corion render [--in <file.html>] [--out <out.png>] [--size <WxH>]");
}
