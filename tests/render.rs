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

// ── milestone 2: text ────────────────────────────────────────────────

/// Count pixels that differ from the background inside a rect.
fn ink_in(png: &[u8], width: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let pixmap = tiny_skia::Pixmap::decode_png(png).expect("valid png");
    let data = pixmap.data();
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let index = ((y * width + x) * 4) as usize;
            if data[index] > 8 || data[index + 1] > 8 || data[index + 2] > 8 {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn text_paints_ink_inside_its_box() {
    let png = render(
        r#"<div style="padding:10px; background:#000000;">
             <div style="font-size:24px; color:#ffffff;">Corion</div>
           </div>"#,
        200,
        80,
    );
    let ink = ink_in(&png, 200, 10, 10, 190, 70);
    assert!(ink > 50, "expected glyphs, found {ink} painted pixels");
    // The text must not paint outside its own padding.
    assert_eq!(ink_in(&png, 200, 0, 0, 200, 4), 0);
}

#[test]
fn a_longer_string_needs_more_width() {
    let narrow = render(
        r#"<div style="padding:0px; background:#000000;"><div style="font-size:16px; color:#ffffff;">ab</div></div>"#,
        400,
        60,
    );
    let wide = render(
        r#"<div style="padding:0px; background:#000000;"><div style="font-size:16px; color:#ffffff;">abababababab</div></div>"#,
        400,
        60,
    );
    let narrow_ink = ink_in(&narrow, 400, 0, 0, 400, 60);
    let wide_ink = ink_in(&wide, 400, 0, 0, 400, 60);
    assert!(wide_ink > narrow_ink, "wide={wide_ink} narrow={narrow_ink}");
}

#[test]
fn text_wraps_when_the_box_is_narrow_and_grows_in_height() {
    let png = render(
        r#"<div style="width:60px; background:#000000;"><div style="font-size:14px; color:#ffffff;">alpha beta gamma delta epsilon</div></div>"#,
        200,
        200,
    );
    // Ink on at least two different rows separated by more than one line.
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("valid png");
    let data = pixmap.data();
    let mut rows = Vec::new();
    for y in 0..200u32 {
        let mut any = false;
        for x in 0..60u32 {
            let index = ((y * 200 + x) * 4) as usize;
            if data[index] > 8 || data[index + 1] > 8 || data[index + 2] > 8 {
                any = true;
                break;
            }
        }
        if any {
            rows.push(y);
        }
    }
    assert!(rows.len() > 20, "expected wrapped lines, got {} ink rows", rows.len());
    assert!(*rows.last().unwrap() > 20, "text should span more than a line");
}

#[test]
fn the_text_colour_is_used() {
    let png = render(
        r#"<div style="padding:0px; background:#000000;"><div style="font-size:32px; color:#ff0000;">INK</div></div>"#,
        160,
        60,
    );
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("valid png");
    let data = pixmap.data();
    let mut reddish = 0;
    for index in (0..data.len()).step_by(4) {
        let (r, g, b) = (data[index], data[index + 1], data[index + 2]);
        if r > 120 && g < 80 && b < 80 {
            reddish += 1;
        }
    }
    assert!(reddish > 20, "expected red glyph pixels, found {reddish}");
}

// ── style: inheritance and sheets ───────────────────────────────────

#[test]
fn text_properties_inherit_from_the_parent() {
    let png = render(
        r#"<div style="padding:0px; background:#000000; color:#ff0000; font-size:24px;">
             <span>INK</span>
           </div>"#,
        160,
        80,
    );
    // The span declares nothing: red and 24px must come from the parent.
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("png");
    let data = pixmap.data();
    let mut reddish = 0;
    for index in (0..data.len()).step_by(4) {
        let (r, g, b) = (data[index], data[index + 1], data[index + 2]);
        if r > 120 && g < 80 && b < 80 {
            reddish += 1;
        }
    }
    assert!(reddish > 20, "inherited colour did not paint: {reddish} red pixels");
    // A 24px font paints a taller ink band than the 13px default.
    assert!(
        ink_band_height(&png, 160, 80) >= 13,
        "inherited font size should paint a taller band"
    );
}

/// Height of the tallest contiguous band of ink rows.
fn ink_band_height(png: &[u8], width: u32, height: u32) -> u32 {
    let pixmap = tiny_skia::Pixmap::decode_png(png).expect("png");
    let data = pixmap.data();
    let mut best = 0;
    let mut current = 0;
    for y in 0..height {
        let mut any = false;
        for x in 0..width {
            let index = ((y * width + x) * 4) as usize;
            if data[index] > 40 || data[index + 1] > 40 || data[index + 2] > 40 {
                any = true;
                break;
            }
        }
        if any {
            current += 1;
            best = best.max(current);
        } else {
            current = 0;
        }
    }
    best
}

#[test]
fn a_style_sheet_paints_the_class() {
    let png = render(
        r#"<style>
             .card { background-color: #0000ff; padding: 6px; }
             .card .value { color: #00ff00; font-size: 20px; }
           </style>
           <div class="card"><span class="value">OK</span></div>"#,
        160,
        80,
    );
    // The sheet's background is painted (blue) and the descendant rule colours the text.
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("png");
    let data = pixmap.data();
    let mut blue = 0;
    let mut green = 0;
    for index in (0..data.len()).step_by(4) {
        let (r, g, b) = (data[index], data[index + 1], data[index + 2]);
        if b > 120 && r < 80 && g < 80 {
            blue += 1;
        }
        if g > 100 && r < 100 && b < 100 {
            green += 1;
        }
    }
    assert!(blue > 500, "sheet background missing: {blue}");
    assert!(green > 10, "sheet colour missing: {green}");
}

#[test]
fn the_inline_attribute_wins_over_the_sheet() {
    let png = render(
        r#"<style>.box { background-color: #ff0000; }</style>
           <div class="box" style="background-color: #00ff00; width: 40px; height: 40px;"></div>"#,
        80,
        60,
    );
    assert_eq!(pixel(&png, 80, 20, 20), (0, 255, 0, 255));
}
#[test]
fn two_stacked_lines_do_not_paint_over_each_other() {
    let png = render(
        r#"<div style="padding:0px; background:#000000;">
             <div style="font-size:22px; color:#00d4ff;">AL DIA</div>
             <div style="font-size:12px; color:#8d8dab;">2 carpetas</div>
           </div>"#,
        200,
        100,
    );
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("png");
    let data = pixmap.data();
    let mut rows = Vec::new();
    for y in 0..100u32 {
        let mut any = false;
        for x in 0..200u32 {
            let index = ((y * 200 + x) * 4) as usize;
            if data[index] > 30 || data[index + 1] > 30 || data[index + 2] > 30 {
                any = true;
                break;
            }
        }
        if any {
            rows.push(y);
        }
    }
    assert!(!rows.is_empty(), "no ink at all");
    // Each line must own a contiguous band: a jump here means the glyphs of one
    // line are painted inside the band of the other.
    let mut bands = Vec::new();
    let mut start = rows[0];
    let mut previous = rows[0];
    for y in rows.iter().skip(1) {
        if *y > previous + 1 {
            bands.push((start, previous));
            start = *y;
        }
        previous = *y;
    }
    bands.push((start, previous));
    for band in &bands {
        assert!(
            band.1 - band.0 < 30,
            "a band of {} rows means two lines share the same pixels: {:?}",
            band.1 - band.0 + 1,
            bands
        );
    }
    assert!(bands.len() >= 2, "expected two separate lines, got {:?}", bands);
}
#[test]
fn a_border_is_painted_on_the_edge() {
    let png = render(
        r#"<div style="width:60px; height:40px; background:#101020; border: 2px solid #ff0000;"></div>"#,
        80,
        60,
    );
    assert_eq!(pixel(&png, 80, 0, 0), (255, 0, 0, 255));
    assert_eq!(pixel(&png, 80, 30, 20), (16, 16, 32, 255));
}

#[test]
fn a_padded_pill_keeps_its_text_on_one_line() {
    let png = render(
        r#"<div style="display:flex; width:366px; height:40px; background:#000000;">
             <span style="padding:2px 8px; font-size:10px; color:#26d97f;">100%</span>
           </div>"#,
        400,
        60,
    );
    // Four characters stacked would give a band of ~40 rows; one line is ~10.
    assert!(ink_band_height(&png, 400, 60) <= 16, "the pill wrapped");
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("png");
    let data = pixmap.data();
    let mut rightmost = 0;
    for y in 0..60u32 {
        for x in 0..400u32 {
            let index = ((y * 400 + x) * 4) as usize;
            if data[index] > 30 || data[index + 1] > 30 || data[index + 2] > 30 {
                rightmost = rightmost.max(x);
            }
        }
    }
    assert!(rightmost >= 30, "the pill is too narrow: rightmost ink at {rightmost}");
}

#[test]
fn text_align_right_moves_the_ink_to_the_right_edge() {
    let png = render(
        r#"<div style="width:200px; background:#000000; text-align:right;">
             <span style="font-size:14px; color:#ffffff;">end</span>
           </div>"#,
        220,
        40,
    );
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("png");
    let data = pixmap.data();
    let mut leftmost = 9999;
    for y in 0..40u32 {
        for x in 0..220u32 {
            let index = ((y * 220 + x) * 4) as usize;
            if data[index] > 30 || data[index + 1] > 30 || data[index + 2] > 30 {
                leftmost = leftmost.min(x);
            }
        }
    }
    assert!(leftmost > 120, "right-aligned text started at {leftmost}");
}
#[test]
fn an_image_is_drawn_into_its_box() {
    let mut source = tiny_skia::Pixmap::new(8, 8).expect("pixmap");
    source.fill(tiny_skia::Color::from_rgba8(255, 0, 0, 255));
    let bytes = source.encode_png().expect("png");
    let resources = corion::Resources::with_resolver(Box::new(move |src: &str| {
        if src == "logo.png" {
            Some(bytes.clone())
        } else {
            None
        }
    }));

    let png = corion::render_with(
        r#"<div style="padding:0; background:#000000;"><img src="logo.png" style="width:40px; height:40px;"></div>"#,
        60,
        60,
        tiny_skia::Color::from_rgba8(0, 0, 0, 255),
        resources,
    )
    .expect("render");

    assert_eq!(pixel(&png, 60, 20, 20), (255, 0, 0, 255));
    assert_eq!(pixel(&png, 60, 50, 50), (0, 0, 0, 255));
}

#[test]
fn display_none_paints_nothing() {
    let png = render(
        r#"<div style="padding:0; background:#000000;">
             <div style="display:none; width:50px; height:50px; background:#ff0000;"></div>
             <div style="width:20px; height:20px; background:#00ff00;"></div>
           </div>"#,
        80,
        80,
    );
    assert_eq!(pixel(&png, 80, 40, 40), (0, 0, 0, 255));
    assert_eq!(pixel(&png, 80, 10, 10), (0, 255, 0, 255));
}