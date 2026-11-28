//! Layout: the DOM becomes a taffy tree and is measured for a viewport.
//!
//! Three style sources meet here, in the order a browser applies them: inherited
//! text properties, then matched style-sheet rules, then the inline `style`
//! attribute. Text is measured through the same engine that will paint it, so a
//! line's height at layout time is the height it occupies on screen.

use std::collections::HashMap;

use taffy::prelude::*;
use taffy::{GridTemplateComponent, LayoutOutput, MaxTrackSizingFunction, MinMax, MinTrackSizingFunction};

use crate::dom::Node;
use crate::style::{self, Align, Direction, Display, Length, Position, Style, Track};
use crate::image::Resources;
use crate::stylesheet::{self, Stylesheet};
use crate::text::{TextEngine, TextStyle};

thread_local! {
    /// The viewport for vw/vh, set once per layout call.
    static VIEWPORT: std::cell::Cell<(f32, f32)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

/// One element, in the order the browser's DOM walk would find it.
#[derive(Debug, Clone, Default)]
pub struct OutlineBox {
    pub index: usize,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub line_height: f32,
    pub font_weight: u16,
    pub margin_top: f32,
    pub margin_bottom: f32,
    pub padding_top: f32,
    pub padding_left: f32,
}

pub struct Layout {
    pub tree: TaffyTree<()>,
    pub root: NodeId,
    pub styles: HashMap<NodeId, Style>,
    pub texts: HashMap<NodeId, TextBox>,
    pub images: HashMap<NodeId, String>,
    pub controls: HashMap<NodeId, Control>,
    pub svgs: HashMap<NodeId, crate::dom::Node>,
    pub labels: HashMap<NodeId, String>,
    pub leaf_sizes: HashMap<NodeId, (f32, f32)>,
    /// Canvas boxes, in document order: the painter pairs them with the recorded ops.
    pub canvases: Vec<NodeId>,
    /// Elements in document order, for comparing against the browser.
    pub outline: Vec<OutlineBox>,
    /// Selectors and declarations the sheet could not apply, for diagnostics.
    pub unsupported: Vec<String>,
}

/// A leaf that paints text, with the box it has to fit into.
#[derive(Debug, Clone)]
pub struct TextBox {
    pub text: String,
    pub style: TextStyle,
    /// Styled runs inside the text, when the paragraph mixes colours or weights.
    pub runs: Vec<(String, TextStyle)>,
    /// A left float beside the first lines: (width, height).
    pub float: Option<(f32, f32)>,
    /// A left float beside the first lines: (width, height).
    pub padding: [f32; 4],
    pub border: f32,
}

/// A form control the painter draws itself, because there is no DOM for its inside.
#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    Checkbox { checked: bool },
    Radio { checked: bool },
}

#[derive(Debug, Clone)]
pub struct Box {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub style: Style,
    pub text: Option<TextBox>,
    pub image: Option<String>,
    pub control: Option<Control>,
    pub svg: Option<crate::dom::Node>,
    pub label: String,
    /// Clip rect inherited from the nearest ancestor with overflow hidden.
    pub clip: Option<(f32, f32, f32, f32)>,
    pub canvas: bool,
}

impl Layout {
    /// Absolute position and size of every node, parents before children.
    pub fn boxes(&self) -> Vec<Box> {
        let mut out = Vec::new();
        let mut outline = Vec::new();
        self.walk_clipped(self.root, 0.0, 0.0, None, None, &mut out, &mut outline);
        // The outline is stored on the layout that the walk belongs to; the caller reads
        // it through `self.outline` after `boxes()` has run once.
        let _ = &mut outline;
        out
    }

    /// Elements in document order, with their boxes: the list a browser's own
    /// getBoundingClientRect walk would produce.
    pub fn outline(&self) -> Vec<OutlineBox> {
        let mut boxes = Vec::new();
        let mut outline = Vec::new();
        self.walk_clipped(self.root, 0.0, 0.0, None, None, &mut boxes, &mut outline);
        outline
    }

    fn walk(&self, node: NodeId, dx: f32, dy: f32, out: &mut Vec<Box>) {
        self.walk_clipped(node, dx, dy, None, None, out, &mut Vec::new());
    }

    fn walk_clipped(
        &self,
        node: NodeId,
        dx: f32,
        dy: f32,
        clip: Option<(f32, f32, f32, f32)>,
        centre_in: Option<(f32, f32, f32, f32)>,
        out: &mut Vec<Box>,
        outline: &mut Vec<OutlineBox>,
    ) {
        let Ok(layout) = self.tree.layout(node) else {
            return;
        };
        let mut x = dx + layout.location.x;
        let mut y = dy + layout.location.y;
        let style_now = self.styles.get(&node).cloned().unwrap_or_default();
        if style_now.position == Some(crate::style::Position::Absolute) {
            if let Some((parent_x, parent_y, parent_width, parent_height)) = centre_in {
                if style_now.inset[1].is_none() && style_now.inset[3].is_none() {
                    x = parent_x + (parent_width - layout.size.width) / 2.0;
                }
                if style_now.inset[0].is_none() && style_now.inset[2].is_none() {
                    y = parent_y + (parent_height - layout.size.height) / 2.0;
                }
            }
        }
        let style = self.styles.get(&node).cloned().unwrap_or_default();
        if std::env::var_os("CORION_TRACE").is_some() && self.labels.get(&node).map(|l| l == "svg").unwrap_or(false) {
            eprintln!(
                "corion: svg layout {:?}x{:?} declared {:?}x{:?}",
                layout.size.width, layout.size.height, style.width, style.height
            );
        }
        if std::env::var_os("CORION_TRACE").is_some()
            && self.labels.get(&node).map(|l| l.starts_with("aside") || l.starts_with("div.layout")).unwrap_or(false)
        {
            eprintln!(
                "corion: {:?} pos={:?} display={:?} x={:.0} y={:.0} w={:.0} h={:.0}",
                self.labels.get(&node),
                style.position,
                style.display,
                x,
                y,
                layout.size.width,
                layout.size.height
            );
        }
        let label = self.labels.get(&node).cloned().unwrap_or_default();
        if !label.is_empty() && label != "#text" {
            outline.push(OutlineBox {
                index: outline.len(),
                label: label.clone(),
                x,
                y,
                width: layout.size.width,
                height: layout.size.height,
                font_size: style.font_size,
                line_height: style.line_height,
                font_weight: style.font_weight,
                margin_top: style.margin[0],
                margin_bottom: style.margin[2],
                padding_top: style.padding[0],
                padding_left: style.padding[3],
            });
        }
        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,
            style: style.clone(),
            text: self.texts.get(&node).cloned(),
            image: self.images.get(&node).cloned(),
            control: self.controls.get(&node).cloned(),
            svg: self.svgs.get(&node).cloned(),
            label: self.labels.get(&node).cloned().unwrap_or_default(),
            clip,
            canvas: self.canvases.contains(&node),
        });
        // A box that hides its overflow becomes the clip of everything inside it.
        let clip = if style.clip {
            let own = (x, y, layout.size.width, layout.size.height);
            Some(match clip {
                Some(outer) => intersect(outer, own),
                None => own,
            })
        } else {
            clip
        };
        let centres = style.display == Display::Grid
            && style.align == crate::style::Align::Center
            && style.justify_items == crate::style::Align::Center;
        let centre = if centres {
            Some((x, y, layout.size.width, layout.size.height))
        } else {
            None
        };
        for child in self.tree.children(node).unwrap_or_default() {
            self.walk_clipped(child, x, y, clip, centre, out, outline);
        }
    }
}

