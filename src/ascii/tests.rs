use std::collections::HashSet;

use super::*;

/// `symbol` mapped in ASCII with no app extras.
fn ascii(symbol: &str) -> Cow<'_, str> {
    sanitize_symbol(symbol, Glyphs::Ascii, &[])
}

/// Each `(glyph, replacement)` maps to exactly that replacement with no
/// extras: a consumer's glyphs need nothing of their own to read in ASCII.
fn assert_maps(consumer: &str, cases: &[(&str, &str)]) {
    for &(glyph, want) in cases {
        assert_eq!(ascii(glyph), want, "{consumer}'s {glyph:?}");
    }
}

#[test]
fn the_base_table_is_one_printable_ascii_cell_per_glyph() {
    let mut seen = HashSet::new();
    for &(rune, replacement) in BASE {
        assert!(seen.insert(rune), "{rune} appears twice in the table");
        assert!(!rune.is_ascii(), "{rune} is already ASCII");
        assert_eq!(
            replacement.len(),
            1,
            "{rune} must map to exactly one cell, or the columns after it shift"
        );
        assert!(
            replacement.bytes().all(|b| b.is_ascii_graphic()),
            "{rune} maps to {replacement:?}, not printable ASCII"
        );
        let symbol = rune.to_string();
        let mapped = ascii(&symbol);
        assert_eq!(
            mapped.trim_end(),
            replacement,
            "{rune} maps through sanitize_symbol"
        );
        assert_eq!(mapped.width(), symbol.width(), "{rune} keeps its width");
    }
}

#[test]
fn the_dots_spinner_keeps_turning() {
    let frames: Vec<_> = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"
        .chars()
        .map(|c| ascii(&c.to_string()).into_owned())
        .collect();
    assert_eq!(frames, ["|", "/", "-", "\\", "|", "/", "-", "\\", "|", "/"]);
}

#[test]
fn every_glyph_hjkl_draws_maps_without_extras() {
    assert_maps(
        "hjkl",
        &[
            ("│", "|"),
            ("…", "~"),
            ("▸", ">"),
            ("▾", "v"),
            ("─", "-"),
            ("├", "+"),
            ("└", "+"),
            ("┌", "+"),
            ("┐", "+"),
            ("┘", "+"),
            ("┤", "+"),
            ("┬", "+"),
            ("┴", "+"),
            ("┼", "+"),
            ("╴", "-"),
            ("✕", "x"),
            ("●", "o"),
        ],
    );
}

#[test]
fn every_glyph_gpur_draws_maps_without_extras() {
    assert_maps(
        "gpur",
        &[
            ("╭", "+"),
            ("╮", "+"),
            ("╰", "+"),
            ("╯", "+"),
            ("─", "-"),
            ("│", "|"),
            ("║", "|"),
            ("┐", "+"),
            ("┌", "+"),
            ("·", "|"),
            ("▸", ">"),
            ("⚠", "!"),
            ("▼", "v"),
            ("▲", "^"),
            ("↓", "v"),
            ("↑", "^"),
            ("—", "-"),
            ("█", "#"),
            ("■", "#"),
            ("␣", "_"),
            ("°", "'"),
            ("▁", "#"),
            ("▂", "#"),
            ("▃", "#"),
            ("▄", "#"),
            ("▅", "#"),
            ("▆", "#"),
            ("▇", "#"),
            ("▔", "#"),
            ("▀", "#"),
            ("▌", "|"),
            ("▐", "|"),
            ("⣿", "|"),
            ("⡀", "|"),
            ("⢁", "|"),
            ("⠀", "|"),
        ],
    );
}

