//! The ratatui pass: the resolved glyph set and colour depth applied to a drawn
//! [`Buffer`], as the last step of an app's draw. Behind the `ratatui` feature,
//! on `ratatui-core`, so the `Buffer` and [`Color`] here are the very types
//! `ratatui` re-exports.
//!
//! The glyph pass ([`sanitize_glyphs`]) and the colour pass ([`map_colors`]) are
//! separate functions on purpose, because the apps need different halves:
//!
//! - an app that draws a frame and writes it out runs both;
//! - gpur quantises colours at style time, when it builds each style, so it
//!   calls [`sanitize_glyphs`] alone;
//! - tmxr never mutates a `Buffer` (its own is its diff state), so it maps
//!   symbols with [`sanitize_symbol`](crate::sanitize_symbol) and colours with
//!   [`map_color`] as it writes them out, and uses neither pass.
//!
//! [`map_color`] is also public for a colour an app emits outside a `Buffer`.

use ratatui_core::buffer::{
    Buffer,
    Cell,
    CellDiffOption,
};
use ratatui_core::style::Color;

use crate::{
    ColorDepth,
    Glyphs,
    nearest_16,
    nearest_256,
    sanitize_symbol,
};

/// The ratatui colour for each base-16 palette index, in index order.
///
/// Named colours, not `Color::Indexed`: they are the base 16 whatever backend
/// draws them, where an indexed colour names a 256-palette entry. How a named
/// colour reaches the terminal is the backend's choice, not capr's: crossterm,
/// ratatui's default backend, writes `38;5;n` for them all.
const BASE16: [Color; 16] = [
    Color::Black,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::Gray,
    Color::DarkGray,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];

/// Lower `color` to what a terminal of `depth` takes.
///
/// - At [`ColorDepth::TrueColor`], unchanged.
/// - At [`ColorDepth::Ansi256`], an RGB colour becomes the [`nearest_256`] index;
///   an indexed or named colour is already in the palette and is unchanged.
/// - At [`ColorDepth::Ansi16`], an RGB colour becomes the [`nearest_16`] of its
///   [`nearest_256`] index, and an indexed colour the [`nearest_16`] of its
///   index, always as the named ratatui colour for that base index (index 7 is
///   `Gray`, 8 `DarkGray`, 15 `White`), never as `Color::Indexed`. A named
///   colour is unchanged.
/// - At [`ColorDepth::None`], every colour becomes `Color::Reset`.
///
/// `Color::Reset` is unchanged at every depth but [`ColorDepth::None`], where it
/// is already `Reset`.
pub fn map_color(color: Color, depth: ColorDepth) -> Color {
    match depth {
        ColorDepth::TrueColor => color,
        ColorDepth::Ansi256 => match color {
            Color::Rgb(r, g, b) => Color::Indexed(nearest_256(r, g, b)),
            other => other,
        },
        ColorDepth::Ansi16 => match color {
            Color::Rgb(r, g, b) => base16(nearest_256(r, g, b)),
            Color::Indexed(index) => base16(index),
            other => other,
        },
        ColorDepth::None => Color::Reset,
    }
}

/// The named colour for palette `index`, lowered to the base 16 first.
fn base16(index: u8) -> Color {
    BASE16[usize::from(nearest_16(index))]
}

