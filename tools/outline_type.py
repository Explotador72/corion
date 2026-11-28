# The outline also carries the type each element ended up with, so the comparison can
# check the typography and not only the boxes.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

text = text.replace(
    """pub struct OutlineBox {
    pub index: usize,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}""",
    """pub struct OutlineBox {
    pub index: usize,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub font_weight: u16,
}""",
    1,
)

text = text.replace(
    """            outline.push(OutlineBox {
                index: outline.len(),
                label: label.clone(),
                x,
                y,
                width: layout.size.width,
                height: layout.size.height,
            });""",
    """            outline.push(OutlineBox {
                index: outline.len(),
                label: label.clone(),
                x,
                y,
                width: layout.size.width,
                height: layout.size.height,
                font_size: style.font_size,
                line_height: style.line_height,
                font_weight: style.font_weight,
            });""",
    1,
)
path.write_text(text, encoding="utf-8")

# the probe prints them too
probe = Path("examples/myrects.rs")
source = probe.read_text(encoding="utf-8")
source = source.replace(
    '''        println!(
            "{}|{}|{:.1}|{:.1}|{:.1}|{:.1}",
            entry.index, entry.label, entry.x, entry.y, entry.width, entry.height
        );''',
    '''        println!(
            "{}|{}|{:.1}|{:.1}|{:.1}|{:.1}|{:.2}|{:.2}|{}",
            entry.index,
            entry.label,
            entry.x,
            entry.y,
            entry.width,
            entry.height,
            entry.font_size,
            entry.line_height,
            entry.font_weight
        );''',
    1,
)
probe.write_text(source, encoding="utf-8")
print("tipografia en el esquema")
