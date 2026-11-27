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
| **M2 — text** | Shaping and metrics (cosmic-text or parley), `color`, `font-size`, `font-family`, line breaking, ellipsis, borders | A test that asserts a glyph's ink at a coordinate and a line's height |
| **M3 — DOM + JS** | DOM API subset (`querySelector`, `classList`, `dataset`, `createElement`, `innerHTML`, events), event loop and timers, QuickJS or Boa bound to it, `fetch` bridged to the host API | An extension's real `script.js` builds its card from an action response |
| **M4 — hard pixels** | Canvas 2D (charts, xterm), scrolling and clipping, observers, image decoding (`/ext-static`) | `image_gallery` and the chart widget render without a browser |
| **M5 — a window** | winit window, input, DPI, a process protocol for CoreFrame to drive it, WebView2 kept as the fallback | CoreFrame runs a scene on Corion behind a flag |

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

## Why not Servo or Blitz

- **Servo** is a browser engine: embedding it means shipping a browser (2026: 0.7.x, still filling
  web-platform gaps) and inheriting its schedule.
- **Blitz** renders HTML and CSS in Rust but has no JS engine, which is half of what the extensions
  do.
- Corion takes the third option: the pieces that are already right (taffy for layout, tiny-skia for
  raster, later QuickJS for JS) and owns the glue and the subset.
