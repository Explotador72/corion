# Compare the box model too: position and size alone leave spacing bugs invisible.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:60]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# the browser side
patch(Path("domrects.mjs"), [
    (
        "      letterSpacing: style.letterSpacing,",
        """      letterSpacing: style.letterSpacing,
      marginTop: parseFloat(style.marginTop) || 0,
      marginBottom: parseFloat(style.marginBottom) || 0,
      paddingTop: parseFloat(style.paddingTop) || 0,
      paddingLeft: parseFloat(style.paddingLeft) || 0,""",
    ),
])

# my side: the outline carries the margins
patch(Path("src/layout.rs"), [
    (
        "    pub font_weight: u16,\n}",
        "    pub font_weight: u16,\n    pub margin_top: f32,\n    pub margin_bottom: f32,\n    pub padding_top: f32,\n    pub padding_left: f32,\n}",
    ),
    (
        """                font_size: style.font_size,
                line_height: style.line_height,
                font_weight: style.font_weight,""",
        """                font_size: style.font_size,
                line_height: style.line_height,
                font_weight: style.font_weight,
                margin_top: style.margin[0],
                margin_bottom: style.margin[2],
                padding_top: style.padding[0],
                padding_left: style.padding[3],""",
    ),
])

patch(Path("examples/myrects.rs"), [
    (
        '''            "{}|{}|{:.1}|{:.1}|{:.1}|{:.1}|{:.2}|{:.2}|{}",''',
        '''            "{}|{}|{:.1}|{:.1}|{:.1}|{:.1}|{:.2}|{:.2}|{}|{:.2}|{:.2}|{:.2}|{:.2}",''',
    ),
    (
        """            entry.font_size,
            entry.line_height,
            entry.font_weight
        );""",
        """            entry.font_size,
            entry.line_height,
            entry.font_weight,
            entry.margin_top,
            entry.margin_bottom,
            entry.padding_top,
            entry.padding_left
        );""",
    ),
])
print("caja completa en los volcados")
