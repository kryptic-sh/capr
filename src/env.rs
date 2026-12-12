//! Reading the injected environment the detection rules run over.

use std::ffi::OsString;

/// A non-empty, UTF-8 environment value, or `None`. A variable set to the empty
/// string is treated as unset, as locale semantics require, and so is one that
/// is not UTF-8: no rule here matches a value it cannot read.
pub fn env_nonempty(env: &dyn Fn(&str) -> Option<OsString>, key: &str) -> Option<String> {
    env(key)
        .and_then(|value| value.into_string().ok())
        .filter(|value| !value.is_empty())
}

/// Whether `term` names a DEC VT terminal by number, case-insensitively: `vt`,
/// one or more ASCII digits, then either nothing or `-` and any suffix
/// (`vt100`, `vt220`, `vt100-am`, `vt220-8bit`). A name containing `color`
/// (`vt100-color`) says the terminal has colour, so it is not one; nor are
/// `vte` (GNOME's library, whose terminals are modern), `xterm-vt220`, a bare
/// `vt` or `vt-100`.
pub fn term_is_numbered_vt(term: &str) -> bool {
    let term = term.to_ascii_lowercase();
    let Some(rest) = term.strip_prefix("vt") else {
        return false;
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let suffix = &rest[digits..];
    digits > 0 && (suffix.is_empty() || suffix.starts_with('-')) && !term.contains("color")
}
