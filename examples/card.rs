//! A CoreFrame card as an extension would build it: title, badge, value, a
//! progress bar and a list of folders, all driven by a script.

use corion::document::Document;
use corion::script;

const MARKUP: &str = r#"
<style>
  .card {
    display: flex; flex-direction: column; gap: 8px;
    padding: 12px; background-color: #14142a; border: 1px solid #2a2a4a; border-radius: 10px;
  }
  .head { display: flex; flex-direction: row; justify-content: space-between; align-items: center; }
  .title { font-size: 13px; font-weight: 600; color: #e8e8f4; }
  .titles { display:flex; flex-direction:row; align-items:center; }
  .badge {
    font-size: 10px; font-weight: 600; color: #26d97f;
    background-color: #14321f; padding: 2px 8px; border-radius: 999px;
  }
  .value { font-size: 22px; font-weight: 600; color: #00d4ff; }
  .detail { font-size: 12px; color: #8d8dab; }
  .bar { height: 6px; background-color: #101020; border-radius: 999px; }
  .fill { height: 6px; background-color: #00d4ff; border-radius: 999px; }
  .divider { height: 1px; background-color: #2a2a4a; }
  .row { display: flex; flex-direction: row; justify-content: space-between; font-size: 11px; color: #c3c3c3; }
  .ok { color: #26d97f; font-weight: 600; }
  .foot { font-size: 10px; color: #5c5c78; text-align: right; }
</style>
<div style="padding: 14px; background-color: #0d0d1a;">
  <div class="card">
    <div class="head">
      <span class="titles"><img src="icon.png" style="width:16px; height:16px; margin:0 6px 0 0;" /><span class="title">Dir Sync</span></span>
      <span class="badge">OK</span>
    </div>
    <div class="body"></div>
  </div>
</div>
"#;

const SCRIPT: &str = r#"
var body = document.querySelector('.card .body');

fetch('/api/extension/demo/get_status').then(function (response) {
  return response.json();
}).then(function (payload) {
  var value = document.createElement('div');
  value.className = 'value';
  value.textContent = payload.state;
  body.appendChild(value);

  var detail = document.createElement('div');
  detail.className = 'detail';
  detail.textContent = payload.message;
  body.appendChild(detail);

  var bar = document.createElement('div');
  bar.className = 'bar';
  var fill = document.createElement('div');
  fill.className = 'fill';
  fill.style.setProperty('width', payload.progress + '%');
  bar.appendChild(fill);
  body.appendChild(bar);

  for (var i = 0; i < payload.folders.length; i++) {
    var divider = document.createElement('div');
    divider.className = 'divider';
    body.appendChild(divider);

    var row = document.createElement('div');
    row.className = 'row';
    row.innerHTML = '<span>' + payload.folders[i].name + '</span>' +
                    '<span class="ok">' + payload.folders[i].state + '</span>';
    body.appendChild(row);
  }

  var foot = document.createElement('div');
  foot.className = 'foot';
  foot.textContent = payload.updated;
  body.appendChild(foot);

  var badge = document.querySelector('.card .badge');
  badge.textContent = payload.progress + '%';
});
"#;

fn main() {
    let document = Document::from_markup(MARKUP).expect("markup");
    let fetch = Box::new(|_method: &str, url: &str, _body: &str| -> Result<String, String> {
        if url == "/api/extension/demo/get_status" {
            Ok(r#"{"state":"AL DIA","message":"2 carpetas · 3 dispositivos","progress":100,"updated":"actualizado hace 1 min","folders":[{"name":"ia-local","state":"up to date"},{"name":"backup","state":"up to date"}]}"#.to_string())
        } else {
            Ok("{}".to_string())
        }
    });

    let document = script::run(SCRIPT, document, fetch).expect("script");

    // A 16x16 green dot as the card icon, served by the host like /ext-static would.
    let mut icon = tiny_skia::Pixmap::new(16, 16).expect("icon");
    icon.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 0));
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(38, 217, 127, 255);
    paint.anti_alias = true;
    let path = tiny_skia::PathBuilder::from_circle(8.0, 8.0, 7.0).expect("circle");
    icon.fill_path(&path, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
    let icon_bytes = icon.encode_png().expect("png");
    let resources = corion::Resources::with_resolver(Box::new(move |src: &str| {
        if src == "icon.png" { Some(icon_bytes.clone()) } else { None }
    }));

    let png = corion::render_document_with(&document, 420, 280, resources).expect("render");
    std::fs::write("card.png", png).expect("write");

    let parsed = corion::dom::parse(&document.to_markup()).expect("parse");
    let mut engine = corion::text::TextEngine::new();
    let laid_out = corion::layout::layout(&parsed, 420.0, 280.0, &mut engine).expect("layout");
    for node in laid_out.boxes().iter().take(14) {
        let label = node.text.as_ref().map(|text_box| format!("{:?}", text_box.text)).unwrap_or_else(|| format!("<{:?}>", node.style.display));
        println!("x={:6.1} y={:6.1} w={:6.1} h={:5.1} fs={:4.1} {}", node.x, node.y, node.width, node.height, node.style.font_size, label);
    }
    println!("card.png from a {} byte document", document.to_markup().len());
}
