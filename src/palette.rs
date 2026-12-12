//! The xterm palette maths: nearest-colour quantisers and the RGB of every
//! palette index.

/// The six steps of each channel of the xterm 6x6x6 colour cube.
const CUBE_STEPS: [u8; 6] = [0x00, 0x5f, 0x87, 0xaf, 0xd7, 0xff];

/// xterm's default RGB for the base 16 colours, in index order.
const BASE16: [(u8, u8, u8); 16] = [
    (0x00, 0x00, 0x00),
    (0xcd, 0x00, 0x00),
    (0x00, 0xcd, 0x00),
    (0xcd, 0xcd, 0x00),
    (0x00, 0x00, 0xee),
    (0xcd, 0x00, 0xcd),
    (0x00, 0xcd, 0xcd),
    (0xe5, 0xe5, 0xe5),
    (0x7f, 0x7f, 0x7f),
    (0xff, 0x00, 0x00),
    (0x00, 0xff, 0x00),
    (0xff, 0xff, 0x00),
    (0x5c, 0x5c, 0xff),
    (0xff, 0x00, 0xff),
    (0x00, 0xff, 0xff),
    (0xff, 0xff, 0xff),
];

/// The RGB xterm assigns to palette `index`: `0..=15` are xterm's default base
/// 16, `16..=231` the 6x6x6 colour cube and `232..=255` the 24-step grey ramp.
///
/// The base 16 are xterm's defaults. A terminal's theme usually paints them
/// differently, and a terminal can even be asked to change them, so their RGB
/// here is a convention, not what the screen shows. The cube and the ramp are
/// fixed by xterm and terminals follow them.
pub fn xterm_rgb(index: u8) -> (u8, u8, u8) {
    match index {
        0..=15 => BASE16[usize::from(index)],
        16..=231 => {
            let n = usize::from(index - 16);
            (
                CUBE_STEPS[n / 36],
                CUBE_STEPS[(n / 6) % 6],
                CUBE_STEPS[n % 6],
            )
        }
        232..=255 => {
            let grey = 8 + 10 * (index - 232);
            (grey, grey, grey)
        }
    }
}

/// The xterm-256 colour nearest `(r, g, b)`: tmux's `colour_find_rgb`
/// (colour.c), which picks the closer of the nearest 6x6x6 cube colour and
/// the nearest of the 24 greys. It only ever returns `16..=255`; the base 16
/// are never chosen, because a terminal's theme may paint them anything.
pub fn nearest_256(r: u8, g: u8, b: u8) -> u8 {
    let q2c = CUBE_STEPS.map(i32::from);
    let to_6cube = |v: i32| match v {
        ..48 => 0,
        48..114 => 1,
        _ => (v - 35) / 40,
    };
    let dist = |(r1, g1, b1): (i32, i32, i32), (r2, g2, b2): (i32, i32, i32)| {
        (r1 - r2).pow(2) + (g1 - g2).pow(2) + (b1 - b2).pow(2)
    };
    let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
    let (qr, qg, qb) = (to_6cube(r), to_6cube(g), to_6cube(b));
    let cube = (q2c[qr as usize], q2c[qg as usize], q2c[qb as usize]);
    let cube_idx = 16 + 36 * qr + 6 * qg + qb;
    if cube == (r, g, b) {
        return cube_idx as u8;
    }
    let avg = (r + g + b) / 3;
    let grey_idx = if avg > 238 { 23 } else { (avg - 3) / 10 };
    let grey = 8 + 10 * grey_idx;
    let idx = if dist((grey, grey, grey), (r, g, b)) < dist(cube, (r, g, b)) {
        232 + grey_idx
    } else {
        cube_idx
    };
    idx as u8
}

/// The ANSI colour (`0..=15`) nearest xterm-256 colour `index`: tmux's
/// `colour_256to16` (colour.c), whose table this is. Total over `u8`; an index
/// already in `0..=15` is returned as it is.
///
/// An RGB colour's nearest base 16 is `nearest_16(nearest_256(r, g, b))`, the
/// route tmux takes.
pub fn nearest_16(index: u8) -> u8 {
    const TABLE: [u8; 256] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 4, 4, 4, 12, 12, 2, 6, 4, 4, 12,
        12, 2, 2, 6, 4, 12, 12, 2, 2, 2, 6, 12, 12, 10, 10, 10, 10, 14, 12, 10, 10, 10, 10, 10, 14,
        1, 5, 4, 4, 12, 12, 3, 8, 4, 4, 12, 12, 2, 2, 6, 4, 12, 12, 2, 2, 2, 6, 12, 12, 10, 10, 10,
        10, 14, 12, 10, 10, 10, 10, 10, 14, 1, 1, 5, 4, 12, 12, 1, 1, 5, 4, 12, 12, 3, 3, 8, 4, 12,
        12, 2, 2, 2, 6, 12, 12, 10, 10, 10, 10, 14, 12, 10, 10, 10, 10, 10, 14, 1, 1, 1, 5, 12, 12,
        1, 1, 1, 5, 12, 12, 1, 1, 1, 5, 12, 12, 3, 3, 3, 7, 12, 12, 10, 10, 10, 10, 14, 12, 10, 10,
        10, 10, 10, 14, 9, 9, 9, 9, 13, 12, 9, 9, 9, 9, 13, 12, 9, 9, 9, 9, 13, 12, 9, 9, 9, 9, 13,
        12, 11, 11, 11, 11, 7, 12, 10, 10, 10, 10, 10, 14, 9, 9, 9, 9, 9, 13, 9, 9, 9, 9, 9, 13, 9,
        9, 9, 9, 9, 13, 9, 9, 9, 9, 9, 13, 9, 9, 9, 9, 9, 13, 11, 11, 11, 11, 11, 15, 0, 0, 0, 0,
        0, 0, 8, 8, 8, 8, 8, 8, 7, 7, 7, 7, 7, 7, 15, 15, 15, 15, 15, 15,
    ];
    TABLE[usize::from(index)]
}

#[cfg(test)]
mod tests;
