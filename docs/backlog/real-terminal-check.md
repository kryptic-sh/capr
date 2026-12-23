# Check capr's output on real terminals

2026-12-12

- **The ratatui passes.** The wide-symbol tests in `src/buffer/tests.rs` check
  the cells `Buffer::diff` emits and a `TestBackend`, not the bytes a backend
  writes. hrdr's `trust_pty.rs` (`assert_ascii_frame_without_colour`) runs both
  passes through a PTY, at ASCII and `never`, though its colour half would pass
  without capr's, as its doc says. Not checked: wide symbols, the 16 and 256
  colour depths, a real terminal. What crossterm sends for named colours was
  [read in its source](../design.md#named-colours-under-crossterm).
- **The no-locale path on Windows.** `GlyphMode::Auto` gives Unicode when
  `LC_ALL`, `LC_CTYPE` and `LANG` are all unset, which is how Windows arrives.
  The test (`no_locale_is_unicode`) injects an empty environment, and CI's
  `windows-latest` job runs the same pure tests, not a real console. Once run on
  one, drop the caveat from `GlyphMode`'s docs.
