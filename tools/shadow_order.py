# A `box-shadow` is painted behind the element's own background, not over it: the
# masthead's shadow was darkening its own interior by half before the glint composed.
from pathlib import Path

path = Path("src/paint.rs")
lines = path.read_text(encoding="utf-8").splitlines()

start = next(
    index
    for index, line in enumerate(lines)
    if "if let Some((offset_y, blur, colour)) = style.drop_shadow {" in line
)
# the block ends at the first line that is exactly "        }" after the start
end = next(
    index
    for index in range(start + 1, len(lines))
    if lines[index] == "        }"
)
block = lines[start : end + 1]

# where to put it: right after the box's style is taken, before any background
anchor = next(
    index
    for index, line in enumerate(lines)
    if line.strip() == "let style = &node.style;" and index < start
)

without = lines[:start] + lines[end + 1 :]
# the anchor moved by the removal if it was before start (it is)
insert_at = next(
    index
    for index, line in enumerate(without)
    if line.strip() == "let style = &node.style;"
) + 1

result = without[:insert_at] + ["        // The shadow goes down first: it belongs behind the box, not on top of it."] + block + without[insert_at:]
path.write_text("\n".join(result) + "\n", encoding="utf-8")
print(f"sombra movida: {len(block)} lineas")
