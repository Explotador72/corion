//! Audit: run every installed CoreFrame extension's `script.js` against Corion.
//!
//! This is the only honest measure of "can Corion carry CoreFrame": the real
//! scripts, the real globals the frontend gives them, and a card shell shaped like
//! the dashboard's. Reports per extension: boot ok, DOM size, milliseconds and the
//! first error when it fails.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use corion::document::{Document, NodeId};
use corion::{script, Resources};

const PRELUDE: &str = r#"
// The globals coreframe/01-core.js gives an extension, stubbed to the same shape.
globalThis.socket = (function () {
  var listeners = {};
  var api = {
    connected: true, id: 'stub',
    on: function (event, handler) {
      (listeners[event] = listeners[event] || []).push(handler);
      return api;
    },
    once: function (event, handler) {
      var wrap = function () { handler.apply(null, arguments); api.off(event, wrap); };
      return api.on(event, wrap);
    },
    off: function (event) { delete listeners[event]; return api; },
    emit: function () { return api; },
    __fire: function (event, payload) {
      (listeners[event] || []).forEach(function (handler) {
        try { handler(payload); } catch (error) { __log('socket ' + event + ': ' + error); }
      });
    },
  };
  // CoreFrame fires these once the page is up, and most extensions boot there.
  setTimeout(function () { api.__fire('connect'); api.__fire('ready'); api.__fire('extensions_updated'); }, 0);
  return api;
})();
globalThis.registerMenuHook = function () {};
globalThis.popupMenu = function () {};
globalThis.closePopup = function () {};
globalThis.showToast = function () {};
globalThis.log = function () {};
globalThis.coreframe = { log: function () {} };
globalThis.apiFetch = function (url, options) {
  __log('apiFetch ' + url);
  return fetch(url, options).then(function (response) { return response; }, function (error) { __log('apiFetch failed ' + url + ': ' + error); throw error; });
};
globalThis.localStorage = (function () {
  var store = {};
  return {
    getItem: function (k) { return Object.prototype.hasOwnProperty.call(store, k) ? store[k] : null; },
    setItem: function (k, v) { store[k] = String(v); },
    removeItem: function (k) { delete store[k]; },
    clear: function () { store = {}; },
    key: function (i) { return Object.keys(store)[i] || null; },
    get length() { return Object.keys(store).length; },
  };
})();
function StubObserver(callback) { this.callback = callback; }
StubObserver.prototype.observe = function (element) {
  if (typeof this.callback === 'function' && element) {
    try { this.callback([{ target: makeHandle(element), isIntersecting: true, intersectionRatio: 1 }], this); } catch (e) {}
  }
};
StubObserver.prototype.unobserve = function () {};
StubObserver.prototype.disconnect = function () {};
StubObserver.prototype.takeRecords = function () { return []; };
globalThis.IntersectionObserver = StubObserver;
globalThis.ResizeObserver = StubObserver;
globalThis.MutationObserver = StubObserver;
globalThis.addEventListener = function () {};
globalThis.removeEventListener = function () {};
globalThis.requestIdleCallback = function (fn) { return setTimeout(function () { fn({ timeRemaining: function () { return 5; } }); }, 1); };
globalThis.cancelIdleCallback = function (id) { clearTimeout(id); };
globalThis.Notification = function () {};
Notification.permission = 'denied';
Notification.requestPermission = function () { return Promise.resolve('denied'); };
globalThis.matchMedia = function () { return { matches: false, addEventListener: function () {}, removeEventListener: function () {} }; };
globalThis.getComputedStyle = function () { return { getPropertyValue: function () { return ''; } }; };

// The observer callbacks receive element handles; the glue builds them.
function makeHandle(element) { return element; }

// CoreFrame reports the extension metadata to the card.
globalThis.extensionsData = globalThis.extensionsData || {};
globalThis.extensionsData[__EXT_ID__] = __EXT_META__;
"#;

struct Outcome {
    ext: String,
    status: String,
    nodes: usize,
    text: usize,
    millis: u128,
    detail: String,
}

fn main() {
    let root = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "E:\\Documentos\\CoreFrame\\extensions".to_string());
    let render_dir = std::env::args().nth(2).map(PathBuf::from);

    let mut outcomes: Vec<Outcome> = Vec::new();
    for entry in fs::read_dir(&root).expect("extensions dir") {
        let path = entry.expect("entry").path();
        if !path.is_dir() {
            continue;
        }
        let script_path = path.join("static").join("script.js");
        if !script_path.exists() {
            continue;
        }
        outcomes.push(audit(&path, &script_path, render_dir.as_deref()));
    }

    outcomes.sort_by(|a, b| a.ext.cmp(&b.ext));
    println!("{:<20} {:<7} {:>6} {:>6} {:>7}  detail", "extension", "boot", "nodes", "chars", "ms");
    for outcome in &outcomes {
        println!(
            "{:<20} {:<7} {:>6} {:>6} {:>7}  {}",
            outcome.ext, outcome.status, outcome.nodes, outcome.text, outcome.millis, outcome.detail
        );
    }
    let ok = outcomes.iter().filter(|o| o.status == "ok").count();
    println!("\n{} of {} extensions boot (~{}%)", ok, outcomes.len(), ok * 100 / outcomes.len().max(1));
}

