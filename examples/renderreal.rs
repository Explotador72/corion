// Render the captured real cards with Corion, at the exact size the real app gave
// them, and report what could not be rendered.
//
//   cargo run --example renderreal -- real corion
use std::fs;
use std::path::Path;

fn main() {
    let real_dir = std::env::args().nth(1).unwrap_or_else(|| "real".into());
    let out_dir = std::env::args().nth(2).unwrap_or_else(|| "corion".into());
    fs::create_dir_all(&out_dir).expect("out dir");

    let manifest = fs::read_to_string(Path::new(&real_dir).join("manifest.json")).unwrap_or_default();
    let sizes = parse_manifest(&manifest);
    if sizes.is_empty() {
        eprintln!("no manifest in {real_dir}");
        return;
    }

    let background = tiny_skia::Color::from_rgba8(8, 8, 15, 255);
    let mut ok = 0;
    let mut entries: Vec<&(String, u32, u32)> = sizes.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, width, height) in entries {
        let markup = match fs::read_to_string(Path::new(&real_dir).join(format!("{name}.html"))) {
            Ok(markup) => markup,
            Err(error) => {
                println!("{name:<22} no markup: {error}");
                continue;
            }
        };
        let body = match markup.find("<body") {
            Some(start) => match markup[start..].find('>') {
                Some(open) => {
                    let rest = &markup[start + open + 1..];
                    match rest.rfind("</body>") {
                        Some(end) => rest[..end].to_string(),
                        None => rest.to_string(),
                    }
                }
                None => markup.clone(),
            },
            None => markup.clone(),
        };

        // The stylesheet lives in the head of the captured page: keep it, or the
        // card renders with the engine's defaults.
        let mut styles = String::new();
        let mut rest = markup.as_str();
        while let Some(start) = rest.find("<style>") {
            let after = &rest[start + 7..];
            let Some(end) = after.find("</style>") else { break };
            styles.push_str("<style>");
            styles.push_str(&after[..end]);
            styles.push_str("</style>");
            rest = &after[end + 8..];
        }

        let page = format!("{styles}{body}");
        match corion::render_with(&page, *width, *height, background, corion::Resources::new()) {
            Ok(png) => {
                let path = Path::new(&out_dir).join(format!("{name}.png"));
                if fs::write(&path, png).is_ok() {
                    ok += 1;
                }
            }
            Err(error) => println!("{name:<22} render: {}", first_line(&error)),
        }
    }
    println!("{ok} of {} rendered at their real size", sizes.len());
}

fn parse_manifest(text: &str) -> Vec<(String, u32, u32)> {
    let mut out = Vec::new();
    for object in text.split('{').skip(1) {
        let Some(id) = field(object, "\"id\"") else { continue };
        let Some(width) = field(object, "\"width\"").and_then(|value| value.parse().ok()) else {
            continue;
        };
        let Some(height) = field(object, "\"height\"").and_then(|value| value.parse().ok()) else {
            continue;
        };
        out.push((id, width, height));
    }
    out
}

fn field(object: &str, key: &str) -> Option<String> {
    let after = object.split(key).nth(1)?;
    let value = after.split(':').nth(1)?.trim_start();
    if let Some(rest) = value.strip_prefix('"') {
        return rest.split('"').next().map(|text| text.to_string());
    }
    let digits: String = value.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() { None } else { Some(digits) }
}

fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or("");
    if line.len() > 90 { format!("{}...", &line[..90]) } else { line.to_string() }
}