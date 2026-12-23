# Backlog

What is not done yet, and why.

- **Phase 05 stays open for colour**: hjkl has not adopted capr's colour half,
  and gpur still detects and lowers colour itself (`src/theme.rs`). When gpur
  adopts it, a numbered VT `TERM` will give no colour; its changelog should say
  so.

- **The release through the shared actions is unverified until the next tag.**
  `.github/workflows/ci.yml` publishes through kryptic-sh/actions, which no capr
  tag has gone through yet. `publish-crates` needs a `release` environment
  restricted to `v*` tags and holding `CARGO_REGISTRY_TOKEN`. The environment
  and its tag policy exist (created 2026-12-14); the secret is not set there
  yet, and until it is, the org secret is what `publish-crates` reads.

## Adoption notes

- **gpur's glyphs `␣` → `_` and `■` → `#` are in the base table**, because tmxr
  maps pane content (which can be gpur's frame) through the base table alone.
  gpur's degree sign `°` maps to `'` there.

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

- **`README.md` and `docs/plan/05-adoption.md` are stale.** They list adoption
  as planned, but gpur v0.14.0, hjkl v0.48.0, hrdr v0.29.0 and tmxr v0.18.0 were
  released with capr. `05-adoption.md` also points at hrdr notes under Adoption
  notes, which are deleted. The colour halves still open are listed above.

- **Two docs misstate how an app calls capr.** The module doc of `src/buffer.rs`
  says tmxr lowers colours with `map_color`; tmxr does not enable the `ratatui`
  feature and calls `nearest_256` and `nearest_16` in its own `sgr_colour`.
  `docs/plan/01-overview.md` says gpur feeds `--once` to `sanitize_symbol`
  grapheme by grapheme; gpur's `ascii_text` feeds it one `char` at a time.
- **CI never checks `rust-version`** (`Cargo.toml`): its jobs run on stable.
- **The published crate carries `docs/`, and will carry `AGENTS.md`**:
  `Cargo.toml` has no `exclude` or `include`. Slice 9 of
  `docs/plan/07-refactor.md`.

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