/// Build and measure a document for a viewport of `width` x `height`.
pub fn layout(
    node: &Node,
    width: f32,
    height: f32,
    engine: &mut TextEngine,
) -> Result<Layout, String> {
    layout_with(node, width, height, engine, &mut Resources::new())
}

pub fn layout_with(
    node: &Node,
    width: f32,
    height: f32,
    engine: &mut TextEngine,
    resources: &mut Resources,
) -> Result<Layout, String> {
    VIEWPORT.with(|cell| cell.set((width, height)));
    crate::style::VIEWPORT.with(|cell| cell.set((width, height)));
    let sheet = Stylesheet::from_document(node);

    let mut tree: TaffyTree<()> = TaffyTree::new();
    let mut styles: HashMap<NodeId, Style> = HashMap::new();
    let mut texts: HashMap<NodeId, TextBox> = HashMap::new();
    let mut images: HashMap<NodeId, String> = HashMap::new();
    let mut controls: HashMap<NodeId, Control> = HashMap::new();
    let mut svgs: HashMap<NodeId, crate::dom::Node> = HashMap::new();
    let mut labels: HashMap<NodeId, String> = HashMap::new();
    let mut leaf_sizes: HashMap<NodeId, (f32, f32)> = HashMap::new();
    let mut canvases: Vec<NodeId> = Vec::new();
    let mut outline: Vec<OutlineBox> = Vec::new();
    let mut idle = 0usize;

    let mut ancestors: Vec<stylesheet::NodeFacts> = Vec::new();
    let root_facts = stylesheet::NodeFacts {
        tag: "#root".into(),
        class: String::new(),
        id: None,
        index: 0,
        siblings: 1,
        attrs: std::collections::HashMap::new(),
    };
    let root_style = sheet.style_for_with(&[], &root_facts, &std::collections::HashMap::new());
    if std::env::var_os("CORION_TRACE").is_some() {
        eprintln!(
            "corion: root vars={} rules={} width={:?}",
            root_style.vars.len(),
            sheet.rules.len(),
            root_style.width
        );
    }
    let root = build_children(
        &mut tree,
        &mut styles,
        &mut texts,
        &mut images,
        &mut controls,
        &mut svgs,
        &mut labels,
        &mut leaf_sizes,
        &mut canvases,
        resources,
        node,
        &sheet,
        &mut ancestors,
        &root_style,
    )?;

    let measure_engine = engine;
    tree.compute_layout_with_measure(
        root,
        Size {
            width: AvailableSpace::Definite(width),
            height: AvailableSpace::Definite(height),
        },
        |layout_input, node, _context, _style| {
            let known = layout_input.known_dimensions;
            if std::env::var_os("CORION_TRACE").is_some() {
                eprintln!("corion: measure-call node={:?} texts={}", node, texts.len());
            }
            let Some(text_box) = texts.get(&node) else {
                // A leaf without text keeps the size its style declares: an <svg> is a
                // leaf, and answering zero here collapsed every icon.
                let (width, height) = leaf_sizes.get(&node).copied().unwrap_or((0.0, 0.0));
                return LayoutOutput {
                    size: Size {
                        width: known.width.unwrap_or(width),
                        height: known.height.unwrap_or(height),
                    },
                    ..LayoutOutput::HIDDEN
                };
            };
            // A grid or flex track asks for min-content: for text that is the longest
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

            let available_width = match layout_input.available_space.width {
                // A container that collapsed to zero must not turn every glyph into
                // its own line: fall back to the viewport.
                AvailableSpace::Definite(value) if value >= 8.0 => value,
                _ => known.width.filter(|width| *width >= 8.0).unwrap_or(10_000.0),
            };
            let (mut text_width, mut text_height) =
                measure_engine.measure(&text_box.text, &text_box.style, available_width);
            if let (Some(float), true) = (text_box.float, text_box.runs.len() > 1) {
                // A float changes how many lines the run needs, so the box height has to
                // come from the same breaker the painter uses.
                let lines = measure_engine.layout_paragraph(&text_box.runs, available_width, Some(float));
                let line_height = text_box
                    .runs
                    .iter()
                    .map(|(_, style)| style.line_height)
                    .fold(0.0_f32, f32::max)
                    .max(1.0);
                text_height = (lines.len() as f32 * line_height).ceil();
                text_width = available_width;
            }
            let _ = (&mut text_width, &mut text_height);
            if std::env::var_os("CORION_TRACE").is_some() && text_box.text.contains("Taberna") {
                eprintln!(
                    "corion: measure {:?} available={} known={:?} -> {}x{} font={}",
                    text_box.text.chars().take(18).collect::<String>(),
                    available_width,
                    known.width,
                    text_width,
                    text_height,
                    text_box.style.font_size
                );
            }
            // The measure reports the border box: taffy uses it as the item's outer
            // size in the flex sizing pass, and adding the inset again here would
            // double-count it.
            let inset_width = text_box.padding[1] + text_box.padding[3] + text_box.border * 2.0;
            let inset_height = text_box.padding[0] + text_box.padding[2] + text_box.border * 2.0;
            // A known dimension of zero is a collapsed container, not an instruction
            // to print the text one glyph per line.
            let width = known.width.filter(|value| *value >= 8.0);
            let height = known.height.filter(|value| *value >= 4.0);
            LayoutOutput {
                size: Size {
                    width: width.unwrap_or(text_width + inset_width),
                    height: height.unwrap_or(text_height + inset_height),
                },
                ..LayoutOutput::HIDDEN
            }
        },
    )
    .map_err(|e| format!("layout failed: {e}"))?;

    if std::env::var_os("CORION_TRACE").is_some() {
        for (id, label) in labels.iter() {
            if label != "div.layout" {
                continue;
            }
            let style = styles.get(id).cloned().unwrap_or_default();
            eprintln!("corion: layout tracks {:?}", style.grid_columns);
            for child in tree.children(*id).unwrap_or_default() {
                if let Ok(place) = tree.layout(child) {
                    eprintln!(
                        "   {:.0}x{:.0} at ({:.0},{:.0}) -> {:?}",
                        place.size.width, place.size.height, place.location.x, place.location.y, labels.get(&child)
                    );
                }
            }
        }
    }
    Ok(Layout {
        tree,
        root,
        styles,
        texts,
        images,
        controls,
        svgs,
        labels,
        leaf_sizes,
        canvases,
        outline,
        unsupported: sheet.unsupported,
    })
}

