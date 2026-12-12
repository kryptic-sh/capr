# 01 — Overview

## Why

hjkl, tmxr, gpur and hrdr each need the same two answers about the terminal they
draw on: can it show Unicode glyphs (box drawing, braille, arrows, emoji), and
how many colours does it take. hrdr (`crates/hrdr-app/src/display.rs`,
`crates/hrdr-tui/src/glyphs.rs`) and gpur (its parked `src/glyphs.rs` on
`wip/ascii-mode`) had each written the detection and an ASCII table of their
own, and tmxr carries the colour maths (`nearest_256`, `nearest_16` in
`crates/tmxr-server/src/backend.rs`). Four copies drift: a terminal would get
ASCII from one app and Unicode from the next, and the same glyph would read
differently in each. capr is the one copy.

## Consumers

- **tmxr** (terminal multiplexer) uses only the primitives: `sanitize_symbol`
  over the cells it encodes, and the colour maths. Its own buffer is its diff
  state and is never mutated, so it cannot take the `Buffer` pass; it maps each
  cell as it writes it, which is why `sanitize_symbol` keeps the exact width (a
  cursor moving through the stream must stay in step). It maps pane content
  through the base table alone, so every consumer's glyphs must be in it.
- **gpur** (GPU monitor) uses the glyphs-only `Buffer` pass for its frame, and
  `sanitize_symbol` for its plain-text `--once` output, fed grapheme by
  grapheme.
- **hjkl** (vim engine and editor) and **hrdr** use the `Buffer` pass, glyphs
  and colour.

## Decisions

Made by the owner:

- The crate is named **capr**.
- **One crate, not two**: the glyph and colour halves live together, with no
  features needed for either.
- The ratatui `Buffer` pass is **behind a `ratatui` feature**, on
  `ratatui-core`, as ttyr does it.
- **Glyphs first**: the glyph core is the first slice. Colour is in the crate
  but adopted by the apps later.

Settled with tmxr and gpur:

- An **unset `TERM` gives `Ansi256` colour** (hrdr gave `Ansi16`).
- **`WT_SESSION` counts only when non-empty.**
- The **truecolour `TERM` and `TERM_PROGRAM` lists**, as the `ColorMode`
  documentation gives them.
- Mode parsing is **`FromStr` with an error that lists the valid values**
  (`ParseModeError`), never a silent fall back to `auto` on a typo, and there is
  no `from_config`.
- The glyph auto order checks **`TERM` before the locale**: `dumb`, `linux` and
  a numbered DEC VT give ASCII whatever the locale says; then the locale's
  codeset; with no locale at all, Unicode.
- **A numbered DEC VT** is `TERM` matching, case-insensitively, `vt` and one or
  more digits, optionally followed by `-` and any suffix (`vt100`, `vt220`,
  `vt100-am`, `vt220-8bit`). A name containing `color` (`vt100-color`) is never
  one, and `vte*`, `xterm-vt220`, a bare `vt` and `vt-100` do not match. Agreed
  with tmxr; the colour rule (03) uses the same test.
- **A bare codeset counts as a UTF-8 locale**: `LC_CTYPE=UTF-8` (or `utf8`, any
  case) with no language part, which macOS sets and ssh forwards, gives Unicode.

## Non-goals

- **Config parsing.** Each app reads its own config, flags and environment
  variables and hands capr a mode; capr parses a mode's spelling and nothing
  else. A shared spelling is an open decision in `docs/backlog.md`.
- **Reverse video for a background at the `None` depth.** Whether a selection or
  a status bar turns into reverse video when colour is off is the app's policy;
  capr's colour pass resets colours and keeps modifiers.
