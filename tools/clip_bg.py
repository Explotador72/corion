# `overflow: hidden` has to clip the backgrounds too, not only the glyphs: the header's
# ::after carries a gradient and, unclipped, paints over the card below it.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

# a helper that builds the mask for a box's clip
helper = '''
/// A mask for a box's inherited clip rect, if it has one.
fn clip_mask(
    pixmap: &Pixmap,
    clip: Option<(f32, f32, f32, f32)>,
) -> Option<tiny_skia::Mask> {
    let (x, y, width, height) = clip?;
    let x = x.max(0.0).round() as u32;
    let y = y.max(0.0).round() as u32;
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let mut mask = tiny_skia::Mask::new(pixmap.width().min(x + width as u32), pixmap.height().min(y + height as u32))?;
    if let Some(rect) = tiny_skia::Rect::from_xywh(x as f32, y as f32, width, height) {
        let path = tiny_skia::PathBuilder::from_rect(rect);
        mask.fill_path(&path, FillRule::Winding, true, tiny_skia::Transform::identity());
    }
    Some(mask)
}

'''
if "fn clip_mask" not in text:
    text = text.replace("fn radius_of(", helper + "fn radius_of(", 1)

# use it for the flat background and the layers
text = text.replace(
    """            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }

        if style.border > 0.0""",
    """            let mask = clip_mask(&pixmap, node.clip);
            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), mask.as_ref());
        }

        if style.border > 0.0""",
    1,
)
text = text.replace(
    """                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }

        if let Some((offset_y, blur, colour)) = style.drop_shadow {""",
    """                let mask = clip_mask(&pixmap, node.clip);
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), mask.as_ref());
            }
        }

        if let Some((offset_y, blur, colour)) = style.drop_shadow {""",
    1,
)

path.write_text(text, encoding="utf-8")
print("recorte en los fondos")
