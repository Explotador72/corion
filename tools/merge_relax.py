# Only a colour change stops the merge, and a merged run fills its container so it
# wraps at the card width instead of running past the border.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

old_guard = """        if child_style.color != effective.color
            || child_style.has_background
            || child_style.font_weight != effective.font_weight
            || (child_style.font_size - effective.font_size).abs() > 0.01
        {"""
new_guard = """        if child_style.color != effective.color {
            plain_run = false;
            break;
        }
        if (child_style.font_size - effective.font_size).abs() > 0.01
            && !child_style.has_background
        {"""
if old_guard not in text:
    print("NO ENCONTRADO: guard")
else:
    text = text.replace(old_guard, new_guard, 1)
    # close the extra block the previous guard left open
    text = text.replace(
        """            plain_run = false;
            break;
        }
        {
            plain_run = false;
            break;
        }""",
        """            plain_run = false;
            break;
        }""",
        1,
    )

old_leaf = """        let leaf_style = taffy::Style {
            display: taffy::Display::Block,
            size: Size {
                width: Dimension::auto(),
                height: Dimension::auto(),
            },
            ..Default::default()
        };"""
new_leaf = """        let leaf_style = taffy::Style {
            display: taffy::Display::Block,
            size: Size {
                // A merged paragraph fills its container so the run wraps there.
                width: if merged_text.is_some() {
                    Dimension::percent(1.0)
                } else {
                    Dimension::auto()
                },
                height: Dimension::auto(),
            },
            ..Default::default()
        };"""
if old_leaf not in text:
    print("NO ENCONTRADO: leaf style")
else:
    text = text.replace(old_leaf, new_leaf, 1)

path.write_text(text, encoding="utf-8")
print("guard relajado y hoja al 100%")
