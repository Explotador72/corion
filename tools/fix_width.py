# Fix the mangled line and keep the word advance without the trailing tracking.
from pathlib import Path

path = Path("src/text.rs")
lines = path.read_text(encoding="utf-8").splitlines()
out = []
for line in lines:
    if "cosmic-text adds the tracking after the last glyph" in line:
        out.append("                // cosmic-text adds the tracking after the last glyph of the run; a")
        out.append("                // word drawn on its own would carry one extra gap.")
        out.append(
            "                let width = (self.advance(word, style) - style.letter_spacing).max(0.0);"
        )
        continue
    out.append(line)
path.write_text("\n".join(out) + "\n", encoding="utf-8")
print("linea corregida")
