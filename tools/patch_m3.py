# Patch M3: QuickJS closures cannot return Result, so success and failure travel
# as a string (empty = ok) or a JSON envelope. Run from the crate root.
from pathlib import Path

script = Path("src/script.rs")
text = script.read_text(encoding="utf-8")

old_inner = '''                Function::new(ctx.clone(), move |id: i64, html: String| -> Result<(), String> {
                    dom.borrow_mut().set_inner_html(NodeId(id as usize), &html)
                })'''
new_inner = '''                Function::new(ctx.clone(), move |id: i64, html: String| -> String {
                    // Empty string is success: a QuickJS closure cannot return Result.
                    match dom.borrow_mut().set_inner_html(NodeId(id as usize), &html) {
                        Ok(()) => String::new(),
                        Err(error) => error,
                    }
                })'''

old_fetch = '''                Function::new(ctx.clone(), move |method: String, url: String, body: String| -> Result<String, String> {
                    fetch_fn(&method, &url, &body)
                })'''
new_fetch = '''                Function::new(ctx.clone(), move |method: String, url: String, body: String| -> String {
                    // A JSON envelope keeps success and failure out of the value space.
                    match fetch_fn(&method, &url, &body) {
                        Ok(body) => format!("{{\\"ok\\":true,\\"text\\":{}}}", json_string(&body)),
                        Err(error) => format!("{{\\"ok\\":false,\\"error\\":{}}}", json_string(&error)),
                    }
                })'''

for old, new, label in ((old_inner, new_inner, "innerHTML"), (old_fetch, new_fetch, "fetch")):
    if old not in text:
        print("NO ENCONTRADO:", label)
    text = text.replace(old, new)

helper = '''
/// Minimal JSON string escaping for the fetch envelope.
fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\\\\""),
            '\\\\' => out.push_str("\\\\\\\\"),
            '\\n' => out.push_str("\\\\n"),
            '\\r' => out.push_str("\\\\r"),
            '\\t' => out.push_str("\\\\t"),
            other if (other as u32) < 0x20 => out.push_str(" "),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
'''
if "fn json_string" not in text:
    text = text.replace("fn js(error: rquickjs::Error) -> String {", helper + "\nfn js(error: rquickjs::Error) -> String {")

script.write_text(text, encoding="utf-8")
print("script.rs parcheado")
