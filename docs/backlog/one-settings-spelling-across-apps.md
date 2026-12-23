# One settings spelling across the apps

2026-12-12

Proposed by gpur: config keys `glyph_mode` and `color`, environment variables
`<APP>_GLYPH_MODE` and `<APP>_COLOR`, flags `--glyph-mode` and `--color`, with
the precedence `flag > env > config > auto`, and optional `serde`
(`Deserialize`) and `clap` (`ValueEnum`) features on the mode enums. The
features need new optional dependencies, which is the owner's call.

gpur, hjkl and hrdr already spell the glyph setting that way, and hrdr the
colour one; tmxr has the options `glyphs` and `rgb-colour`. A precedence helper
in capr was optional in the agreed API, and its shape depends on this decision:
until then each app keeps its own (`resolve_glyphs` in gpur, `glyph_mode::pick`
in hjkl).

- (a) Adopt the spelling in capr, with the features and perhaps the helper.
- (b) Leave the config and flag wiring in each app, parsing through capr's
  `FromStr`, as now.
