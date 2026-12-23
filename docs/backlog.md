# Backlog

What is not done yet, and why.

- **Phase 05 is not done**: adoption, planned in `docs/plan/`.

- **The release through the shared actions is unverified until the next tag.**
  `.github/workflows/ci.yml` publishes through kryptic-sh/actions, which no capr
  tag has gone through yet. `publish-crates` needs a `release` environment
  restricted to `v*` tags and holding `CARGO_REGISTRY_TOKEN`. The environment
  and its tag policy exist (created 2026-12-14); the secret is not set there
  yet, and until it is, the org secret is what `publish-crates` reads.

## Write a refactor plan: file sizes, seams and names (asked by the owner, 2026-12-23)

`AGENTS.md` now carries the org-wide rules on file size, seams, splitting and
naming. Write the plan that brings this repo in line with them, as
`docs/plan/NN-file-splits.md`, listed in `docs/plan/00-index.md`. No split
starts before the plan is reviewed.

No file is past the limits at `7ab448f`, and tests are already in
`<module>/tests.rs`: the largest production files are `src/ascii.rs` (195
lines), `src/buffer.rs` (193) and `src/color.rs` (162). So the plan may find
nothing to split.

Still to check: a second responsibility in any file, long functions to cut at
their steps, and names of constants, tests and modules against the naming rules.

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
  - A numbered VT `TERM` (`vt100`, `vt220-8bit`) now gives no colour; hrdr gave
    `Ansi16`.
  - `foot` in `TERM`, and a `TERM_PROGRAM` of exactly `iTerm.app`, `WezTerm`,
    `ghostty` or `vscode`, are new truecolour hints.
  - Lowered colours differ. hrdr reduced to 16 by nearest RGB over its VGA-style
    table, and to 256 with hudr's `rgb_to_ansi256`, which skips indices 16 to
    21; capr uses tmux's `colour_find_rgb` and `colour_256to16`, so the same RGB
    can land on a different index.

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
  it adopts capr, and so do the colour changes above that apply to it (a
  numbered VT `TERM` giving no colour, and the new truecolour hints).

- **An app that encodes cells itself, not through ratatui's backend, has to
  track symbol width.** tmxr hit this adopting capr: ratatui's `Buffer::diff`
  emits the trailing cell after a VS16 emoji (`❤️`), so an encoder that writes
  every cell it is given drifts a column when the emoji becomes
  `sanitize_symbol`'s two ASCII characters, and erases the emoji in Unicode
  mode. tmxr skips the cells that lie under the symbol it just wrote and clears
  the emoji's width with spaces before drawing it. `sanitize_glyphs` is not
  affected, since every cell it writes is one column wide; this is for apps that
  call `sanitize_symbol` at encode time.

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

- **`README.md` lists all app adoption as planned**, while
  `docs/plan/05-adoption.md` marks tmxr done.
- **CI never checks `rust-version`** (`Cargo.toml`): its jobs run on stable.
- **The published crate carries `docs/`, and will carry `AGENTS.md`**:
  `Cargo.toml` has no `exclude` or `include`.

## Considered and declined

- **A precedence helper** (flag, then `<APP>_GLYPH_MODE`, then config, then
  `Auto`), as gpur's parked `glyphs::resolve` has: optional in the agreed API,
  and its shape depends on the settings spelling above. Each app keeps its own
  until that is decided.

- **A non-exhaustive `ColorDepth`** (`#[non_exhaustive]`, so an `Ansi8` could be
  added without breaking callers): declined. Like slice 1's enums it stays
  exhaustive, so apps can match on it without a wildcard arm; while capr is
  below 1.0, adding `Ansi8` later is a minor bump, which says the same thing.

- **A combined glyph-plus-colour pass** (one `sanitize(buf, glyphs, depth)`, as
  hrdr's has), which the ratatui plan listed beside the separate passes: not
  built. gpur calls only `sanitize_glyphs` and tmxr neither pass, so the pair is
  the API; an app that wants one call writes the two lines itself.

## Coverage gaps

- **The ratatui pass was not run against a real terminal.** The wide-symbol
  tests check the cells `Buffer::diff` emits and a `TestBackend`, not the bytes
  a backend writes. Read in the registry sources: ratatui-crossterm 0.1.2 maps
  `Gray`, `DarkGray` and `White` to crossterm's `Grey`, `DarkGrey` and `White`,
  and crossterm 0.29 writes every named colour as `38;5;n` (`Colored`'s
  `Display`). So under crossterm `Color::Gray` and `Color::Indexed(7)` are the
  same bytes, and a 16-colour terminal with no `38;5` support still gets
  `38;5;n` from it, which capr cannot change; the named colours capr gives at
  `Ansi16` are the base 16 either way.

- **`BASE16`'s xterm default values (`src/palette.rs`) were only partly checked
  against a source on disk.** Indices 1 to 6 match the X11 names red3, green3,
  yellow3, blue2, magenta3 and cyan3 in tmxr's `x11_colours.rs` table, and `e5`
  and `7f` follow the X11 `grayN` formula. Which name each index uses, and
  `5c5cff` for index 12, come from memory, with no xterm source or app-defaults
  file on disk.
- **The Windows "no locale → Unicode" path has not been run on a Windows
  machine.** The test injects an empty environment; CI's windows-latest runs the
  same pure tests, not a real console.
