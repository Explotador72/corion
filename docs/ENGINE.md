# Corion engine: scope and milestones

## The contract it has to keep

An extension ships `extension.json`, `main.py`, `static/script.js` and `static/style.css`. The
dashboard renders the card, the scene puts it in a grid, and the script builds the inside. Corion has
to render that, and the dashboard around it, without a browser.

Measured inventory of what the 21 installed extensions actually use (2026-11-27, 28 JS files, 656 KB):

| API | Files | What it means for the engine |
|---|---|---|
| `innerHTML` | 23 | The engine needs an HTML parser and a DOM, not just layout |
| `addEventListener` | 24 | A real event system, dispatch and bubbling |
| `createElement` | 20 | DOM construction, not only parsing |
| `fetch` | 26 | Bridge to the Flask API; not a network stack inside the renderer |
| `classList` / `dataset` | 16 / 15 | DOM attributes are load-bearing, not decoration |
| `setTimeout` / `setInterval` | 24 / 8 | An event loop with timers |
| `Promise` / `async` | 12 | A JS runtime, not a scripting toy |
| `canvas` + `getContext` | 2 + 1 | Charts and the console; hardest single feature |
| Observers (`Mutation`, `Resize`, `Intersection`) | 4 / 2 / 1 | Layout feedback loops |
| `localStorage` | 3 | Small key-value store |
| `Audio`, `Blob`, `FileReader` | 4 / 2 / 5 | Media and files: deferred, bridged to the host |
| SVG / feather icons | 3 / 7 | SVG subset, or a host-provided icon set |

## Milestones

| # | Scope | Proof |
|---|---|---|
| **M1 — boxes** | HTML subset parser, CSS subset (display, flex/grid, gap, size, padding, margin, colour, radius), taffy layout, tiny-skia paint, PNG out | **done**: 6 pixel tests, deterministic bytes |
| **M2 — text** | cosmic-text shaping and metrics, `color`, `font-size`, `line-height`, wrapping, measure-through-paint | **done**: 4 tests (ink inside the box, width grows with the string, wrapping grows the height, the declared colour is the painted colour) |
| **M3 — DOM + JS** | Live DOM (create, append, remove, query, classList, dataset, style, innerHTML/text), QuickJS through rquickjs, `fetch` bridged to the host, promise jobs drained | **done**: 5 tests (an extension boot mutates the card, `createElement` builds rows, the mutated document paints, a thrown error carries its message, console output travels with the error) |
| **M3b — events and timers** | `addEventListener` storage and dispatch, `setTimeout`/`setInterval` with a real loop, `MutationObserver`/`IntersectionObserver` basics | An extension that listens for a click and repaints on a timer |
| **M4 — hard pixels** | Canvas 2D (charts, xterm), scrolling and clipping, image decoding (`/ext-static`) | `image_gallery` and the chart widget render without a browser |
| **M5 — a window** | winit window, input, DPI, a process protocol for CoreFrame to drive it, WebView2 kept as the fallback | CoreFrame runs a scene on Corion behind a flag |

## What runs today

```bash
cargo test                                   # 45 tests: 16 lib, 19 render, 10 script
cargo run --example card                     # a script builds a card, then it is painted
cargo run --example boxes                    # the layout dump used to debug text placement
cargo run -- render --out demo.png --size 640x360
```

An extension script can already: find the card with `querySelector`, set `.innerHTML`, build nodes
with `createElement`/`appendChild`, read and write `classList`, `dataset` and `style`, call `fetch`
and paint the answer. A boot script of that shape runs green in `tests/script.rs`.

## Rules

- **A feature lands with a measurement.** Pixels at coordinates, timings, byte counts. Never "looks
  right on my screen".
- **The subset grows from usage, not from the spec.** If no extension uses a feature, it does not
  exist yet, and the parser says so instead of guessing.
- **The engine never owns the network.** `fetch`, WebSocket and file access go through the host,
  which already has the permission model. Corion renders; CoreFrame decides.
