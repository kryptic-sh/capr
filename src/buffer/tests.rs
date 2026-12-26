use ratatui_core::backend::TestBackend;
use ratatui_core::buffer::{
    Cell,
    CellDiffOption,
};
use ratatui_core::layout::{
    Position,
    Rect,
};
use ratatui_core::style::{
    Modifier,
    Style,
};
use ratatui_core::terminal::Terminal;
use unicode_width::{
    UnicodeWidthChar,
    UnicodeWidthStr,
};

use super::*;

const DEPTHS: [ColorDepth; 4] = [
    ColorDepth::TrueColor,
    ColorDepth::Ansi256,
    ColorDepth::Ansi16,
    ColorDepth::None,
];

/// A one-row buffer holding `cells` in order, each with its style. An empty
/// symbol leaves the cell as ratatui leaves a wide symbol's continuation.
fn row(cells: &[(&str, Style)]) -> Buffer {
    let width = u16::try_from(cells.len()).expect("a short row");
    let mut buf = Buffer::empty(Rect::new(0, 0, width, 1));
    for (x, (symbol, style)) in cells.iter().enumerate() {
        let cell = &mut buf[(u16::try_from(x).expect("a short row"), 0)];
        if !symbol.is_empty() {
            cell.set_symbol(symbol);
        }
        cell.set_style(*style);
    }
    buf
}

/// A row of unstyled cells.
fn plain(symbols: &[&str]) -> Buffer {
    let cells: Vec<_> = symbols.iter().map(|s| (*s, Style::default())).collect();
    row(&cells)
}

fn symbols(buf: &Buffer) -> Vec<&str> {
    buf.content.iter().map(|cell| cell.symbol()).collect()
}

/// A buffer whose every cell carries a colour of each kind and a modifier, over
/// symbols the glyph pass rewrites.
fn styled() -> Buffer {
    let style = Style::default()
        .fg(Color::Rgb(255, 0, 0))
        .bg(Color::Indexed(33))
        .underline_color(Color::Rgb(0, 128, 255))
        .add_modifier(Modifier::BOLD | Modifier::REVERSED | Modifier::UNDERLINED);
    row(&[
        ("┃", style),
        ("⠹", style),
        ("🔑", style),
        ("", style),
        ("x", style),
    ])
}

#[test]
fn unicode_and_truecolor_leave_the_buffer_byte_identical() {
    let mut buf = styled();
    buf.set_string(0, 0, "日", Style::default().fg(Color::Rgb(1, 2, 3)));
    // A decomposed accent is one cell holding two scalars.
    buf[(4, 0)].set_symbol("e\u{301}");
    let before = buf.clone();

    sanitize_glyphs(&mut buf, Glyphs::Unicode, &[('┃', "!")]);
    map_colors(&mut buf, ColorDepth::TrueColor);

    // `Buffer` equality covers every cell's symbol, colours (underline
    // included) and modifiers.
    assert_eq!(buf, before);
}

#[test]
fn the_ascii_pass_maps_box_braille_wide_and_decomposed_cells() {
    let mut buf = plain(&["┃", "⠹", "🔑", "", "日", "", "e\u{301}", "x", "┌", "é"]);

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(
        symbols(&buf),
        ["|", "-", "*", " ", "?", "?", "e", "x", "+", "?"],
        "box, braille, a padded wide emoji, a wide CJK character, an NFD base, \
         plain ASCII, a corner and a precomposed accent"
    );
}

#[test]
fn ascii_text_is_left_alone() {
    let mut buf = plain(&["a", " ", "~", "{"]);
    let before = buf.clone();

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[('a', "z")]);

    assert_eq!(buf, before, "an extra only applies to a non-ASCII symbol");
}

#[test]
fn a_zero_width_cell_becomes_a_space() {
    let mut buf = plain(&["\u{301}", "a"]);

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(symbols(&buf), [" ", "a"]);
}

#[test]
fn extras_beat_the_table() {
    let mut buf = plain(&["┃", "⠹", "🔑", ""]);

    // `┃` and `⠹` are in the shared table and ranges, `🔑` is not.
    sanitize_glyphs(
        &mut buf,
        Glyphs::Ascii,
        &[('┃', "!"), ('⠹', "@"), ('🔑', "k")],
    );

    assert_eq!(symbols(&buf), ["!", "@", "k", " "]);
}

