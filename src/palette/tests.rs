use super::*;

#[test]
fn nearest_256_matches_tmux() {
    // Cube corners and exact cube colours map to themselves.
    assert_eq!(nearest_256(0, 0, 0), 16);
    assert_eq!(nearest_256(255, 255, 255), 231);
    assert_eq!(nearest_256(255, 0, 0), 196);
    assert_eq!(nearest_256(0x5f, 0x87, 0xaf), 67);
    // Mid grey is nearer a grey ramp entry than any cube colour.
    assert_eq!(nearest_256(128, 128, 128), 244);
    assert_eq!(nearest_256(8, 8, 8), 232);
    // Near black stays on the cube.
    assert_eq!(nearest_256(1, 2, 3), 16);
    // Tokyo Night's blue, #7aa2f7.
    assert_eq!(nearest_256(0x7a, 0xa2, 0xf7), 111);
    // Just inside the cube's top step, where the grey ramp is almost as near:
    // the cube's 0xff decides these, and 252 is a grey.
    assert_eq!(nearest_256(193, 195, 235), 252);
    assert_eq!(nearest_256(235, 193, 195), 252);
    assert_eq!(nearest_256(194, 194, 235), 252);
}

#[test]
fn nearest_256_switches_cube_step_at_tmuxs_thresholds() {
    // With green full and blue off, the grey ramp is never nearer. 47 and 48
    // straddle the first threshold; the `48..114` arm ends at 113, and from 114
    // the step is `(red - 35) / 40`, so 114 is still 1 and 115, 155, 195 and
    // 235 are where it reaches 2, 3, 4 and 5.
    for (red, step) in [
        (47, 0),
        (48, 1),
        (114, 1),
        (115, 2),
        (154, 2),
        (155, 3),
        (194, 3),
        (195, 4),
        (234, 4),
        (235, 5),
    ] {
        assert_eq!(nearest_256(red, 255, 0), 16 + 36 * step + 30, "red {red}");
    }
}

#[test]
fn nearest_256_round_trips_every_cube_and_ramp_index() {
    for index in 16..=255u8 {
        let (r, g, b) = xterm_rgb(index);
        assert_eq!(
            nearest_256(r, g, b),
            index,
            "index {index} is ({r}, {g}, {b})"
        );
    }
}

#[test]
fn nearest_256_never_picks_a_base_colour() {
    // Pure primaries are exact base-16 matches and still map into the cube.
    assert_eq!(nearest_256(0xff, 0x00, 0x00), 196);
    assert!((0..=255u8).all(|v| nearest_256(v, v, v) >= 16));
    assert!((0..=255u8).all(|v| nearest_256(v, 255 - v, v / 2) >= 16));
}

#[test]
fn sixteen_colours_send_the_nearest_ansi_colour() {
    // Pure red, blue, green, yellow and white.
    for (index, want) in [(196, 9), (21, 12), (46, 10), (226, 11), (231, 15)] {
        assert_eq!(nearest_16(index), want, "colour {index}");
    }
    assert_eq!((nearest_16(232), nearest_16(255)), (0, 15));
    assert!((0..16).all(|index| nearest_16(index) == index));
    assert!((0..=255u8).all(|index| nearest_16(index) < 16));
}

#[test]
fn an_rgb_colour_reaches_the_base_16_through_the_256() {
    assert_eq!(nearest_16(nearest_256(255, 0, 0)), 9);
    assert_eq!(nearest_16(nearest_256(0, 0, 255)), 12);
    assert_eq!(nearest_16(nearest_256(0, 0, 0)), 0);
    assert_eq!(nearest_16(nearest_256(255, 255, 255)), 15);
}

#[test]
fn xterm_rgb_gives_the_base_16_defaults() {
    // xterm's own defaults (red3, green3, yellow3, blue2, gray90, gray50 and
    // the bright blue 5c5cff), not the VGA palette.
    let want: [u32; 16] = [
        0x000000, 0xcd0000, 0x00cd00, 0xcdcd00, 0x0000ee, 0xcd00cd, 0x00cdcd, 0xe5e5e5, 0x7f7f7f,
        0xff0000, 0x00ff00, 0xffff00, 0x5c5cff, 0xff00ff, 0x00ffff, 0xffffff,
    ];
    for (index, rgb) in want.into_iter().enumerate() {
        let (r, g, b) = xterm_rgb(index as u8);
        assert_eq!(
            u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b),
            rgb,
            "index {index}"
        );
    }
}

#[test]
fn xterm_rgb_gives_the_cube() {
    assert_eq!(xterm_rgb(16), (0x00, 0x00, 0x00));
    assert_eq!(xterm_rgb(21), (0x00, 0x00, 0xff));
    assert_eq!(xterm_rgb(46), (0x00, 0xff, 0x00));
    assert_eq!(xterm_rgb(67), (0x5f, 0x87, 0xaf));
    assert_eq!(xterm_rgb(196), (0xff, 0x00, 0x00));
    assert_eq!(xterm_rgb(231), (0xff, 0xff, 0xff));
}

#[test]
fn xterm_rgb_gives_the_grey_ramp() {
    assert_eq!(xterm_rgb(232), (8, 8, 8));
    assert_eq!(xterm_rgb(244), (128, 128, 128));
    assert_eq!(xterm_rgb(255), (238, 238, 238));
}

#[test]
fn the_grey_ramp_steps_by_ten() {
    for index in 232..255u8 {
        let (grey, _, _) = xterm_rgb(index);
        assert_eq!(xterm_rgb(index + 1).0, grey + 10, "index {index}");
    }
}