#[test]
fn every_glyph_hrdr_draws_maps_without_extras() {
    // hrdr's own spinner frames are its extras, not the base table's (⠹ and
    // ⠏ are the dots spinner's here); without them any braille still reads.
    for glyph in [
        "✓", "✗", "○", "●", "▾", "▸", "↑", "↓", "←", "→", "↳", "×", "…", "·", "—", "–", "⋮", "▌",
        "│", "┃", "█", "•", "🔑", "⚠", "❯", "🤖", "≥", "⏸", "−", "✅", "💤", "⏳", "⢸", "⣰", "⣤",
        "⣆", "⡇", "⠛",
    ] {
        let mapped = ascii(glyph);
        assert!(
            !mapped.contains('?'),
            "hrdr's {glyph:?} falls to ?: {mapped:?}"
        );
        assert!(mapped.is_ascii() && !mapped.trim().is_empty(), "{glyph:?}");
    }
    assert_eq!(
        ascii("❓"),
        "? ",
        "a question mark is the one ? that is meant"
    );
}

#[test]
fn the_ranges_cover_braille_box_drawing_and_blocks() {
    for (glyph, want) in [
        ("⣿", "|"),
        ("━", "-"),
        ("═", "-"),
        ("┄", "-"),
        ("┅", "-"),
        ("┈", "-"),
        ("┉", "-"),
        ("╌", "-"),
        ("╍", "-"),
        ("╶", "-"),
        ("╸", "-"),
        ("╺", "-"),
        ("╼", "-"),
        ("╾", "-"),
        ("┃", "|"),
        ("┆", "|"),
        ("┇", "|"),
        ("┊", "|"),
        ("┋", "|"),
        ("╎", "|"),
        ("╏", "|"),
        ("╵", "|"),
        ("╷", "|"),
        ("╹", "|"),
        ("╻", "|"),
        ("╽", "|"),
        ("╿", "|"),
        ("╱", "/"),
        ("╲", "\\"),
        ("╳", "x"),
        ("╔", "+"),
        ("╬", "+"),
        ("░", "#"),
        ("▓", "#"),
        ("▟", "#"),
    ] {
        assert_eq!(ascii(glyph), want, "{glyph:?}");
    }
    assert_eq!(range_symbol('é'), None, "outside every range");
    assert_eq!(
        ascii("é"),
        "?",
        "a precomposed letter is one unmapped scalar"
    );
    assert_eq!(ascii("\u{e0b0}"), "?", "a Nerd Font private-use glyph");
}

#[test]
fn a_decomposed_grapheme_keeps_its_ascii_base() {
    assert_eq!(ascii("e\u{301}"), "e", "NFD e-acute");
    assert_eq!(ascii("a\u{308}\u{301}"), "a", "two combining marks");
    assert_eq!(
        ascii("\x1b\u{301}"),
        "?",
        "an ESC base is a sequence start, not a cell, so it is never kept"
    );
    assert_eq!(ascii("\t\u{301}"), "?", "nor is any other control base");
    assert_eq!(ascii(" \u{301}"), " ", "a space is a printable base");
    assert_eq!(
        ascii("\u{301}"),
        "",
        "a lone combining mark is zero cells, so nothing is drawn"
    );
}

#[test]
fn the_replacement_is_exactly_as_wide_as_the_symbol() {
    for symbol in [
        "日",
        "語",
        "한",
        "🔑",
        "🦀",
        "❤\u{fe0f}",
        "⚠\u{fe0f}",
        "👍🏽",
        "e\u{301}",
        "\u{301}",
        "é",
        "─",
        "⣿",
        "\u{e0b0}",
        "＃",
    ] {
        let mapped = ascii(symbol);
        assert!(mapped.is_ascii(), "{symbol:?} → {mapped:?} is not ASCII");
        assert_eq!(
            mapped.width(),
            symbol.width(),
            "{symbol:?} → {mapped:?} changes the width"
        );
    }
    assert_eq!(ascii("日"), "??", "an unmapped two-cell character");
    assert_eq!(ascii("🦀"), "??", "an unmapped emoji");
    assert_eq!(ascii("🔑"), "* ", "a table hit padded to two cells");
    assert_eq!(ascii("＃"), "??", "a fullwidth form is two cells too");
}

