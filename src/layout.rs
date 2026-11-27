//! Layout: the DOM becomes a taffy tree and is measured for a viewport.
//!
//! Three style sources meet here, in the order a browser applies them: inherited
//! text properties, then matched style-sheet rules, then the inline `style`
//! attribute. Text is measured through the same engine that will paint it, so a
//! line's height at layout time is the height it occupies on screen.

use std::collections::HashMap;

use taffy::prelude::*;
use taffy::LayoutOutput;

use crate::dom::Node;
use crate::style::{self, Align, Direction, Display, Length, Style};
use crate::image::Resources;
use crate::stylesheet::{self, Stylesheet};
use crate::text::{TextEngine, TextStyle};

pub struct Layout {
    pub tree: TaffyTree<()>,
    pub root: NodeId,
    pub styles: HashMap<NodeId, Style>,
    pub texts: HashMap<NodeId, TextBox>,
    pub images: HashMap<NodeId, String>,
    /// Selectors and declarations the sheet could not apply, for diagnostics.
    pub unsupported: Vec<String>,
}

/// A leaf that paints text, with the box it has to fit into.
#[derive(Debug, Clone)]
pub struct TextBox {
    pub text: String,
    pub style: TextStyle,
    pub padding: [f32; 4],
    pub border: f32,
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
}

impl Layout {
    /// Absolute position and size of every node, parents before children.
    pub fn boxes(&self) -> Vec<Box> {
        let mut out = Vec::new();
        self.walk(self.root, 0.0, 0.0, &mut out);
        out
    }

