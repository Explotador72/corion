# Sets has_* flags on the box properties so a stylesheet can override a user-agent
# default (including back to `auto`), and rewrites overlay() to use them.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

fields = """    pub has_color: bool,"""
new_fields = """    pub has_width: bool,
    pub has_height: bool,
    pub has_padding: bool,
    pub has_margin: bool,
    pub has_background: bool,
    pub has_border: bool,
    pub has_display: bool,
    pub has_gap: bool,
    pub has_radius: bool,
    pub has_opacity: bool,
    pub has_color: bool,"""
text = text.replace(fields, new_fields, 1)

defaults = """            has_color: false,"""
new_defaults = """            has_width: false,
            has_height: false,
            has_padding: false,
            has_margin: false,
            has_background: false,
            has_border: false,
            has_display: false,
            has_gap: false,
            has_radius: false,
            has_opacity: false,
            has_color: false,"""
text = text.replace(defaults, new_defaults, 1)

# Mark the properties as explicitly declared where they are parsed.
pairs = [
    ('style.gap = px(value).unwrap_or(0.0);', 'style.gap = px(value).unwrap_or(0.0);\n                style.has_gap = true;'),
    ('"width" => style.width = length(value),', '"width" => { style.width = length(value); style.has_width = true; }'),
    ('"height" => style.height = length(value),', '"height" => { style.height = length(value); style.has_height = true; }'),
    ('"padding" => style.padding = box_sides(value),', '"padding" => { style.padding = box_sides(value); style.has_padding = true; }'),
    ('"margin" => style.margin = box_sides(value),', '"margin" => { style.margin = box_sides(value); style.has_margin = true; }'),
    ('"border-radius" => style.radius = px(value).unwrap_or(0.0),', '"border-radius" => { style.radius = px(value).unwrap_or(0.0); style.has_radius = true; }'),
    ('"opacity" => style.opacity = value.parse::<f32>().unwrap_or(1.0).clamp(0.0, 1.0),', '"opacity" => { style.opacity = value.parse::<f32>().unwrap_or(1.0).clamp(0.0, 1.0); style.has_opacity = true; }'),
    ('style.display = match value {', 'style.has_display = true;\n                style.display = match value {'),
]
for old, new in pairs:
    if old not in text:
        print("NO ENCONTRADO:", old)
    text = text.replace(old, new)

# Background and border shorthands.
text = text.replace("""                if let Some(color) = color_of(value) {
                    style.background = color;
                } else {""", """                if let Some(color) = color_of(value) {
                    style.background = color;
                    style.has_background = true;
                } else {""", 1)
text = text.replace("""                style.border = width;
                style.border_color = color;""", """                style.border = width;
                style.border_color = color;
                style.has_border = true;""")

# overlay(): every box property guarded by its flag.
old_overlay = """        if from.background.alpha() > 0.0 {
            self.background = from.background;
        }
        if from.radius > 0.0 {
            self.radius = from.radius;
        }
        if from.border > 0.0 {
            self.border = from.border;
            self.border_color = from.border_color;
        }
        if from.gap > 0.0 {
            self.gap = from.gap;
        }
        if from.width != Length::Auto {
            self.width = from.width;
        }
        if from.height != Length::Auto {
            self.height = from.height;
        }
        if from.min_width != Length::Auto {
            self.min_width = from.min_width;
        }
        if from.max_width != Length::Auto {
            self.max_width = from.max_width;
        }
        if from.padding != [0.0; 4] {
            self.padding = from.padding;
        }
        if from.margin != [0.0; 4] {
            self.margin = from.margin;
        }
        if from.justify != Align::Start {
            self.justify = from.justify;
        }
        if from.align != Align::Stretch {
            self.align = from.align;
        }
        if from.direction != Direction::Row {
            self.direction = from.direction;
        }
        if from.display != Display::Block {
            self.display = from.display;
        }
        if from.wrap {
            self.wrap = true;
        }
        if from.opacity < 1.0 {
            self.opacity = from.opacity;
        }"""
new_overlay = """        if from.has_background {
            self.background = from.background;
            self.has_background = true;
        }
        if from.has_radius {
            self.radius = from.radius;
            self.has_radius = true;
        }
        if from.has_border {
            self.border = from.border;
            self.border_color = from.border_color;
            self.has_border = true;
        }
        if from.has_gap {
            self.gap = from.gap;
            self.has_gap = true;
        }
        if from.has_width {
            self.width = from.width;
            self.has_width = true;
        }
        if from.has_height {
            self.height = from.height;
            self.has_height = true;
        }
        if from.min_width != Length::Auto {
            self.min_width = from.min_width;
        }
        if from.max_width != Length::Auto {
            self.max_width = from.max_width;
        }
        if from.has_padding {
            self.padding = from.padding;
            self.has_padding = true;
        }
        if from.has_margin {
            self.margin = from.margin;
            self.has_margin = true;
        }
        if from.justify != Align::Start {
            self.justify = from.justify;
        }
        if from.align != Align::Stretch {
            self.align = from.align;
        }
        if from.direction != Direction::Row {
            self.direction = from.direction;
        }
        if from.has_display {
            self.display = from.display;
            self.has_display = true;
        }
        if from.wrap {
            self.wrap = true;
        }
        if from.has_opacity {
            self.opacity = from.opacity;
            self.has_opacity = true;
        }"""
if old_overlay not in text:
    print("overlay original no encontrado")
text = text.replace(old_overlay, new_overlay)

path.write_text(text, encoding="utf-8")
print("flags aplicados")
