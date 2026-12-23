# capr

Terminal capability detection for Rust: which glyph set a terminal can show
(Unicode or ASCII) and the colour depth it takes, plus a width-preserving ASCII
fallback for the symbols it cannot show. Shared by
[hjkl](https://github.com/kryptic-sh/hjkl),
[tmxr](https://github.com/kryptic-sh/tmxr),
[gpur](https://github.com/kryptic-sh/gpur) and
[hrdr](https://github.com/kryptic-sh/hrdr), so the four agree on what `auto`
means and draw the same ASCII for the same glyph.

**Status: in progress.** Implemented: the no-feature core, with no dependency
beyond `unicode-width`. Glyphs: `GlyphMode` (`auto`, `unicode`, `ascii`, parsed
with `FromStr`) resolved from `TERM` and the locale into `Glyphs`, and
`sanitize_symbol`, which rewrites one drawn symbol as ASCII of exactly the same
width. Colour: `ColorMode` (`auto`, `always`, `256`, `16`, `never`) resolved
from the environment into a `ColorDepth`, and the palette maths `nearest_256`,
`nearest_16` and `xterm_rgb`. Behind the `ratatui` feature (on `ratatui-core`):
`sanitize_glyphs` and `map_colors`, passes over a drawn `Buffer`, and
`map_color` for a single colour. hjkl, tmxr, gpur and hrdr use it;
[docs/design.md](docs/design.md) says which parts each takes.

## Usage

```rust
use capr::{ColorDepth, ColorMode, GlyphMode, Glyphs, ParseModeError, nearest_256, sanitize_symbol};

fn main() -> Result<(), ParseModeError> {
    let mode: GlyphMode = "auto".parse()?;
    let glyphs = mode.resolve();
    // One cell's symbol at a time; the app's own glyphs go in `extra`.
    let drawn = sanitize_symbol("─", glyphs, &[('⏻', "o")]);
    assert_eq!(drawn, if glyphs == Glyphs::Ascii { "-" } else { "─" });

    let depth = "auto".parse::<ColorMode>()?.resolve();
    // Lower an RGB colour to what the terminal takes.
    let index = nearest_256(0xff, 0x00, 0x00);
    assert_eq!(index, 196);
    if depth == ColorDepth::Ansi16 {
        assert_eq!(capr::nearest_16(index), 9);
    }
    Ok(())
}
```

## Ratatui

With `features = ["ratatui"]`, run the passes as the last step of a draw. The
glyph pass and the colour pass are separate, so an app that quantises colours
itself calls only `sanitize_glyphs`; `map_color` lowers a colour drawn outside a
`Buffer`.

```toml
capr = { version = "0.1", features = ["ratatui"] }
```

```rust,ignore
capr::sanitize_glyphs(frame.buffer_mut(), glyphs, &[]);
capr::map_colors(frame.buffer_mut(), depth);
```

## License

MIT
