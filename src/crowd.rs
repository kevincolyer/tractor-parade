// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The spectators. Those along the bottom stand with their backs to us; those
//! across the road, by the houses, face us.

use crate::palette::{self, PAINT};
use crate::video::{Frame, HEIGHT, Rgb, rgb};

const HAIR: [Rgb; 4] = [rgb(70, 44, 30), rgb(30, 24, 28), rgb(170, 130, 70), rgb(150, 140, 140)];

const SKIN: [Rgb; 3] = [rgb(214, 160, 128), rgb(176, 122, 92), rgb(128, 86, 66)];

/// A spectator on our side, seen from behind, whose head starts at `(x, y)`. `h` decides how they look, and
/// `shade` dims those further from the road's lights.
pub fn spectator(f: &mut Frame, x: i32, y: i32, h: u32, ticks: u64, shade: f32) {
    let clock = ticks + u64::from(h % 97);
    let jump = i32::from(clock % (36 + u64::from(h % 20)) < 9) * 2;
    let y = y - jump;
    let coat = palette::scale(PAINT[h as usize % 5].bottom, 0.5 * shade);
    let hat = palette::scale(PAINT[(h >> 3) as usize % 5].top, shade);
    let skin = palette::scale(SKIN[(h >> 6) as usize % 3], shade);
    let hair = palette::scale(HAIR[(h >> 18) as usize % 4], shade);
    // The back of a head with ears and hair, bobble hat, scarf and coat.
    f.rect(x + 3, y + 2, 7, 6, hair);
    f.put(x + 2, y + 5, skin);
    f.put(x + 10, y + 5, skin);
    f.rect(x + 3, y, 7, 4, hat);
    f.rect(x + 6, y - 2, 2, 2, hat);
    // The nape of the neck.
    f.rect(x + 5, y + 7, 3, 1, skin);
    f.rect(x + 3, y + 8, 7, 2, palette::scale(PAINT[(h >> 9) as usize % 5].top, shade));
    f.rect(x + 1, y + 10, 11, HEIGHT as i32 - y - 10, coat);
    f.rect(x + 1, y + 10, 11, 1, palette::lerp(coat, 0xFFFFFF, 0.2));
    // The tail of the scarf and the coat's back seam.
    f.rect(x + 7, y + 10, 2, 4, palette::scale(PAINT[(h >> 9) as usize % 5].top, shade * 0.8));
    f.rect(x + 6, y + 14, 1, HEIGHT as i32 - y - 14, palette::scale(coat, 0.6));
    match (h >> 12) % 6 {
        // Waving, sometimes with a glow stick.
        0 | 1 => {
            let swing = [0, 1, 2, 1][(clock / 7 % 4) as usize];
            f.rect(x + 11 + swing, y + 2, 2, 10, coat);
            f.rect(x + 11 + swing, y, 2, 2, skin);
            if h >> 16 & 1 == 1 {
                f.rect(x + 12 + swing, y - 5, 1, 5, PAINT[1].top);
                f.add(x + 11 + swing, y - 4, rgb(20, 70, 20));
                f.add(x + 13 + swing, y - 4, rgb(20, 70, 20));
            }
        }
        // Filming the parade: we see the screen over their shoulder.
        2 => {
            f.rect(x + 9, y + 6, 5, 4, rgb(20, 20, 28));
            f.rect(x + 10, y + 7, 3, 2, rgb(150, 200, 255));
            if clock % 190 < 3 {
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0)] {
                    f.add(x + 11 + dx, y + 5 + dy, rgb(200, 200, 220));
                }
            }
        }
        // A collector in hi-vis, rattling a bucket.
        3 => {
            f.rect(x + 1, y + 10, 11, 7, palette::scale(rgb(220, 255, 40), shade));
            f.rect(x + 1, y + 13, 11, 1, rgb(200, 200, 210));
            let rattle = i32::from(clock % 16 < 8);
            f.rect(x + 8 + rattle, y + 11, 7, 7, rgb(230, 200, 60));
            f.rect(x + 8 + rattle, y + 11, 7, 1, rgb(255, 240, 150));
        }
        _ => {}
    }
}

/// Space along the route for each person across the road.
const PLACE: i64 = 11;
/// Where their feet are.
const FEET: i32 = 156;

/// The crowd across the road, facing us, on the middle layer with the houses.
/// `offset` is how far the route of length `route` has scrolled.
pub fn far_side(f: &mut Frame, offset: i64, route: i64, ticks: u64) {
    let along = offset.rem_euclid(route);
    // A lap either side, so that people carry on across the join.
    for lap in [0, route] {
        for n in 0..route / PLACE {
            let x = n * PLACE + lap - along;
            if !(-PLACE..=crate::video::WIDTH as i64).contains(&x) {
                continue;
            }
            let h = (n as u32 + 1).wrapping_mul(0x9E37_79B9).rotate_left(11).wrapping_mul(0x85EB_CA6B);
            // Leave the odd gap.
            if h % 9 != 0 {
                facing(f, x as i32 + (h >> 4) as i32 % 3, h, ticks);
            }
        }
    }
}

/// A small figure seen from the front.
fn facing(f: &mut Frame, x: i32, h: u32, ticks: u64) {
    let clock = ticks + u64::from(h % 89);
    let jump = i32::from(clock % (44 + u64::from(h >> 8) % 30) < 8);
    let child = h % 5 == 0;
    let y = FEET - if child { 13 } else { 18 - (h >> 12) as i32 % 3 } - jump;
    let coat = palette::scale(PAINT[(h >> 3) as usize % 5].bottom, 0.65);
    let hat = palette::scale(PAINT[(h >> 6) as usize % 5].top, 0.75);
    let skin = palette::scale(SKIN[(h >> 9) as usize % 3], 0.85);
    let dark = rgb(24, 18, 28);
    f.mid_rect(x + 2, y, 5, 2, hat);
    f.mid_rect(x + 4, y - 1, 1, 1, hat);
    f.mid_rect(x + 2, y + 2, 5, 4, skin);
    f.mid_rect(x + 3, y + 3, 1, 1, dark);
    f.mid_rect(x + 5, y + 3, 1, 1, dark);
    // Cheering mouths open now and then.
    if clock % 50 < 14 {
        f.mid_rect(x + 4, y + 5, 1, 1, dark);
    }
    f.mid_rect(x + 1, y + 6, 7, FEET - y - 9, coat);
    f.mid_rect(x + 2, FEET - 3, 2, 3, dark);
    f.mid_rect(x + 5, FEET - 3, 2, 3, dark);
    // Some wave, one arm raised.
    if h >> 15 & 3 == 0 {
        let up = i32::from(clock % 20 < 10);
        f.mid_rect(x + 8, y + 2 + up, 1, 6, coat);
        f.mid_rect(x + 8, y + 1 + up, 1, 1, skin);
    }
}
