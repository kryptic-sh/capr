# 05 — Adoption

After capr 0.1.0 is published, each app moves onto it in its own repo, tested
there, in this order:

1. **tmxr**: `sanitize_symbol` over the cells it encodes, and the colour maths
   it already has (`nearest_256`, `nearest_16`) replaced by capr's.
2. **gpur**: its parked `wip/ascii-mode` branch, with `src/glyphs.rs` replaced
   by capr (the glyph pass and `sanitize_symbol` for `--once`); its settings,
   precedence and app-only rules stay in gpur. Its `␣` and `■` extras are in the
   base table now and can go.
3. **hjkl**: the `Buffer` pass, glyphs and colour.
4. **hrdr**: `display.rs` and `glyphs.rs` replaced, with the behaviour changes
   and the spinner extras the backlog lists (`docs/backlog.md`, Adoption notes).

Each port says in its own changelog what changes for its users: the auto rules
are capr's from then on.
