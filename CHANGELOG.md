# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- CI and the release run on the shared actions of kryptic-sh/actions. New
  checks: cargo-machete (unused dependencies) and cargo-audit. A `v*` tag is
  checked against `Cargo.toml`'s version and the changelog before anything is
  published, the GitHub Release is made from the changelog's section for the tag
  (a hyphenated tag is a prerelease), and crates.io comes after it, with a check
  that the version is listed. Every push to main rehearses the release in
  dry-run.

## [0.1.0] - 2026-12-12

### Added

- `GlyphMode` (`Auto`, `Unicode`, `Ascii`; `Auto` is the default) and its
  `FromStr`, which accepts `auto`, `unicode` and `ascii`, trimmed and
  case-insensitively, and rejects anything else with a `ParseModeError` rather
  than falling back to `auto`. `ParseModeError` names the setting, the rejected
  value and the valid ones
  (`invalid glyph mode "fancy": expected auto, unicode or ascii`), and exposes
  them through `setting()`, `value()` and `expected()`.
- `GlyphMode::resolve`, which decides `auto` from the process environment, and
  `GlyphMode::resolve_with`, the same decision over an injected environment.
  `TERM=dumb`, `TERM=linux` and a numbered DEC VT (`vt100`, `vt220-8bit`, but
  not `vt100-color`) give ASCII whatever the locale says; otherwise the first
  non-empty of `LC_ALL`, `LC_CTYPE` and `LANG` decides by its codeset (UTF-8
  gives Unicode, anything else ASCII; a bare `UTF-8` with no language part, as
  macOS sets it, counts); with no locale at all, Unicode. `TERM` is matched
  case-insensitively, and an empty value, or one that is not UTF-8, counts as
  unset. An explicit `Unicode` or `Ascii` ignores the environment.
- `Glyphs` (`Unicode`, `Ascii`), the resolved glyph set, with `is_ascii()`.
- `sanitize_symbol(symbol, glyphs, extra)`, which rewrites one drawn symbol (one
  grapheme, one cell's content) as ASCII exactly as many cells wide as the
  original, so a cell grid or a terminal's cursor never shifts: a mapped
  two-cell emoji is padded (`🔑` → `"* "`), an unmapped two-cell character is
  `"??"`, a lone combining mark is `""`. It looks up the app's own `extra`
  entries, then a shared table (the dots spinner keeps turning as `| / - \`),
  then the printable ASCII base of a decomposed grapheme, then the braille,
  box-drawing and block-element ranges, then `?`; the table and the ranges cover
  every glyph in the lists of what hjkl, gpur and hrdr draw, so none of them
  falls through to the `?` fallback. An `extra` entry whose replacement is not
  printable ASCII, is empty or is wider than the symbol is skipped. Unicode and
  already-ASCII symbols are returned borrowed and unchanged, and so is any
  replacement that needs no padding, an `extra` one included.
- `ColorMode` (`Auto`, `Always`, `Ansi256`, `Ansi16`, `Never`; `Auto` is the
  default) and its `FromStr`, which accepts `auto`, `always`, `256`, `16` and
  `never`, trimmed and case-insensitively, and rejects anything else with a
  `ParseModeError`
  (`invalid color mode "x": expected auto, always, 256, 16 or never`).
- `ColorMode::resolve` and `ColorMode::resolve_with`, returning a `ColorDepth`
  (`TrueColor`, `Ansi256`, `Ansi16`, `None`). An explicit mode ignores the
  environment, `NO_COLOR` included. `Auto` gives no colour for a non-empty
  `NO_COLOR` (a value that is not UTF-8 counts), `TERM=dumb` or a numbered DEC
  VT; then truecolour for `COLORTERM` `truecolor` or `24bit`, a non-empty
  `WT_SESSION`, a `TERM` containing `-direct`, `truecolor`, `24bit`, `kitty`,
  `alacritty`, `wezterm`, `ghostty` or `foot`, or a `TERM_PROGRAM` of exactly
  `iTerm.app`, `WezTerm`, `ghostty` or `vscode`; then 16 colours for
  `TERM=linux`; then 256 for a `TERM` containing `256col` or an unset or empty
  `TERM`; otherwise 16. `TERM` and `COLORTERM` are matched case-insensitively,
  `TERM_PROGRAM` exactly, and an empty value, or one that is not UTF-8
  (`NO_COLOR` aside), counts as unset.
- `nearest_256(r, g, b)` (tmux's `colour_find_rgb`), `nearest_16(index)` (tmux's
  `colour_256to16` table) and `xterm_rgb(index)`, the RGB xterm gives every
  palette index: its default base 16, the 6x6x6 cube and the grey ramp. All
  three are total over `u8`.
- A `ratatui` feature (on `ratatui-core`, with its `underline-color` feature),
  for a pass over a drawn `Buffer` as the last step of an app's draw. The crate
  builds with no dependency beyond `unicode-width` without it.
- `sanitize_glyphs(buf, glyphs, extra)`, which runs every cell's symbol through
  `sanitize_symbol` and returns before touching a cell for `Glyphs::Unicode`. A
  symbol it returns unchanged is left alone, a symbol that maps to nothing is
  written as `" "`, and a wide symbol becomes one ASCII character per cell it
  covered (`🔑` over two cells is `*` then a space). A cell with
  `CellDiffOption::Skip`, `CellDiffOption::ForcedWidth` or the legacy `skip`
  flag (with no other diff option) belongs to an external renderer (an image, a
  hyperlink) and is left alone, with the cells a forced width covers. Colours
  and modifiers are never touched.
- `map_colors(buf, depth)`, which lowers every cell's foreground, background and
  underline colour with `map_color` and never touches symbols or modifiers; it
  returns at once for `ColorDepth::TrueColor`. What a background means at
  `ColorDepth::None` (such as marking a selection with `REVERSED`) is left to
  the app.
- `map_color(color, depth)`, the same lowering for one `ratatui` `Color`: RGB
  becomes an indexed colour at `Ansi256`, and at `Ansi16` an RGB or indexed
  colour becomes the named colour of its base index (`Gray` for 7, `DarkGray`
  for 8, `White` for 15), never `Color::Indexed`; every colour becomes
  `Color::Reset` at `None`. How a named colour reaches the terminal is the
  backend's choice (crossterm writes `38;5;n` for them).

[Unreleased]: https://github.com/kryptic-sh/capr/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/kryptic-sh/capr/releases/tag/v0.1.0
