# Attribute selectors were discarded at parse time, and they are how the page picks
# its dark theme: html[data-theme="dark"] { --paper: ... }.
from pathlib import Path

stylesheet = Path("src/stylesheet.rs")
text = stylesheet.read_text(encoding="utf-8")

old = """                if selector.contains('>') || selector.contains('[') || selector.contains('+') {"""
new = """                // Attribute selectors are matched; child and sibling combinators are not.
                if selector.contains('>') || selector.contains('+') || selector.contains('~') {"""
if old not in text:
    print("NO ENCONTRADO: filtro de selectores")
else:
    text = text.replace(old, new, 1)
stylesheet.write_text(text, encoding="utf-8")

# documentElement is the real <html>, so the theme attribute lands where the CSS looks.
glue = Path("src/script/glue.js")
source = glue.read_text(encoding="utf-8")
old_glue = "    get documentElement() { return root; },"
new_glue = """    get documentElement() {
      const found = __query("html", -1);
      return found < 0 ? root : makeNode(found);
    },"""
if old_glue in source:
    source = source.replace(old_glue, new_glue, 1)
    glue.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: documentElement")

print("selectores de atributo y documentElement")