#[test]
fn an_emoji_with_its_presentation_selector_maps_through_its_base() {
    let symbol = "⚠\u{fe0f}";
    assert_eq!(symbol.width(), 2, "VS16 makes ⚠ a two-cell emoji");
    assert_eq!(ascii(symbol), "! ", "the table entry for ⚠, padded");
    assert_eq!(ascii("⚠"), "!", "the text presentation stays one cell");
}

#[test]
fn unicode_and_ascii_symbols_are_borrowed_unchanged() {
    for symbol in ["🔑", "日", "─", "e\u{301}", "x"] {
        let out = sanitize_symbol(symbol, Glyphs::Unicode, &[('🔑', "k")]);
        assert!(
            matches!(out, Cow::Borrowed(s) if std::ptr::eq(s, symbol)),
            "{symbol:?} in Unicode"
        );
    }
    for symbol in ["x", "", " ", "|", "abc"] {
        let out = ascii(symbol);
        assert!(
            matches!(out, Cow::Borrowed(s) if std::ptr::eq(s, symbol)),
            "{symbol:?} is already ASCII"
        );
    }
    assert!(
        matches!(ascii("─"), Cow::Borrowed("-")),
        "a one-cell table or range hit needs no allocation"
    );
}

#[test]
fn extras_are_checked_first() {
    let extra = [
        ('·', "."),
        ('▀', "="),
        ('é', "e"),
        ('🔑', "k!"),
        ('日', "r"),
    ];
    let with = |symbol: &str| sanitize_symbol(symbol, Glyphs::Ascii, &extra).into_owned();
    assert_eq!(with("·"), ".", "over the base table");
    assert_eq!(with("▀"), "=", "over the block range");
    assert_eq!(with("é"), "e", "over the ? fallback");
    assert_eq!(
        with("🔑"),
        "k!",
        "a two-cell replacement for a two-cell glyph"
    );
    assert_eq!(with("日"), "r ", "padded like a table hit");
    assert_eq!(with("▸"), ">", "the base table still applies");
}

#[test]
fn a_usable_extra_is_borrowed_from_the_entry() {
    let replacement: &str = "k!";
    let extra = [('🔑', replacement)];
    let out = sanitize_symbol("🔑", Glyphs::Ascii, &extra);
    assert!(
        matches!(out, Cow::Borrowed(s) if std::ptr::eq(s, replacement)),
        "an unpadded extras hit needs no allocation: {out:?}"
    );
}

#[test]
fn an_unusable_extra_is_skipped_and_the_width_holds() {
    let extra = [
        ('·', "ab"),     // wider than the one-cell glyph
        ('▸', "→"),      // not ASCII
        ('─', ""),       // empty
        ('│', "\t"),     // a control character
        ('🔑', "abc"),   // wider than the two-cell glyph
        ('é', "\u{7f}"), // DEL
    ];
    let with = |symbol: &str| sanitize_symbol(symbol, Glyphs::Ascii, &extra).into_owned();
    assert_eq!(with("·"), "|", "falls through to the base table");
    assert_eq!(with("▸"), ">", "falls through to the base table");
    assert_eq!(with("─"), "-", "falls through to the range");
    assert_eq!(with("│"), "|", "falls through to the range");
    assert_eq!(with("🔑"), "* ", "falls through to the base table");
    assert_eq!(with("é"), "?", "falls through to ?");
    for &(rune, _) in &extra {
        let symbol = rune.to_string();
        let mapped = with(&symbol);
        assert!(mapped.is_ascii(), "{symbol:?} → {mapped:?}");
        assert_eq!(mapped.width(), symbol.width(), "{symbol:?} → {mapped:?}");
    }

    // A later usable entry for the same glyph is still found.
    let extra = [('·', "→"), ('·', ".")];
    assert_eq!(sanitize_symbol("·", Glyphs::Ascii, &extra), ".");
}
