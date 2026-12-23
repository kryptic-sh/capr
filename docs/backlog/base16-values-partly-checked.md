# `BASE16`'s xterm values are only partly checked

2026-12-12

`BASE16` in `src/palette.rs` holds xterm's default base 16, checked only in part
against a source. Indices 1 to 6 match the X11 names red3, green3, yellow3,
blue2, magenta3 and cyan3 in tmxr's `x11_colours.rs` table, and `e5` and `7f`
follow the X11 `grayN` formula. Which name each index uses, and `5c5cff` for
index 12, come from memory.

Check the table against xterm's source or app-defaults file.
