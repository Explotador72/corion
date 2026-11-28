# Skip the layer composite for boxes too small to matter, and allow disabling it with
# CORION_NO_LAYERS while profiling.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = "        if !style.background_layers.is_empty() && node.width > 0.0 && node.height > 0.0 {"
new = """        let layers_enabled = std::env::var_os("CORION_NO_LAYERS").is_none();
        // Tiny boxes with a gradient are rare and the composite is not free.
        if layers_enabled
            && !style.background_layers.is_empty()
            && node.width > 16.0
            && node.height > 16.0
        {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: capas")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("capas con umbral y conmutador")
