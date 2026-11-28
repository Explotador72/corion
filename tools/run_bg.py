# A run can carry a background: the gold chips behind the inline <code> words.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/text.rs"), [
    (
        "    pub family: Option<String>,",
        "    pub family: Option<String>,\n    /// Painted behind the run, as an inline <code> does.\n    pub background: Option<tiny_skia::Color>,",
    ),
    (
        "            family: None,",
        "            family: None,\n            background: None,",
    ),
    (
        """                self.draw(pixmap, word, style, cursor_x, cursor_y, 10_000.0, clip);""",
        """                if let Some(background) = style.background {
                    if background.alpha() > 0.0 {
                        let mut paint = tiny_skia::Paint::default();
                        paint.set_color(background);
                        paint.anti_alias = true;
                        let rect = tiny_skia::Rect::from_xywh(
                            cursor_x - 1.0,
                            cursor_y + 1.0,
                            width + 2.0,
                            style.line_height.max(1.0) - 2.0,
                        );
                        if let Some(rect) = rect {
                            let path = tiny_skia::PathBuilder::from_rect(rect);
                            pixmap.fill_path(
                                &path,
                                &paint,
                                tiny_skia::FillRule::Winding,
                                tiny_skia::Transform::identity(),
                                None,
                            );
                        }
                    }
                }
                self.draw(pixmap, word, style, cursor_x, cursor_y, 10_000.0, clip);""",
    ),
])

patch(Path("src/style.rs"), [
    (
        "    pub color: Color,",
        "    pub color: Color,",
    ),
])

# the run carries the background of its own element
patch(Path("src/layout.rs"), [
    (
        """    if owns_text && node.children.is_empty() {
        out.push((node.text.trim().to_string(), style.text_style()));
        return;
    }""",
        """    if owns_text && node.children.is_empty() {
        let mut text_style = style.text_style();
        if style.has_background && style.background.alpha() > 0.0 {
            text_style.background = Some(style.background);
        }
        out.push((node.text.trim().to_string(), text_style));
        return;
    }""",
    ),
    (
        """    for child in &node.children {
        collect_runs(child, sheet, ancestors, &style, out);
    }
}""",
        """    for child in &node.children {
        collect_runs(child, sheet, ancestors, &style, out);
    }
}""",
    ),
])

print("fondo de tramo")
