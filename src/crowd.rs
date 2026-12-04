//! The spectators along the bottom: hats, scarves, waving arms, glow sticks,
//! phone cameras and collectors with buckets.

use crate::palette::{self, PAINT};
use crate::video::{Frame, HEIGHT, Rgb, rgb};

const SKIN: [Rgb; 3] = [rgb(214, 160, 128), rgb(176, 122, 92), rgb(128, 86, 66)];

/// A spectator whose head starts at `(x, y)`. `h` decides how they look, and
/// `shade` dims those further from the road's lights.
pub fn spectator(f: &mut Frame, x: i32, y: i32, h: u32, ticks: u64, shade: f32) {
    let clock = ticks + u64::from(h % 97);
    let jump = i32::from(clock % (36 + u64::from(h % 20)) < 9) * 2;
    let y = y - jump;
    let coat = palette::scale(PAINT[h as usize % 5].bottom, 0.5 * shade);
    let hat = palette::scale(PAINT[(h >> 3) as usize % 5].top, shade);
    let skin = palette::scale(SKIN[(h >> 6) as usize % 3], shade);
    // Head, bobble hat, scarf and coat.
    f.rect(x + 3, y + 2, 7, 6, skin);
    f.rect(x + 3, y, 7, 3, hat);
    f.rect(x + 6, y - 2, 2, 2, hat);
    f.put(x + 5, y + 4, rgb(30, 20, 30));
    f.put(x + 8, y + 4, rgb(30, 20, 30));
    f.rect(x + 3, y + 8, 7, 2, palette::scale(PAINT[(h >> 9) as usize % 5].top, shade));
    f.rect(x + 1, y + 10, 11, HEIGHT as i32 - y - 10, coat);
    f.rect(x + 1, y + 10, 11, 1, palette::lerp(coat, 0xFFFFFF, 0.2));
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
        // Filming on a phone, with the odd flash.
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
