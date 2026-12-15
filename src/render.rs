// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing the three bands: the scanner, the parade and the crowd.

use crate::crowd;
use crate::font::Font;
use crate::hazards;
use crate::items::{self, HOLD, What};
use crate::game::{Game, LEAD, Mode};
use crate::hazard_art;
use crate::item_art;
use crate::palette::{self, AMBER, SKY, WHITE};
use crate::scenery;
use crate::screens;
use crate::tractors;
use crate::world::PARADE;
use crate::vehicles::{Entry, KINDS};
use crate::video::{DASH, Frame, HEIGHT, SUB, WIDTH, rgb};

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
        let (camera, exact) = game.view(alpha);
        frame.clear_layers();
        self.sky(frame, game.ticks);
        // Two fifths of the parade's pace: a screen pixel a tick at 5×.
        let along = exact * 2 / 5;
        frame.shift = along.rem_euclid(SUB);
        scenery::draw(frame, along.div_euclid(SUB), game.ticks);
        self.parade(frame, game, alpha, camera, exact);
        self.crowd(frame, exact, game.ticks);
        screens::draw(frame, &self.font, game, alpha);
        self.scanner(frame, game);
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

    fn parade(&self, f: &mut Frame, game: &Game, alpha: f32, camera: i64, exact: i64) {
        let ticks = game.ticks;
        let tarmac = rgb(34, 32, 40);
        f.rect(0, ROAD_TOP, W, CROWD_TOP - ROAD_TOP, tarmac);
        f.rect(0, ROAD_TOP, W, 1, rgb(80, 76, 90));
        let ground = CROWD_TOP - 6;
        // The centre line runs underneath the vehicles. Its pace is between
        // that of the crowd across the road and that of the crowd on our side.
        f.rect(0, ground - 3, W, 1, DASH);
        f.tarmac = tarmac;
        f.dash_shift = exact * 4 / 5;
        let from = camera.div_euclid(SUB);
        let near: Vec<_> = game
            .world
            .parade
            .entries
            .iter()
            .filter(|e| (-100..i64::from(W)).contains(&(e.x - from)))
            .collect();
        let at = game.world.at_alpha(alpha);
        let (x, y) = (at.x.div_euclid(SUB), at.y.div_euclid(SUB));
        // The parade's wheels turn only while it is on the move.
        let rolled_on = game.world.ticks;
        // The drivers watch you.
        let (width, height) = game.world.body();
        let look = ((x - from + width / 2) as i32, ground - (y + height / 2) as i32);
        let lift = |e: &Entry| {
            let i = game.world.parade.entries.partition_point(|o| o.x < e.x);
            game.world.lift[i] as i32
        };
        for e in &near {
            tractors::vehicle(f, e, (e.x - from) as i32, ground, lift(e), ticks, rolled_on, look);
        }
        let rolled = (exact + HOLD * SUB).div_euclid(SUB);
        let world = &game.world;
        for item in &world.items {
            let sx = item.x - from;
            if (-12..i64::from(W) + 12).contains(&sx) {
                let (sx, sy, seed) = (sx as i32, ground - item.y as i32, item.x as u64 / 14);
                if item.what == What::Coin {
                    item_art::item(f, item.what, sx, sy, ticks, seed);
                } else {
                    item_art::prize(f, item.what, sx, sy, ticks, seed);
                }
            }
        }
        // Flash while nothing more can happen to you.
        if world.mercy == 0 || ticks % 8 < 5 {
            tractors::player(f, (x - from) as i32, ground - y as i32, world, rolled, world.ticks);
        }
        if world.stunned > 0 {
            hazard_art::dazed(f, (x - from) as i32, ground - y as i32, ticks);
        }
        // Underneath a vehicle, its near wheels pass in front of you.
        for e in &near {
            let (width, height) = world.body();
            let over = KINDS[e.kind].parts.iter().any(|p| {
                let left = e.x + i64::from(p.x);
                x < left + i64::from(p.w) && x + width > left && y + height <= i64::from(p.low) + i64::from(lift(e))
            });
            // While you are pushing it up, stay in view.
            if over && lift(e) == 0 {
                tractors::wheels(f, e, (e.x - from) as i32, ground - lift(e), rolled_on);
            }
        }
        // Smoke goes over everything, to hide what is in it.
        for e in &near {
            hazard_art::smoke(f, e, (e.x - from) as i32, ground - lift(e), world.ticks);
        }
        // Road coins have a layer of their own, keeping pace with the line.
        // Nothing on the road is drawn over the cards between years.
        let road = world.road.filter(|_| matches!(game.mode, Mode::Playing | Mode::Demo));
        if let Some(seed) = road {
            let line = exact * 4 / 5;
            let along = line.div_euclid(SUB);
            f.on_near(0, line.rem_euclid(SUB), |f| {
                for (n, at) in items::road_coins(seed, along - 8, along + i64::from(W) + 8) {
                    if !world.had.contains(&n) {
                        let sy = ground - items::ROAD_COIN_Y as i32;
                        item_art::item(f, What::Coin, (at - along) as i32, sy, ticks, n as u64);
                    }
                }
            });
        }
        // Things on the road share a layer, slid by screen pixels.
        if let Some(seed) = road {
            let along = exact.div_euclid(SUB);
            // The farm entrance comes to meet the front of the parade.
            let farm = world.parade.length + LEAD + world.travelled() + game.left() as i64 * PARADE / SUB;
            let font = &self.font;
            let antlered = world.antler_sheep().filter(|_| !world.stolen);
            f.on_near(1, exact.rem_euclid(SUB), |f| {
                if (-70..i64::from(W) + 8).contains(&(farm - along)) {
                    screens::farm(f, font, (farm - along) as i32, ground, ticks);
                }
                for (spec, left, n) in hazards::road(seed, world.stretch, along - 8, along + i64::from(W) + 8, world.ticks) {
                    // What the horn has seen off is gone.
                    if !world.cleared.contains(&n) {
                        hazard_art::road(f, spec, (left - along) as i32, ground, world.ticks);
                        if antlered == Some(n) {
                            hazard_art::antlered(f, (left - along) as i32, ground, world.ticks);
                        }
                    }
                }
            });
        }
        if let Some(ball) = world.snowball {
            let (bx, by) = ball.at();
            hazard_art::snowball(f, (bx - from) as i32, ground - by as i32);
        }
        let mix = |a: i64, b: i64| a + ((b - a) as f64 * f64::from(alpha)) as i64;
        for c in &world.flyers {
            let sx = (mix(c.was.x, c.at.x).div_euclid(SUB) - from) as i32;
            let sy = ground - mix(c.was.y, c.at.y).div_euclid(SUB) as i32;
            // The tail trails behind its motion.
            let tail = ((c.at.x - c.was.x) / SUB, (c.was.y - c.at.y) / SUB);
            item_art::flyer(f, sx, sy, (tail.0 as i32, tail.1 as i32), ticks);
        }
        if world.blasting > 0 {
            let (width, height) = world.body();
            let (cx, cy) = ((x - from + width) as i32, ground - (y + height / 2) as i32);
            item_art::blast(f, cx, cy, world.blasting);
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
            f.on_near(row + 2, along.rem_euclid(SUB), |f| {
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

    fn scanner(&self, f: &mut Frame, game: &Game) {
        let world = &game.world;
        let progress = world.progress();
        f.rect(0, 0, W, PARADE_TOP, rgb(0, 0, 0));
        f.rect(0, PARADE_TOP - 1, W, 1, rgb(80, 90, 160));
        f.text(&self.font, 4, 3, "START", WHITE);
        f.text(&self.font, W - 36, 3, "FARM", AMBER);
        let (left, right) = (8, W - 8);
        f.rect(left, 19, right - left, 1, rgb(70, 70, 90));
        // The parade creeps towards the farm, and you move along it.
        const LONG: i32 = 120;
        let elapsed = 1.0 - game.left() as f32 / game.this_year().limit as f32;
        let attract = matches!(game.mode, Mode::Title | Mode::Scores | Mode::Cast);
        let gone = if attract { 0.0 } else { elapsed };
        let rear = left + (gone * (right - left - LONG) as f32) as i32;
        f.rect(rear, 18, LONG, 3, rgb(210, 80, 70));
        for n in (0..LONG).step_by(10) {
            f.rect(rear + n, 18, 2, 3, rgb(120, 40, 50));
        }
        let along = rear + (progress * (LONG - 3) as f32) as i32;
        // Seconds left, which flash in the last half minute.
        let seconds = game.left().div_ceil(60);
        if !attract && (seconds > 30 || game.ticks % 30 < 20) {
            let ramp = if seconds > 30 { WHITE } else { AMBER };
            f.text(&self.font, 296, 3, &format!("{}:{:02}", seconds / 60, seconds % 60), ramp);
        }
        f.rect(along, 15, 3, 9, AMBER.top);
        // Money raised in the middle; coins in hand and what you wear beside it.
        let money = format!("£{}", game.total());
        f.text(&self.font, W / 2 - money.chars().count() as i32 * 4, 3, &money, AMBER);
        item_art::item(f, What::Coin, 58, 7, 0, 0);
        f.text(&self.font, 66, 3, &world.coins.to_string(), WHITE);
        for (i, &part) in world.worn.iter().enumerate() {
            let x = 232 + i as i32 * 14;
            item_art::item(f, part, x, 7, 0, 0);
            if part == What::Horn {
                for n in 0..world.blasts as i32 {
                    f.rect(x - 4 + n * 3, 13, 2, 2, WHITE.top);
                }
            }
        }
        // A bar runs down while a power-up lasts.
        for (what, left, x) in [(What::SantaHat, world.boost, 104), (What::Star, world.lit, 138)] {
            if left > 0 {
                item_art::item(f, what, x, 7, 0, 0);
                f.rect(x + 7, 6, left as i32 / 24 + 1, 3, AMBER.top);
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
