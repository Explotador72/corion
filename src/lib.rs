//! Corion: CoreFrame's own renderer.
//!
//! Markup in, pixels out. The engine that replaces a browser has to prove layout,
//! text and painting before it owns a window.

pub mod dom;
pub mod document;
pub mod layout;
pub mod paint;
pub mod script;
pub mod style;
pub mod stylesheet;
pub mod text;

use tiny_skia::Color;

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
    let document = dom::parse(markup)?;
    let mut engine = text::TextEngine::new();
    let laid_out = layout::layout(&document, width as f32, height as f32, &mut engine)?;
    let pixmap = paint::paint(&laid_out, width, height, background, &mut engine)?;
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
