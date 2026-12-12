use std::collections::HashMap;
use std::ffi::OsString;

use super::*;

/// A pure environment built from `(name, value)` pairs; a name absent from the
/// list is unset.
fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    let map: HashMap<&str, &str> = pairs.iter().copied().collect();
    move |key| map.get(key).map(|value| OsString::from(*value))
}

fn auto(pairs: &[(&str, &str)]) -> ColorDepth {
    ColorMode::Auto.resolve_with(env(pairs))
}

#[test]
fn explicit_modes_ignore_the_environment() {
    let hostile = [("NO_COLOR", "1"), ("TERM", "dumb")];
    assert_eq!(
        ColorMode::Always.resolve_with(env(&hostile)),
        ColorDepth::TrueColor,
        "an explicit always overrides NO_COLOR and a dumb terminal"
    );
    assert_eq!(
        ColorMode::Ansi256.resolve_with(env(&hostile)),
        ColorDepth::Ansi256
    );
    assert_eq!(
        ColorMode::Ansi16.resolve_with(env(&hostile)),
        ColorDepth::Ansi16
    );
    assert_eq!(ColorMode::Never.resolve_with(env(&[])), ColorDepth::None);
    assert_eq!(
        ColorMode::Never.resolve_with(env(&[("COLORTERM", "truecolor")])),
        ColorDepth::None,
        "an explicit never overrides a truecolour advertisement"
    );
}

#[cfg(unix)]
#[test]
fn explicit_modes_beat_a_non_utf8_no_color() {
    use std::os::unix::ffi::OsStringExt;
    let hostile = |key: &str| (key == "NO_COLOR").then(|| OsString::from_vec(vec![0xff, 0xfe]));
    assert_eq!(
        ColorMode::Always.resolve_with(hostile),
        ColorDepth::TrueColor
    );
}

#[test]
fn no_color_wins_over_every_hint() {
    let mut pairs = vec![
        ("COLORTERM", "truecolor"),
        ("TERM", "xterm-256color"),
        ("WT_SESSION", "guid"),
        ("TERM_PROGRAM", "vscode"),
    ];
    assert_eq!(auto(&pairs), ColorDepth::TrueColor);
    pairs.push(("NO_COLOR", "1"));
    assert_eq!(
        auto(&pairs),
        ColorDepth::None,
        "NO_COLOR beats a truecolour advertisement"
    );
    pairs.pop();
    pairs.push(("NO_COLOR", ""));
    assert_eq!(
        auto(&pairs),
        ColorDepth::TrueColor,
        "an empty NO_COLOR means nothing (no-color.org)"
    );
    assert_eq!(
        auto(&[("NO_COLOR", "0")]),
        ColorDepth::None,
        "any non-empty value counts, `0` too"
    );
}

#[cfg(unix)]
#[test]
fn a_non_utf8_no_color_counts_as_set() {
    use std::os::unix::ffi::OsStringExt;
    let non_utf8 = |key: &str| match key {
        "NO_COLOR" => Some(OsString::from_vec(vec![0xff, 0xfe])),
        "COLORTERM" => Some(OsString::from("truecolor")),
        _ => None,
    };
    assert_eq!(ColorMode::Auto.resolve_with(non_utf8), ColorDepth::None);
}

#[cfg(unix)]
#[test]
fn a_non_utf8_term_counts_as_unset() {
    use std::os::unix::ffi::OsStringExt;
    let bad = || OsString::from_vec(vec![0xff, 0xfe]);
    let bad_term = |key: &str| (key == "TERM").then(bad);
    assert_eq!(ColorMode::Auto.resolve_with(bad_term), ColorDepth::Ansi256);
}

#[test]
fn dumb_and_numbered_vt_terms_have_no_colour() {
    for term in [
        "dumb",
        "DUMB",
        "vt100",
        "vt220",
        "VT52",
        "vt100-am",
        "vt220-8bit",
    ] {
        assert_eq!(auto(&[("TERM", term)]), ColorDepth::None, "TERM={term}");
        assert_eq!(
            auto(&[
                ("TERM", term),
                ("WT_SESSION", "guid"),
                ("COLORTERM", "truecolor")
            ]),
            ColorDepth::None,
            "TERM={term} is checked before truecolour hints"
        );
    }
    assert_eq!(
        auto(&[("TERM", "vt100-color")]),
        ColorDepth::Ansi16,
        "a name that says color is not a monochrome VT"
    );
}

