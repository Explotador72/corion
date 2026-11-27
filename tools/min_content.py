# min-content for text is the longest word, not the whole line: measuring the line
# makes a grid track grow past its fr share.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

old = """            let available_width = match layout_input.available_space.width {"""
new = """            // A grid or flex track asks for min-content: for text that is the longest
            // word, and answering with the whole line makes the track overflow.
            if matches!(layout_input.available_space.width, AvailableSpace::MinContent) {
                if let Some(text_box) = texts.get(&node) {
                    let widest = text_box
                        .text
                        .split_whitespace()
                        .map(|word| {
                            measure_engine
                                .measure(word, &text_box.style, 10_000.0)
                                .0
                        })
                        .fold(0.0_f32, f32::max);
                    return LayoutOutput {
                        size: Size {
                            width: known.width.unwrap_or(widest),
                            height: known
                                .height
                                .unwrap_or(text_box.style.line_height.max(1.0)),
                        },
                        ..LayoutOutput::HIDDEN
                    };
                }
            }

            let available_width = match layout_input.available_space.width {"""
if old not in text:
    print("NO ENCONTRADO: available width")
else:
    text = text.replace(old, new, 1)

path.write_text(text, encoding="utf-8")
print("min-content por palabra")