#[test]
fn a_wide_symbol_gets_one_ascii_character_per_cell() {
    let mut buf = plain(&["a", "🔑", "", "日", "", "b"]);
    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    let empty = Buffer::empty(buf.area);
    let drawn: Vec<_> = empty
        .diff(&buf)
        .into_iter()
        .map(|(x, _, cell)| (x, cell.symbol().to_owned()))
        .collect();

    assert_eq!(
        drawn,
        [
            (0, "a".to_owned()),
            (1, "*".to_owned()),
            (3, "?".to_owned()),
            (4, "?".to_owned()),
            (5, "b".to_owned()),
        ],
        "each cell the wide symbols covered is its own column; the blank \
         continuation of the emoji equals an empty cell, so nothing is owed there"
    );
    assert!(
        buf.content.iter().all(|cell| cell.symbol().width() == 1),
        "no cell is wider than a column, so the diff never skips one"
    );
}

/// What a terminal shows after the `(x, y, cell)` writes of `diff`: each symbol
/// is written from column `x`, advancing by the width of each character. A
/// column nothing wrote stays `~`.
fn paint(screen: &mut [char], diff: &[(u16, u16, &Cell)]) {
    for &(x, _, cell) in diff {
        let mut column = usize::from(x);
        for ch in cell.symbol().chars() {
            let width = ch.width().unwrap_or(0);
            if width == 0 {
                continue;
            }
            screen[column] = ch;
            for covered in 1..width {
                screen[column + covered] = '\u{fffd}';
            }
            column += width;
        }
    }
}

#[test]
fn a_wide_symbol_renders_in_its_own_columns_and_leaves_nothing_stale() {
    // Frame one fills the row with a wide emoji over a styled background; frame
    // two replaces it with different text. Both go through the diff the way a
    // backend receives them.
    let red = Style::default().bg(Color::Red);
    let mut first = row(&[
        ("a", red),
        ("🔑", red),
        ("", red),
        ("日", Style::default()),
        ("", Style::default()),
        ("z", Style::default()),
    ]);
    let mut second = plain(&["a", "b", "c", "日", "", "z"]);
    sanitize_glyphs(&mut first, Glyphs::Ascii, &[]);
    sanitize_glyphs(&mut second, Glyphs::Ascii, &[]);

    let mut screen = ['~'; 6];
    paint(&mut screen, &Buffer::empty(first.area).diff(&first));
    assert_eq!(
        screen.iter().collect::<String>(),
        "a* ??z",
        "the first frame fills all six columns, the emoji's second one as a space"
    );
    paint(&mut screen, &first.diff(&second));
    assert_eq!(
        screen.iter().collect::<String>(),
        "abc??z",
        "the second frame overwrites the emoji's two columns"
    );
}

#[test]
fn a_frame_drawn_into_a_test_backend_shows_the_ascii_columns() {
    let mut terminal = Terminal::new(TestBackend::new(6, 1)).expect("a test backend draws");
    for _ in 0..2 {
        // The second draw diffs against the first sanitised frame, as an app's
        // every redraw does.
        terminal
            .draw(|frame| {
                frame
                    .buffer_mut()
                    .set_string(0, 0, "🔑日ab", Style::default());
                sanitize_glyphs(frame.buffer_mut(), Glyphs::Ascii, &[]);
            })
            .expect("a test backend draws");
    }

    terminal.backend().assert_buffer_lines(["* ??ab"]);
}

#[test]
fn map_color_leaves_truecolor_unchanged() {
    for color in [
        Color::Reset,
        Color::Red,
        Color::Indexed(200),
        Color::Rgb(1, 2, 3),
    ] {
        assert_eq!(map_color(color, ColorDepth::TrueColor), color);
    }
}

#[test]
fn map_color_at_256_quantises_only_rgb() {
    let depth = ColorDepth::Ansi256;
    assert_eq!(
        map_color(Color::Rgb(255, 0, 0), depth),
        Color::Indexed(nearest_256(255, 0, 0))
    );
    assert_eq!(map_color(Color::Rgb(255, 0, 0), depth), Color::Indexed(196));
    for color in [
        Color::Indexed(5),
        Color::Indexed(16),
        Color::Indexed(250),
        Color::Red,
        Color::DarkGray,
        Color::Reset,
    ] {
        assert_eq!(
            map_color(color, depth),
            color,
            "{color:?} is in the palette"
        );
    }
}

