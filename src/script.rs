//! Scripts: QuickJS with a DOM facade.
//!
//! The glue in `script/glue.js` builds the `document` object out of a handful of
//! host functions, so the Rust side moves integers and strings and the API shape
//! lives in one readable file. What is here today: query, create, append, remove,
//! innerHTML/text, classList, dataset, attributes, style properties, fetch.
//! Events and timers are the next slice (M3b) and are not advertised yet.

use std::cell::RefCell;
use std::rc::Rc;

use rquickjs::{Context, Ctx, Function, Runtime};

use crate::document::{Document, NodeId};

const GLUE: &str = include_str!("script/glue.js");

pub type FetchFn = Box<dyn Fn(&str, &str, &str) -> Result<String, String>>;

/// Run a script against a document; returns the document it leaves behind.
pub fn run(script: &str, document: Document, fetch: FetchFn) -> Result<Document, String> {
    run_logs(script, document, fetch).map(|(document, _logs)| document)
}

/// Same, keeping everything the script wrote to console: the diagnostics an
/// extension author would expect from the browser console.
pub fn run_logs(
    script: &str,
    document: Document,
    fetch: FetchFn,
) -> Result<(Document, Vec<String>), String> {
    let document = Rc::new(RefCell::new(document));
    let fetch = Rc::new(fetch);
    let logs = Rc::new(RefCell::new(Vec::<String>::new()));

    let runtime = Runtime::new().map_err(|e| format!("js runtime: {e}"))?;
    let context = Context::full(&runtime).map_err(|e| format!("js context: {e}"))?;

    let result = context.with(|ctx| -> Result<(), String> {
        let globals = ctx.globals();
        install(&ctx, &globals, &document, &fetch, &logs)?;
        if let Err(error) = ctx.eval::<(), _>(GLUE) {
            return Err(format!("glue: {error}: {}", exception_text(&ctx)));
        }
        if let Err(error) = ctx.eval::<(), _>(script) {
            return Err(format!("script: {error}: {}", exception_text(&ctx)));
        }
        while ctx.execute_pending_job() {}

        // DOMContentLoaded and load, as a browser would fire them.
        if let Err(error) = ctx.eval::<(), _>("__boot()") {
            return Err(format!("boot: {error}: {}", exception_text(&ctx)));
        }
        while ctx.execute_pending_job() {}

        // One short tick: enough for the deferred first paint (a 0 ms timeout or a
        // requestAnimationFrame), not enough to run refresh intervals, which would
        // append a second copy of the card on every tick.
        for _ in 0..2 {
            let ran: i64 = match ctx.eval("__pump(50)") {
                Ok(ran) => ran,
                Err(error) => {
                    return Err(format!("timers: {error}: {}", exception_text(&ctx)));
                }
            };
            while ctx.execute_pending_job() {}
            if ran == 0 {
                break;
            }
        }

        // Whatever the page drew on a canvas, recorded as operations.
        if let Ok(records) = ctx.eval::<String, _>("__takeCanvasOps()") {
            let parsed = crate::canvas::parse(&records);
            if !parsed.is_empty() {
                if let Ok(mut document) = document.try_borrow_mut() {
                    document.canvas = parsed;
                }
            }
        }
        Ok(())
    });

    // The host functions hold Rc clones of the document; the runtime has to go
    // before the document can be taken back out.
    drop(context);
    drop(runtime);

    match result {
        Ok(()) => {
            let mut document = Rc::try_unwrap(document)
                .map_err(|_| "document still borrowed".to_string())?
                .into_inner();
            Ok((document, logs.borrow().clone()))
        }
        Err(error) => {
            let logs = logs.borrow();
            if logs.is_empty() {
                Err(error)
            } else {
                Err(format!("{error} (console: {})", logs.join(" | ")))
            }
        }
    }
}

