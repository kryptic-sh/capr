//! The ASCII fallback: one drawn symbol rewritten as ASCII of the same width.
//!
//! The apps keep their Unicode literals in the source and rewrite what they
//! draw, one symbol at a time, when the resolved [`Glyphs`] is ASCII. One table
//! here instead of a branch at every call site, and an app's tests that pin its
//! Unicode literals keep reading the Unicode frame.

use std::borrow::Cow;

use unicode_width::UnicodeWidthStr;

use crate::Glyphs;

/// The shared 1:1 replacements, beyond what the ranges cover. Every value is
/// one printable ASCII character, so a hit is always one cell wide.
///
/// The dots spinner (`⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏`) cycles through `| / - \` in its
/// own order, so the animation survives the fallback although each frame is
/// mapped on its own; any other braille pattern falls to the range's `|`.
///
/// `·` is a list separator almost everywhere it is drawn (`a · b`, a pane
/// caption, a footer), so it becomes `|`: a `.` would read as a decimal point
/// beside the figures it separates, and a `-` would run into a `1-7/12` range.
const BASE: &[(char, &str)] = &[
    // The dots spinner.
    ('⠋', "|"),
    ('⠙', "/"),
    ('⠹', "-"),
    ('⠸', "\\"),
    ('⠼', "|"),
    ('⠴', "/"),
    ('⠦', "-"),
    ('⠧', "\\"),
    ('⠇', "|"),
    ('⠏', "/"),
    // Marks.
    ('✓', "+"),
    ('✗', "x"),
    ('✕', "x"),
    ('×', "x"),
    ('○', "o"),
    ('●', "o"),
    ('•', "*"),
    ('■', "#"),
    ('⚠', "!"),
    ('❯', ">"),
    ('≥', ">"),
    ('−', "-"),
    ('°', "'"),
    ('␣', "_"),
    // Arrows and triangles.
    ('▾', "v"),
    ('▸', ">"),
    ('▼', "v"),
    ('▲', "^"),
    ('↑', "^"),
    ('↓', "v"),
    ('←', "<"),
    ('→', ">"),
    ('↳', ">"),
    // Punctuation.
    ('…', "~"),
    ('·', "|"),
    ('—', "-"),
    ('–', "-"),
    ('⋮', ":"),
    // Emoji and other pictographs. A replacement is padded to the symbol's own
    // width, so a two-cell emoji becomes its character and a space.
    ('🔑', "*"),
    ('🤖', "*"),
    ('⏸', "|"),
    ('✅', "+"),
    ('❓', "?"),
    ('💤', "z"),
    ('⏳', "~"),
];