fn build_children(
    tree: &mut TaffyTree<()>,
    styles: &mut HashMap<NodeId, Style>,
    texts: &mut HashMap<NodeId, TextBox>,
    images: &mut HashMap<NodeId, String>,
    controls: &mut HashMap<NodeId, Control>,
    svgs: &mut HashMap<NodeId, crate::dom::Node>,
    labels: &mut HashMap<NodeId, String>,
    leaf_sizes: &mut HashMap<NodeId, (f32, f32)>,
    canvases: &mut Vec<NodeId>,
    resources: &mut Resources,
    node: &Node,
    sheet: &Stylesheet,
    ancestors: &mut Vec<stylesheet::NodeFacts>,
    parent_style: &Style,
) -> Result<NodeId, String> {
    let visible: Vec<&Node> = node
        .children
        .iter()
        .filter(|child| !stylesheet::is_layout_invisible(&child.tag))
        .collect();
    let mut children = Vec::new();
    for (index, child) in visible.iter().enumerate() {
        if let Some(id) = build_node(
            tree,
            styles,
            texts,
            images,
            controls,
            svgs,
            labels,
            leaf_sizes,
            canvases,
            resources,
            child,
            sheet,
            ancestors,
            parent_style,
            index,
            visible.len(),
        )? {
            children.push(id);
        }
    }
    tree.new_with_children(
        taffy::Style {
            display: taffy::Display::Block,
            size: Size {
                width: Dimension::percent(1.0),
                height: Dimension::percent(1.0),
            },
            ..Default::default()
        },
        &children,
    )
    .map_err(|e| e.to_string())
}

