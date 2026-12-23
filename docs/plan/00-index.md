# capr plan — index

capr is the kryptic-sh terminal apps' shared capability detection: the glyph set
(Unicode or ASCII) and colour depth a terminal can take, and a width-preserving
ASCII fallback, used by hjkl, tmxr, gpur and hrdr.

Phases are numbered in build order. Glyphs come first (the apps' ASCII modes are
waiting on them); colour lives in the crate but is adopted later; the ratatui
pass builds on both; adoption starts once 0.1.0 is published.

| #   | Phase                                        | Covers                                                              | Status      |
| --- | -------------------------------------------- | ------------------------------------------------------------------- | ----------- |
| 00  | [00-index.md](00-index.md)                   | This list                                                           |             |
| 01  | [01-overview.md](01-overview.md)             | Why capr exists, its consumers, decisions, non-goals                | —           |
| 02  | Glyph core                                   | `GlyphMode`, `Glyphs`, detection, `sanitize_symbol`, the base table | done        |
| 03  | Colour core                                  | `ColorMode`, `ColorDepth`, detection, the palette maths             | done        |
| 04  | Ratatui pass                                 | The `Buffer` pass behind the `ratatui` feature                      | done        |
| 05  | [05-adoption.md](05-adoption.md)             | Moving tmxr, gpur, hjkl and hrdr onto capr after 0.1.0 is published | planned     |
| 06  | [06-ci-and-release.md](06-ci-and-release.md) | CI and release on the shared kryptic-sh/actions                     | in progress |
| 07  | [07-refactor.md](07-refactor.md)             | Org rules and Rust API Guidelines: split, names, idiom, docs        | planned     |