#[test]
fn truecolor_is_detected_from_every_advertisement() {
    for pairs in [
        vec![("COLORTERM", "truecolor")],
        vec![("COLORTERM", "TrueColor")],
        vec![("COLORTERM", "24bit")],
        vec![("COLORTERM", "24BIT")],
        vec![("WT_SESSION", "some-guid")],
        vec![("TERM", "xterm-truecolor")],
        vec![("TERM", "xterm-24bit")],
        vec![("TERM", "xterm-direct")],
        vec![("TERM", "XTERM-DIRECT")],
        vec![("TERM", "xterm-kitty")],
        vec![("TERM", "alacritty")],
        vec![("TERM", "Alacritty-direct")],
        vec![("TERM", "wezterm")],
        vec![("TERM", "xterm-ghostty")],
        vec![("TERM", "foot")],
        vec![("TERM", "foot-extra")],
        vec![("TERM", "xterm-kitty-256color")],
        vec![("TERM_PROGRAM", "iTerm.app")],
        vec![("TERM_PROGRAM", "WezTerm")],
        vec![("TERM_PROGRAM", "ghostty")],
        vec![("TERM_PROGRAM", "vscode")],
        vec![("TERM", "xterm"), ("TERM_PROGRAM", "vscode")],
    ] {
        assert_eq!(
            auto(&pairs),
            ColorDepth::TrueColor,
            "{pairs:?} advertises truecolour"
        );
    }
}

#[test]
fn near_misses_are_not_truecolor_advertisements() {
    // COLORTERM is a hint only in its two truecolour spellings.
    assert_eq!(
        auto(&[("COLORTERM", "256"), ("TERM", "xterm-256color")]),
        ColorDepth::Ansi256
    );
    assert_eq!(
        auto(&[("COLORTERM", "yes"), ("TERM", "xterm")]),
        ColorDepth::Ansi16
    );
    assert_eq!(
        auto(&[("WT_SESSION", ""), ("TERM", "xterm")]),
        ColorDepth::Ansi16,
        "an empty WT_SESSION is ignored"
    );
    // TERM_PROGRAM is an exact, case-sensitive match.
    for program in [
        "iterm.app",
        "iTerm",
        "wezterm",
        "Ghostty",
        "VSCode",
        "vscode2",
    ] {
        assert_eq!(
            auto(&[("TERM_PROGRAM", program), ("TERM", "xterm")]),
            ColorDepth::Ansi16,
            "TERM_PROGRAM={program}"
        );
    }
    // None of the common terminals' names holds a hint by accident.
    for term in [
        "xterm",
        "xterm-256color",
        "screen",
        "screen-256color",
        "tmux",
        "tmux-256color",
        "rxvt-unicode-256color",
        "st-256color",
        "linux",
        "vte-256color",
    ] {
        assert_ne!(
            auto(&[("TERM", term)]),
            ColorDepth::TrueColor,
            "TERM={term}"
        );
    }
}

#[test]
fn the_linux_console_has_16_colours() {
    assert_eq!(auto(&[("TERM", "linux")]), ColorDepth::Ansi16);
    assert_eq!(auto(&[("TERM", "Linux")]), ColorDepth::Ansi16);
    assert_eq!(
        auto(&[("TERM", "linux"), ("COLORTERM", "256")]),
        ColorDepth::Ansi16,
        "only a truecolour hint outranks TERM=linux"
    );
    assert_eq!(
        auto(&[("TERM", "linux"), ("COLORTERM", "truecolor")]),
        ColorDepth::TrueColor,
        "an explicit truecolour advertisement outranks TERM=linux"
    );
}

#[test]
fn ansi256_and_ansi16_fall_out_of_term() {
    assert_eq!(auto(&[("TERM", "xterm-256color")]), ColorDepth::Ansi256);
    assert_eq!(auto(&[("TERM", "screen-256color")]), ColorDepth::Ansi256);
    assert_eq!(auto(&[("TERM", "XTERM-256COLOR")]), ColorDepth::Ansi256);
    assert_eq!(auto(&[("TERM", "xterm")]), ColorDepth::Ansi16);
    assert_eq!(auto(&[("TERM", "linux-16color")]), ColorDepth::Ansi16);
    // Settled with tmxr: Windows conhost sends no TERM and takes 256 colours,
    // so an unset or empty TERM is 256, not the base 16 hrdr assumed.
    assert_eq!(auto(&[]), ColorDepth::Ansi256);
    assert_eq!(auto(&[("TERM", "")]), ColorDepth::Ansi256);
}

#[test]
fn modes_parse_trimmed_and_case_insensitively() {
    for (spelling, mode) in [
        ("auto", ColorMode::Auto),
        ("always", ColorMode::Always),
        ("256", ColorMode::Ansi256),
        ("16", ColorMode::Ansi16),
        ("never", ColorMode::Never),
        (" ALWAYS ", ColorMode::Always),
        ("Never\n", ColorMode::Never),
    ] {
        assert_eq!(spelling.parse::<ColorMode>(), Ok(mode), "{spelling:?}");
    }
    assert_eq!(ColorMode::default(), ColorMode::Auto);
}

#[test]
fn an_unknown_mode_is_an_error_that_lists_the_valid_ones() {
    for spelling in ["truecolor", "", "8", "on"] {
        let err = spelling.parse::<ColorMode>().unwrap_err();
        assert_eq!(err.setting(), "color mode");
        assert_eq!(err.value(), spelling);
        assert_eq!(err.expected(), "auto, always, 256, 16 or never");
    }
    assert_eq!(
        "truecolor".parse::<ColorMode>().unwrap_err().to_string(),
        r#"invalid color mode "truecolor": expected auto, always, 256, 16 or never"#
    );
}
