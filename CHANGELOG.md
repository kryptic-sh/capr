# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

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
  macOS sets it, counts); with no locale at all, Unicode. An explicit `Unicode`
  or `Ascii` ignores the environment.
- `Glyphs` (`Unicode`, `Ascii`), the resolved glyph set, with `is_ascii()`.
- `sanitize_symbol(symbol, glyphs, extra)`, which rewrites one drawn symbol (one
  grapheme, one cell's content) as ASCII exactly as many cells wide as the
  original, so a cell grid or a terminal's cursor never shifts: a mapped
  two-cell emoji is padded (`🔑` → `"* "`), an unmapped two-cell character is
  `"??"`, a lone combining mark is `""`. It looks up the app's own `extra`
  entries, then a shared table (the dots spinner keeps turning as `| / - \`),
  then the printable ASCII base of a decomposed grapheme, then the braille,
  box-drawing and block-element ranges, then `?`; the table and the ranges
  together cover every glyph in the agreed hjkl, gpur and hrdr lists. An `extra`
  entry whose replacement is not printable ASCII, is empty or is wider than the
  symbol is skipped. Unicode and already-ASCII symbols are returned borrowed and
  unchanged, and so is any replacement that needs no padding, an `extra` one
  included.