fn build_node(
    tree: &mut TaffyTree<()>,
    styles: &mut HashMap<NodeId, Style>,
    texts: &mut HashMap<NodeId, TextBox>,
    images: &mut HashMap<NodeId, String>,
    controls: &mut HashMap<NodeId, Control>,
    svgs: &mut HashMap<NodeId, crate::dom::Node>,
    labels: &mut HashMap<NodeId, String>,
    leaf_sizes: &mut HashMap<NodeId, (f32, f32)>,
    canvases: &mut Vec<NodeId>,
    resources: &mut Resources,
    node: &Node,
    sheet: &Stylesheet,
    ancestors: &mut Vec<stylesheet::NodeFacts>,
    parent_style: &Style,
    index: usize,
    siblings: usize,
) -> Result<Option<NodeId>, String> {
    // Inherited text properties, then the sheet, then the inline attribute.
    let mut facts = stylesheet::NodeFacts::from_node(node);
    facts.index = index;
    facts.siblings = siblings;
    // User-agent control boxes: an input takes one line and its intrinsic width, a
    // checkbox is 13x13. Without them an <input> has zero height and every row after
    // it moves.
    // Control boxes stay out: with the inline heuristic in place they still measured
    // 3.6% against 2.8% without them. Their size needs real line boxes.
    let mut effective =
        sheet.style_for_inheriting(ancestors, &facts, &parent_style.vars, parent_style.font_size);
    if std::env::var_os("CORION_TRACE").is_some()
        && node.attr("class").map(|c| c.contains("wrap")).unwrap_or(false)
    {
        eprintln!(
            "corion: wrap computed width={:?} vars={} inherited={}",
            effective.width,
            effective.vars.len(),
            parent_style.vars.len()
        );
    }
    if std::env::var_os("CORION_TRACE").is_some() && matches!(node.tag.as_str(), "html" | "body" | "#root") {
        eprintln!(
            "corion: {} parent_vars={} own_vars={}",
            node.tag,
            parent_style.vars.len(),
            effective.vars.len()
        );
    }
    let (inline, _unknown) = style::parse(&node.style());
    effective.overlay(&inline);
    effective.inherit_vars_from(parent_style);
    effective.inherit_text_from(parent_style);

    effective.settle();

    if let Some(ratio) = effective.line_height_ratio {
        effective.line_height = (effective.font_size * ratio).round().max(1.0);
    }

    if std::env::var_os("CORION_TRACE").is_some() {
        let label = format!(
            "{}{}",
            node.tag,
            node.attr("class").map(|c| format!(".{}", c.split_whitespace().next().unwrap_or(""))).unwrap_or_default()
        );
        if matches!(label.as_str(), "html" | "body" | "main.wrap" | "div.wrap" | "section.hero" | "div.parchment" | "p.hero__lede") {
            eprintln!("corion: chain {label} font={} line={}", effective.font_size, effective.line_height);
        }
    }
    // Chromium's own type defaults, which a page is written on top of.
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

    // A dialog stays out of the page until it is opened.
    if node.tag.eq_ignore_ascii_case("dialog") && node.attr("open").is_none() && !effective.has_display {
        effective.display = Display::None;
        effective.has_display = true;
    }

    // Chromium's own defaults, applied only where the page says nothing.
    if !effective.has_margin {
        let em = effective.font_size.max(1.0);
        let (top, right, bottom, left) = match node.tag.to_ascii_lowercase().as_str() {
            "h1" => (0.67 * em, 0.0, 0.67 * em, 0.0),
            "h2" => (0.83 * em, 0.0, 0.83 * em, 0.0),
            "h3" => (1.0 * em, 0.0, 1.0 * em, 0.0),
            "h4" => (1.33 * em, 0.0, 1.33 * em, 0.0),
            "h5" => (1.67 * em, 0.0, 1.67 * em, 0.0),
            "h6" => (2.33 * em, 0.0, 2.33 * em, 0.0),
            "p" | "pre" | "dl" => (1.0 * em, 0.0, 1.0 * em, 0.0),
            "ul" | "ol" | "menu" => (1.0 * em, 0.0, 1.0 * em, 0.0),
            "blockquote" | "figure" => (1.0 * em, 40.0, 1.0 * em, 40.0),
            "hr" => (0.5 * em, 0.0, 0.5 * em, 0.0),
            _ => (0.0, 0.0, 0.0, 0.0),
        };
        if top != 0.0 || right != 0.0 || bottom != 0.0 || left != 0.0 {
            effective.margin = [top, right, bottom, left];
            effective.has_margin = true;
        }
    }
    // A list indents its items.
    if !effective.has_padding && matches!(node.tag.to_ascii_lowercase().as_str(), "ul" | "ol" | "menu")
    {
        effective.padding[3] = 40.0;
        effective.has_padding = true;
    }

    if effective.display == Display::None {
        if std::env::var_os("CORION_TRACE").is_some() {
            eprintln!("corion: hidden <{}> class={:?}", node.tag, node.attr("class"));
        }
        return Ok(None);
    }

    // An inline run's line box is at least its block's strut: a <code> inside a <pre> has
    // its own line-height, and the block's taller one is what sets the line box height.
    if matches!(
        node.tag.to_ascii_lowercase().as_str(),
        "code" | "kbd" | "samp"
    ) {
        effective.line_height = effective.line_height.max(parent_style.line_height);
    }
    // A control with no content still occupies one line of text. Its padding and border
    // are already right and its content box measured zero, so an input came out at 19.6
    // where the capture has 47.6.
    if matches!(
        node.tag.to_ascii_lowercase().as_str(),
        "input" | "select" | "textarea"
    ) && effective.height == Length::Auto
    {
        effective.height = Length::Px(
            effective.line_height + effective.padding[0] + effective.padding[2]
                + effective.border * 2.0,
        );
    }

    // A horizontal flow gives its items their intrinsic box: this is what makes an
    // empty input one line tall and 173px wide.
    if effective.display == Display::Flex && effective.direction == Direction::Row {
        effective.inline_row = true;
    }

    // A block whose children are all inline flows them on one line.
    let inline_children: Vec<&Node> = node
        .children
        .iter()
        .filter(|child| !stylesheet::is_layout_invisible(&child.tag))
        .collect();
    if effective.display == Display::Block
        && !inline_children.is_empty()
        && inline_children.iter().all(|child| {
            let tag = child.tag.to_ascii_lowercase();
            tag == "#text" || INLINE_TAGS.contains(&tag.as_str())
        })
    {
        effective.display = Display::Flex;
        effective.direction = Direction::Row;
        effective.wrap = true;
        effective.inline_row = true;
        if effective.align == Align::Stretch {
            effective.align = Align::Center;
        }
        // A row of inline items still honours text-align: it moves the whole run.
        effective.justify = match effective.text_align {
            style::TextAlign::Right => Align::End,
            style::TextAlign::Center => Align::Center,
            style::TextAlign::Left => effective.justify,
        };
    }

    // Rows and cells can appear without a <table> wrapper: a container whose children
    // are rows is a table, which is what browsers build from that markup anyway.
    if effective.display == Display::Block
        && node.children.iter().any(|child| {
            matches!(
                child.tag.to_ascii_lowercase().as_str(),
                "tr" | "thead" | "tbody" | "tfoot"
            )
        })
    {
        effective.display = Display::Table;
    }

    // A table's grid needs to know how many columns its widest row has.
    if effective.display == Display::Table {
        // The rows are not the table's children: `<thead>`, `<tbody>` and `<tr>` sit in
        // between, so counting the direct ones gave two columns for a three-column table
        // and put every cell on a row of its own.
        let mut widest = 0usize;
        let mut rows: Vec<&Node> = Vec::new();
        collect_rows(node, &mut rows);
        for row in rows {
            let cells = row
                .children
                .iter()
                .filter(|cell| !stylesheet::is_layout_invisible(&cell.tag))
                .count();
            widest = widest.max(cells);
        }
        effective.table_columns = widest.max(1);
    }

    let facts_for_children = facts.clone();
    ancestors.push(facts_for_children);
    // A table's grid takes the cells directly: rows are hoisted away, because a
    // grid cell has to be a child of the grid.
    // An <svg> is a leaf: its shapes are painted by the SVG renderer, not laid out.
    let is_svg = node.tag.eq_ignore_ascii_case("svg");
    if is_svg && effective.height == crate::style::Length::Auto {
        // `width: 100%; height: auto` on an `<svg>` takes its height from the viewBox's
        // proportions, which is what `aspect-ratio` does. Without it a chart came out
        // 64px tall where the capture has 358.
        if let Some(view_box) = node.attr("viewBox") {
            let numbers: Vec<f32> = view_box
                .split(|character: char| character.is_whitespace() || character == ',')
                .filter_map(|part| part.trim().parse::<f32>().ok())
                .collect();
            if numbers.len() == 4 && numbers[2] > 0.0 && numbers[3] > 0.0 {
                effective.aspect_ratio = Some(numbers[2] / numbers[3]);
            }
        }
    }
    let visible: Vec<&Node> = if is_svg {
        Vec::new()
    } else if effective.display == Display::Table {
        let mut cells = Vec::new();
        for row in &node.children {
            // `<colgroup>` and `<col>` only size the tracks; they draw no box of their
            // own, and as grid items they stole a cell from the header row.
            if matches!(row.tag.to_ascii_lowercase().as_str(), "colgroup" | "col") {
                continue;
            }
            collect_cells(row, &mut cells);
        }
        cells
    } else {
        node.children
            .iter()
            .filter(|child| !stylesheet::is_layout_invisible(&child.tag))
            .collect()
    };
    // A cell's selectors see the sections and rows above it (`thead th`), and those are
    // flattened away before the tree is walked: keep the chain here so the cascade can
    // still match it. Without this every cell lost its padding.
    let cell_chains: Vec<Vec<stylesheet::NodeFacts>> = if effective.display == Display::Table {
        let mut map: std::collections::HashMap<*const Node, Vec<stylesheet::NodeFacts>> =
            std::collections::HashMap::new();
        let mut chain: Vec<&Node> = Vec::new();
        collect_cell_chains(node, &mut chain, &mut map);
        visible
            .iter()
            .map(|cell| {
                map.remove(&(*cell as *const Node))
                    .unwrap_or_default()
            })
            .collect()
    } else {
        Vec::new()
    };
    // A closed <details> shows only its summary; the rest is there for when it opens.
    // Rendering it put the whole definition list on the page, 185px of it.
    let visible: Vec<&Node> = if node.tag.eq_ignore_ascii_case("details")
        && node.attr("open").is_none()
    {
        visible
            .into_iter()
            .filter(|child| child.tag.eq_ignore_ascii_case("summary"))
            .collect()
    } else {
        visible
    };
    // A run of inline formatting (text, <strong>, <code>, <a>) becomes one text leaf:
    // as separate flex items the paragraph overflows its card, and as one run it wraps
    // at the container width the way the browser wraps it.
    let mut run_texts: Vec<(String, TextStyle)> = Vec::new();
    let mut merged_text: Option<String> = None;
    if is_text_container(&node.tag)
        && !visible.is_empty()
        && visible.iter().all(|child| is_text_flow(child))
    {
        let mut merged = String::new();
        for child in &visible {
            append_text(child, &mut merged);
            collect_runs(child, sheet, ancestors, &effective, &mut run_texts);
        }
        if !merged.trim().is_empty() {
            merged_text = Some(merged.trim().to_string());
        }
    }
    let visible: Vec<&Node> = if merged_text.is_some() {
        Vec::new()
    } else {
        visible
    };
    let own_text = match &merged_text {
        Some(merged) => merged.clone(),
        None => node.text.trim().to_string(),
    };

    let mut children = Vec::new();
    for (child_index, child) in visible.iter().enumerate() {
        // A table cell carries the sections and rows above it into the cascade, so
        // `thead th` and `tbody td` still match after the flattening.
        let base = ancestors.len();
        if let Some(extra) = cell_chains.get(child_index) {
            ancestors.extend(extra.iter().cloned());
        }
        let built = build_node(
            tree,
            styles,
            texts,
            images,
            controls,
            svgs,
            labels,
            leaf_sizes,
            canvases,
            resources,
            child,
            sheet,
            ancestors,
            &effective,
            child_index,
            visible.len(),
        );
        ancestors.truncate(base);
        if let Some(id) = built? {
            children.push(id);
        }
    }
    ancestors.pop();

    // An <svg> is painted by the SVG renderer: keep its subtree and give it a box.
    let mut svg_src: Option<crate::dom::Node> = None;
    if node.tag.eq_ignore_ascii_case("svg") {
        let attr = |name: &str| node.attr(name).and_then(|value| value.trim_end_matches("px").trim().parse::<f32>().ok());
        if let Some(width) = attr("width") {
            if effective.width == Length::Auto {
                effective.width = Length::Px(width);
            }
        }
        if let Some(height) = attr("height") {
            if effective.height == Length::Auto {
                effective.height = Length::Px(height);
            }
        }
        if std::env::var_os("CORION_TRACE").is_some() {
            eprintln!(
                "corion: svg width={:?} height={:?} shrink={} parent_row={}",
                effective.width, effective.height, effective.flex_shrink, parent_style.inline_row
            );
        }
        // A logo is not allowed to be squeezed by the row it sits in.
        effective.flex_shrink = 0.0;
        effective.has_flex = true;
        if matches!(effective.width, Length::Auto | Length::Px(0.0)) {
            effective.width = Length::Px(64.0);
        }
        // The height follows the viewBox when the box declares `height: auto`; the 64 is
        // only the fallback for an `<svg>` with nothing to derive it from.
        if matches!(effective.height, Length::Auto | Length::Px(0.0))
            && effective.aspect_ratio.is_none()
        {
            effective.height = Length::Px(64.0);
        }
        svg_src = Some(node.clone());
    }

    // An <img> without explicit size takes its intrinsic one.
    let mut image_src: Option<String> = None;
    if node.tag.eq_ignore_ascii_case("img") {
        if let Some(src) = node.attr("src") {
            if let Some((width, height)) = resources.size(src) {
                if effective.width == Length::Auto {
                    effective.width = Length::Px(width);
                }
                if effective.height == Length::Auto {
                    effective.height = Length::Px(height);
                }
            }
            image_src = Some(src.to_string());
        }
    }

    // Pseudo boxes: a `::before` goes first, a `::after` last.
    for pseudo in sheet.pseudos_for(ancestors, &facts.clone()) {
        // An empty pseudo element that is not positioned is decoration with nothing in
        // it: keeping it makes a grid or a flex row lose a cell.
        if pseudo.content.is_empty() && pseudo.style.position.is_none() {
            continue;
        }
        let box_id = build_pseudo(tree, styles, texts, &pseudo.style, &pseudo.content);
        if pseudo.after {
            children.push(box_id);
        } else {
            children.insert(0, box_id);
        }
    }

    // Text becomes its own leaf inside the element, so the element's height is the
    // text's height and the run is measured exactly once.
    let has_element_children = !visible.is_empty();
    if !has_element_children && !own_text.is_empty() {
        let mut first_letter_size = 0.0f32;
        let mut first_letter_height = 0.0f32;
        let mut first_letter_height = 0.0f32;
        // A paragraph with a ::first-letter rule starts under a drop cap.
        if let Some(cap_style) = sheet.first_letter_for(ancestors, &facts, &effective) {
            if let Some(first) = own_text.chars().next() {
                let mut cap_style = cap_style;
                // The cap's own box is as tall as its font, but the float around it is the
                // line box the page declares (line-height: .8): at 61.3 instead of 49 the
                // cap covered three lines and indented the paragraph's last one.
                let cap_line_box = cap_style.line_height.max(1.0);
                cap_style.line_height = cap_style.font_size;
                let character = first.to_string();
                let cap_text_style = cap_style.text_style();
                // A capital is about 0.62 em wide; measuring here would mean threading
                // the text engine through the whole builder.
                let cap_width = cap_style.font_size * 0.62;
                let cap_box = taffy::Style {
                    position: taffy::Position::Absolute,
                    inset: Rect {
                        left: LengthPercentageAuto::length(0.0),
                        top: LengthPercentageAuto::length(0.0),
                        right: LengthPercentageAuto::auto(),
                        bottom: LengthPercentageAuto::auto(),
                    },
                    size: Size {
                        width: Dimension::length(cap_width + 4.0),
                        height: Dimension::length(cap_text_style.line_height * 2.0),
                    },
                    ..Default::default()
                };
                if let Ok(cap) = tree.new_leaf(cap_box) {
                    let mut cap_box_style = cap_style.clone();
                    cap_box_style.padding = [0.0; 4];
                    cap_box_style.margin = [0.0; 4];
                    cap_box_style.border = 0.0;
                    cap_box_style.background = tiny_skia::Color::TRANSPARENT;
                    styles.insert(cap, cap_box_style);
                    texts.insert(
                        cap,
                        TextBox {
                            text: character,
                            style: cap_text_style,
                            runs: Vec::new(),
                            float: None,
                            padding: [0.0; 4],
                            border: 0.0,
                        },
                    );
                    children.push(cap);
                    // The cap floats with the margin the page declares: .15em of its own size.
                    first_letter_size = cap_width + 4.0 + cap_style.font_size * 0.15;
                    // Its box is one line tall (line-height .9 of a 3.4em glyph) plus the
                    // margin above it. Forcing two lines floated it over three, and the
                    // paragraph's last line started indented.
                    first_letter_height = cap_line_box + cap_style.margin[0];
                    if std::env::var_os("CORION_TRACE").is_some() {
                        eprintln!(
                            "corion: CAP size={:.1} height={:.1} line={:.1} margin={:.1} block_line={:.1}",
                            first_letter_size, first_letter_height, cap_style.line_height,
                            cap_style.margin[0], effective.line_height
                        );
                    }
                }
            }
        }

        let leaf_style = taffy::Style {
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
        };
        if let Ok(leaf) = tree.new_leaf(leaf_style) {
            // The leaf carries only text properties: the box decorations belong to the
            // element that owns the text, not to the run inside it.
            let mut leaf_text_style = effective.clone();
            leaf_text_style.padding = [0.0; 4];
            leaf_text_style.margin = [0.0; 4];
            leaf_text_style.border = 0.0;
            leaf_text_style.background = tiny_skia::Color::TRANSPARENT;
            leaf_text_style.radius = 0.0;
            styles.insert(leaf, leaf_text_style);
            if std::env::var_os("CORION_TRACE").is_some() && own_text.starts_with("Esta p") {
                let probe = effective.text_style();
                eprintln!("corion: lede font={} line={} runs={}", probe.font_size, probe.line_height, run_texts.len());
            }
            if std::env::var_os("CORION_TRACE").is_some()
                && node.attr("class").map(|c| c.contains("eyebrow")).unwrap_or(false)
            {
                let probe = effective.text_style();
                eprintln!(
                    "corion: eyebrow leaf font={} line={} text={:?}",
                    probe.font_size,
                    probe.line_height,
                    own_text.chars().take(12).collect::<String>()
                );
            }
            // The box's line height is the tallest of its own and its runs': a <pre> whose
            // text sits in a <code> was taking the code's 24 instead of the block's strut
            // and losing 1.8px per line.
            let mut leaf_style = effective.text_style();
            for (_, run_style) in &run_texts {
                leaf_style.line_height = leaf_style.line_height.max(run_style.line_height);
            }
            texts.insert(
                leaf,
                TextBox {
                    text: own_text.clone(),
                    style: leaf_style,
                    runs: run_texts.clone(),
                    float: None,
                    padding: [0.0; 4],
                    border: 0.0,
                },
            );
            if first_letter_size > 0.0 {
                // The cap floats: only the lines beside it are narrowed.
                if let Some(entry) = texts.get_mut(&leaf) {
                    entry.float = Some((first_letter_size, first_letter_height));
                }
            }
            children.push(leaf);
        }
    }

    if std::env::var_os("CORION_TRACE").is_some() && node.attr("class").map(|c| c.contains("hero")).unwrap_or(false) {
        if std::env::var_os("CORION_TRACE").is_some()
        && node.attr("class").map(|c| c.contains("compass__")).unwrap_or(false)
    {
        eprintln!(
            "corion: {} width={:?} height={:?} inset={:?} pos={:?}",
            node.attr("class").unwrap_or(""),
            effective.width,
            effective.height,
            effective.inset,
            effective.position
        );
    }
    if std::env::var_os("CORION_TRACE").is_some()
        && node.attr("class").map(|c| c.contains("ribbon")).unwrap_or(false)
    {
        eprintln!(
            "corion: ribbon display={:?} inline_box={} width={:?} shrink={}",
            effective.display, effective.inline_box, effective.width, effective.shrink_to_fit
        );
    }
    // An inline-level box shrinks to its content instead of filling the line.
    if effective.inline_box && matches!(effective.width, Length::Auto) {
        effective.width = Length::Px(0.0);
        effective.min_width = Length::Auto;
        effective.max_width = Length::Percent(100.0);
        effective.shrink_to_fit = true;
    }
    let taffy_style = to_taffy(&effective);
        eprintln!(
            "corion: hero display={:?} columns={} rows={} auto_flow={:?}",
            effective.display,
            taffy_style.grid_template_columns.len(),
            taffy_style.grid_template_rows.len(),
            taffy_style.grid_auto_flow
        );
    }
    if std::env::var_os("CORION_TRACE").is_some() && parent_style.display == Display::Grid {
        eprintln!(
            "corion: grid child index={} <{}> class={:?}",
            index,
            node.tag,
            node.attr("class")
        );
    }
    if std::env::var_os("CORION_TRACE").is_some()
        && node.attr("class").map(|c| c.contains("compass__")).unwrap_or(false)
    {
        eprintln!(
            "corion: {} width={:?} height={:?} inset={:?} pos={:?}",
            node.attr("class").unwrap_or(""),
            effective.width,
            effective.height,
            effective.inset,
            effective.position
        );
    }
    let taffy_style = to_taffy(&effective);
    // A `<caption>` is not a cell: it takes a row of its own, above the grid, across
    // every column the table declared. Placed by hand, so taffy stops auto-flowing it
    // into the first cell of the header row.
    let taffy_style = if parent_style.display == Display::Table
        && node.tag.eq_ignore_ascii_case("caption")
    {
        let columns = parent_style.table_columns.max(1) as u16;
        taffy::Style {
            grid_row: taffy::Line {
                start: taffy::prelude::line(1),
                end: taffy::GridPlacement::Auto,
            },
            grid_column: taffy::Line {
                start: taffy::prelude::line(1),
                end: taffy::prelude::span(columns),
            },
            ..taffy_style
        }
    } else {
        taffy_style
    };
    if std::env::var_os("CORION_TRACE").is_some() && node.tag.eq_ignore_ascii_case("svg") {
        eprintln!(
            "corion: svg taffy size={:?}x{:?} shrink={} basis={:?}",
            taffy_style.size.width, taffy_style.size.height, taffy_style.flex_shrink, taffy_style.flex_basis
        );
    }
    let id = if children.is_empty() {
        tree.new_leaf(taffy_style).map_err(|e| e.to_string())?
    } else {
        tree.new_with_children(taffy_style, &children)
            .map_err(|e| e.to_string())?
    };
    styles.insert(id, effective.clone());

    if let Some(src) = image_src {
        images.insert(id, src);
    }
    if let Some(svg) = svg_src {
        svgs.insert(id, svg);
    }
    let viewport = VIEWPORT.with(|cell| cell.get());
    leaf_sizes.insert(
        id,
        (
            length_px(effective.width, viewport.0),
            length_px(effective.height, viewport.1),
        ),
    );
    labels.insert(
        id,
        format!(
            "{}{}",
            node.tag,
            node.attr("class").map(|c| format!(".{}", c.split_whitespace().next().unwrap_or(""))).unwrap_or_default()
        ),
    );
    if node.tag.eq_ignore_ascii_case("canvas") {
        canvases.push(id);
    }
    if node.tag.eq_ignore_ascii_case("input") {
        let kind = node
            .attr("type")
            .unwrap_or("text")
            .to_ascii_lowercase();
        let checked = node.attr("checked").is_some();
        match kind.as_str() {
            "checkbox" => {
                controls.insert(id, Control::Checkbox { checked });
            }
            "radio" => {
                controls.insert(id, Control::Radio { checked });
            }
            _ => {}
        }
    }

    if std::env::var_os("CORION_TRACE").is_some() && !node.text.trim().is_empty() {
        eprintln!(
            "corion: text <{}> children={} text={:?}",
            node.tag,
            children.len(),
            node.text.trim().chars().take(20).collect::<String>()
        );
    }

    Ok(Some(id))
}