- **The extension contract does not move.** An extension keeps shipping HTML, CSS and JS. If Corion
  cannot render it, Corion grows.
- **No fallback inside the engine.** A construct it does not support is an error with the file and
  line, not a silent default: a wrong render that looks plausible is worse than a crash.

## Known gaps (deliberate, in order of pain)

1. **No events or timers.** Listeners are accepted and ignored; `setTimeout` does not exist yet. That
   is M3b and it is what most extensions do first.
2. **No CSS inheritance.** `font-size` set on a container does not reach its children; every element
   declares its own. The dashboard's CSS relies on inheritance heavily.
3. **No `<style>` sheets.** Only the `style` attribute is read. Extension `style.css` files are not
   applied, so cards look unstyled even when their script works.
4. **No images, no canvas, no SVG.** Charts and icons are absent.
5. **Text on leaf elements only.** A container with both text and children drops its text.

## Why not Servo or Blitz

- **Servo** is a browser engine: embedding it means shipping a browser (2026: 0.7.x, still filling
  web-platform gaps) and inheriting its schedule.
- **Blitz** renders HTML and CSS in Rust but has no JS engine, which is half of what the extensions
  do.
- Corion takes the third option: the pieces that are already right (taffy for layout, tiny-skia for
  raster, cosmic-text for shaping, QuickJS for JS) and owns the glue and the subset.

## Readiness against CoreFrame (measured 2026-11-27)

cargo run --example audit -- E:\Documentos\CoreFrame\extensions audit/ boots every installed
extension's real script.js against a card shell, with the real style.css, and talks to the
running host over http://127.0.0.1:8420.

**16 of 19 extensions boot and build their card.** What still fails and why:

| Extension | Failure | What it needs |
|---|---|---|
| console | document.head.querySelector | a head node in the glue |
| dshweb | 
ot a function | iframe loading (it embeds a page) |
| metadata_stripper | ddEventListener of null | its full card markup, not only the script |

What blocks **visual** parity even when the script runs:

1. **position: relative/absolute** — most extension CSS positions overlays, panels and badges.
2. **::before / ::after** — icons and separators.
3. **Units other than px/%** — 
em, em, calc().
4. **!important**, white-space: nowrap, overflow: hidden, line-clamp.
5. **iframe** — dirsync's panel and dshweb are pages in a frame.
6. **canvas** — charts and the console.

So the engine is **not ready to replace WebView2** in CoreFrame: it can carry scripts and simple
cards, but a real card's stylesheet is beyond the subset. The next slice is CSS (position, pseudo
elements, units) before anything else, then iframe and canvas.

## Parity against the real app (measured 2026-11-27)

The earlier reference was wrong: it rendered the extension's script against a shell of my own with
only the extension's stylesheet. The real cards live inside CoreFrame's page, so they inherit its
variables, fonts and card chrome. capture.mjs now opens the running app, switches scene by scene
with window.__wc.switchScene(), keeps the version of each card with the most content, and saves its
markup at its real size together with the app's whole stylesheet. shotreal.mjs renders that same
HTML in Chromium; 
enderreal renders it with Corion at the same size.

Metric: 4x4 block average, so a glyph hinted a pixel differently does not count. Mean difference over
the 21 real cards: **13.6%**.

Matches (under 4%): console 0.1, dshweb 0.3, windows_autoruns 0.7, image_gallery 1.1, abyss 2.3,
process_manager 2.3, security_test 2.8, network_monitor 3.7.
Off (6-34%): crypto_vault 9.0, system_monitor 10.8, meshy_downloader 17.5, spotify_downloader 18.5,
glb_convex_hull 19.3, razer_mouse 20.3, windows_shaper 22.9, metadata_stripper 23.2, dirsync 25.1,
msd_deck 32.6, win_tweaker 32.6, spotzero 33.7.

The pictures say the same: in system_monitor Chromium draws two large cyan percentages and Corion
stacks plain text; in dirsync Chromium's type is larger and better spaced. Those are the gaps the
next pass has to close, and now the reference proves them instead of a guess.
