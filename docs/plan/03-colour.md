# 03 — Colour core

The colour half of the no-feature core: `ColorMode`, the resolved `ColorDepth`,
detection, and the palette maths the ratatui pass and tmxr both need.

## API

- `ColorMode` (`Auto`, the default, and one explicit mode per depth), parsed
  with `FromStr` and rejected with the same `ParseModeError` the glyph modes
  use, listing its own valid spellings.
- `ColorDepth`: `TrueColor`, `Ansi256`, `Ansi16`, `None`. Four depths; an
  8-colour depth is deferred (`docs/backlog.md`).
- `ColorMode::resolve` and `ColorMode::resolve_with(env)`, as the glyph modes
  have.

## Auto order (first match wins)

1. `NO_COLOR` set and non-empty → `None`.
2. `TERM` is `dumb`, or a numbered DEC VT (as for the glyph rule: `vt` and
   digits, optionally `-` and a suffix, never a name containing `color`) →
   `None`.
3. Truecolour is advertised → `TrueColor`:
   - `COLORTERM` is `truecolor` or `24bit`, case-insensitively;
   - `WT_SESSION` is non-empty;
   - `TERM` contains `-direct`, `truecolor` or `24bit`;
   - `TERM` contains `kitty`, `alacritty`, `wezterm`, `ghostty` or `foot`;
   - `TERM_PROGRAM` is one of `iTerm.app`, `WezTerm`, `ghostty`, `vscode`.
4. `TERM=linux` → `Ansi16`.
5. `TERM` contains `256col`, or `TERM` is unset → `Ansi256`.
6. Otherwise → `Ansi16`.

An explicit mode beats `NO_COLOR` and all of the environment: a user who asked
for colour gets colour. Empty and non-UTF-8 values count as unset, as for the
glyph rules (the `env` module's helpers, including the numbered-VT test, are
shared).

## Maths

Public, so tmxr can use them without the ratatui pass. Taken from tmxr's
`crates/tmxr-server/src/backend.rs`, with its tests:

- `nearest_256(r, g, b) -> u8`: the xterm-256 colour nearest an RGB, a port of
  tmux's `colour_find_rgb`.
- `nearest_16(index) -> u8`: a 256-colour index to the base 16, tmux's
  `colour_256to16` table.
- `xterm_rgb(index) -> (u8, u8, u8)`: the RGB the xterm palette gives an index.