#[test]
fn map_color_at_16_gives_the_named_colour_of_the_base_index() {
    let depth = ColorDepth::Ansi16;
    assert_eq!(map_color(Color::Rgb(255, 0, 0), depth), Color::LightRed);
    assert_eq!(map_color(Color::Rgb(0, 0, 0), depth), Color::Black);
    assert_eq!(map_color(Color::Rgb(255, 255, 255), depth), Color::White);
    assert_eq!(
        map_color(Color::Rgb(10, 20, 200), depth),
        BASE16[usize::from(nearest_16(nearest_256(10, 20, 200)))],
        "an RGB colour goes through the 256 palette, then tmux's table"
    );
    // Indexed below 16 is already a base colour, above it goes through the table.
    assert_eq!(map_color(Color::Indexed(1), depth), Color::Red);
    assert_eq!(map_color(Color::Indexed(7), depth), Color::Gray);
    assert_eq!(map_color(Color::Indexed(8), depth), Color::DarkGray);
    assert_eq!(map_color(Color::Indexed(15), depth), Color::White);
    assert_eq!(map_color(Color::Indexed(196), depth), Color::LightRed);
    assert_eq!(map_color(Color::Indexed(21), depth), Color::LightBlue);
    assert_eq!(map_color(Color::Indexed(244), depth), Color::Gray);
    for color in [Color::Green, Color::DarkGray, Color::Reset] {
        assert_eq!(map_color(color, depth), color);
    }
}

/// The names ratatui-core parses for the base 16, in palette index order (the
/// ANSI order its `Color` documentation lists them in).
const BASE16_NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "gray",
    "darkgray",
    "lightred",
    "lightgreen",
    "lightyellow",
    "lightblue",
    "lightmagenta",
    "lightcyan",
    "white",
];

#[test]
fn each_base_index_maps_to_the_colour_ratatui_names_for_it() {
    for (index, name) in BASE16_NAMES.iter().enumerate() {
        let named: Color = name.parse().expect("ratatui parses its own colour names");
        assert_eq!(
            map_color(
                Color::Indexed(u8::try_from(index).unwrap()),
                ColorDepth::Ansi16
            ),
            named,
            "base index {index} is {name}"
        );
    }
}

#[test]
fn map_color_at_16_only_gives_named_colours_or_reset() {
    for index in 0..=u8::MAX {
        let color = map_color(Color::Indexed(index), ColorDepth::Ansi16);
        assert!(BASE16.contains(&color), "{index} gave {color:?}");
    }
    for r in (0..=255).step_by(15) {
        for g in (0..=255).step_by(15) {
            for b in (0..=255).step_by(15) {
                let color = map_color(Color::Rgb(r, g, b), ColorDepth::Ansi16);
                assert!(BASE16.contains(&color), "({r},{g},{b}) gave {color:?}");
            }
        }
    }
    assert_eq!(map_color(Color::Reset, ColorDepth::Ansi16), Color::Reset);
}

#[test]
fn map_color_at_256_never_gives_rgb() {
    for r in (0..=255).step_by(15) {
        for g in (0..=255).step_by(15) {
            for b in (0..=255).step_by(15) {
                let color = map_color(Color::Rgb(r, g, b), ColorDepth::Ansi256);
                assert!(
                    matches!(color, Color::Indexed(_)),
                    "({r},{g},{b}) gave {color:?}"
                );
            }
        }
    }
}

#[test]
fn map_color_at_none_resets_everything() {
    for color in [
        Color::Reset,
        Color::Red,
        Color::White,
        Color::Indexed(9),
        Color::Rgb(1, 2, 3),
    ] {
        assert_eq!(map_color(color, ColorDepth::None), Color::Reset);
    }
}

#[test]
fn map_colors_at_none_resets_all_three_colours_and_keeps_modifiers() {
    let mut buf = styled();
    map_colors(&mut buf, ColorDepth::None);

    for cell in &buf.content {
        assert_eq!(cell.fg, Color::Reset);
        assert_eq!(cell.bg, Color::Reset);
        assert_eq!(cell.underline_color, Color::Reset);
        assert_eq!(
            cell.modifier,
            Modifier::BOLD | Modifier::REVERSED | Modifier::UNDERLINED
        );
    }
}

#[test]
fn map_colors_maps_foreground_background_and_underline_colour() {
    let mut buf = styled();
    map_colors(&mut buf, ColorDepth::Ansi16);

    let cell = &buf[(0, 0)];
    assert_eq!(cell.fg, Color::LightRed, "foreground");
    assert_eq!(cell.bg, map_color(Color::Indexed(33), ColorDepth::Ansi16));
    assert_eq!(
        cell.underline_color,
        map_color(Color::Rgb(0, 128, 255), ColorDepth::Ansi16),
        "underline colour"
    );
    assert_ne!(cell.underline_color, Color::Rgb(0, 128, 255));

    let mut buf = styled();
    map_colors(&mut buf, ColorDepth::Ansi256);
    assert_eq!(buf[(0, 0)].fg, Color::Indexed(196));
    assert_eq!(buf[(0, 0)].bg, Color::Indexed(33));
    assert_eq!(
        buf[(0, 0)].underline_color,
        Color::Indexed(nearest_256(0, 128, 255))
    );
}

