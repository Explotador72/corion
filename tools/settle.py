# The late resolutions (a line-height ratio, an em margin, an em letter-spacing) have to
# run wherever a style is finished, not only in the box builder: the runs of a merged
# paragraph are built on their own path and were skipping them.
from pathlib import Path

style = Path("src/style.rs")
text = style.read_text(encoding="utf-8")
method = '''
    /// Everything that can only be resolved once the font size is final.
    pub fn settle(&mut self) {
        if let Some(ratio) = self.line_height_ratio {
            self.line_height = (self.font_size * ratio).round().max(1.0);
        }
        if let Some(em) = self.letter_spacing_em {
            self.letter_spacing = em * self.font_size;
        }
        for side in 0..4 {
            if self.margin_em[side] != 0.0 {
                self.margin[side] = self.margin_em[side] * self.font_size;
            }
            if self.padding_em[side] != 0.0 {
                self.padding[side] = self.padding_em[side] * self.font_size;
            }
        }
    }

'''
if "pub fn settle" not in text:
    text = text.replace("    pub fn text_style(&self) -> TextStyle {", method + "    pub fn text_style(&self) -> TextStyle {", 1)
    style.write_text(text, encoding="utf-8")

layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
old = """    if let Some(ratio) = effective.line_height_ratio {
        effective.line_height = (effective.font_size * ratio).round().max(1.0);
    }

    if let Some(em) = effective.letter_spacing_em {
        effective.letter_spacing = em * effective.font_size;
    }

    // The `em` part of a margin or a padding belongs to the final font size.
    for side in 0..4 {
        if effective.margin_em[side] != 0.0 {
            effective.margin[side] = effective.margin_em[side] * effective.font_size;
        }
        if effective.padding_em[side] != 0.0 {
            effective.padding[side] = effective.padding_em[side] * effective.font_size;
        }
    }"""
if old in source:
    source = source.replace(old, "    effective.settle();", 1)
    layout.write_text(source, encoding="utf-8")
    print("settle en el constructor")
else:
    print("NO ENCONTRADO: bloque de resolucion")

# and in the runs path
source = layout.read_text(encoding="utf-8")
old_runs = """    let mut style = sheet.style_for_with(ancestors, &facts, &parent.vars);
    style.inherit_text_from(parent);
    style.inherit_vars_from(parent);"""
if old_runs in source:
    source = source.replace(
        old_runs,
        old_runs + "\n    style.settle();",
        1,
    )
    layout.write_text(source, encoding="utf-8")
    print("settle en las tiradas")
else:
    print("NO ENCONTRADO: tiradas")
