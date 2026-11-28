# inline-flex is a flex container, not a block: the icon and the label of a button sit
# side by side and the pill shrinks to them.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/style.rs"), [
    (
        "    Grid,",
        "    Grid,\n    /// inline-flex / inline-grid: a flex container that shrinks to its content.\n    InlineFlex,",
    ),
    (
        '''                    "inline" => Display::Inline,
                    "inline-block" | "inline-flex" | "inline-grid" => {
                        style.inline_box = true;
                        Display::Inline
                    }''',
        '''                    "inline" => Display::Inline,
                    "inline-block" => {
                        style.inline_box = true;
                        Display::Inline
                    }
                    "inline-flex" | "inline-grid" => {
                        style.inline_box = true;
                        Display::InlineFlex
                    }''',
    ),
])

patch(Path("src/layout.rs"), [
    (
        "        Display::Flex => taffy::Display::Flex,",
        "        Display::Flex | Display::InlineFlex => taffy::Display::Flex,",
    ),
])

# the inline-row heuristic must not touch an inline-flex box
text = Path("src/layout.rs").read_text(encoding="utf-8")
if "Display::InlineFlex => taffy::Display::Flex," in text:
    print("taffy listo")

print("inline-flex")