fn install<'a>(
    ctx: &Ctx<'a>,
    globals: &rquickjs::Object<'a>,
    document: &Rc<RefCell<Document>>,
    fetch: &Rc<FetchFn>,
    logs: &Rc<RefCell<Vec<String>>>,
) -> Result<(), String> {
    let dom = document.clone();
    let sink = logs.clone();
    let fetch_fn = fetch.clone();

    let root = Function::new(ctx.clone(), move || 0i64).map_err(bind)?;
    globals.set("__rootId", root).map_err(bind)?;

    let dom_query = dom.clone();
    let query = Function::new(ctx.clone(), move |selector: String, from: i64| -> i64 {
        let document = dom_query.borrow();
        if from < 0 {
            document.query(&selector).map(|id| id.0 as i64).unwrap_or(-1)
        } else {
            document
                .query_scope(NodeId(from as usize), &selector)
                .map(|id| id.0 as i64)
                .unwrap_or(-1)
        }
    })
    .map_err(bind)?;
    globals.set("__query", query).map_err(bind)?;

    let dom_all = dom.clone();
    let query_all = Function::new(ctx.clone(), move |selector: String, from: i64| -> Vec<i64> {
        let document = dom_all.borrow();
        let ids = if from < 0 {
            document.query_all(&selector)
        } else {
            document
                .query_all(&selector)
                .into_iter()
                .filter(|id| document.is_within(*id, NodeId(from as usize)))
                .collect()
        };
        ids.into_iter().map(|id| id.0 as i64).collect()
    })
    .map_err(bind)?;
    globals.set("__queryAll", query_all).map_err(bind)?;

    let dom_create = dom.clone();
    let create = Function::new(ctx.clone(), move |tag: String| -> i64 {
        dom_create.borrow_mut().create(&tag).0 as i64
    })
    .map_err(bind)?;
    globals.set("__create", create).map_err(bind)?;

    let dom_append = dom.clone();
    let append = Function::new(ctx.clone(), move |parent: i64, child: i64| {
        dom_append
            .borrow_mut()
            .append(NodeId(parent as usize), NodeId(child as usize));
    })
    .map_err(bind)?;
    globals.set("__append", append).map_err(bind)?;

    let dom_remove = dom.clone();
    let remove = Function::new(ctx.clone(), move |id: i64| {
        dom_remove.borrow_mut().remove(NodeId(id as usize));
    })
    .map_err(bind)?;
    globals.set("__remove", remove).map_err(bind)?;

    let dom_html = dom.clone();
    let read_html = Function::new(ctx.clone(), move |id: i64| -> String {
        dom_html.borrow().inner_html(NodeId(id as usize))
    })
    .map_err(bind)?;
    globals.set("__innerHTML", read_html).map_err(bind)?;

    let dom_set_html = dom.clone();
    let write_html = Function::new(ctx.clone(), move |id: i64, html: String| -> String {
        // Empty string is success: a QuickJS closure cannot return Result.
        match dom_set_html
            .borrow_mut()
            .set_inner_html(NodeId(id as usize), &html)
        {
            Ok(()) => String::new(),
            Err(error) => error,
        }
    })
    .map_err(bind)?;
    globals.set("__setInnerHTML", write_html).map_err(bind)?;

    let dom_text = dom.clone();
    let read_text = Function::new(ctx.clone(), move |id: i64| -> String {
        dom_text.borrow().text_of(NodeId(id as usize))
    })
    .map_err(bind)?;
    globals.set("__text", read_text).map_err(bind)?;

    let dom_set_text = dom.clone();
    let write_text = Function::new(ctx.clone(), move |id: i64, text: String| {
        let mut document = dom_set_text.borrow_mut();
        if let Some(node) = document.get_mut(NodeId(id as usize)) {
            node.children.clear();
            node.text = text;
        }
    })
    .map_err(bind)?;
    globals.set("__setText", write_text).map_err(bind)?;

    let dom_attr = dom.clone();
    let read_attr = Function::new(ctx.clone(), move |id: i64, name: String| -> Option<String> {
        dom_attr.borrow().attr(NodeId(id as usize), &name)
    })
    .map_err(bind)?;
    globals.set("__attr", read_attr).map_err(bind)?;

    let dom_set_attr = dom.clone();
    let write_attr = Function::new(ctx.clone(), move |id: i64, name: String, value: String| {
        dom_set_attr
            .borrow_mut()
            .set_attr(NodeId(id as usize), &name, &value);
    })
    .map_err(bind)?;
    globals.set("__setAttr", write_attr).map_err(bind)?;

    let dom_class_add = dom.clone();
    let class_add = Function::new(ctx.clone(), move |id: i64, name: String| -> bool {
        dom_class_add
            .borrow_mut()
            .class_add(NodeId(id as usize), &name)
    })
    .map_err(bind)?;
    globals.set("__classAdd", class_add).map_err(bind)?;

    let dom_class_remove = dom.clone();
    let class_remove = Function::new(ctx.clone(), move |id: i64, name: String| -> bool {
        dom_class_remove
            .borrow_mut()
            .class_remove(NodeId(id as usize), &name)
    })
    .map_err(bind)?;
    globals.set("__classRemove", class_remove).map_err(bind)?;

    let dom_class_has = dom.clone();
    let class_contains = Function::new(ctx.clone(), move |id: i64, name: String| -> bool {
        dom_class_has
            .borrow()
            .class_contains(NodeId(id as usize), &name)
    })
    .map_err(bind)?;
    globals.set("__classContains", class_contains).map_err(bind)?;

    let dom_style = dom.clone();
    let set_style = Function::new(ctx.clone(), move |id: i64, name: String, value: String| {
        dom_style
            .borrow_mut()
            .set_style_property(NodeId(id as usize), &name, &value);
    })
    .map_err(bind)?;
    globals.set("__setStyle", set_style).map_err(bind)?;

    let fetch_envelope = Function::new(
        ctx.clone(),
        move |method: String, url: String, body: String| -> String {
            // A JSON envelope keeps success and failure out of the value space.
            match fetch_fn(&method, &url, &body) {
                Ok(text) => format!("{{\"ok\":true,\"text\":{}}}", json_string(&text)),
                Err(error) => format!("{{\"ok\":false,\"error\":{}}}", json_string(&error)),
            }
        },
    )
    .map_err(bind)?;
    globals.set("__fetch", fetch_envelope).map_err(bind)?;

    let log_line = Function::new(ctx.clone(), move |message: String| {
        sink.borrow_mut().push(message);
    })
    .map_err(bind)?;
    globals.set("__log", log_line).map_err(bind)?;

    let dom_children = dom.clone();
    let children = Function::new(ctx.clone(), move |id: i64| -> Vec<i64> {
        dom_children
            .borrow()
            .get(NodeId(id as usize))
            .map(|element| element.children.iter().map(|child| child.0 as i64).collect())
            .unwrap_or_default()
    })
    .map_err(bind)?;
    globals.set("__children", children).map_err(bind)?;

    let dom_sibling = dom.clone();
    let sibling = Function::new(ctx.clone(), move |id: i64, offset: i64| -> i64 {
        let document = dom_sibling.borrow();
        let Some(element) = document.get(NodeId(id as usize)) else { return -1 };
        let Some(parent) = element.parent else { return -1 };
        let Some(parent_element) = document.get(parent) else { return -1 };
        let Some(position) = parent_element.children.iter().position(|child| *child == NodeId(id as usize)) else { return -1 };
        let target = position as i64 + offset;
        if target < 0 || target >= parent_element.children.len() as i64 {
            return -1;
        }
        parent_element.children[target as usize].0 as i64
    })
    .map_err(bind)?;
    globals.set("__sibling", sibling).map_err(bind)?;

    let dom_tag = dom.clone();
    let tag = Function::new(ctx.clone(), move |id: i64| -> String {
        dom_tag
            .borrow()
            .get(NodeId(id as usize))
            .map(|element| element.tag.clone())
            .unwrap_or_default()
    })
    .map_err(bind)?;
    globals.set("__tag", tag).map_err(bind)?;

    let dom_matches = dom.clone();
    let matches = Function::new(ctx.clone(), move |id: i64, selector: String| -> bool {
        dom_matches.borrow().matches_selector(NodeId(id as usize), &selector)
    })
    .map_err(bind)?;
    globals.set("__matches", matches).map_err(bind)?;

    let dom_rect = dom.clone();
    let rect = Function::new(ctx.clone(), move |id: i64| -> Vec<f64> {
        // Layout has not run yet while scripts execute: report the declared size.
        let document = dom_rect.borrow();
        let element = document.get(NodeId(id as usize));
        let style = element.map(|element| element.attrs.get("style").cloned().unwrap_or_default()).unwrap_or_default();
        let width = parse_px(&style, "width").unwrap_or(0.0);
        let height = parse_px(&style, "height").unwrap_or(0.0);
        vec![width as f64, height as f64]
    })
    .map_err(bind)?;
    globals.set("__rect", rect).map_err(bind)?;

    let dom_outer = dom.clone();
    let outer_html = Function::new(ctx.clone(), move |id: i64| -> String {
        dom_outer.borrow().outer_html(NodeId(id as usize))
    })
    .map_err(bind)?;
    globals.set("__outerHTML", outer_html).map_err(bind)?;

    let dom_insert = dom.clone();
    let insert_html = Function::new(ctx.clone(), move |id: i64, html: String| -> String {
        match dom_insert.borrow_mut().append_html(NodeId(id as usize), &html, false) {
            Ok(()) => String::new(),
            Err(error) => error,
        }
    })
    .map_err(bind)?;
    globals.set("__insertHTML", insert_html).map_err(bind)?;

    let dom_prepend = dom.clone();
    let prepend_html = Function::new(ctx.clone(), move |id: i64, html: String| -> String {
        match dom_prepend.borrow_mut().append_html(NodeId(id as usize), &html, true) {
            Ok(()) => String::new(),
            Err(error) => error,
        }
    })
    .map_err(bind)?;
    globals.set("__prependHTML", prepend_html).map_err(bind)?;

    let dom_sibling_html = dom.clone();
    let sibling_html = Function::new(ctx.clone(), move |id: i64, html: String, after: bool| -> String {
        match dom_sibling_html.borrow_mut().insert_sibling_html(NodeId(id as usize), &html, after) {
            Ok(()) => String::new(),
            Err(error) => error,
        }
    })
    .map_err(bind)?;
    globals.set("__insertSiblingHTML", sibling_html).map_err(bind)?;

    // Events and timers live in the glue; the host only needs the parent chain
    // (for bubbling) and a clock that advances through due timers.
    let dom_parent = dom.clone();
    let parent_of = Function::new(ctx.clone(), move |id: i64| -> i64 {
        if id < 0 {
            return -1;
        }
        dom_parent
            .borrow()
            .get(NodeId(id as usize))
            .and_then(|element| element.parent)
            .map(|parent| parent.0 as i64)
            .unwrap_or(-1)
    })
    .map_err(bind)?;
    globals.set("__parent", parent_of).map_err(bind)?;

    Ok(())
}

