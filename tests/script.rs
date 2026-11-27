//! Milestone 3: a real script mutating a live DOM, then painting the result.
//!
//! The script here is the shape of an extension's boot: find the card, mark it,
//! write the body, fetch an action and paint its answer. If this passes, the
//! engine can carry the contract the installed extensions are written against.

use corion::document::Document;
use corion::script;

const EXTENSION_BOOT: &str = r#"
var card = document.querySelector('.ext-demo');
if (!card) { throw new Error('card missing'); }
card.classList.add('loaded');
card.dataset.state = 'loaded';

var body = card.querySelector('.widget-body');
body.innerHTML = '<div class="value">loading</div>';

fetch('/api/extension/demo/get_value').then(function (response) {
  return response.json();
}).then(function (payload) {
  body.innerHTML = '<span class="value">' + payload.value + '</span>';
  body.classList.add('painted');
});
"#;

fn canned_fetch() -> script::FetchFn {
    Box::new(|_method: &str, url: &str, _body: &str| {
        if url == "/api/extension/demo/get_value" {
            Ok(r#"{"value":"42"}"#.to_string())
        } else {
            Ok("{}".to_string())
        }
    })
}

#[test]
fn an_extension_boot_mutates_the_document() {
    let document = Document::from_markup(
        r#"<div class="widget-extension ext-demo"><div class="widget-body"></div></div>"#,
    )
    .expect("markup");

    let document = script::run(EXTENSION_BOOT, document, canned_fetch()).expect("script runs");

    let card = document.query(".ext-demo").expect("card");
    assert!(document.class_contains(card, "loaded"));
    assert_eq!(document.attr(card, "data-state").as_deref(), Some("loaded"));

    let body = document.query(".ext-demo .widget-body").expect("body");
    assert!(document.class_contains(body, "painted"), "fetch callback did not paint");
    assert_eq!(document.text_of(body), "42");
}

#[test]
fn the_mutated_document_paints_its_text() {
    let document = Document::from_markup(
        r#"<div class="widget-extension ext-demo" style="padding:8px; background:#000000;"><div class="widget-body" style="font-size:24px; color:#ffffff;"></div></div>"#,
    )
    .expect("markup");
    let document = script::run(EXTENSION_BOOT, document, canned_fetch()).expect("script runs");

    let png = corion::render_document(&document, 240, 80).expect("render");
    let pixmap = tiny_skia::Pixmap::decode_png(&png).expect("png");
    let data = pixmap.data();
    let ink = data
        .chunks_exact(4)
        .filter(|pixel| pixel[0] > 40 || pixel[1] > 40 || pixel[2] > 40)
        .count();
    assert!(ink > 20, "expected the painted value, found {ink} ink pixels");
}

#[test]
fn create_element_and_append_build_the_card() {
    let script_source = r#"
var card = document.querySelector('.ext-demo');
for (var i = 0; i < 3; i++) {
  var row = document.createElement('div');
  row.className = 'row';
  row.textContent = 'row ' + i;
  card.appendChild(row);
}
"#;
    let document = Document::from_markup(r#"<div class="widget-extension ext-demo"></div>"#).unwrap();
    let document = script::run(script_source, document, canned_fetch()).expect("script runs");
    let card = document.query(".ext-demo").unwrap();
    assert_eq!(document.get(card).unwrap().children.len(), 3);
    assert_eq!(document.text_of(card), "row 0row 1row 2");
}

#[test]
fn a_throwing_script_is_reported_with_its_message() {
    let document = Document::from_markup("<div></div>").unwrap();
    let error = script::run("throw new Error('boom')", document, canned_fetch()).unwrap_err();
    assert!(error.contains("boom"), "{error}");
}

#[test]
fn console_output_is_kept_for_diagnostics() {
    let document = Document::from_markup("<div></div>").unwrap();
    let error = script::run(
        "console.log('starting'); throw new Error('after log')",
        document,
        canned_fetch(),
    )
    .unwrap_err();
    assert!(error.contains("starting"), "logs should travel with the error: {error}");
    assert!(error.contains("after log"), "{error}");
}
