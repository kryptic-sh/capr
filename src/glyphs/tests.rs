use std::collections::HashMap;
use std::ffi::OsString;

use super::*;

/// A pure environment built from `(name, value)` pairs; a name absent from the
/// list is unset.
fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    let map: HashMap<&str, &str> = pairs.iter().copied().collect();
    move |key| map.get(key).map(|value| OsString::from(*value))
}

fn auto(pairs: &[(&str, &str)]) -> Glyphs {
    GlyphMode::Auto.resolve_with(env(pairs))
}

#[test]
fn explicit_modes_ignore_the_environment() {
    let hostile = [("TERM", "dumb"), ("LC_ALL", "C"), ("LANG", "POSIX")];
    assert_eq!(
        GlyphMode::Unicode.resolve_with(env(&hostile)),
        Glyphs::Unicode,
        "an explicit unicode must survive a dumb, C-locale terminal"
    );
    assert_eq!(
        GlyphMode::Unicode.resolve_with(env(&[("TERM", "linux")])),
        Glyphs::Unicode,
        "an explicit unicode must survive the Linux console"
    );
    let utf8 = [("TERM", "xterm-256color"), ("LC_ALL", "en_US.UTF-8")];
    assert_eq!(
        GlyphMode::Ascii.resolve_with(env(&utf8)),
        Glyphs::Ascii,
        "an explicit ascii must survive a UTF-8 terminal"
    );
    assert_eq!(GlyphMode::Ascii.resolve_with(env(&[])), Glyphs::Ascii);
}

#[test]
fn ascii_terms_win_over_a_utf8_locale() {
    for term in [
        "dumb",
        "DUMB",
        "linux",
        "Linux",
        "vt100",
        "vt220",
        "VT52",
        "vt100-am",
        "vt220-8bit",
        "VT102-NAM",
    ] {
        assert_eq!(
            auto(&[("TERM", term), ("LC_ALL", "en_US.UTF-8")]),
            Glyphs::Ascii,
            "TERM={term} is checked before the locale"
        );
        assert_eq!(auto(&[("TERM", term)]), Glyphs::Ascii, "TERM={term}");
    }
}

#[test]
fn only_vt_digits_and_an_optional_suffix_is_a_numbered_vt() {
    for term in [
        "vte",
        "vte-256color",
        "vt100-color",
        "VT220-Color",
        "vt100color",
        "vt100am",
        "vt",
        "vt-100",
        "vtx100",
        "xterm-vt220",
    ] {
        assert!(!term_is_numbered_vt(term), "{term} is not a numbered VT");
        assert_eq!(
            auto(&[("TERM", term), ("LANG", "en_US.UTF-8")]),
            Glyphs::Unicode,
            "TERM={term} is not caught by the TERM rule"
        );
    }
    for term in ["vt100", "VT220", "vt100-am", "vt220-8bit", "vt52-"] {
        assert!(term_is_numbered_vt(term), "{term} is a numbered VT");
    }
    assert!(!term_is_numbered_vt("v"));
    assert!(
        !term_is_numbered_vt("vé1"),
        "a non-ASCII TERM does not panic"
    );
}

#[test]
fn the_locale_codeset_decides() {
    for locale in [
        "en_US.UTF-8",
        "en_US.utf8",
        "C.UTF-8",
        "de_DE.utf-8@euro",
        "UTF-8",
        "utf8",
        "Utf-8",
    ] {
        assert_eq!(
            auto(&[("TERM", "xterm-256color"), ("LANG", locale)]),
            Glyphs::Unicode,
            "{locale} is a UTF-8 locale"
        );
    }
    for locale in [
        "en_US.ISO-8859-1",
        "C",
        "POSIX",
        "en_US",
        "C.ASCII",
        "de_DE@euro",
        "en_US.UTF-16",
        "UTF-16",
        "utf",
    ] {
        assert_eq!(
            auto(&[("TERM", "xterm-256color"), ("LANG", locale)]),
            Glyphs::Ascii,
            "{locale} has no UTF-8 codeset"
        );
    }
}

#[test]
fn a_bare_utf8_lc_ctype_is_unicode() {
    assert_eq!(
        auto(&[("TERM", "xterm-256color"), ("LC_CTYPE", "UTF-8")]),
        Glyphs::Unicode,
        "macOS's LC_CTYPE, forwarded over ssh"
    );
}