/// Rewrite every cell's symbol in `buf` for `glyphs`, through
/// [`sanitize_symbol`] with the app's own `extra` entries. Only symbols change;
/// colours and modifiers are never touched.
///
/// [`Glyphs::Unicode`] returns before touching a cell. A cell is written only
/// when its symbol changes: a symbol [`sanitize_symbol`] returns unchanged (any
/// ASCII one, several characters long or not) is left as it is.
///
/// A symbol that maps to nothing (a lone combining mark, zero cells wide) is
/// written as `" "`: a cell has to draw something, or the terminal keeps what
/// was there before.
///
/// A wide symbol becomes one ASCII character per cell it covered: `🔑` over two
/// cells is `*` and then `" "`, `日` is `?` and `?`. Its continuation cell,
/// which ratatui leaves empty, is written too, so each cell the pass wrote is
/// one column wide. A buffer is assumed well-formed, a wide symbol followed by
/// the continuation cells it covers; a wide symbol in the last column, with no
/// room for them, keeps only the characters that fit.
///
/// A cell that belongs to an external renderer is left alone, and so are the
/// cells it covers. That is a cell [`Buffer::diff`] skips, with
/// [`CellDiffOption::Skip`] or the legacy `skip` flag (an image, say), whose
/// symbol is never drawn; and one with [`CellDiffOption::ForcedWidth`] (an
/// escape sequence such as a hyperlink), whose symbol is not text and whose
/// width is the forced one. The pass steps past a `ForcedWidth` cell by that
/// width, and past a skipped one by a single cell, as [`Buffer::diff`] does.
pub fn sanitize_glyphs(buf: &mut Buffer, glyphs: Glyphs, extra: &[(char, &str)]) {
    if glyphs == Glyphs::Unicode {
        return;
    }
    let width = usize::from(buf.area.width);
    if width == 0 {
        return;
    }
    // Reused for every replacement, so the pass allocates once, not per cell.
    let mut mapped = String::new();
    let mut utf8 = [0u8; 4];
    for row in buf.content.chunks_mut(width) {
        let mut x = 0;
        while x < row.len() {
            let cell = &row[x];
            if let Some(covered) = external_width(cell) {
                x += covered;
                continue;
            }
            mapped.clear();
            mapped.push_str(&sanitize_symbol(cell.symbol(), glyphs, extra));
            if mapped == cell.symbol() {
                x += 1;
                continue;
            }
            if mapped.is_empty() {
                mapped.push(' ');
            }
            // The cells this symbol covered: one per replacement character, as
            // the replacement is exactly as wide as the symbol it stands for.
            let mut covered = 0;
            for (cell, ch) in row[x..].iter_mut().zip(mapped.chars()) {
                if external_width(cell).is_some() {
                    break;
                }
                let symbol: &str = ch.encode_utf8(&mut utf8);
                if cell.symbol() != symbol {
                    cell.set_symbol(symbol);
                }
                covered += 1;
            }
            x += covered;
        }
    }
}

/// For a cell an external renderer owns, how many cells the pass steps past:
/// the forced width, or one for a skipped cell. `None` for an ordinary cell,
/// including one with the legacy `skip` flag set and `AlwaysUpdate` as its diff
/// option: [`Buffer::diff`] honours that flag only when the diff option is
/// `None`, and draws the cell when it is `AlwaysUpdate`.
fn external_width(cell: &Cell) -> Option<usize> {
    match cell.diff_option {
        CellDiffOption::ForcedWidth(width) => Some(usize::from(width.get())),
        CellDiffOption::Skip => Some(1),
        // ratatui-core deprecates the `skip` flag but still honours it when
        // diffing, so a cell that sets it has to be recognised here.
        #[allow(deprecated)]
        CellDiffOption::None => cell.skip.then_some(1),
        CellDiffOption::AlwaysUpdate => None,
    }
}

/// Lower the colours of every cell in `buf` to `depth` with [`map_color`]:
/// foreground, background and underline colour. Modifiers and symbols are never
/// touched, so bold, reverse and underline still read on a frame with no colour.
///
/// [`ColorDepth::TrueColor`] returns before touching a cell.
///
/// What a background means at [`ColorDepth::None`] is the app's policy, not
/// this pass's: it resets the background like every other colour, and an app
/// that marks a selection or a cursor by background adds `REVERSED` itself.
pub fn map_colors(buf: &mut Buffer, depth: ColorDepth) {
    if depth == ColorDepth::TrueColor {
        return;
    }
    for cell in &mut buf.content {
        cell.fg = map_color(cell.fg, depth);
        cell.bg = map_color(cell.bg, depth);
        cell.underline_color = map_color(cell.underline_color, depth);
    }
}

#[cfg(test)]
mod tests;