/// `symbol` as it should be drawn under `glyphs`.
///
/// In [`Glyphs::Unicode`], and for a symbol that is already all ASCII, the
/// symbol itself, borrowed: an all-ASCII symbol passes through as given,
/// control characters included. Otherwise an ASCII string exactly as many cells wide as
/// `symbol` ([`UnicodeWidthStr::width`]): a cell grid or a stream of cells
/// keeps every column, and a terminal's cursor stays where the app expects it.
/// A mapped two-cell emoji (`🔑`) becomes its one-cell replacement and a space
/// (`"* "`); a two-cell character nothing maps (`日`) becomes `"??"`; a
/// zero-width symbol (a lone combining mark) becomes `""`.
///
/// `symbol` is one grapheme, the content of one cell: the lookup reads only
/// its first scalar (see Lookup, below), so a whole string is not
/// mapped character by character. Split it into graphemes first.
///
/// `extra` holds the app's own replacements, checked before the shared table.
/// An entry is used only when its replacement is printable ASCII (letters,
/// digits, punctuation, space), not empty, and no wider than `symbol`; any
/// other entry is skipped and the lookup goes on as if it were absent, so a
/// bad entry can never put non-ASCII on screen or move a column.
///
/// # Lookup (first match wins, on the symbol's first scalar)
///
/// 1. The app's own `extra` entries, where usable (above).
/// 2. The shared base table.
/// 3. A symbol of several scalars whose first is printable ASCII (NFD `e`
///    plus a combining accent) keeps that ASCII base: the rest is zero-width,
///    and dropping it is what makes the symbol ASCII. A control character
///    (`ESC`) is never kept as the base of a longer symbol, since a terminal
///    reads it as the start of a sequence rather than a cell.
/// 4. The ranges: braille → `|`; box drawing → `-` for a horizontal line, `|`
///    for a vertical one, `/`, `\` and `x` for the diagonals, `+` for every
///    corner, tee and cross; block elements → `|` for the half blocks `▌` and
///    `▐`, `#` for the rest.
/// 5. `?`, one per cell: a visible mark for a symbol nothing maps (a CJK
///    character, an unmapped emoji, a Nerd Font private-use glyph).
///
/// The table and the ranges together cover every glyph in the agreed lists of
/// what hjkl, gpur and hrdr draw, so tmxr can map their frames in its panes
/// with no extras.
///
/// The replacement is then padded with spaces to the original symbol's width.
pub fn sanitize_symbol<'a>(
    symbol: &'a str,
    glyphs: Glyphs,
    extra: &[(char, &'a str)],
) -> Cow<'a, str> {
    if !glyphs.is_ascii() || symbol.is_ascii() {
        return Cow::Borrowed(symbol);
    }
    let width = symbol.width();
    if width == 0 {
        return Cow::Borrowed("");
    }
    let mut scalars = symbol.chars();
    let Some(first) = scalars.next() else {
        return Cow::Borrowed(symbol);
    };
    let usable = |replacement: &str| {
        !replacement.is_empty() && replacement.len() <= width && is_printable(replacement)
    };
    let replacement: Cow<'a, str> = if let Some(&(_, replacement)) = extra
        .iter()
        .find(|&&(rune, replacement)| rune == first && usable(replacement))
    {
        Cow::Borrowed(replacement)
    } else if let Some(&(_, replacement)) = BASE.iter().find(|(rune, _)| *rune == first) {
        Cow::Borrowed(replacement)
    } else if is_printable(&symbol[..first.len_utf8()]) && scalars.next().is_some() {
        Cow::Borrowed(&symbol[..first.len_utf8()])
    } else if let Some(replacement) = range_symbol(first) {
        Cow::Borrowed(replacement)
    } else {
        return Cow::Owned("?".repeat(width));
    };
    // Every replacement is printable ASCII, one cell per byte, so its length
    // is its width.
    if replacement.len() == width {
        return replacement;
    }
    let mut padded = replacement.into_owned();
    padded.extend(std::iter::repeat_n(' ', width - padded.len()));
    Cow::Owned(padded)
}

/// Whether every byte of `s` is printable ASCII: a letter, digit, punctuation
/// mark or space, each one cell wide. Control characters are not: a terminal
/// acts on them rather than drawing a cell.
fn is_printable(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
}

/// The range rules for braille, box drawing and block elements, so a glyph the
/// table does not name is still drawn as something that reads like it.
fn range_symbol(c: char) -> Option<&'static str> {
    let replacement = match c {
        '\u{2800}'..='\u{28ff}' => "|",
        '\u{2500}'..='\u{257f}' => match c {
            '─' | '━' | '═' | '┄' | '┅' | '┈' | '┉' | '╌' | '╍' | '╴' | '╶' | '╸' | '╺' | '╼'
            | '╾' => "-",
            '│' | '┃' | '║' | '┆' | '┇' | '┊' | '┋' | '╎' | '╏' | '╵' | '╷' | '╹' | '╻' | '╽'
            | '╿' => "|",
            '╱' => "/",
            '╲' => "\\",
            '╳' => "x",
            _ => "+",
        },
        '\u{2580}'..='\u{259f}' => match c {
            '▌' | '▐' => "|",
            _ => "#",
        },
        _ => return None,
    };
    Some(replacement)
}

#[cfg(test)]
mod tests;