#[test]
fn lc_all_then_lc_ctype_then_lang() {
    assert_eq!(
        auto(&[
            ("LC_ALL", "C"),
            ("LC_CTYPE", "en_US.UTF-8"),
            ("LANG", "en_US.UTF-8"),
        ]),
        Glyphs::Ascii,
        "LC_ALL wins over a UTF-8 LC_CTYPE and LANG"
    );
    assert_eq!(
        auto(&[("LC_ALL", "en_US.UTF-8"), ("LC_CTYPE", "C"), ("LANG", "C")]),
        Glyphs::Unicode,
        "LC_ALL wins the other way round too"
    );
    assert_eq!(
        auto(&[("LC_CTYPE", "C"), ("LANG", "en_US.UTF-8")]),
        Glyphs::Ascii,
        "without LC_ALL, LC_CTYPE outranks LANG"
    );
    assert_eq!(
        auto(&[("LC_CTYPE", "C.UTF-8"), ("LANG", "C")]),
        Glyphs::Unicode
    );
}

#[test]
fn empty_values_count_as_unset() {
    assert_eq!(
        auto(&[("LC_ALL", ""), ("LC_CTYPE", ""), ("LANG", "en_US.UTF-8")]),
        Glyphs::Unicode,
        "an empty LC_ALL or LC_CTYPE must not shadow a UTF-8 LANG"
    );
    assert_eq!(
        auto(&[("LC_ALL", "")]),
        Glyphs::Unicode,
        "an empty LC_ALL alone is no locale at all"
    );
    // An empty TERM cannot be told apart from an unset one: neither equals
    // `dumb`, `linux` or a numbered VT, so there is no case to test.
}

#[cfg(unix)]
#[test]
fn non_utf8_values_count_as_unset() {
    use std::os::unix::ffi::OsStringExt;

    // A lossy read gives "\u{fffd}.C", whose codeset is not UTF-8, so only
    // skipping LC_ALL lets the UTF-8 LANG decide.
    let bad_locale = OsString::from_vec(vec![0xff, b'.', b'C']);
    let env = |key: &str| match key {
        "LC_ALL" => Some(bad_locale.clone()),
        "LANG" => Some(OsString::from("en_US.UTF-8")),
        _ => None,
    };
    assert_eq!(
        GlyphMode::Auto.resolve_with(env),
        Glyphs::Unicode,
        "a non-UTF-8 LC_ALL is skipped, so LANG decides"
    );

    // No non-UTF-8 TERM can discriminate a skip from `to_string_lossy`: a
    // replacement character never equals `dumb`, `linux` or a numbered VT.
    // This one catches a read that drops the invalid byte instead.
    let bad_term = OsString::from_vec(b"lin\xffux".to_vec());
    let env = |key: &str| match key {
        "TERM" => Some(bad_term.clone()),
        "LANG" => Some(OsString::from("en_US.UTF-8")),
        _ => None,
    };
    assert_eq!(
        GlyphMode::Auto.resolve_with(env),
        Glyphs::Unicode,
        "a non-UTF-8 TERM is skipped, not read as linux"
    );
}

#[test]
fn no_locale_is_unicode() {
    assert_eq!(auto(&[]), Glyphs::Unicode, "nothing set: the Windows case");
    assert_eq!(auto(&[("TERM", "xterm-256color")]), Glyphs::Unicode);
    assert_eq!(auto(&[("TERM", "xterm-kitty")]), Glyphs::Unicode);
}

#[test]
fn mode_spellings_parse_trimmed_and_case_insensitive() {
    for (s, mode) in [
        ("auto", GlyphMode::Auto),
        ("unicode", GlyphMode::Unicode),
        ("ascii", GlyphMode::Ascii),
        (" ASCII ", GlyphMode::Ascii),
        ("Unicode\n", GlyphMode::Unicode),
        ("\tAuto", GlyphMode::Auto),
    ] {
        assert_eq!(s.parse::<GlyphMode>(), Ok(mode), "{s:?}");
    }
    assert_eq!(GlyphMode::default(), GlyphMode::Auto);
}

#[test]
fn anything_else_is_an_error_naming_the_value_and_the_valid_ones() {
    for s in ["", "  ", "utf8", "asci", "none", "auto unicode"] {
        let err = s.parse::<GlyphMode>().unwrap_err();
        assert_eq!(err.setting(), "glyph mode");
        assert_eq!(err.value(), s);
        assert_eq!(err.expected(), "auto, unicode or ascii");
        assert_eq!(
            err.to_string(),
            format!("invalid glyph mode {s:?}: expected auto, unicode or ascii")
        );
    }
    let err: Box<dyn std::error::Error> = Box::new("fancy".parse::<GlyphMode>().unwrap_err());
    assert_eq!(
        err.to_string(),
        r#"invalid glyph mode "fancy": expected auto, unicode or ascii"#
    );
}

#[test]
fn is_ascii_names_the_ascii_set() {
    assert!(Glyphs::Ascii.is_ascii());
    assert!(!Glyphs::Unicode.is_ascii());
}
