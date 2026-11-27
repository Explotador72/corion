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

// ── milestone 3b: events and timers ─────────────────────────────────

#[test]
fn a_timeout_runs_after_the_script() {
    let source = r#"
var card = document.querySelector('.ext-demo');
setTimeout(function () {
  card.innerHTML = '<span class="late">late</span>';
  card.classList.add('updated');
}, 0);
"#;
    let document = Document::from_markup(r#"<div class="widget-extension ext-demo"></div>"#).unwrap();
    let document = script::run(source, document, canned_fetch()).expect("script");
    let card = document.query(".ext-demo").unwrap();
    assert_eq!(document.text_of(card), "late");
    assert!(document.class_contains(card, "updated"));
}

#[test]
fn an_interval_runs_and_stops_at_the_budget() {
    let source = r#"
var card = document.querySelector('.ext-demo');
var ticks = 0;
var handle = setInterval(function () {
  ticks += 1;
  card.textContent = 'tick ' + ticks;
  if (ticks >= 3) { clearInterval(handle); }
}, 100);
"#;
    let document = Document::from_markup(r#"<div class="widget-extension ext-demo"></div>"#).unwrap();
    let document = script::run(source, document, canned_fetch()).expect("script");
    let card = document.query(".ext-demo").unwrap();
    assert_eq!(document.text_of(card), "tick 3");
}

#[test]
fn a_click_listener_runs_on_dispatch() {
    let source = r#"
var card = document.querySelector('.ext-demo');
card.addEventListener('click', function (event) {
  event.target.classList.add('clicked');
});
card.dispatchEvent('click');
"#;
    let document = Document::from_markup(r#"<div class="widget-extension ext-demo"></div>"#).unwrap();
    let document = script::run(source, document, canned_fetch()).expect("script");
    let card = document.query(".ext-demo").unwrap();
    assert!(document.class_contains(card, "clicked"));
}

#[test]
fn events_bubble_to_the_parent() {
    let source = r#"
var card = document.querySelector('.ext-demo');
var button = card.querySelector('.button');
button.dispatchEvent('click');
card.addEventListener('click', function () {
  card.classList.add('bubbled');
});
button.dispatchEvent('click');
"#;
    let document = Document::from_markup(
        r#"<div class="widget-extension ext-demo"><span class="button">go</span></div>"#,
    )
    .unwrap();
    let document = script::run(source, document, canned_fetch()).expect("script");
    let card = document.query(".ext-demo").unwrap();
    assert!(document.class_contains(card, "bubbled"));
}

#[test]
fn a_timer_that_throws_does_not_kill_the_engine() {
    let source = r#"
setTimeout(function () { throw new Error('timer boom'); }, 0);
setTimeout(function () { document.body.setAttribute('data-after', 'yes'); }, 10);
"#;
    let document = Document::from_markup("<div></div>").unwrap();
    let document = script::run(source, document, canned_fetch()).expect("script survives");
    assert_eq!(document.attr(document.body(), "data-after").as_deref(), Some("yes"));
}