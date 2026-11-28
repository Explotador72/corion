# A background stack is painted bottom up: the flat colour, then the stripes, then the
# gradients. The flat colour was going on top of the stripes, so the body's own blue
# (#070d12) was covering what should be seen through it.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = """    for node in boxes {
        let style = &node.style;
        if let Some((period, colours, horizontal)) = &style.stripes {"""
new = """    for node in boxes {
        let style = &node.style;
        // The bottom of a stack: a page writes `gradients, stripes, colour` and the colour
        // is what everything else is laid on.
        let stacked =
            !style.background_layers.is_empty() || style.stripes.is_some() || style.radial_gradient.is_some() || style.background_gradient.is_some();
        if stacked
            && style.background.alpha() > 0.0
            && node.width > 0.0
            && node.height > 0.0
        {
            let mut paint = Paint::default();
            paint.set_color(style.background);
            paint.anti_alias = false;
            let path = rounded_rect(node.x, node.y, node.width, node.height, 0.0);
            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }
        if let Some((period, colours, horizontal)) = &style.stripes {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: cabecera del bucle")
text = text.replace(old, new, 1)

# and the later block must not paint it a second time
old_fill = """        if style.background.alpha() > 0.0 && node.width > 0.0 && node.height > 0.0 {
            let mut paint = Paint::default();
            paint.set_color(style.background);"""
new_fill = """        if style.background.alpha() > 0.0 && !stacked && node.width > 0.0 && node.height > 0.0 {
            let mut paint = Paint::default();
            paint.set_color(style.background);"""
if old_fill not in text:
    raise SystemExit("NO ENCONTRADO: relleno plano")
text = text.replace(old_fill, new_fill, 1)
path.write_text(text, encoding="utf-8")
print("color plano debajo de la pila")
