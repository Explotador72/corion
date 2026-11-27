//! End-to-end: markup in, pixels out, asserted at known coordinates.
//!
//! These tests are the contract of milestone 1: if layout or painting drifts,
//! they fail with a coordinate, not with "the screenshot looks off".

use tiny_skia::Color;

fn pixel(png: &[u8], width: u32, x: u32, y: u32) -> (u8, u8, u8, u8) {
    // Decode through tiny-skia so the test reads the same buffer the renderer wrote.
    let pixmap = tiny_skia::Pixmap::decode_png(png).expect("valid png");
    let index = ((y * width + x) * 4) as usize;
    let data = pixmap.data();
    (data[index], data[index + 1], data[index + 2], data[index + 3])
}

fn render(markup: &str, width: u32, height: u32) -> Vec<u8> {
    let document = corion::render(markup, width, height).expect("render");
    document
}

#[test]
fn a_flex_row_places_children_left_to_right() {
    let png = render(
        r#"<div style="display:flex; gap:10px; padding:10px; background:#000000;">
             <div style="width:50px; height:50px; background:#ff0000;"></div>
             <div style="width:50px; height:50px; background:#00ff00;"></div>
           </div>"#,
        200,
        100,
    );

    // First box starts at the padding edge and is red.
    assert_eq!(pixel(&png, 200, 20, 20), (255, 0, 0, 255));
    // The gap separates it from the second box, which is green.
    assert_eq!(pixel(&png, 200, 80, 20), (0, 255, 0, 255));
    // The gap itself shows the parent's background.
    assert_eq!(pixel(&png, 200, 65, 20), (0, 0, 0, 255));
}

#[test]
fn a_column_stacks_children_and_centers_them() {
    let png = render(
        r#"<div style="display:flex; flex-direction:column; gap:10px; padding:10px; align-items:center; background:#000000;">
             <div style="width:40px; height:40px; background:#0000ff;"></div>
             <div style="width:40px; height:40px; background:#ffff00;"></div>
           </div>"#,
        100,
        200,
    );

    assert_eq!(pixel(&png, 100, 50, 20), (0, 0, 255, 255));
    assert_eq!(pixel(&png, 100, 50, 80), (255, 255, 0, 255));
}

#[test]
fn border_radius_relieves_the_corner() {
    let png = render(
        r#"<div style="padding:10px; background:#000000;">
             <div style="width:80px; height:80px; background:#ff0000; border-radius:40px;"></div>
           </div>"#,
        120,
        120,
    );

    // The centre is painted, the top-left corner of the box is not.
    assert_eq!(pixel(&png, 120, 50, 50), (255, 0, 0, 255));
    assert_eq!(pixel(&png, 120, 11, 11), (0, 0, 0, 255));
}

#[test]
fn percentages_resolve_against_the_parent() {
    // A percentage height needs a definite parent height, exactly like CSS.
    let png = render(
        r#"<div style="height:100px; background:#000000;">
             <div style="width:50%; height:50%; background:#00ffff;"></div>
           </div>"#,
        100,
        100,
    );

    assert_eq!(pixel(&png, 100, 10, 10), (0, 255, 255, 255));
    assert_eq!(pixel(&png, 100, 80, 80), (0, 0, 0, 255));
}

#[test]
fn the_same_markup_renders_the_same_bytes() {
    let markup = r#"<div style="display:flex; gap:4px; padding:8px; background:#111111;">
                      <div style="width:20px; height:20px; background:#222222;"></div>
                    </div>"#;
    assert_eq!(render(markup, 64, 64), render(markup, 64, 64));
}

#[test]
fn a_malformed_document_is_an_error_not_a_guess() {
    assert!(corion::render("<div><span></div>", 10, 10).is_err());
}

#[allow(dead_code)]
fn unused_color_reference() -> Color {
    Color::from_rgba8(0, 0, 0, 0)
}