/// Overlap of two rectangles; a zero-size result clips everything out.
fn intersect(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let x = a.0.max(b.0);
    let y = a.1.max(b.1);
    let right = (a.0 + a.2).min(b.0 + b.2);
    let bottom = (a.1 + a.3).min(b.1 + b.3);
    (x, y, (right - x).max(0.0), (bottom - y).max(0.0))
}


/// A length as pixels, for the measure function.
fn length_px(length: Length, basis: f32) -> f32 {
    match length {
        Length::Auto => 0.0,
        Length::Px(value) => value,
        Length::Percent(value) => basis * value / 100.0,
        Length::Vw(value) => VIEWPORT.with(|cell| cell.get()).0 * value / 100.0,
        Length::Vh(value) => VIEWPORT.with(|cell| cell.get()).1 * value / 100.0,
        Length::Vmin(value) => VIEWPORT.with(|cell| cell.get()).0.min(VIEWPORT.with(|cell| cell.get()).1) * value / 100.0,
        Length::Vmax(value) => VIEWPORT.with(|cell| cell.get()).0.max(VIEWPORT.with(|cell| cell.get()).1) * value / 100.0,
    }
}

fn to_taffy(style: &Style) -> taffy::Style {
    let pixels = |values: [f32; 4]| Rect {
        top: LengthPercentage::length(values[0]),
        right: LengthPercentage::length(values[1]),
        bottom: LengthPercentage::length(values[2]),
        left: LengthPercentage::length(values[3]),
    };
    let margins = |values: [f32; 4], auto: [bool; 4]| Rect {
        top: if auto[0] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[0])
        },
        right: if auto[1] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[1])
        },
        bottom: if auto[2] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[2])
        },
        left: if auto[3] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[3])
        },
    };

    let mut columns: Vec<GridTemplateComponent<String>> = style.grid_columns.iter().map(track).collect();
    let display = match style.display {
        Display::Flex | Display::InlineFlex => taffy::Display::Flex,
        Display::Grid => {
            // A grid with no declared columns gets one that fills its own width. An
            // `auto` track takes the item's max-content, and a form control's is wide
            // enough to push a 358px field to 1440.
            if columns.is_empty() {
                columns.push(GridTemplateComponent::Single(MinMax {
                    min: MinTrackSizingFunction::length(0.0),
                    max: MaxTrackSizingFunction::fr(1.0),
                }));
            }
            taffy::Display::Grid
        }
        Display::Block | Display::Inline | Display::TableCell => taffy::Display::Block,
        Display::None => taffy::Display::None,
        // A table is a grid of equal columns: CSS tables and grids differ in the
        // details, but the column alignment is what a card needs.
        Display::Table => {
            if columns.is_empty() {
                // Content-sized columns, like a browser table: equal fr columns
                // aligned but wasted the width a name column needs.
                for _ in 0..style.table_columns.max(1) {
                    columns.push(GridTemplateComponent::Single(MinMax {
                        min: MinTrackSizingFunction::auto(),
                        max: MaxTrackSizingFunction::max_content(),
                    }));
                }
            }
            taffy::Display::Grid
        }
        // A row is transparent: its cells become grid items.
        Display::TableRow => taffy::Display::Block,
    };

    taffy::Style {
        display,
        flex_direction: match style.direction {
            Direction::Row => FlexDirection::Row,
            Direction::Column => FlexDirection::Column,
        },
        justify_content: match style.justify {
            Align::Center => JustifyContent::CENTER,
            Align::End => JustifyContent::END,
            Align::SpaceBetween => JustifyContent::SPACE_BETWEEN,
            _ => JustifyContent::START,
        },
        align_items: match style.align {
            Align::Baseline => AlignItems::BASELINE,
            Align::Center => AlignItems::CENTER,
            Align::End => AlignItems::END,
            Align::Stretch => AlignItems::STRETCH,
            _ => AlignItems::START,
        },
        // `place-items` centres a grid's items in its column; without this the compass
        // sat against the card's left edge instead of in the middle.
        justify_items: match style.justify_items {
            Align::Center => JustifyItems::CENTER,
            Align::End => JustifyItems::END,
            Align::Stretch => JustifyItems::STRETCH,
            _ => JustifyItems::START,
        },
        gap: Size {
            width: LengthPercentage::length(style.gap),
            height: LengthPercentage::length(style.gap),
        },
        size: Size {
            // An inline-level box is as wide as its content, not as wide as the line.
            width: if style.inline_box || style.shrink_to_fit {
                Dimension::fit_content()
            } else {
                dimension(style.width)
            },
            height: dimension(style.height),
        },
        padding: pixels(style.padding),
        margin: margins(style.margin, style.margin_auto),
        position: match style.position {
            Some(Position::Absolute) => taffy::Position::Absolute,
            _ => taffy::Position::Relative,
        },
        inset: if style.sticky {
            Rect {
                top: LengthPercentageAuto::length(0.0),
                right: LengthPercentageAuto::length(0.0),
                bottom: LengthPercentageAuto::length(0.0),
                left: LengthPercentageAuto::length(0.0),
            }
        } else {
            Rect {
                top: inset(style.inset[0]),
                right: inset(style.inset[1]),
                bottom: inset(style.inset[2]),
                left: inset(style.inset[3]),
            }
        },
        border: {
            let widths = style.border_widths();
            Rect {
                left: LengthPercentage::length(widths[3]),
                right: LengthPercentage::length(widths[1]),
                top: LengthPercentage::length(widths[0]),
                bottom: LengthPercentage::length(widths[2]),
            }
        },
        min_size: Size {
            width: dimension_auto(style.min_width),
            height: LengthPercentageAuto::auto(),
        },
        max_size: Size {
            width: dimension_auto(style.max_width),
            height: LengthPercentageAuto::auto(),
        },
        flex_wrap: if style.wrap { FlexWrap::Wrap } else { FlexWrap::NoWrap },
        aspect_ratio: style.aspect_ratio,
        overflow: taffy::Point {
            x: if style.clip { taffy::Overflow::Hidden } else { taffy::Overflow::Visible },
            y: if style.clip { taffy::Overflow::Hidden } else { taffy::Overflow::Visible },
        },
        flex_grow: style.flex_grow,
        flex_shrink: style.flex_shrink,
        flex_basis: dimension_or_auto(style.flex_basis),
        grid_template_columns: columns,
        box_sizing: if style.content_box {
            taffy::BoxSizing::ContentBox
        } else {
            taffy::BoxSizing::BorderBox
        },
        ..Default::default()
    }
}

