# Corion

The renderer for **CoreFrame**: HTML, CSS and eventually the DOM, without a browser engine.

Corion exists because CoreFrame's UI is a grid of cards whose markup and JS come from extensions, and
every browser engine that can run that contract costs what Chromium costs. Corion is the other trade:
implement the subset the dashboard and its extensions actually use, and own it.

Status: **milestone 1 works** â€” markup in, PNG out, six tests. No window, no JS, no text yet.

```bash
cargo run -- render --out demo.png --size 640x360
cargo test
```

## What it is not

- **Not a browser.** No arbitrary websites, no address bar, no tabs.
- **Not a spec project.** Each milestone is defined by what an extension needs, not by the HTML spec.
- **Not a promise to run anything.** A feature lands when a real extension uses it and a test proves it.

## Layout

| File | What it does |
|---|---|
| `src/dom.rs` | A tab-sized HTML subset parser: the markup CoreFrame generates, and nothing else |\n| `src/document.rs` | The live DOM the scripts mutate: query, append, classList, dataset, style, innerHTML |\n| `src/text.rs` | cosmic-text shaping, measurement and glyph blending |\n| `src/script.rs` | QuickJS plus the host functions the JS glue calls |\n| `src/script/glue.js` | The DOM surface an extension sees, built on those host functions |
| `src/style.rs` | The CSS subset: display, flex direction, alignment, gap, size, padding, margin, colours, radius |
| `src/layout.rs` | Taffy (flexbox and grid) behind a tree Corion owns |
| `src/paint.rs` | tiny-skia: rounded rectangles, painter order |
| `src/lib.rs` | `render(markup, w, h) -> PNG` |
| `tests/render.rs` | Pixel assertions at known coordinates |

## Next

`docs/ENGINE.md` has the scope, the milestones and the measured extension API inventory they are
built from.

## License

GPL-3.0-or-later, same as CoreFrame.
