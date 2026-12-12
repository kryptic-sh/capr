//! The error for a mode spelling that is not one of the valid ones.

use std::fmt;

/// A configured mode that is not one of its valid spellings, returned by
/// [`GlyphMode`](crate::GlyphMode)'s and [`ColorMode`](crate::ColorMode)'s
/// [`FromStr`](std::str::FromStr).
///
/// The message names the setting and the rejected value and lists the valid
/// ones, so an app can show it to the user as it is:
///
/// ```
/// let err = "fancy".parse::<capr::GlyphMode>().unwrap_err();
/// assert_eq!(
///     err.to_string(),
///     r#"invalid glyph mode "fancy": expected auto, unicode or ascii"#
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseModeError {
    setting: &'static str,
    value: String,
    expected: &'static str,
}

impl ParseModeError {
    /// `value` rejected for `setting` (`"glyph mode"`), with `expected` the
    /// list of valid spellings as the message shows it
    /// (`"auto, unicode or ascii"`).
    pub(crate) fn new(setting: &'static str, value: &str, expected: &'static str) -> Self {
        Self {
            setting,
            value: value.to_owned(),
            expected,
        }
    }

    /// The setting the value was for, as the message names it
    /// (`"glyph mode"`).
    pub fn setting(&self) -> &'static str {
        self.setting
    }

    /// The value as it was given, untrimmed.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The valid spellings, as the message lists them.
    pub fn expected(&self) -> &'static str {
        self.expected
    }
}

impl fmt::Display for ParseModeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid {} {:?}: expected {}",
            self.setting, self.value, self.expected
        )
    }
}

impl std::error::Error for ParseModeError {}
