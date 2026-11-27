//! Layout: the DOM is turned into a taffy tree and measured for a viewport.
//!
//! Taffy gives flexbox and grid for free, which is most of what the dashboard
//! needs: the 12-column grid, the card rows and the toolbar all reduce to flex
//! or grid containers.

use std::collections::HashMap;

use taffy::prelude::*;

use crate::dom::Node;
use crate::style::{self, Align, Direction, Display, Length, Style};

pub struct Layout {
    pub tree: TaffyTree<()>,
    pub root: NodeId,
    /// Style by node, for the painter (taffy does not carry colours).
    pub styles: HashMap<NodeId, Style>,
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
        });
        for child in self.tree.children(node).unwrap_or_default() {
            self.walk(child, x, y, out);
        }
    }
}

#[derive(Debug, Clone)]
pub struct Box {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub style: Style,
}

/// Build and measure a document for a viewport of `width` x `height`.
pub fn layout(node: &Node, width: f32, height: f32) -> Result<Layout, String> {
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let mut styles = HashMap::new();

    let root = build_children(&mut tree, &mut styles, node)?;
    tree.compute_layout(
        root,
        Size {
            width: AvailableSpace::Definite(width),
            height: AvailableSpace::Definite(height),
        },
    )
    .map_err(|e| format!("layout failed: {e}"))?;

    Ok(Layout { tree, root, styles })
}

/// The synthetic document root: its children are laid out inside the viewport.
fn build_children(
    tree: &mut TaffyTree<()>,
    styles: &mut HashMap<NodeId, Style>,
    node: &Node,
) -> Result<NodeId, String> {
    let mut children = Vec::new();
    for child in &node.children {
        children.push(build_node(tree, styles, child)?);
    }
    if node.tag == "#root" {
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
    } else {
        unreachable!("build_children is only called for the synthetic root")
    }
}

fn build_node(
    tree: &mut TaffyTree<()>,
    styles: &mut HashMap<NodeId, Style>,
    node: &Node,
) -> Result<NodeId, String> {
    let (parsed, _unknown) = style::parse(&node.style());

    let mut children = Vec::new();
    for child in &node.children {
        children.push(build_node(tree, styles, child)?);
    }

    let taffy_style = to_taffy(&parsed);
    let id = if children.is_empty() {
        tree.new_leaf(taffy_style).map_err(|e| e.to_string())?
    } else {
        tree.new_with_children(taffy_style, &children)
            .map_err(|e| e.to_string())?
    };
    styles.insert(id, parsed);
    Ok(id)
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
        ..Default::default()
    }
}

fn dimension(length: Length) -> Dimension {
    match length {
        Length::Auto => Dimension::auto(),
        Length::Px(value) => Dimension::length(value),
        Length::Percent(value) => Dimension::percent(value / 100.0),
    }
}
