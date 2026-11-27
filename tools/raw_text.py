# Raw text elements (<style>, <script>, <textarea>) keep their content literally:
# escaping a stylesheet turns a CSS quote into &quot; on the page.
from pathlib import Path

path = Path("src/document.rs")
text = path.read_text(encoding="utf-8")

old = """    fn serialize(&self, id: NodeId, out: &mut String) {
        let Some(element) = self.get(id) else {
            return;
        };
        if element.kind == Kind::Text {
            out.push_str(&escape(&element.text));
            return;
        }"""
new = """    fn serialize(&self, id: NodeId, out: &mut String) {
        let Some(element) = self.get(id) else {
            return;
        };
        if element.kind == Kind::Text {
            // Inside <style> or <script> the text is code, not markup.
            let raw = element
                .parent
                .and_then(|parent| self.get(parent))
                .map(|parent| {
                    let tag = parent.tag.to_ascii_lowercase();
                    tag == "style" || tag == "script" || tag == "textarea"
                })
                .unwrap_or(false);
            if raw {
                out.push_str(&element.text);
            } else {
                out.push_str(&escape(&element.text));
            }
            return;
        }"""
if old not in text:
    print("NO ENCONTRADO: serialize head")
else:
    text = text.replace(old, new, 1)

old_text = """        out.push('>');
        if !element.text.is_empty() {
            out.push_str(&escape(&element.text));
        }"""
new_text = """        out.push('>');
        if !element.text.is_empty() {
            let tag = element.tag.to_ascii_lowercase();
            if tag == "style" || tag == "script" || tag == "textarea" {
                out.push_str(&element.text);
            } else {
                out.push_str(&escape(&element.text));
            }
        }"""
if old_text not in text:
    print("NO ENCONTRADO: element text")
else:
    text = text.replace(old_text, new_text, 1)

path.write_text(text, encoding="utf-8")
print("raw text en el serializador")
