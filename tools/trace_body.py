# One box, printed: what the body's background is made of, in the order the painter uses.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

anchor = """    for node in boxes {
        let style = &node.style;"""
new = """    for node in boxes {
        let style = &node.style;
        if std::env::var_os("CORION_TRACE").is_some() && node.label == "body" {
            eprintln!(
                "corion: body box {:.0}x{:.0} bg={:?} alpha={:.3} layers={} stripes={} radial={} linear={}",
                node.width,
                node.height,
                style.background,
                style.background.alpha(),
                style.background_layers.len(),
                style.stripes.is_some(),
                style.radial_gradient.is_some(),
                style.background_gradient.is_some()
            );
            for layer in &style.background_layers {
                match layer {
                    crate::style::BackgroundLayer::Radial { centre, stops } => eprintln!(
                        "corion:   radial at ({:.2},{:.2}) stops={:?}",
                        centre.0,
                        centre.1,
                        stops.iter().map(|(o, c)| (*o, c.alpha())).collect::<Vec<_>>()
                    ),
                    _ => eprintln!("corion:   other layer"),
                }
            }
        }"""
if anchor not in text:
    raise SystemExit("NO ENCONTRADO: bucle")
text = text.replace(anchor, new, 1)
path.write_text(text, encoding="utf-8")
print("traza del fondo")
