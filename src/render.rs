//! Drawing the three bands: the scanner, the parade and the crowd. The shapes
//! here are placeholders to judge layout and motion by.

use crate::font::Font;
use crate::game::Game;
use crate::palette::{self, AMBER, PAINT, SKY, WHITE};
use crate::video::{Frame, HEIGHT, Rgb, SUB, WIDTH, rgb};

const W: i32 = WIDTH as i32;
const H: i32 = HEIGHT as i32;
/// First row of the parade band, and of the crowd band.
pub const PARADE_TOP: i32 = H / 8;
pub const CROWD_TOP: i32 = PARADE_TOP + H * 2 / 3;
const ROAD_TOP: i32 = CROWD_TOP - 14;

pub struct Renderer {
    font: Font,
}

/// A cheap fixed scatter, for stars and variety.
fn hash(n: i64) -> u32 {
    let mut x = (n as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (x >> 32) as u32
}

/// The left edges and indices of items `spacing` apart that may be on screen
/// when the layer has scrolled `offset` pixels.
fn visible(offset: i64, spacing: i64) -> impl Iterator<Item = (i32, i64)> {
    let first = offset.div_euclid(spacing) - 1;
    (first..=first + i64::from(W) / spacing + 2).map(move |i| ((i * spacing - offset) as i32, i))
}

impl Renderer {
    pub fn new() -> Self {
        Self { font: Font::new() }
    }

    pub fn draw(&mut self, game: &Game, frame: &mut Frame, alpha: f32) {
        let exact = game.scroll_at(alpha);
        let scroll = exact / SUB;
        frame.clear_layers();
        self.sky(frame, game.ticks);
        // Two fifths of the parade's pace: a screen pixel a tick at 5×.
        self.scenery(frame, exact * 2 / 5);
        self.parade(frame, scroll);
        self.crowd(frame, scroll, game.ticks);
        self.scanner(frame, scroll);
        if game.paused {
            frame.text(&self.font, W / 2 - 24, H / 2, "PAUSED", WHITE);
        }
    }

    /// Still sky with stars that stay put and twinkle.
    fn sky(&self, f: &mut Frame, ticks: u64) {
        for y in PARADE_TOP..ROAD_TOP {
            let t = (y - PARADE_TOP) as f32 / (ROAD_TOP - PARADE_TOP) as f32;
            let start = y as usize * WIDTH;
            f.back[start..start + WIDTH].fill(palette::lerp(SKY.top, SKY.bottom, t));
        }
        for n in 0..70 {
            let h = hash(n);
            let x = h as usize % WIDTH;
            let y = (PARADE_TOP + (h >> 12) as i32 % 70) as usize;
            // Each star has its own pace and place in the cycle.
            let period = 50 + u64::from(h >> 20) % 110;
            let phase = ((ticks + u64::from(h >> 4)) % period) as f32 / period as f32;
            let glow = 0.5 - 0.5 * (phase * std::f32::consts::TAU).cos();
            let i = y * WIDTH + x;
            f.back[i] = palette::lerp(f.back[i], rgb(235, 240, 255), 0.15 + 0.85 * glow * glow);
        }
    }

    /// Distant houses with lit windows, on the sliding middle layer. `exact`
    /// is how far they have scrolled, in 1/SUB of a pixel.
    fn scenery(&self, f: &mut Frame, exact: i64) {
        f.shift = exact.rem_euclid(SUB);
        for (x, i) in visible(exact.div_euclid(SUB), 44) {
            let h = hash(i);
            let height = 20 + (h % 18) as i32;
            let top = ROAD_TOP - height;
            f.mid_rect(x, top, 40, height, rgb(22, 20, 40));
            for step in 0..6 {
                f.mid_rect(x + step * 3, top - step - 1, 40 - step * 6, 1, rgb(34, 28, 52));
            }
            for w in 0..3 {
                if h >> (8 + w) & 1 == 1 {
                    f.mid_rect(x + 6 + w * 11, top + 6, 5, 6, rgb(235, 180, 80));
                }
            }
        }
    }

    fn parade(&self, f: &mut Frame, scroll: i64) {
        f.rect(0, ROAD_TOP, W, CROWD_TOP - ROAD_TOP, rgb(30, 30, 36));
        for (x, _) in visible(scroll, 32) {
            f.rect(x, CROWD_TOP - 4, 14, 1, rgb(110, 110, 100));
        }
        let ground = CROWD_TOP - 6;
        for (x, i) in visible(scroll, 110) {
            let paint = PAINT[i.rem_euclid(PAINT.len() as i64) as usize];
            // Bonnet, cab and body, clear of the ground between the wheels.
            f.rect(x + 8, ground - 34, 56, 16, paint.bottom);
            f.rect(x + 8, ground - 34, 56, 2, paint.top);
            f.rect(x + 16, ground - 58, 28, 24, paint.bottom);
            f.rect(x + 20, ground - 54, 20, 14, rgb(120, 160, 190));
            wheel(f, x + 18, ground - 14, 14);
            wheel(f, x + 60, ground - 9, 9);
            for n in 0..12 {
                let colour = PAINT[(n % 4) as usize].top;
                f.put(x + 9 + n * 5, ground - 36, colour);
                f.add(x + 9 + n * 5, ground - 37, palette::scale(colour, 0.4));
            }
        }
    }

    /// Bobbing spectators, slightly nearer than the parade.
    fn crowd(&self, f: &mut Frame, scroll: i64, ticks: u64) {
        f.rect(0, CROWD_TOP, W, H - CROWD_TOP, rgb(12, 10, 18));
        for (row, (speed, y, colour)) in [
            (5, CROWD_TOP + 8, rgb(52, 40, 66)),
            (6, CROWD_TOP + 22, rgb(34, 26, 46)),
        ]
        .into_iter()
        .enumerate()
        {
            for (x, i) in visible(scroll * speed / 4 + row as i64 * 7, 15) {
                let h = hash(i * 2 + row as i64);
                let bob = i32::from((ticks + u64::from(h % 40)) % 40 < 10);
                let top = y + (h >> 8) as i32 % 5 - bob * 2;
                f.rect(x + 3, top, 6, 6, colour);
                f.rect(x, top + 6, 12, H - top - 6, colour);
                f.rect(x + 3, top, 6, 2, PAINT[h as usize % PAINT.len()].bottom);
            }
        }
    }

    fn scanner(&self, f: &mut Frame, scroll: i64) {
        f.rect(0, 0, W, PARADE_TOP, rgb(0, 0, 0));
        f.rect(0, PARADE_TOP - 1, W, 1, rgb(80, 90, 160));
        f.text(&self.font, 4, 3, "START", WHITE);
        f.text(&self.font, W - 36, 3, "FARM", AMBER);
        let (left, right) = (8, W - 8);
        f.rect(left, 19, right - left, 1, rgb(70, 70, 90));
        let along = left + (scroll / 40).rem_euclid(i64::from(right - left - 3)) as i32;
        f.rect(along, 15, 3, 9, AMBER.top);
    }
}

fn wheel(f: &mut Frame, cx: i32, cy: i32, r: i32) {
    for y in -r..=r {
        for x in -r..=r {
            let d = x * x + y * y;
            if d <= r * r {
                let colour: Rgb = if d > r * r * 3 / 7 { rgb(8, 8, 10) } else { rgb(190, 180, 150) };
                f.put(cx + x, cy + y, colour);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_are_an_eighth_two_thirds_and_the_rest() {
        assert_eq!((PARADE_TOP, CROWD_TOP, H), (27, 171, 216));
    }
}