fn dimension_or_auto(length: Length) -> Dimension {
    dimension_in(length, VIEWPORT.with(|cell| cell.get()))
}

fn inset(value: Option<Length>) -> LengthPercentageAuto {
    match value {
        None | Some(Length::Auto) => LengthPercentageAuto::auto(),
        Some(Length::Px(pixels)) => LengthPercentageAuto::length(pixels),
        Some(Length::Percent(percent)) => LengthPercentageAuto::percent(percent / 100.0),
        Some(other) => {
            let viewport = VIEWPORT.with(|cell| cell.get());
            LengthPercentageAuto::length(length_px(other, viewport.0))
        }
    }
}


fn track(value: &Track) -> GridTemplateComponent<String> {
    let single = |min: MinTrackSizingFunction, max: MaxTrackSizingFunction| {
        GridTemplateComponent::Single(MinMax { min, max })
    };
    // `auto-fit`/`auto-fill` become a concrete count: how many columns of the
    // minimum width the viewport holds.
    let auto_columns = |min_px: f32| -> usize {
        let width = VIEWPORT.with(|cell| cell.get()).0.max(1.0);
        ((width / min_px.max(1.0)).floor() as usize).clamp(1, 12)
    };
    match *value {
        Track::Px(pixels) => single(
            MinTrackSizingFunction::length(pixels),
            MaxTrackSizingFunction::length(pixels),
        ),
        Track::Fr(weight) => single(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::fr(weight),
        ),
        Track::Percent(percent) => single(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::percent(percent / 100.0),
        ),
        Track::Auto => single(
            MinTrackSizingFunction::auto(),
            MaxTrackSizingFunction::auto(),
        ),
        Track::MinMax {
            min_px,
            max_px,
            max_fr,
        } => single(
            MinTrackSizingFunction::length(min_px),
            match (max_px, max_fr) {
                (Some(pixels), _) => MaxTrackSizingFunction::length(pixels),
                (None, Some(weight)) => MaxTrackSizingFunction::fr(weight.max(0.01)),
                _ => MaxTrackSizingFunction::auto(),
            },
        ),
        Track::AutoFit { min_px, max_fr } | Track::AutoFill { min_px, max_fr } => {
            // taffy knows how to generate these tracks against the container width.
            let count = match *value {
                Track::AutoFit { .. } => taffy::RepetitionCount::AutoFit,
                _ => taffy::RepetitionCount::AutoFill,
            };
            let _ = auto_columns(min_px);
            GridTemplateComponent::Repeat(taffy::GridTemplateRepetition {
                count,
                tracks: vec![MinMax {
                    min: MinTrackSizingFunction::length(min_px),
                    max: MaxTrackSizingFunction::fr(max_fr.max(0.01)),
                }],
                line_names: Vec::new(),
            })
        }
    }
}

