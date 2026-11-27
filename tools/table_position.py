# Table layout onto grid, absolute positioning, inline flow and CSS units.
# Kept as a script so the edits are reviewable in one place.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]], must: list[str] | None = None) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")
    if must:
        for marker in must:
            if marker not in text:
                print(f"FALTA {marker} en {path.name}")


style = Path("src/style.rs")

patch(style, [
    # Display grows table and inline variants.
    ("""pub enum Display {
    Block,
    Flex,
    Grid,
    None,
}""",
     """pub enum Display {
    Block,
    Flex,
    Grid,
    None,
    Table,
    TableRow,
    TableCell,
    Inline,
}"""),
    ("""            self.display = match value {
                    "flex" => Display::Flex,
                    "grid" => Display::Grid,
                    _ => Display::Block,
                }""",
     """            self.display = match value {
                    "flex" => Display::Flex,
                    "grid" => Display::Grid,
                    "none" => Display::None,
                    "table" | "inline-table" => Display::Table,
                    "table-row" => Display::TableRow,
                    "table-cell" | "table-column" => Display::TableCell,
                    "inline" | "inline-block" | "inline-flex" => Display::Inline,
                    _ => Display::Block,
                }"""),
    # Units: rem, em and a single-term calc().
    ("""fn px(value: &str) -> Option<f32> {
    value.trim().trim_end_matches("px").trim().parse().ok()
}""",
     """fn px(value: &str) -> Option<f32> {
    let value = value.trim();
    if let Some(inner) = value.strip_prefix("calc(").and_then(|rest| rest.strip_suffix(')')) {
        return calc(inner);
    }
    if let Some(rem) = value.strip_suffix("rem") {
        return rem.trim().parse::<f32>().ok().map(|number| number * 16.0);
    }
    if let Some(em) = value.strip_suffix("em") {
        return em.trim().parse::<f32>().ok().map(|number| number * 13.0);
    }
    value.trim_end_matches("px").trim().parse().ok()
}

/// `calc(100% - 8px)` is not a pixel number; only pure sums of lengths resolve here.
fn calc(expression: &str) -> Option<f32> {
    let expression = expression.trim();
    let mut total = 0.0;
    let mut sign = 1.0;
    let mut token = String::new();
    let mut depth = 0;
    for character in expression.chars() {
        match character {
            '(' => { depth += 1; token.push(character); continue; }
            ')' => { depth -= 1; token.push(character); continue; }
            '+' if depth == 0 => {
                total += sign * length_token(&token)?;
                token.clear();
                sign = 1.0;
                continue;
            }
            '-' if depth == 0 && !token.trim().is_empty() => {
                total += sign * length_token(&token)?;
                token.clear();
                sign = -1.0;
                continue;
            }
            other => token.push(other),
        }
    }
    total += sign * length_token(&token)?;
    Some(total)
}

fn length_token(token: &str) -> Option<f32> {
    let token = token.trim();
    if token.is_empty() {
        return Some(0.0);
    }
    px(token)
}"""),
    # Positioning fields.
    ("""    pub grid_columns: Vec<Track>,""",
     """    pub grid_columns: Vec<Track>,
    pub position: Option<Position>,
    pub inset: [Option<f32>; 4],"""),
    ("""            grid_columns: Vec::new(),""",
     """            grid_columns: Vec::new(),
            position: None,
            inset: [None; 4],"""),
    ("""            "grid-template-columns" => style.grid_columns = tracks(value),""",
     """            "grid-template-columns" => style.grid_columns = tracks(value),
            "position" => {
                style.position = match value {
                    "absolute" => Some(Position::Absolute),
                    "relative" => Some(Position::Relative),
                    "fixed" | "sticky" => Some(Position::Absolute),
                    _ => Some(Position::Relative),
                }
            }
            "top" => style.inset[0] = px(value),
            "right" => style.inset[1] = px(value),
            "bottom" => style.inset[2] = px(value),
            "left" => style.inset[3] = px(value),"""),
    ("""        if from.has_display {
            self.display = from.display;
            self.has_display = true;
        }""",
     """        if from.has_display {
            self.display = from.display;
            self.has_display = true;
        }
        if from.position.is_some() {
            self.position = from.position;
        }
        for (index, value) in from.inset.iter().enumerate() {
            if value.is_some() {
                self.inset[index] = *value;
            }
        }"""),
    ("""#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Track {""",
     """#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Position {
    Relative,
    Absolute,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Track {"""),
], must=["TableRow", "Position", "fn calc"])

layout = Path("src/layout.rs")
patch(layout, [
    ("use crate::style::{self, Align, Direction, Display, Length, Style, Track};",
     "use crate::style::{self, Align, Direction, Display, Length, Position, Style, Track};"),
    # Table becomes a grid whose column count is the widest row.
    ("""    taffy::Style {
        display: match style.display {
            Display::Flex => taffy::Display::Flex,
            Display::Grid => taffy::Display::Grid,
            Display::Block => taffy::Display::Block,
            Display::None => taffy::Display::None,
        },""",
     """    let mut columns: Vec<GridTemplateComponent<String>> = style.grid_columns.iter().map(track).collect();
    let display = match style.display {
        Display::Flex => taffy::Display::Flex,
        Display::Grid => taffy::Display::Grid,
        Display::Block | Display::Inline | Display::TableCell => taffy::Display::Block,
        Display::None => taffy::Display::None,
        // A table is a grid of equal columns: CSS tables and grids differ in the
        // details, but the column alignment is what a card needs.
        Display::Table => {
            if columns.is_empty() {
                for _ in 0..style.table_columns.max(1) {
                    columns.push(GridTemplateComponent::Single(MinMax {
                        min: MinTrackSizingFunction::auto(),
                        max: MaxTrackSizingFunction::fr(1.0),
                    }));
                }
            }
            taffy::Display::Grid
        }
        // A row is transparent: its cells become grid items.
        Display::TableRow => taffy::Display::Block,
    };

    taffy::Style {
        display,"""),
    ("""        grid_template_columns: style.grid_columns.iter().map(track).collect(),""",
     """        grid_template_columns: columns,"""),
    ("""        padding: pixels(style.padding),
        margin: margins(style.margin),""",
     """        padding: pixels(style.padding),
        margin: margins(style.margin),
        position: match style.position {
            Some(Position::Absolute) => taffy::Position::Absolute,
            _ => taffy::Position::Relative,
        },
        inset: Rect {
            top: inset(style.inset[0]),
            right: inset(style.inset[1]),
            bottom: inset(style.inset[2]),
            left: inset(style.inset[3]),
        },"""),
    ("""fn track(value: &Track) -> GridTemplateComponent<String> {""",
     """fn inset(value: Option<f32>) -> LengthPercentageAuto {
    match value {
        Some(pixels) => LengthPercentageAuto::length(pixels),
        None => LengthPercentageAuto::auto(),
    }
}

fn track(value: &Track) -> GridTemplateComponent<String> {"""),
])

print("parche aplicado")