fn bind(error: rquickjs::Error) -> String {
    format!("js binding: {error}")
}

/// The pending exception as text. rquickjs only says "Exception generated by
/// QuickJS", which is useless in a log, so the object is read here.
fn exception_text(ctx: &Ctx<'_>) -> String {
    let value = ctx.catch();
    if value.is_null() || value.is_undefined() {
        return "<empty exception>".to_string();
    }
    if let Some(object) = value.as_object() {
        let mut text = String::new();
        if let Ok(message) = object.get::<_, String>("message") {
            text.push_str(&message);
        }
        if let Ok(stack) = object.get::<_, String>("stack") {
            if !stack.is_empty() {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(&stack);
            }
        }
        if !text.is_empty() {
            return text;
        }
    }
    if let Some(text) = value.as_string() {
        return text.to_string().unwrap_or_default();
    }
    "<unreadable exception>".to_string()
}

/// Pull a pixel length out of an inline style string.
fn parse_px(style: &str, property: &str) -> Option<f32> {
    for declaration in style.split(';') {
        let (name, value) = declaration.split_once(':')?;
        if name.trim().eq_ignore_ascii_case(property) {
            return value.trim().trim_end_matches("px").trim().parse().ok();
        }
    }
    None
}

/// Minimal JSON string escaping for the fetch envelope.
fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => out.push(' '),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
