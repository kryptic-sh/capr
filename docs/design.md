# Design

Who uses capr, what it leaves to them, and what was declined.

## Who uses what

All four resolve the glyph set through `GlyphMode`.

- **hjkl** (editor): the glyph pass, `sanitize_glyphs`. Its
  [colour half is still open](https://github.com/kryptic-sh/hjkl/blob/main/docs/backlog/colour-depth-capr.md).
- **hrdr**: glyphs and colour, both `Buffer` passes, with its own `extra`
  entries for its spinner frames and `░`.
- **gpur** (GPU monitor): the glyph pass for its frame, and `sanitize_symbol`
  for its plain-text `--once` output, one `char` at a time. It still
  [detects and lowers colour itself](https://github.com/kryptic-sh/gpur/blob/main/docs/backlog/capr-colour.md).
- **tmxr** (terminal multiplexer): no `ratatui` feature. Its buffer is its diff
  state and is never mutated, so it calls `sanitize_symbol` on each cell as it
  encodes it (and on each `char` of the window title), and lowers colours with
  `nearest_256` and `nearest_16`. Its `rgb-colour` option picks the `ColorMode`,
  and capr resolves the depth.

tmxr passes no `extra`, so another app's frame shown in a pane maps through the
base table and the ranges alone. That is why a glyph an app draws needs its
mapping there, and why gpur's `␣`, `■` and `°` are in the base table.

## One crate

The owner decided that the glyph and colour halves live together, with no
feature needed for either.

## Encoding cells outside ratatui's backend

An app that calls `sanitize_symbol` as it encodes cells has to track symbol
width. ratatui's `Buffer::diff` (ratatui-core 0.1.2) emits the trailing cell
after a VS16 emoji (`❤️`) when that cell changes, so an encoder that writes
every cell it is given drifts a column when the emoji becomes two ASCII
characters, and erases the emoji in Unicode mode. tmxr skips the cells that lie
under the symbol it just wrote, and clears a VS16 emoji's width with spaces
before drawing it. `sanitize_glyphs` is not affected: every cell it writes is
one column wide.

## What capr leaves to the app

- **Config.** Each app reads its own config, flags and environment variables and
  hands capr a mode. capr parses a mode's spelling and nothing else, and has no
  `from_config`. A shared spelling is
  [waiting on the owner](backlog/one-settings-spelling-across-apps.md).

## Named colours under crossterm

A known limit, read in the sources of ratatui-crossterm 0.1.2 and crossterm
0.29: `Gray`, `DarkGray` and `White` become crossterm's `Grey`, `DarkGrey` and
`White`, and crossterm writes every named colour as `38;5;n`. So `Color::Gray`
and `Color::Indexed(7)` are the same bytes, and a 16-colour terminal with no
`38;5` support still gets `38;5;n`, which capr cannot change. The named colours
capr gives at `Ansi16` are the base 16 either way.

## Declined

- **A non-exhaustive `ColorDepth`** (`#[non_exhaustive]`, so that a depth such
  as [`Ansi8`](backlog/ansi8-depth.md) could be added without breaking callers).
  It stays exhaustive, like the other public enums, so apps match on it without
  a wildcard arm. While capr is below 1.0, a new variant is a minor bump, which
  says the same thing.
- **One pass for glyphs and colour** (`sanitize(buf, glyphs, depth)`). gpur and
  hjkl call only `sanitize_glyphs` and tmxr neither pass, so the two passes are
  the API. An app that wants one call writes the two lines itself, as hrdr does.