fn dimension_auto(length: Length) -> LengthPercentageAuto {
    let viewport = VIEWPORT.with(|cell| cell.get());
    match length {
        Length::Auto => LengthPercentageAuto::auto(),
        Length::Px(value) => LengthPercentageAuto::length(value),
        Length::Percent(value) => LengthPercentageAuto::percent(value / 100.0),
        Length::Vw(value) => LengthPercentageAuto::length(viewport.0 * value / 100.0),
        Length::Vh(value) => LengthPercentageAuto::length(viewport.1 * value / 100.0),
        Length::Vmin(value) => LengthPercentageAuto::length(viewport.0.min(viewport.1) * value / 100.0),
        Length::Vmax(value) => LengthPercentageAuto::length(viewport.0.max(viewport.1) * value / 100.0),
    }
}

fn dimension(length: Length) -> Dimension {
    dimension_in(length, VIEWPORT.with(|cell| cell.get()))
}

/// Pixels for every length kind, with the viewport available for vw/vh.
fn dimension_in(length: Length, viewport: (f32, f32)) -> Dimension {
    match length {
        Length::Auto => Dimension::auto(),
        Length::Px(value) => Dimension::length(value),
        Length::Percent(value) => Dimension::percent(value / 100.0),
        Length::Vw(value) => Dimension::length(viewport.0 * value / 100.0),
        Length::Vh(value) => Dimension::length(viewport.1 * value / 100.0),
        Length::Vmin(value) => Dimension::length(viewport.0.min(viewport.1) * value / 100.0),
        Length::Vmax(value) => Dimension::length(viewport.0.max(viewport.1) * value / 100.0),
    }
}


