# 04 — Ratatui pass

A pass over a drawn ratatui `Buffer` that applies the resolved glyph set and
colour depth, as the last step of an app's draw. Behind a `ratatui` feature, on
`ratatui-core` (an optional dependency), as ttyr does it.

## API

- A glyph pass and a colour pass, callable separately (gpur takes the glyph pass
  alone), and one that runs both.
- The glyph pass runs each cell's symbol through `sanitize_symbol`. A cell whose
  result is empty (a lone combining mark, zero cells wide) is written as `" "`,
  so every cell still holds something to draw. A wide symbol's continuation
  cells are left alone.
- The colour pass changes foreground and background only and keeps every
  modifier, so bold, reverse and underline still read on a monochrome frame.
- `map_color(Color, ColorDepth) -> Color`, public, for a colour the app emits
  outside a `Buffer`.
- Unicode at `TrueColor` returns before touching a cell, so the rich frame is
  byte-for-byte what was drawn.

## Tests

hrdr's rendered-frame tests (`crates/hrdr-tui/src/glyphs.rs`): a frame drawn by
ratatui into a test backend, then mapped, asserting the colours the renderer
actually paints and that modifiers survive each depth.
