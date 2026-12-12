//! Terminal capability detection for the kryptic-sh terminal apps: which glyph
//! set a terminal can show, and a width-preserving ASCII fallback for the
//! symbols it cannot.
//!
//! # Glyphs
//!
//! [`GlyphMode`] is what a user configures (`auto`, `unicode` or `ascii`, parsed
//! with [`FromStr`](std::str::FromStr)); [`GlyphMode::resolve`] decides `auto`
//! from `TERM` and the locale and returns the [`Glyphs`] to draw with.
//! [`sanitize_symbol`] then rewrites one drawn symbol for that glyph set: a
//! no-op in Unicode, and in ASCII an ASCII string exactly as many cells wide as
//! the symbol it replaces, so a cell grid and a terminal's cursor stay in step.
//!
//! # Colour
//!
//! [`ColorMode`] (`auto`, `always`, `256`, `16` or `never`) resolves to the
//! [`ColorDepth`] a terminal takes, from `NO_COLOR`, `TERM`, `COLORTERM` and a
//! few terminal-specific variables. [`nearest_256`], [`nearest_16`] and
//! [`xterm_rgb`] are the palette maths for lowering an RGB colour to that depth.
//!
//! Detection, glyphs and colour alike, is a pure function over an injected
//! environment ([`GlyphMode::resolve_with`], [`ColorMode::resolve_with`]), so
//! every rule is testable without touching the process environment and without
//! querying the terminal.

mod ascii;
mod color;
mod env;
mod error;
mod glyphs;
mod palette;

pub use ascii::sanitize_symbol;
pub use color::{ColorDepth, ColorMode};
pub use error::ParseModeError;
pub use glyphs::{GlyphMode, Glyphs};
pub use palette::{nearest_16, nearest_256, xterm_rgb};

/// The README's examples, compiled and run as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