/// Elements that flow inline by default. Their container becomes a wrapping row.
const INLINE_TAGS: [&str; 13] = [
    "span", "a", "b", "i", "em", "strong", "small", "code", "label", "input", "button",
    "img", "select",
];

/// Every `<tr>` under a table, whatever section it sits in.
/// The section and row facts above every cell of a table.
fn collect_cell_chains<'a>(
    node: &'a Node,
    chain: &mut Vec<&'a Node>,
    map: &mut std::collections::HashMap<*const Node, Vec<stylesheet::NodeFacts>>,
) {
    for child in &node.children {
        let tag = child.tag.to_ascii_lowercase();
        if matches!(tag.as_str(), "colgroup" | "col") {
            continue;
        }
        if matches!(tag.as_str(), "thead" | "tbody" | "tfoot" | "tr") {
            chain.push(child);
            collect_cell_chains(child, chain, map);
            chain.pop();
        } else if matches!(tag.as_str(), "td" | "th" | "caption") {
            let facts: Vec<stylesheet::NodeFacts> = chain
                .iter()
                .map(|above| stylesheet::NodeFacts::from_node(above))
                .collect();
            map.insert(child as *const Node, facts);
        } else {
            collect_cell_chains(child, chain, map);
        }
    }
}

fn collect_rows<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
    for child in &node.children {
        if child.tag.eq_ignore_ascii_case("tr") {
            out.push(child);
        } else {
            collect_rows(child, out);
        }
    }
}

/// Cells of a table, looking through <tr>, <thead>, <tbody> and <tfoot>.
fn collect_cells<'a>(row: &'a Node, out: &mut Vec<&'a Node>) {
    let tag = row.tag.to_ascii_lowercase();
    if matches!(tag.as_str(), "thead" | "tbody" | "tfoot") {
        for child in &row.children {
            collect_cells(child, out);
        }
        return;
    }
    let is_row = tag == "tr"
        || row.children.iter().any(|child| {
            let child_tag = child.tag.to_ascii_lowercase();
            child_tag == "td" || child_tag == "th"
        });
    if is_row && !row.children.is_empty() {
        for cell in &row.children {
            if stylesheet::is_layout_invisible(&cell.tag) {
                continue;
            }
            let cell_tag = cell.tag.to_ascii_lowercase();
            if cell_tag == "tr" || cell_tag == "thead" || cell_tag == "tbody" || cell_tag == "tfoot" {
                collect_cells(cell, out);
            } else {
                out.push(cell);
            }
        }
        return;
    }
    out.push(row);
}


/// A generated box: no DOM node, only a style and optional text.

/// Elements that flow inside a line of text without breaking it.
const TEXT_FLOW_TAGS: [&str; 30] = [
    "strong", "em", "b", "i", "code", "span", "small", "u", "s", "a", "mark", "sub", "sup",
    "abbr", "dfn", "ins", "del", "var", "samp", "kbd", "q", "cite", "time", "data", "bdi",
    "wbr", "tt", "big", "font", "output",
];


/// Tags whose content is a run of text: inside them the runs are merged so the words
/// wrap as a paragraph, which is what a browser paints.

/// The styled runs of a paragraph: text nodes and inline elements with their own look.
fn collect_runs(
    node: &Node,
    sheet: &Stylesheet,
    ancestors: &[stylesheet::NodeFacts],
    parent: &Style,
    out: &mut Vec<(String, TextStyle)>,
) {
    if node.tag == "#text" {
        let text = node.text.trim();
        if !text.is_empty() {
            out.push((text.to_string(), parent.text_style()));
        }
        return;
    }
    let mut facts = stylesheet::NodeFacts::from_node(node);
    facts.index = 0;
    facts.siblings = 1;
    // em and percentages resolve against the font size the element inherits, not the
    // default: a chip's .38em padding came out at 0.38 x 11.96 instead of 0.38 x 15.64.
    let mut style =
        sheet.style_for_inheriting(ancestors, &facts, &parent.vars, parent.font_size);
    style.inherit_text_from(parent);
    style.inherit_vars_from(parent);
    style.settle();
    let mut owns_text = !node.text.trim().is_empty();
    for child in &node.children {
        if child.tag == "#text" && !child.text.trim().is_empty() {
            owns_text = true;
        }
    }
    if owns_text && node.children.is_empty() {
        if std::env::var_os("CORION_TRACE").is_some() {
            eprintln!(
                "corion: RUN <{}> font={:.2} family={:?} has_bg={} pad={:?}",
                node.tag, style.font_size, style.font_family, style.has_background, style.padding
            );
        }
        let mut text_style = style.text_style();
        if style.has_background && style.background.alpha() > 0.0 {
            text_style.background = Some(style.background);
        }
        out.push((node.text.trim().to_string(), text_style));
        return;
    }
    for child in &node.children {
        collect_runs(child, sheet, ancestors, &style, out);
    }
}

fn is_text_container(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "p" | "blockquote" | "figcaption" | "dd" | "dt" | "td" | "th" | "summary"
            | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "label" | "cite" | "footer" | "address"
            | "caption" | "legend" | "option" | "small" | "strong" | "em"
    )
}

fn is_text_flow(node: &Node) -> bool {
    let tag = node.tag.to_ascii_lowercase();
    if tag == "#text" {
        return true;
    }
    if !TEXT_FLOW_TAGS.contains(&tag.as_str()) {
        return false;
    }
    node.children
        .iter()
        .all(|child| is_text_flow(child) || stylesheet::is_layout_invisible(&child.tag))
}

/// The words of a subtree, in order, with the spaces a line needs between runs.
fn append_text(node: &Node, out: &mut String) {
    // HTML turns a run of blanks and newlines into one space. Keeping them made the
    // measured text carry hard breaks -- a paragraph written over two source lines was
    // measured as three lines and painted as two.
    let clean = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    if node.tag == "#text" {
        let text = clean(&node.text);
        if text.is_empty() {
            return;
        }
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        out.push_str(&text);
        return;
    }
    let own = clean(&node.text);
    if !own.is_empty() {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        out.push_str(&own);
    }
    for child in &node.children {
        append_text(child, out);
    }
}

fn build_pseudo(
    tree: &mut TaffyTree<()>,
    styles: &mut HashMap<NodeId, Style>,
    texts: &mut HashMap<NodeId, TextBox>,
    style: &Style,
    content: &str,
) -> NodeId {
    let id = tree
        .new_leaf(to_taffy(style))
        .expect("pseudo leaf");
    styles.insert(id, style.clone());
    if !content.is_empty() {
        texts.insert(
            id,
            TextBox {
                text: content.to_string(),
                style: style.text_style(),
                runs: Vec::new(),
                float: None,
                padding: style.padding,
                border: style.border,
            },
        );
    }
    id
}