#[test]
fn map_colors_keeps_modifiers_at_every_depth() {
    for depth in DEPTHS {
        let mut buf = styled();
        map_colors(&mut buf, depth);
        for cell in &buf.content {
            assert_eq!(
                cell.modifier,
                Modifier::BOLD | Modifier::REVERSED | Modifier::UNDERLINED,
                "{depth:?}"
            );
        }
    }
}

#[test]
fn the_glyph_pass_does_not_touch_colours_or_modifiers() {
    let mut buf = styled();
    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(symbols(&buf), ["|", "-", "*", " ", "x"], "the pass ran");
    let mut expected = styled();
    for (cell, symbol) in expected.content.iter_mut().zip(symbols(&buf)) {
        cell.set_symbol(symbol);
    }
    assert_eq!(buf, expected, "only the symbols differ from the input");
}

#[test]
fn the_colour_pass_does_not_touch_symbols() {
    for depth in DEPTHS {
        let mut buf = styled();
        map_colors(&mut buf, depth);
        assert_eq!(symbols(&buf), symbols(&styled()), "{depth:?}");
    }
    let mut buf = styled();
    map_colors(&mut buf, ColorDepth::None);
    assert_ne!(buf, styled(), "the pass ran");
}

#[test]
fn an_empty_buffer_is_fine() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 0, 0));
    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);
    map_colors(&mut buf, ColorDepth::None);
    assert!(buf.content.is_empty());
    assert!(buf.cell(Position::new(0, 0)).is_none());
}

#[test]
fn a_wide_symbol_in_the_last_column_keeps_what_fits() {
    let mut buf = plain(&["a", "🔑"]);

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(symbols(&buf), ["a", "*"]);
}

/// A cell with a hyperlink escape sequence as its symbol.
const LINK: &str = "\x1b]8;;http://x\x1b\\ab\x1b]8;;\x1b\\";

#[test]
fn a_multi_character_ascii_symbol_is_left_alone() {
    let mut buf = plain(&["ab", "", "c", "┃"]);
    let before = buf.clone();

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(buf.content[0], before.content[0]);
    assert_eq!(
        buf.content[1], before.content[1],
        "its neighbour is untouched"
    );
    assert_eq!(symbols(&buf), ["ab", " ", "c", "|"]);
}

#[test]
fn a_forced_width_cell_and_the_cells_it_covers_are_left_alone() {
    let mut buf = plain(&["", "", "┃"]);
    buf.content[0].set_symbol(LINK);
    buf.content[0].set_diff_option(CellDiffOption::ForcedWidth(2.try_into().unwrap()));
    // What the link covers is not text the pass should rewrite either.
    buf.content[1].set_symbol("日");

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(symbols(&buf), [LINK, "日", "|"]);
}

#[test]
fn a_skipped_cell_is_left_alone_and_its_neighbour_is_still_mapped() {
    let mut buf = plain(&["日", "┃", "日", ""]);
    buf.content[0].set_diff_option(CellDiffOption::Skip);

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(
        symbols(&buf),
        ["日", "|", "?", "?"],
        "the skipped cell keeps its symbol, the next cell is mapped"
    );
}

#[test]
#[allow(deprecated)]
fn a_cell_with_the_legacy_skip_flag_is_left_alone_and_its_neighbour_is_still_mapped() {
    let mut buf = plain(&["日", "┃", "日", ""]);
    buf.content[0].skip = true;

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(symbols(&buf), ["日", "|", "?", "?"]);
}

#[test]
#[allow(deprecated)]
fn a_legacy_skip_flag_beside_always_update_is_still_drawn_so_still_mapped() {
    // `Buffer::diff` only skips the flag beside no diff option.
    let mut buf = plain(&["┃", "┃"]);
    buf.content[0].skip = true;
    buf.content[0].set_diff_option(CellDiffOption::AlwaysUpdate);

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(symbols(&buf), ["|", "|"]);
}

#[test]
fn a_wide_replacement_stops_at_an_external_cell() {
    let mut buf = plain(&["日", ""]);
    buf.content[1].set_symbol(LINK);
    buf.content[1].set_diff_option(CellDiffOption::ForcedWidth(1.try_into().unwrap()));

    sanitize_glyphs(&mut buf, Glyphs::Ascii, &[]);

    assert_eq!(
        symbols(&buf),
        ["?", LINK],
        "the second `?` has nowhere to go"
    );
}
