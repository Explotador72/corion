# The browser's own type defaults: h1-h6 bold, strong/b bold, em/i italic, small at
# 0.83em, code/pre monospaced. Without them every heading was rendered at 400 and the
# page's text came out several percent narrower than the capture.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# ── style: italic + letter spacing ───────────────────────────────────────────
patch(Path("src/style.rs"), [
    (
        "    pub font_weight: u16,",
        "    pub font_weight: u16,\n    pub italic: bool,\n    /// Spacing added after every glyph, in pixels.\n    pub letter_spacing: f32,",
    ),
    (
        "            font_weight: 400,",
        "            font_weight: 400,\n            italic: false,\n            letter_spacing: 0.0,",
    ),
    (
        '''            "line-height" => {''',
        '''            "letter-spacing" => {
                style.letter_spacing = resolve_px(value, style.font_size).unwrap_or(0.0);
            }
            "font-style" => {
                style.italic = value.contains("italic") || value.contains("oblique");
            }
            "line-height" => {''',
    ),
    (
        "            family: self.font_family.clone(),",
        "            family: self.font_family.clone(),\n            italic: self.italic,\n            letter_spacing: self.letter_spacing,",
    ),
    (
        "        if from.has_font_weight {",
        "        if from.italic {\n            self.italic = true;\n        }\n        if from.letter_spacing.abs() > 0.001 {\n            self.letter_spacing = from.letter_spacing;\n        }\n        if from.has_font_weight {",
    ),
])

# ── text: italic and letter spacing through cosmic-text ─────────────────────
patch(Path("src/text.rs"), [
    (
        "    pub weight: u16,",
        "    pub weight: u16,\n    pub italic: bool,\n    /// Extra space after every glyph, as the browser applies it.\n    pub letter_spacing: f32,",
    ),
    (
        "            weight: 400,",
        "            weight: 400,\n            italic: false,\n            letter_spacing: 0.0,",
    ),
    (
        "        let mut attrs = Attrs::new().weight(cosmic_text::Weight(style.weight));",
        "        let mut attrs = Attrs::new().weight(cosmic_text::Weight(style.weight));\n        if style.italic {\n            attrs = attrs.style(cosmic_text::Style::Italic);\n        }\n        if style.letter_spacing.abs() > 0.01 {\n            attrs = attrs.letter_spacing(style.letter_spacing);\n        }",
    ),
])

# ── layout: the user agent's type defaults ──────────────────────────────────
patch(Path("src/layout.rs"), [
    (
        "    // A dialog stays out of the page until it is opened.",
        """    // Chromium's own type defaults, which a page is written on top of.
    if !effective.has_font_weight {
        if matches!(
            node.tag.to_ascii_lowercase().as_str(),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "strong" | "b" | "th"
        ) {
            effective.font_weight = 700;
            effective.has_font_weight = true;
        }
    }
    if !effective.italic
        && matches!(
            node.tag.to_ascii_lowercase().as_str(),
            "em" | "i" | "cite" | "dfn" | "var" | "address"
        )
    {
        effective.italic = true;
    }
    if !effective.has_font_family
        && matches!(
            node.tag.to_ascii_lowercase().as_str(),
            "code" | "kbd" | "samp" | "pre" | "tt"
        )
    {
        effective.font_family = Some("Consolas, 'Courier New', monospace".into());
        effective.has_font_family = true;
    }
    if matches!(node.tag.to_ascii_lowercase().as_str(), "small" | "sub" | "sup") {
        effective.font_size *= 0.83;
    }

    // A dialog stays out of the page until it is opened.""",
    ),
])

print("tipografia por defecto del navegador")
