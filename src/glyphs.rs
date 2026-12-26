//! The glyph set a terminal can show: the configured [`GlyphMode`] and the
//! resolved [`Glyphs`].

use std::ffi::OsString;
use std::str::FromStr;

use crate::ParseModeError;
use crate::env::{
    env_nonempty,
    term_is_numbered_vt,
};

/// The setting a [`GlyphMode`] is, as [`ParseModeError`] names it.
const SETTING: &str = "glyph mode";

/// The valid [`GlyphMode`] spellings, as [`ParseModeError`] lists them.
const EXPECTED: &str = "auto, unicode or ascii";

/// Configured glyph policy: `auto` (detect), or a forced glyph set.
///
/// Parsed from a config value, environment variable or flag with
/// [`FromStr`]: `auto`, `unicode` or `ascii`, trimmed and case-insensitive.
/// Anything else is a [`ParseModeError`], never a silent `auto`.
///
/// # Auto rules (first match wins)
///
/// 1. `TERM` (non-empty, case-insensitively) is `dumb`, `linux` or a numbered
///    DEC VT (`vt` and digits, optionally `-` and a suffix: `vt100`, `vt220`,
///    `vt100-am`; never a name containing `color`) → ASCII. These
///    are checked before the locale: a Linux console font holds at most 512
///    glyphs, so braille and most symbols are missing even under a UTF-8
///    locale, and a numbered VT is a DEC terminal or an emulation of one.
///    `vte`, `vte-256color`, `vt100-color` and `xterm-vt220` are not caught
///    here.
/// 2. The first non-empty of `LC_ALL`, `LC_CTYPE`, `LANG` (POSIX precedence)
///    names a codeset after `.` and before `@`, case-insensitively `utf8` /
///    `utf-8` → Unicode; any other codeset, or none at all (`C`, `POSIX`,
///    `en_US`, `en_US.ISO-8859-1`) → ASCII. A bare codeset with no `.`
///    (`UTF-8`, `utf8`) counts as one: macOS sets `LC_CTYPE=UTF-8`, and ssh
///    forwards it to the remote host as it is.
/// 3. None of the three is set → Unicode. Windows normally sets none of
///    them, and its consoles draw Unicode; this path has not been run on a
///    Windows machine.
///
/// A value that is not UTF-8 counts as unset, like an empty one. An explicit
/// [`GlyphMode::Unicode`] or [`GlyphMode::Ascii`] ignores the environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GlyphMode {
    /// Detect from `TERM` and the locale, by the [auto rules](Self).
    #[default]
    Auto,
    /// Unicode box drawing, braille, arrows and marks, whatever the
    /// environment says.
    Unicode,
    /// Strict ASCII, whatever the environment says.
    Ascii,
}

impl GlyphMode {
    /// The glyph set to draw with, read from the live process environment.
    pub fn resolve(self) -> Glyphs {
        self.resolve_with(|key| std::env::var_os(key))
    }

    /// [`Self::resolve`]'s decision over `env` in place of the process
    /// environment: `env(name)` is the variable's value, `None` when unset.
    pub fn resolve_with(self, env: impl Fn(&str) -> Option<OsString>) -> Glyphs {
        match self {
            Self::Unicode => Glyphs::Unicode,
            Self::Ascii => Glyphs::Ascii,
            Self::Auto => {
                if env_nonempty(&env, "TERM").is_some_and(|term| {
                    term.eq_ignore_ascii_case("dumb")
                        || term.eq_ignore_ascii_case("linux")
                        || term_is_numbered_vt(&term)
                }) {
                    return Glyphs::Ascii;
                }
                // The first one set (non-empty) decides, and the ones after
                // it are not read.
                let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
                    .iter()
                    .find_map(|key| env_nonempty(&env, key));
                match locale {
                    Some(locale) if codeset_is_utf8(&locale) => Glyphs::Unicode,
                    Some(_) => Glyphs::Ascii,
                    None => Glyphs::Unicode,
                }
            }
        }
    }
}

impl FromStr for GlyphMode {
    type Err = ParseModeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("auto") {
            Ok(Self::Auto)
        } else if trimmed.eq_ignore_ascii_case("unicode") {
            Ok(Self::Unicode)
        } else if trimmed.eq_ignore_ascii_case("ascii") {
            Ok(Self::Ascii)
        } else {
            Err(ParseModeError::new(SETTING, s, EXPECTED))
        }
    }
}

/// A resolved glyph set: [`GlyphMode::Auto`] already decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Glyphs {
    /// Unicode box drawing, braille, arrows and marks.
    Unicode,
    /// Strict ASCII: every drawn symbol goes through
    /// [`sanitize_symbol`](crate::sanitize_symbol).
    Ascii,
}

impl Glyphs {
    /// Whether the UI must draw the ASCII set.
    pub const fn is_ascii(self) -> bool {
        matches!(self, Self::Ascii)
    }
}

/// Whether a POSIX locale string names a UTF-8 codeset: the part after `.` and
/// before any `@modifier`, case-insensitively `utf8` / `utf-8`. A locale with
/// no `.` is read whole as the codeset, so macOS's bare `UTF-8` counts and
/// `C`, `POSIX` and `en_US` do not.
fn codeset_is_utf8(locale: &str) -> bool {
    let codeset = locale.split_once('.').map_or(locale, |(_, rest)| rest);
    let codeset = codeset.split('@').next().unwrap_or(codeset);
    codeset.eq_ignore_ascii_case("utf8") || codeset.eq_ignore_ascii_case("utf-8")
}

#[cfg(test)]
mod tests;
