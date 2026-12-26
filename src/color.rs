//! The colour depth a terminal can take: the configured [`ColorMode`] and the
//! resolved [`ColorDepth`].

use std::ffi::OsString;
use std::str::FromStr;

use crate::ParseModeError;
use crate::env::{
    env_nonempty,
    term_is_numbered_vt,
};

/// The setting a [`ColorMode`] is, as [`ParseModeError`] names it.
const SETTING: &str = "color mode";

/// The valid [`ColorMode`] spellings, as [`ParseModeError`] lists them.
const EXPECTED: &str = "auto, always, 256, 16 or never";

/// `TERM` substrings (lower case) of terminals that take truecolour.
const TRUECOLOR_TERMS: [&str; 8] = [
    "-direct",
    "truecolor",
    "24bit",
    "kitty",
    "alacritty",
    "wezterm",
    "ghostty",
    "foot",
];

/// `TERM_PROGRAM` values of terminals that take truecolour, matched exactly.
const TRUECOLOR_PROGRAMS: [&str; 4] = ["iTerm.app", "WezTerm", "ghostty", "vscode"];

/// Configured colour policy: `auto` (detect), or a forced depth.
///
/// Parsed from a config value, environment variable or flag with
/// [`FromStr`]: `auto`, `always` (truecolour), `256`, `16` or `never`, trimmed
/// and case-insensitive. Anything else is a [`ParseModeError`], never a silent
/// `auto`.
///
/// # Auto rules (first match wins)
///
/// 1. `NO_COLOR` set and non-empty → [`ColorDepth::None`]. The value is not
///    read, so one that is not UTF-8 still counts as set.
/// 2. `TERM` (case-insensitively) is `dumb`, or a numbered DEC VT (`vt` and
///    digits, optionally `-` and a suffix: `vt100`, `vt220-8bit`; never a name
///    containing `color`) → [`ColorDepth::None`].
/// 3. Truecolour is advertised → [`ColorDepth::TrueColor`], by any of:
///    - `COLORTERM` is `truecolor` or `24bit`, case-insensitively;
///    - `WT_SESSION` is non-empty;
///    - `TERM` contains `-direct`, `truecolor` or `24bit`, case-insensitively;
///    - `TERM` contains `kitty`, `alacritty`, `wezterm`, `ghostty` or `foot`,
///      case-insensitively;
///    - `TERM_PROGRAM` is exactly `iTerm.app`, `WezTerm`, `ghostty` or
///      `vscode`.
/// 4. `TERM` is `linux`, case-insensitively → [`ColorDepth::Ansi16`].
/// 5. `TERM` contains `256col`, or is unset or empty → [`ColorDepth::Ansi256`].
///    An unset `TERM` is how Windows consoles arrive, and they take 256
///    colours.
/// 6. Anything else → [`ColorDepth::Ansi16`].
///
/// An explicit mode ignores the environment, `NO_COLOR` included: a user who
/// asked for colour gets colour. An empty value, or one that is not UTF-8
/// (`NO_COLOR` aside, which is not read), counts as unset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ColorMode {
    /// Detect from the environment, by the [auto rules](Self).
    #[default]
    Auto,
    /// Truecolour, whatever the environment says.
    Always,
    /// The 256-colour palette, whatever the environment says.
    Ansi256,
    /// The 16 ANSI colours, whatever the environment says.
    Ansi16,
    /// No colour, whatever the environment says.
    Never,
}

impl ColorMode {
    /// The colour depth to draw with, read from the live process environment.
    pub fn resolve(self) -> ColorDepth {
        self.resolve_with(|key| std::env::var_os(key))
    }

    /// [`Self::resolve`]'s decision over `env` in place of the process
    /// environment: `env(name)` is the variable's value, `None` when unset.
    pub fn resolve_with(self, env: impl Fn(&str) -> Option<OsString>) -> ColorDepth {
        match self {
            Self::Always => ColorDepth::TrueColor,
            Self::Ansi256 => ColorDepth::Ansi256,
            Self::Ansi16 => ColorDepth::Ansi16,
            Self::Never => ColorDepth::None,
            Self::Auto => auto_depth(&env),
        }
    }
}

/// The [auto rules](ColorMode) over `env`.
fn auto_depth(env: &dyn Fn(&str) -> Option<OsString>) -> ColorDepth {
    // Raw, so that a value that is not UTF-8 counts as set.
    if env("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return ColorDepth::None;
    }
    let term = env_nonempty(env, "TERM");
    if term
        .as_deref()
        .is_some_and(|term| term.eq_ignore_ascii_case("dumb") || term_is_numbered_vt(term))
    {
        return ColorDepth::None;
    }
    let lower_term = term.as_deref().map(str::to_ascii_lowercase);
    let advertises_truecolor = env_nonempty(env, "COLORTERM")
        .is_some_and(|v| v.eq_ignore_ascii_case("truecolor") || v.eq_ignore_ascii_case("24bit"))
        || env_nonempty(env, "WT_SESSION").is_some()
        || lower_term
            .as_deref()
            .is_some_and(|term| TRUECOLOR_TERMS.iter().any(|hint| term.contains(hint)))
        || env_nonempty(env, "TERM_PROGRAM")
            .is_some_and(|program| TRUECOLOR_PROGRAMS.contains(&program.as_str()));
    if advertises_truecolor {
        return ColorDepth::TrueColor;
    }
    match lower_term.as_deref() {
        Some("linux") => ColorDepth::Ansi16,
        Some(term) if term.contains("256col") => ColorDepth::Ansi256,
        Some(_) => ColorDepth::Ansi16,
        None => ColorDepth::Ansi256,
    }
}

impl FromStr for ColorMode {
    type Err = ParseModeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        [
            ("auto", Self::Auto),
            ("always", Self::Always),
            ("256", Self::Ansi256),
            ("16", Self::Ansi16),
            ("never", Self::Never),
        ]
        .into_iter()
        .find(|(spelling, _)| trimmed.eq_ignore_ascii_case(spelling))
        .map(|(_, mode)| mode)
        .ok_or_else(|| ParseModeError::new(SETTING, s, EXPECTED))
    }
}

/// A resolved colour depth: [`ColorMode::Auto`] already decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorDepth {
    /// 24-bit RGB.
    TrueColor,
    /// The xterm 256-colour palette.
    Ansi256,
    /// The 16 ANSI colours.
    Ansi16,
    /// No colour at all.
    None,
}

#[cfg(test)]
mod tests;
