# Backlog

What is not done yet, and why.

- **Phases 03 to 05 are not done**: colour, the ratatui pass and adoption,
  planned in `docs/plan/`.

## Adoption notes

- **hrdr moves onto capr once 0.1.0 is published.** `GlyphMode`, `Glyphs` and
  the detection in `crates/hrdr-app/src/display.rs`, and the table, ranges and
  grapheme rule in `crates/hrdr-tui/src/glyphs.rs`, are replaced by capr's.
  These behaviour changes come with capr's rules, and each needs a line in
  hrdr's changelog:
  - `TERM=linux` now gives ASCII before the locale is read; hrdr gave Unicode on
    `TERM=linux` with a UTF-8 locale.
  - A numbered VT `TERM`, suffixed ones included (`vt100`, `vt220`, `vt100-am`),
    now gives ASCII before the locale is read; hrdr read the locale and gave
    Unicode under a UTF-8 one.
  - A bare codeset (`LC_CTYPE=UTF-8`, as macOS sets it and ssh forwards it) now
    gives Unicode; hrdr's `codeset_is_utf8` needed a `.` and gave ASCII.
  - An unset `TERM` gives `Ansi256` colour; hrdr gave `Ansi16`.

  hrdr's own spinner frames (`⠹ ⢸ ⣰ ⣤ ⣆ ⡇ ⠏ ⠛` → `| / - \ | / - \`) move to
  hrdr's `extra` slice, because capr's base table maps the common dots spinner
  instead, and `⠹` and `⠏` are in both with different replacements. Without the
  extras hrdr's frames still read, as the braille range's `|`. hrdr's session
  was offline when capr was built, so none of this has been agreed with it.

- **gpur's own extras (`␣` → `_`, `■` → `#`) are in the base table**, because
  tmxr maps pane content (which can be gpur's frame) through the base table
  alone; gpur can drop them from its `extra` slice. gpur's degree sign `°` maps
  to `'` in the base table, where gpur's parked branch (`wip/ascii-mode`) mapped
  it to `?` and dropped it at the source. gpur's detection matches hrdr's, so
  the same glyph behaviour changes listed for hrdr (`TERM=linux`, numbered VT
  `TERM`s and a bare `UTF-8` codeset) each need a line in gpur's changelog when
  it adopts capr.

## Decisions for the owner

- **One settings spelling across the apps**, proposed by gpur: config keys
  `glyph_mode` and `color`, environment variables `<APP>_GLYPH_MODE` and
  `<APP>_COLOR`, flags `--glyph-mode` and `--color`, with the precedence
  `flag > env > config > auto`, and optional `serde` (`Deserialize`) and `clap`
  (`ValueEnum`) features on the mode enums. The features need new optional
  dependencies (serde, clap), which is the owner's call. Until it is made, the
  config and flag wiring stays in each app, parsing through capr's `FromStr`.

## Deferred

- **An 8-colour depth** (`Ansi8`, bold standing in for the bright colours, for
  example a `needs_bold_for_bright` helper), asked for by gpur for `TERM=linux`.
  Not in the agreed 0.1.0 API, which has four depths; `TERM=linux` resolves to
  `Ansi16`.

## Considered and declined

- **A precedence helper** (flag, then `<APP>_GLYPH_MODE`, then config, then
  `Auto`), as gpur's parked `glyphs::resolve` has: optional in the agreed API,
  and its shape depends on the settings spelling above. Each app keeps its own
  until that is decided.

## Coverage gaps

- **The Windows "no locale → Unicode" path has not been run on a Windows
  machine.** The test injects an empty environment; CI's windows-latest runs the
  same pure tests, not a real console.