    fn walk(&self, node: NodeId, dx: f32, dy: f32, out: &mut Vec<Box>) {
        let Ok(layout) = self.tree.layout(node) else {
            return;
        };
        let x = dx + layout.location.x;
        let y = dy + layout.location.y;
        out.push(Box {
            x,
            y,
            width: layout.size.width,
            height: layout.size.height,
            style: self.styles.get(&node).cloned().unwrap_or_default(),
            text: self.texts.get(&node).cloned(),
            image: self.images.get(&node).cloned(),
        });
        for child in self.tree.children(node).unwrap_or_default() {
            self.walk(child, x, y, out);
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
    let sheet = Stylesheet::from_document(node);

    let mut tree: TaffyTree<()> = TaffyTree::new();
    let mut styles: HashMap<NodeId, Style> = HashMap::new();
    let mut texts: HashMap<NodeId, TextBox> = HashMap::new();
    let mut images: HashMap<NodeId, String> = HashMap::new();

    let mut ancestors: Vec<stylesheet::NodeFacts> = Vec::new();
    let root_style = Style::default();
    let root = build_children(
        &mut tree,
        &mut styles,
        &mut texts,
        &mut images,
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
            let Some(text_box) = texts.get(&node) else {
                return LayoutOutput {
                    size: Size {
                        width: known.width.unwrap_or(0.0),
                        height: known.height.unwrap_or(0.0),
                    },
                    ..LayoutOutput::HIDDEN
                };
            };
            let available_width = match layout_input.available_space.width {
                AvailableSpace::Definite(value) => value,
                _ => known.width.unwrap_or(10_000.0),
            };
            let (text_width, text_height) =
                measure_engine.measure(&text_box.text, &text_box.style, available_width);
            // The measure reports the border box: taffy uses it as the item's outer
            // size in the flex sizing pass, and adding the inset again here would
            // double-count it.
            let inset_width = text_box.padding[1] + text_box.padding[3] + text_box.border * 2.0;
            let inset_height = text_box.padding[0] + text_box.padding[2] + text_box.border * 2.0;
            LayoutOutput {
                size: Size {
                    width: known.width.unwrap_or(text_width + inset_width),
                    height: known.height.unwrap_or(text_height + inset_height),
                },
                ..LayoutOutput::HIDDEN
            }
        },
    )
    .map_err(|e| format!("layout failed: {e}"))?;

    Ok(Layout {
        tree,
        root,
        styles,
        texts,
        images,
        unsupported: sheet.unsupported,
    })
}

fn build_children(
    tree: &mut TaffyTree<()>,
    styles: &mut HashMap<NodeId, Style>,
    texts: &mut HashMap<NodeId, TextBox>,
    images: &mut HashMap<NodeId, String>,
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
    let mut effective = sheet.style_for(ancestors, &facts);
    let (inline, _unknown) = style::parse(&node.style());
    effective.overlay(&inline);
    effective.inherit_text_from(parent_style);

    if effective.display == Display::None {
        return Ok(None);
    }

    ancestors.push(facts);
    let visible: Vec<&Node> = node
        .children
        .iter()
        .filter(|child| !stylesheet::is_layout_invisible(&child.tag))
        .collect();
    let mut children = Vec::new();
    for (child_index, child) in visible.iter().enumerate() {
        if let Some(id) = build_node(
            tree,
            styles,
            texts,
            images,
            resources,
            child,
            sheet,
            ancestors,
            &effective,
            child_index,
            visible.len(),
        )? {
            children.push(id);
        }
    }
    ancestors.pop();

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

    let taffy_style = to_taffy(&effective);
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

    // Text on a leaf element only: a container's stray text has no box to live in.
    if children.is_empty() && !node.text.trim().is_empty() {
        texts.insert(
            id,
            TextBox {
                text: node.text.trim().to_string(),
                style: effective.text_style(),
                padding: effective.padding,
                border: effective.border,
            },
        );
    }

    Ok(Some(id))
}

fn to_taffy(style: &Style) -> taffy::Style {
    let pixels = |values: [f32; 4]| Rect {
        top: LengthPercentage::length(values[0]),
        right: LengthPercentage::length(values[1]),
        bottom: LengthPercentage::length(values[2]),
        left: LengthPercentage::length(values[3]),
    };
    let margins = |values: [f32; 4]| Rect {
        top: LengthPercentageAuto::length(values[0]),
        right: LengthPercentageAuto::length(values[1]),
        bottom: LengthPercentageAuto::length(values[2]),
        left: LengthPercentageAuto::length(values[3]),
    };

    taffy::Style {
        display: match style.display {
            Display::Flex => taffy::Display::Flex,
            Display::Grid => taffy::Display::Grid,
            Display::Block => taffy::Display::Block,
            Display::None => taffy::Display::None,
        },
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
            Align::Center => AlignItems::CENTER,
            Align::End => AlignItems::END,
            Align::Stretch => AlignItems::STRETCH,
            _ => AlignItems::START,
        },
        gap: Size {
            width: LengthPercentage::length(style.gap),
            height: LengthPercentage::length(style.gap),
        },
        size: Size {
            width: dimension(style.width),
            height: dimension(style.height),
        },
        padding: pixels(style.padding),
        margin: margins(style.margin),
        border: Rect {
            top: LengthPercentage::length(style.border),
            right: LengthPercentage::length(style.border),
            bottom: LengthPercentage::length(style.border),
            left: LengthPercentage::length(style.border),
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
        box_sizing: if style.content_box {
            taffy::BoxSizing::ContentBox
        } else {
            taffy::BoxSizing::BorderBox
        },
        ..Default::default()
    }
}

fn dimension_auto(length: Length) -> LengthPercentageAuto {
    match length {
        Length::Auto => LengthPercentageAuto::auto(),
        Length::Px(value) => LengthPercentageAuto::length(value),
        Length::Percent(value) => LengthPercentageAuto::percent(value / 100.0),
    }
}

fn dimension(length: Length) -> Dimension {
    match length {
        Length::Auto => Dimension::auto(),
        Length::Px(value) => Dimension::length(value),
        Length::Percent(value) => Dimension::percent(value / 100.0),
    }
}
