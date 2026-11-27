//! A card built by a script, the way an extension builds one: query the card,
//! write the body, fetch an action and paint its answer.

use corion::document::Document;
use corion::script;

const MARKUP: &str = r#"
<div style="padding:16px; background:#0d0d1a;">
  <div class="widget-extension ext-demo" style="display:flex; flex-direction:column; gap:8px; padding:12px; background:#14142a; border-radius:10px; border:1px solid #26264a;">
    <div class="widget-header" style="font-size:13px; color:#e8e8f4;">Dir Sync</div>
    <div class="widget-body" style="display:flex; flex-direction:column; gap:6px;"></div>
  </div>
</div>
"#;

const SCRIPT: &str = r#"
var card = document.querySelector('.ext-demo');
var body = card.querySelector('.widget-body');

fetch('/api/extension/demo/get_status').then(function (response) {
  return response.json();
}).then(function (payload) {
  body.innerHTML =
    '<div style="display:flex; gap:8px; align-items:center; padding:2px 0 8px 0;">' +
      '<span style="font-size:22px; color:#00d4ff;">' + payload.state + '</span>' +
      '<span style="font-size:12px; color:#8d8dab;">' + payload.message + '</span>' +
    '</div>';

  for (var i = 0; i < payload.folders.length; i++) {
    var row = document.createElement('div');
    row.className = 'row';
    row.setAttribute('style', 'display:flex; justify-content:space-between; padding:4px 0; font-size:11px; color:#c3c3c3;');
    row.innerHTML =
      '<span>' + payload.folders[i].name + '</span>' +
      '<span style="color:#26d97f;">' + payload.folders[i].state + '</span>';
    body.appendChild(row);
  }

  card.classList.add('loaded');
  card.dataset.state = 'loaded';
});
"#;

fn main() {
    let document = Document::from_markup(MARKUP).expect("markup");
    let fetch = Box::new(|_method: &str, url: &str, _body: &str| -> Result<String, String> {
        if url == "/api/extension/demo/get_status" {
            Ok(r#"{"state":"AL DIA","message":"2 carpetas, 0 conflictos","folders":[{"name":"ia-local","state":"up to date"},{"name":"backup","state":"up to date"}]}"#.to_string())
        } else {
            Ok("{}".to_string())
        }
    });

    let document = script::run(SCRIPT, document, fetch).expect("script");
    let png = corion::render_document(&document, 420, 220).expect("render");
    std::fs::write("card.png", png).expect("write");
    println!("card.png: {}", document.to_markup());
}
