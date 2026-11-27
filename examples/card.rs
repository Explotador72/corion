//! A card built by a script with a style sheet, a listener and a timer: the whole
//! M2â€“M3b slice in one picture.

use corion::document::Document;
use corion::script;

const MARKUP: &str = r#"
<style>
  .card {
    display: flex; flex-direction: column; gap: 6px;
    padding: 12px; background-color: #14142a; border-radius: 10px;
  }
  .header { font-size: 12px; color: #8d8dab; }
  .state { font-size: 22px; color: #00d4ff; }
  .message { font-size: 12px; color: #8d8dab; }
  .row { display: flex; justify-content: space-between; padding: 4px 0; font-size: 11px; color: #c3c3c3; }
  .ok { color: #26d97f; }
  .card.clicked { background-color: #1b1b34; }
  .stamp { font-size: 10px; color: #5c5c78; }
</style>
<div style="padding: 16px; background-color: #0d0d1a;">
  <div class="card">
    <div class="header">Dir Sync</div>
    <div class="body"></div>
  </div>
</div>
"#;

const SCRIPT: &str = r#"
var card = document.querySelector('.card');
var body = card.querySelector('.body');

fetch('/api/extension/demo/get_status').then(function (response) {
  return response.json();
}).then(function (payload) {
  var summary = document.createElement('div');
  summary.innerHTML =
    '<span class="state">' + payload.state + '</span> ' +
    '<span class="message">' + payload.message + '</span>';
  body.appendChild(summary);

  for (var i = 0; i < payload.folders.length; i++) {
    var row = document.createElement('div');
    row.className = 'row';
    row.innerHTML = '<span>' + payload.folders[i].name + '</span>' +
                    '<span class="ok">' + payload.folders[i].state + '</span>';
    body.appendChild(row);
  }

  var stamp = document.createElement('div');
  stamp.className = 'stamp';
  stamp.textContent = 'updated ' + payload.updated;
  body.appendChild(stamp);
});

// A listener that repaints the card when it is clicked.
card.addEventListener('click', function () {
  card.classList.toggle('clicked');
});
card.dispatchEvent('click');

// A timer: the kind of refresh loop an extension runs.
var ticks = 0;
var handle = setInterval(function () {
  ticks += 1;
  if (ticks >= 3) { clearInterval(handle); }
}, 50);
"#;

fn main() {
    let document = Document::from_markup(MARKUP).expect("markup");
    let fetch = Box::new(|_method: &str, url: &str, _body: &str| -> Result<String, String> {
        if url == "/api/extension/demo/get_status" {
            Ok(r#"{"state":"AL DIA","message":"2 carpetas","updated":"hace 1 min","folders":[{"name":"ia-local","state":"up to date"},{"name":"backup","state":"up to date"}]}"#.to_string())
        } else {
            Ok("{}".to_string())
        }
    });

    let document = script::run(SCRIPT, document, fetch).expect("script");
    let png = corion::render_document(&document, 420, 220).expect("render");
    std::fs::write("card.png", png).expect("write");
    std::fs::write("card.html", document.to_markup()).expect("html");

    // Layout dump: the numbers behind the picture.
    let parsed = corion::dom::parse(&document.to_markup()).expect("parse");
    let mut engine = corion::text::TextEngine::new();
    let laid_out = corion::layout::layout(&parsed, 420.0, 220.0, &mut engine).expect("layout");
    for node in laid_out.boxes() {
        let label = node.text.as_ref().map(|(text, _)| format!("{text:?}")).unwrap_or_else(|| "<box>".to_string());
        println!("x={:6.1} y={:6.1} w={:6.1} h={:6.1} fs={:4.1} display={:?} {}", node.x, node.y, node.width, node.height, node.style.font_size, node.style.display, label);
    }
    println!("unsupported: {:?}", laid_out.unsupported);
    println!("card.png and card.html written");
}
