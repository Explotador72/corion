//! Corion: CoreFrame's own renderer.
//!
//! Markup in, pixels out. The engine that replaces a browser has to prove layout,
//! text and painting before it owns a window.

pub mod dom;
pub mod document;
pub mod image;
pub mod layout;
pub mod paint;
pub mod script;
pub mod style;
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
    let document = dom::parse(markup)?;
    let mut engine = text::TextEngine::new();
    let laid_out = layout::layout_with(&document, width as f32, height as f32, &mut engine, &mut resources)?;
    let pixmap = paint::paint(&laid_out, width, height, background, &mut engine, &mut resources)?;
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
