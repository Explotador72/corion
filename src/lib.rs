//! Corion: CoreFrame's own renderer.
//!
//! Markup in, pixels out. The engine that replaces a browser has to prove layout,
//! text and painting before it owns a window.

pub mod dom;
pub mod canvas;
pub mod document;
pub mod image;
pub mod layout;
pub mod paint;
pub mod script;
pub mod style;
pub mod svg;
pub mod stylesheet;
pub mod text;

use tiny_skia::Color;

pub use image::{Resolver, Resources};

/// Parse, lay out and paint a document, returning the encoded PNG.
pub fn render(markup: &str, width: u32, height: u32) -> Result<Vec<u8>, String> {
    render_on(markup, width, height, Color::from_rgba8(0, 0, 0, 255))
}

/// Same, with an explicit background colour.
pub fn render_on(
    markup: &str,
    width: u32,
    height: u32,
    background: Color,
) -> Result<Vec<u8>, String> {
    render_with(markup, width, height, background, Resources::new())
}

/// Same, with a resolver that turns an src into image bytes for the host.
pub fn render_with(
    markup: &str,
    width: u32,
    height: u32,
    background: Color,
    mut resources: Resources,
) -> Result<Vec<u8>, String> {
    render_with_canvas(markup, width, height, background, resources, Vec::new())
}

/// Same, with the operations a page's canvas recorded.
pub fn render_with_canvas(
    markup: &str,
    width: u32,
    height: u32,
    background: Color,
    mut resources: Resources,
    canvases: Vec<Vec<canvas::Op>>,
) -> Result<Vec<u8>, String> {
    let document = dom::parse(markup)?;
    let mut engine = text::TextEngine::new();
    let laid_out = layout::layout_with(&document, width as f32, height as f32, &mut engine, &mut resources)?;
    let pixmap = paint::paint(&laid_out, width, height, background, &mut engine, &mut resources, &canvases)?;
    pixmap.encode_png().map_err(|e| format!("png: {e}"))
}

/// Render a live document after a script has mutated it.
pub fn render_document(
    document: &document::Document,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    render(&document.to_markup(), width, height)
}

/// Same, with images resolvable through the host.
pub fn render_document_with(
    document: &document::Document,
    width: u32,
    height: u32,
    resources: Resources,
) -> Result<Vec<u8>, String> {
    render_with(
        &document.to_markup(),
        width,
        height,
        Color::from_rgba8(0, 0, 0, 255),
        resources,
    )
}

/// Render an HTML file from disk: relative stylesheets are inlined and relative
/// images resolve against its folder, which is what a person means by "open this
/// file with the engine".
pub fn render_file(path: &std::path::Path, width: u32, height: u32) -> Result<Vec<u8>, String> {
    let markup = std::fs::read_to_string(path).map_err(|error| format!("cannot read: {error}"))?;
    let folder = path.parent().map(|parent| parent.to_path_buf()).unwrap_or_default();

    // <link rel="stylesheet" href="..."> becomes a <style> block when it is local.
    let mut page = String::with_capacity(markup.len());
    let mut rest = markup.as_str();
    while let Some(start) = rest.find("<link") {
        let Some(end) = rest[start..].find('>').map(|offset| start + offset) else { break };
        let tag = &rest[start..=end];
        page.push_str(&rest[..start]);
        let href = tag
            .split("href=\"")
            .nth(1)
            .and_then(|after| after.split('"').next());
        let is_stylesheet = tag.contains("stylesheet");
        match href {
            Some(href) if is_stylesheet && !href.starts_with("http") && !href.starts_with("data:") => {
                if let Ok(css) = std::fs::read_to_string(folder.join(href)) {
                    page.push_str("<style>");
                    page.push_str(&css);
                    page.push_str("</style>");
                }
            }
            _ => {}
        }
        rest = &rest[end + 1..];
    }
    page.push_str(rest);

    let resources = Resources::with_resolver(Box::new(move |src: &str| {
        if src.starts_with("http") || src.starts_with("data:") {
            return None;
        }
        let candidate = src.trim_start_matches('/');
        std::fs::read(folder.join(candidate)).ok().or_else(|| {
            folder
                .parent()
                .and_then(|parent| std::fs::read(parent.join(candidate)).ok())
        })
    }));

    // A browser runs the page's scripts before painting, and a page that reveals its
    // content from JavaScript needs the same treatment.
    let mut document = document::Document::from_markup(&page)?;
    let scripts = collect_scripts(&document);
    for source in scripts {
        let fetch: script::FetchFn = Box::new(|_method, url, _body| {
            Err(format!("no network in a local shot: {url}"))
        });
        let current = std::mem::take(&mut document);
        match script::run(&source, current, fetch) {
            Ok(next) => document = next,
            Err(error) => {
                eprintln!("corion: page script failed: {error}");
                document = document::Document::from_markup(&page)?;
            }
        }
    }

    let markup = document.to_markup();
    if let Some(path) = std::env::var_os("CORION_DUMP_HTML") {
        let _ = std::fs::write(path, &markup);
    }
    let canvases = document.canvas.clone();
    render_with_canvas(&markup, width, height, Color::from_rgba8(0, 0, 0, 255), resources, canvases)
}

/// Every <script> text in the document, in order.
fn collect_scripts(document: &document::Document) -> Vec<String> {
    let mut out = Vec::new();
    for index in 0..document.len() {
        if let Some(element) = document.get(document::NodeId(index)) {
            if element.tag.eq_ignore_ascii_case("script") && !element.text.trim().is_empty() {
                out.push(element.text.clone());
            }
        }
    }
    out
}
