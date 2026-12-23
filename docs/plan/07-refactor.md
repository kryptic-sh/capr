# 07 — Refactor: org rules and API guidelines

Status: **planned** (2026-12-23), asked by the owner. Nothing is done. The rules
are in [AGENTS.md](../../AGENTS.md).

## Survey

Measured at `986aa34`: 939 production and 1,545 test lines of Rust, no file past
a limit or over 1,000 production lines. `src/buffer.rs` (193) names two
responsibilities that share no code, a glyph pass and a colour pass, so it
splits (slice 1). The other production files, read in full, and
`.github/workflows/ci.yml` have nothing to split. The test files were skimmed.

## Long functions

None is too long. One cut for symmetry: the `Auto` arm of
`GlyphMode::resolve_with` becomes `auto_glyphs`, the twin of `auto_depth`.

## Names

No public item breaks the naming rules, and capr defines no config key,
environment variable or flag. Only tests are renamed, which users do not see.

| Old name                                            | New name                                        | File               |
| --------------------------------------------------- | ----------------------------------------------- | ------------------ |
| `lc_all_then_lc_ctype_then_lang`                    | `lc_all_beats_lc_ctype_and_lc_ctype_beats_lang` | `glyphs/tests.rs`  |
| `mode_spellings_parse_trimmed_and_case_insensitive` | `modes_parse_trimmed_and_case_insensitively`    | `glyphs/tests.rs`  |
| `sixteen_colours_send_the_nearest_ansi_colour`      | `nearest_16_maps_every_index_into_the_base_16`  | `palette/tests.rs` |
| `an_empty_buffer_is_fine`                           | `both_passes_accept_an_empty_buffer`            | `buffer/tests.rs`  |

Nothing public is renamed; a later rename would have callers in gpur, hjkl, hrdr
and tmxr to follow.

## Rust idiom

The shared lints are adopted, and production code has no `unwrap`, `expect` or
panic. What breaks the rules:

- `#[allow(deprecated)]` with no reason, on an arm of `external_width` and on
  two tests (`grep -rn 'allow(' src`).
- The two `from_str`s state one rule, trimmed and case-insensitive, in two
  shapes.

Rust API Guidelines, the items with work or a decision; the rest are met or
don't apply:

- **C-COMMON-TRAITS:** no `Display` on the two modes (slice 6).
- **C-CRATE-DOC, C-EXAMPLE:** no crate example, and only `ParseModeError` has
  one (slice 8).
- **C-SERDE:** part of an
  [open decision](../backlog/one-settings-spelling-across-apps.md).
- **C-METHOD, C-VALIDATE:** left, see below.

## Slices, in build order

The move, then the cut, the renames and the idiom changes. Slice 7 goes before
slice 8, so CI checks the new docs.

1. **Split `buffer.rs`** and its tests, one move in one commit.
   `buffer/glyphs.rs` takes `sanitize_glyphs` and `external_width`;
   `buffer/color.rs` takes `BASE16`, `map_color`, `base16` and `map_colors`;
   `buffer.rs` keeps the module doc and re-exports the three public items. Its
   doc links to `Buffer` and `Color` get full paths in the same commit, as the
   imports move away; CI's `cargo doc` skips private modules and would not see
   them break. Each child gets the tests of its pass in its `tests.rs`, `plain`
   with the glyph ones. `row`, `styled` and `symbols` go to a `#[cfg(test)]`
   `buffer/fixtures.rs`. The tests that run both passes stay in
   `buffer/tests.rs`. Proof: the line comparison, and the same test names. Must
   not break: the public paths, the `ratatui` gate.
2. **Cut `auto_glyphs`** out of `GlyphMode::resolve_with`. Proof: the reviewer
   puts it back and compares. Must not break: the order the variables are read.
3. **Rename the four tests** in the table. Proof: the test lists differ by those
   names only.
4. **`allow` to `expect`**, with a reason, on the match arm in
   `buffer/glyphs.rs` and on the same two test functions. An attribute cannot go
   on the assignment to `skip` itself. Proof: clippy with all features and
   `-D warnings`.
5. **One parsing helper** in a new `mode.rs`, which both `from_str`s call. Each
   mode gets an exhaustive `spelling()` match and a private `ALL` array, and the
   helper returns the variant in `ALL` whose `spelling()` matches. The compiler
   forces a spelling for a new variant, not its entry in `ALL`. That is
   acceptable here: a new variant of these public enums is a deliberate breaking
   change, `ALL` sits beside `spelling()`, and a forgotten entry refuses the
   mode with an error rather than reading it as another. Add `mode.rs` to the
   module list in `AGENTS.md`'s project section. Proof: a test that every
   spelling in `ALL` parses and appears in the error's valid values, seen to
   fail; the error tests pass unchanged. Must not break: the spellings, the
   error message.
6. **`Display` for `GlyphMode` and `ColorMode`**, printing `spelling()` through
   `f.pad`. Changelog: `Added`. tmxr is the first caller: the `"glyphs"` arm of
   `set-option` (`tmxr-server`, `cmds/options.rs`) parses the value, drops the
   mode and stores a trimmed, lowercased copy, which `show-options` prints. No
   app writes a `ColorMode` back; symmetry and the guidelines are its case.
   Proof: a round trip through `to_string` and `parse`, seen to fail.
7. **`doc: 'true'`** on the `linux` job's `rust-checks` step in `ci.yml`, and
   the same `cargo doc` command in `AGENTS.md`'s list. The pinned action has the
   input and denies warnings. Whether the tree passes today was not run. It
   documents all features only.
8. **Rustdoc examples** in the crate doc and on the public types and functions,
   using `resolve_with`, not the process environment. Proof: `cargo test --doc`
   with and without the feature. Must not break: the README doctests.
9. **Package:** `exclude = ["/AGENTS.md", "/docs/", "/.github/"]` in
   `Cargo.toml`, which has neither `exclude` nor `include`, so the package takes
   them. Proof: `cargo package --list` before and after, and
   `cargo publish --dry-run`.
10. **The module doc of `buffer.rs`**, after slice 1, in a commit of its own: it
    says tmxr lowers colours with `map_color`, but tmxr does not enable the
    `ratatui` feature and calls `nearest_256` and `nearest_16` in its own
    `sgr_colour`. Proof: read against tmxr's `backend.rs`.

## What breaks silently here

- `lib.rs` includes `README.md` under `cfg(doctest)`: excluding it breaks only
  doctests run from the package.
- A forgotten `mod` for a new test file drops its tests and stays green.
- A doc link to a `ratatui` item from an ungated one breaks only the
  default-feature docs, which CI does not build.
- The apps build against the published crate, so CI here cannot show a break.

## Checks and order

Per slice, the Linux commands in `AGENTS.md`'s project section. Only CI proves
Windows and macOS; it skips branch pushes, so open a pull request or start it by
hand. No open pull request or other branch at `986aa34`.

## Left alone

- **The `BASE` table in `ascii.rs`**, beside its one reader.
- **`sanitize_symbol` and `map_color` as free functions** (C-METHOD): methods
  would change the apps for no gain.
- **`sanitize_symbol` reads the first scalar only** (C-VALIDATE): enforcing one
  grapheme needs a new dependency.