fn audit(dir: &Path, script_path: &Path, render_dir: Option<&Path>) -> Outcome {
    let name = dir
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_default();
    let meta = fs::read_to_string(dir.join("extension.json")).unwrap_or_else(|_| "{}".into());
    let script_source = fs::read_to_string(script_path).unwrap_or_default();

    let css = fs::read_to_string(dir.join("static").join("style.css")).unwrap_or_default();
    let markup = format!(
        r#"<style>{css}</style><div class="widget-extension ext-{name}" data-ext-id="{name}" data-widget-id="{name}">
             <div class="widget-inner">
               <div class="widget-header"><span class="widget-title">{name}</span></div>
               <div class="widget-body"><div class="cf-loading">loading</div></div>
             </div>
           </div>"#
    );

    let document = match Document::from_markup(&markup) {
        Ok(document) => document,
        Err(error) => {
            return Outcome {
                ext: name,
                status: "markup".into(),
                nodes: 0,
                text: 0,
                millis: 0,
                detail: error,
            }
        }
    };

    let prelude = PRELUDE
        .replace("__EXT_ID__", &format!("\"{name}\""))
        .replace("__EXT_META__", &(meta.clone().trim().to_string()));
    let program = format!("{prelude}\n(() => {{\n{script_source}\n}})();");

    // The real host: the card has to be built from the payload CoreFrame sends.
    let base = std::env::var("COREFRAME_URL").unwrap_or_else(|_| "http://127.0.0.1:8420".to_string());
    let token = std::env::var("COREFRAME_TOKEN").unwrap_or_default();
    let fetch = Box::new(move |method: &str, url: &str, body: &str| -> Result<String, String> {
        let target = if url.starts_with("http") { url.to_string() } else { format!("{base}{url}") };
        let response = if method.eq_ignore_ascii_case("POST") {
            ureq::post(&target)
                .header("X-CoreFrame-Token", &token)
                .header("Content-Type", "application/json")
                .send(body)
        } else {
            ureq::get(&target).header("X-CoreFrame-Token", &token).call()
        };
        match response {
            Ok(mut response) => {
                let text = response.body_mut().read_to_string().map_err(|e| e.to_string())?;
                if std::env::var_os("CORION_TRACE").is_some() {
                    eprintln!("host {method} {target} -> {} chars: {}", text.len(), &text[..text.len().min(140)]);
                }
                Ok(text)
            }
            Err(ureq::Error::StatusCode(code)) => Err(format!("http {code}")),
            Err(other) => Err(format!("{other}")),
        }
    });

    let started = Instant::now();
    let result = script::run_logs(&program, document, fetch);
    let millis = started.elapsed().as_millis();

    match result {
        Ok((document, logs)) => {
            let body = document.body();
            let nodes = document.len();
            // Skip the injected <style> so the number counts extension content.
            let text = document
                .get(body)
                .map(|element| {
                    element
                        .children
                        .iter()
                        .filter(|child| {
                            document
                                .get(**child)
                                .map(|node| node.tag != "style")
                                .unwrap_or(false)
                        })
                        .map(|child| document.text_of(*child).len())
                        .sum::<usize>()
                })
                .unwrap_or(0);
            let mut rendered = String::new();
            if let Some(dir) = render_dir {
                let _ = fs::create_dir_all(dir);
                let resources = Resources::new();
                let page_background = tiny_skia::Color::from_rgba8(13, 13, 26, 255);
                match corion::render_with(&document.to_markup(), 320, 220, page_background, resources) {
                    Ok(png) => {
                        let file = dir.join(format!("{name}.png"));
                        if fs::write(&file, png).is_ok() {
                            // The same DOM for the reference renderer: layout and paint
                            // are what has to match, not the scripting.
                            let page = format!(
                                r#"<!doctype html><html><head><meta charset="utf-8"></head><body style="margin:0;background:#0d0d1a">{}</body></html>"#,
                                document.to_markup()
                            );
                            let _ = fs::write(dir.join(format!("{name}.dom.html")), page);
                            rendered = format!("png {}", file.display());
                        }
                    }
                    Err(error) => rendered = format!("render: {error}"),
                }
            }
            if std::env::var("CORION_DUMP").ok().as_deref() == Some(name.as_str()) {
                println!("--- {name} ---\n{}", document.to_markup());
                for line in &logs {
                    println!("  log: {line}");
                }
            }
            let _ = body;
            Outcome {
                ext: name,
                status: "ok".into(),
                nodes,
                text,
                millis,
                detail: rendered,
            }
        }
        Err(error) => Outcome {
            ext: name,
            status: "fail".into(),
            nodes: 0,
            text: 0,
            millis,
            detail: first_line(&error),
        },
    }
}

fn first_line(text: &str) -> String {
    let line = text.lines().find(|line| !line.trim().is_empty()).unwrap_or("");
    let line = line.replace('\n', " ");
    if line.len() > 110 {
        format!("{}…", &line[..110])
    } else {
        line
    }
}
