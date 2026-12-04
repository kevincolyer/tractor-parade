//! Drawing the three bands: the scanner, the parade and the crowd.

use crate::crowd;
use crate::font::Font;
use crate::game::Game;
use crate::palette::{self, AMBER, SKY, WHITE};
use crate::scenery;
use crate::tractors;
use crate::vehicles::Parade;
use crate::video::{Frame, HEIGHT, SUB, WIDTH, rgb};

const W: i32 = WIDTH as i32;
const H: i32 = HEIGHT as i32;
/// First row of the parade band, and of the crowd band.
pub const PARADE_TOP: i32 = H / 8;
pub const CROWD_TOP: i32 = PARADE_TOP + H * 2 / 3;
const ROAD_TOP: i32 = CROWD_TOP - 14;

pub struct Renderer {
    font: Font,
    parade: Parade,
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
        Self { font: Font::new(), parade: Parade::new(1987, 100) }
    }

    pub fn draw(&mut self, game: &Game, frame: &mut Frame, alpha: f32) {
        let exact = game.scroll_at(alpha);
        let scroll = exact / SUB;
        frame.clear_layers();
        self.sky(frame, game.ticks);
        // Two fifths of the parade's pace: a screen pixel a tick at 5×.
        let along = exact * 2 / 5;
        frame.shift = along.rem_euclid(SUB);
        scenery::draw(frame, along.div_euclid(SUB), game.ticks);
        self.parade(frame, scroll, game.ticks);
        self.crowd(frame, exact, game.ticks);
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

    fn parade(&self, f: &mut Frame, scroll: i64, ticks: u64) {
        f.rect(0, ROAD_TOP, W, CROWD_TOP - ROAD_TOP, rgb(34, 32, 40));
        f.rect(0, ROAD_TOP, W, 1, rgb(80, 76, 90));
        let ground = CROWD_TOP - 6;
        // The centre line runs underneath the vehicles. They are driving
        // forward, so it passes left under them at the speed their wheels turn,
        // on top of any movement of the view.
        for (x, _) in visible(scroll + (ticks / 2) as i64, 32) {
            f.rect(x, ground - 3, 14, 1, rgb(120, 118, 100));
        }
        let length = self.parade.length;
        let from = scroll.rem_euclid(length);
        for e in &self.parade.entries {
            // The parade repeats, so a vehicle may be a lap ahead.
            for lap in [0, length] {
                let left = e.x + lap - from;
                if (-100..i64::from(W)).contains(&left) {
                    tractors::vehicle(f, e, left as i32, ground, ticks);
                }
            }
        }
    }

    /// Two rows of spectators with their backs to us, nearer than the parade.
    /// `exact` is the scroll in 1/SUB of a pixel.
    fn crowd(&self, f: &mut Frame, exact: i64, ticks: u64) {
        f.rect(0, CROWD_TOP, W, H - CROWD_TOP, rgb(14, 12, 22));
        // Six and eight fifths of the parade's pace: whole screen pixels a
        // tick at 5×, so that neither row judders.
        for (row, (fifths, y, spacing, shade)) in
            [(6, CROWD_TOP + 8, 17, 0.7), (8, CROWD_TOP + 22, 19, 1.0)].into_iter().enumerate()
        {
            let along = exact * fifths / 5;
            let whole = along.div_euclid(SUB);
            f.on_near(row, along.rem_euclid(SUB), |f| {
                if row == 0 {
                    // A barrier rope between the crowd and the road.
                    for (x, _) in visible(whole, 40) {
                        f.rect(x, CROWD_TOP, 2, 8, rgb(150, 150, 165));
                        f.rect(x, CROWD_TOP + 2, 40, 1, rgb(170, 60, 60));
                    }
                }
                for (x, i) in visible(whole + row as i64 * 7, spacing) {
                    let h = hash(i * 2 + row as i64);
                    // Some are children.
                    let short = if h % 7 == 0 { 7 } else { (h >> 8) as i32 % 4 };
                    crowd::spectator(f, x, y + short, h, ticks, shade);
                }
            });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_are_an_eighth_two_thirds_and_the_rest() {
        assert_eq!((PARADE_TOP, CROWD_TOP, H), (27, 171, 216));
    }
}
