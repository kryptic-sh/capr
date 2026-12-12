# capr

Terminal capability detection for Rust: which glyph set a terminal can show
(Unicode or ASCII) and the colour depth it takes, plus a width-preserving ASCII
fallback for the symbols it cannot show. Shared by
[hjkl](https://github.com/kryptic-sh/hjkl),
[tmxr](https://github.com/kryptic-sh/tmxr),
[gpur](https://github.com/kryptic-sh/gpur) and
[hrdr](https://github.com/kryptic-sh/hrdr), so the four agree on what `auto`
means and draw the same ASCII for the same glyph.

**Status: in progress.** Implemented: the glyph half of the core, with no
features and no dependency beyond `unicode-width`: `GlyphMode` (`auto`,
`unicode`, `ascii`, parsed with `FromStr`) resolved from `TERM` and the locale
into `Glyphs`, and `sanitize_symbol`, which rewrites one drawn symbol as ASCII
of exactly the same width. Planned: colour depth detection and the palette maths
(`ColorMode`, `ColorDepth`), then a pass over a ratatui `Buffer` behind a
`ratatui` feature; see [docs/plan](docs/plan/00-index.md).

## Usage

```rust
use capr::{GlyphMode, Glyphs, ParseModeError, sanitize_symbol};

fn main() -> Result<(), ParseModeError> {
    let mode: GlyphMode = "auto".parse()?;
    let glyphs = mode.resolve();
    // One cell's symbol at a time; the app's own glyphs go in `extra`.
    let drawn = sanitize_symbol("─", glyphs, &[('⏻', "o")]);
    assert_eq!(drawn, if glyphs == Glyphs::Ascii { "-" } else { "─" });
    Ok(())
}
```

## License

MIT
