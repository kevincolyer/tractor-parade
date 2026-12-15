// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The simulation: your tractor among the vehicles. Pure and deterministic.
//!
//! Positions are in the parade's own frame, in 1/SUB of a pixel: `x` towards
//! the front, `y` up from the road. The vehicles do not move in this frame;
//! the road does.

use crate::hazards::{self, Effect, Road, Snowball};
use crate::input::Stick;
use crate::items::{self, HOLD, Item, SIZES, What};
use crate::rng::Rng;
use crate::vehicles::{KINDS, Material, Parade};
use crate::video::SUB;

/// What a coin is worth to charity, and each vehicle overtaken.
const COIN_POUNDS: u32 = 5;
const PLACE_POUNDS: u32 = 2;
/// What a prize is worth, on top of what it does.
const PRIZE_POUNDS: u32 = 10;
/// Blasts in a stolen air horn, how far ahead one clears, and its length.
const BLASTS: u32 = 3;
const BLAST_REACH: i64 = 260;
const BLAST_TICKS: u32 = 30;
/// How long the Santa boost and the full lights last, and the boost's speed.
const BOOST: u32 = 360;
const LIT: u32 = 480;
const BOOSTED: i64 = SUB * 2;
/// While fully lit, a passed coin sets off after you this often, from no
/// further back than this; it starts slowly and gathers speed.
const STREAM_EVERY: u32 = 5;
const STREAM_FROM: i64 = 130;
const STREAM_START: i64 = SUB;
const STREAM_GAIN: i64 = SUB / 8;
const STREAM_FASTEST: i64 = SUB * 6;

/// How fast the parade moves along its route, per tick: half a pixel.
pub const PARADE: i64 = SUB / 2;

/// A jolt's hop and push back, and how long you crawl after it.
const HOP: i64 = SUB * 3 / 2;
const CRAWL: u32 = 60;
const JOLT: (u32, i64) = (20, SUB * 3 / 2);
/// How long a snowball stuns you.
const STUNNED: u32 = 40;
/// The fastest a marshal moves you back: quicker than you can drive at him.
const MARSHAL_PUSH: i64 = SUB * 3;
/// Ticks and speed of being pushed back.
const SHOVE: (u32, i64) = (45, SUB * 2);
/// An inflatable's backward bounce.
const REBOUND: (u32, i64) = (20, SUB * 3 / 2);
const KNOCK: (u32, i64) = (40, SUB * 2);
/// How hard an inflatable throws you up.
const BOING: i64 = SUB * 3;
/// How hard smoke pushes you back.
const SMOKE_PUSH: i64 = SUB / 2;
/// Ticks between snowballs: the least, and how many more it may be.
const THROW: (u32, u32) = (360, 360);

/// Speed along the parade, each way.
const DRIVE: i64 = SUB;
/// Gravity. Take-off speed goes with size: the tiny tractor jumps about 45
/// pixels, lasting 54 ticks.
const GRAVITY: i64 = SUB / 8;
const FASTEST_FALL: i64 = SUB * 4;
/// Letting go of jump early cuts the rise to this speed.
const CUT: i64 = SUB;
/// Ledges this low are driven up without jumping.
const STEP: i64 = 6;
/// Ticks after driving off an edge in which a jump still works.
const GRACE: u32 = 6;
/// A landing faster than this bounces, keeping this much of the speed.
const BOUNCE_FROM: i64 = SUB * 2;
const BOUNCE_KEEPS: (i64, i64) = (2, 5);
/// Ticks a jump pressed just before landing is remembered.
const BUFFER: u32 = 6;

/// Where the run starts, behind the last vehicle, and how far past the first
/// one the tractor may go.
pub const START: i64 = -60;
const BEYOND: i64 = 120;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pos {
    /// The tractor's back edge, and the underside of its wheels.
    pub x: i64,
    pub y: i64,
}

/// A coin flying to you. In 1/SUB.
#[derive(Clone, Copy, Debug)]
pub struct Flyer {
    pub at: Pos,
    pub was: Pos,
    speed: i64,
}

/// How fast a vehicle rises and settles, in pixels a tick, and how far off it
/// starts to rise as you come to it with the antlers on.
const LIFT_SPEED: i64 = 2;
const LIFT_AHEAD: i64 = 14;

/// The height of the lowest part of a kind of vehicle.
fn underside(kind: usize) -> i64 {
    KINDS[kind].parts.iter().map(|p| i64::from(p.low)).min().unwrap_or(0)
}

/// Things that happened this tick, to be heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Jump,
    Land,
    Boing,
    Coin,
    Part,
    Power,
    Grow,
    Jolt,
    Hit,
    Snow,
    Whistle,
    Horn,
}

/// A tractor in every so many blares a carol, heard from this far off.
const CAROL_EVERY: usize = 3;
const EARSHOT: i64 = 170;

#[derive(Clone)]
pub struct World {
    pub events: Vec<Event>,
    /// A marshal was in the way last tick.
    walled: bool,
    pub parade: Parade,
    pub at: Pos,
    pub was: Pos,
    rise: i64,
    pub grounded: bool,
    airborne_for: u32,
    /// Rising from your own jump, which letting go cuts short.
    jumping: bool,
    /// The last thing stood on was the road, not a vehicle.
    from_road: bool,
    jump_wanted: u32,
    fire_was: bool,
    pub ticks: u64,
    /// The road's layout of hazards; none for a clear run.
    pub road: Option<u64>,
    /// Road hazards come one in each stretch this long.
    pub stretch: i64,
    pub snowball: Option<Snowball>,
    next_throw: u32,
    rng: Rng,
    bounces: u32,
    /// Which of `SIZES` you are.
    pub size: usize,
    /// The coins each size costs in this parade.
    prices: [u32; 4],
    /// Coins collected for charity. They are never lost.
    pub coins: u32,
    /// Coins counting towards your size, which a hit can set back.
    growth: u32,
    /// Pounds raised.
    pub pounds: u32,
    pub items: Vec<Item>,
    /// Passed coins streaming in while fully lit.
    pub flyers: Vec<Flyer>,
    /// Road coins you have had.
    pub had: Vec<i64>,
    /// Stolen parts you are wearing, the latest last.
    pub worn: Vec<What>,
    pub blasts: u32,
    pub blasting: u32,
    down_was: bool,
    pub boost: u32,
    pub lit: u32,
    /// Road hazards the horn has seen off.
    pub cleared: Vec<i64>,
    /// The most vehicles ever behind you.
    passed: usize,
    /// How far each vehicle is pushed up, in pixels.
    pub lift: Vec<i64>,
    /// The antlers have been taken from their sheep.
    pub stolen: bool,
    /// Ticks left unable to steer, and why.
    pub stunned: u32,
    pub sliding: u32,
    slide: i64,
    pub crawling: u32,
    pub mercy: u32,
}

impl World {
    pub fn new(parade: Parade) -> Self {
        let at = Pos { x: START * SUB, y: 0 };
        let lift = vec![0; parade.entries.len()];
        Self {
            events: Vec::new(),
            walled: false,
            lift,
            stolen: false,
            parade,
            at,
            was: at,
            rise: 0,
            grounded: true,
            airborne_for: 0,
            jumping: false,
            from_road: true,
            jump_wanted: 0,
            fire_was: false,
            ticks: 0,
            road: None,
            stretch: hazards::STRETCH,
            snowball: None,
            next_throw: THROW.0,
            rng: Rng::new(1),
            bounces: 0,
            size: 0,
            prices: items::prices(17_000),
            coins: 0,
            growth: 0,
            pounds: 0,
            items: Vec::new(),
            flyers: Vec::new(),
            had: Vec::new(),
            worn: Vec::new(),
            blasts: 0,
            blasting: 0,
            down_was: false,
            boost: 0,
            lit: 0,
            cleared: Vec::new(),
            passed: 0,
            stunned: 0,
            sliding: 0,
            slide: 0,
            crawling: 0,
            mercy: 0,
        }
    }

    /// A run with all the hazards, laid out from `seed`.
    pub fn with_hazards(parade: Parade, seed: u64) -> Self {
        let items = items::lay(&parade, seed);
        let prices = items::prices(parade.length);
        Self { road: Some(seed), items, prices, rng: Rng::new(seed), ..Self::new(parade) }
    }

    /// Your width and height, in pixels.
    pub fn body(&self) -> (i64, i64) {
        (SIZES[self.size].w, SIZES[self.size].h)
    }

    /// Whether a tractor with its back at `x` and wheels at `y` (whole pixels)
    /// would be inside any vehicle. A cab roof counts only for a tractor
    /// coming down on to its top (`falling`).
    pub fn blocked(&self, x: i64, y: i64, falling: bool) -> bool {
        self.blocked_at(self.body(), x, y, falling)
    }

    fn blocked_at(&self, (w, h): (i64, i64), x: i64, y: i64, falling: bool) -> bool {
        if y < 0 {
            return true;
        }
        let entries = &self.parade.entries;
        // Vehicles are in order, so only those near need looking at.
        let from = entries.partition_point(|e| e.x + i64::from(KINDS[e.kind].length) <= x);
        entries[from..].iter().enumerate().take_while(|(_, e)| e.x < x + w).any(|(i, e)| {
            let lift = self.lift[from + i];
            KINDS[e.kind].parts.iter().any(|p| {
                let (low, high) = (i64::from(p.low) + lift, i64::from(p.high) + lift);
                let left = e.x + i64::from(p.x);
                let across = x < left + i64::from(p.w) && x + w > left;
                let up = if p.material == Material::Roof {
                    falling && y == high - 1
                } else {
                    y < high && y + h > low
                };
                across && up
            })
        })
    }

    fn standing(&self) -> bool {
        self.at.y % SUB == 0 && self.blocked(self.at.x.div_euclid(SUB), self.at.y / SUB - 1, true)
    }

    pub fn tick(&mut self, stick: Stick) {
        self.was = self.at;
        self.ticks += 1;
        self.events.clear();
        let airborne = !self.grounded;
        // Stunned or sliding, the controls do nothing.
        let helpless = self.stunned > 0 || self.sliding > 0;
        let stick = if helpless { Stick::default() } else { stick };
        let sliding = self.sliding > 0;
        if stick.down && !self.down_was {
            self.blast();
        }
        self.down_was = stick.down;
        for timer in [
            &mut self.stunned,
            &mut self.sliding,
            &mut self.crawling,
            &mut self.mercy,
            &mut self.blasting,
            &mut self.boost,
            &mut self.lit,
        ] {
            *timer = timer.saturating_sub(1);
        }
        if stick.fire && !self.fire_was {
            self.jump_wanted = BUFFER;
        }
        self.fire_was = stick.fire;

        self.lift_vehicles();

        if self.jump_wanted > 0 && (self.grounded || self.airborne_for < GRACE) {
            self.rise = SIZES[self.size].jump * SUB / 8;
            self.jumping = true;
            self.events.push(Event::Jump);
            self.jump_wanted = 0;
            self.grounded = false;
            self.airborne_for = GRACE;
        }
        self.jump_wanted = self.jump_wanted.saturating_sub(1);
        if self.jumping && !stick.fire && self.rise > CUT {
            self.rise = CUT;
        }

        let speed = match () {
            () if self.boost > 0 => BOOSTED,
            () if self.crawling > 0 => DRIVE / 2,
            () => DRIVE,
        };
        let mut drive = (i64::from(stick.right) - i64::from(stick.left)) * speed;
        if sliding {
            drive = -self.slide;
        }
        self.drive(drive);
        self.fall();

        // Any touch of a vehicle, even one you bounce off, gets you up among
        // the parade.
        if self.at.y > 0 && self.standing() {
            self.from_road = false;
        }

        // A bounce counts as being on the ground, so a jump still works.
        self.grounded = self.rise <= 0 && self.standing();
        if self.rise > 0 && self.standing() {
            self.airborne_for = 0;
        }
        if self.grounded {
            self.rise = 0;
            self.airborne_for = 0;
            self.from_road = self.at.y == 0;
        } else {
            self.airborne_for = self.airborne_for.saturating_add(1);
        }
        if airborne && self.grounded {
            self.events.push(Event::Land);
        }
        if self.road.is_some() {
            self.hazards();
        }
        self.steal();
        self.collect();
        self.overtake();
        self.resize();
    }

    /// Sound the horn: the road ahead is cleared.
    fn blast(&mut self) {
        let Some(seed) = self.road else { return };
        if self.blasts == 0 || !self.worn.contains(&What::Horn) {
            return;
        }
        self.blasts -= 1;
        self.blasting = BLAST_TICKS;
        self.events.push(Event::Horn);
        self.snowball = None;
        let x = self.at.x.div_euclid(SUB) + self.travelled();
        let ahead: Vec<i64> = hazards::road(seed, self.stretch, x, x + BLAST_REACH, self.ticks)
            // A lamp post will not budge.
            .filter(|(s, _, n)| s.what != Road::Lamp && (self.stolen || self.antler_sheep() != Some(*n)))
            .map(|(.., n)| n)
            .collect();
        self.cleared.extend(ahead);
    }

    /// Where the road coins are in the parade: their numbers and places, in
    /// whole pixels, from `from` to `to`.
    pub fn road_coins(&self, from: i64, to: i64) -> Vec<(i64, i64)> {
        let Some(seed) = self.road else { return Vec::new() };
        let line = items::line(self.at.x, self.ticks as i64 * PARADE);
        // The line coordinate of a place in the parade.
        let shift = (line - self.at.x).div_euclid(SUB) + HOLD;
        items::road_coins(seed, from + shift, to + shift)
            .filter(|(n, _)| !self.had.contains(n))
            .map(|(n, at)| (n, at - shift))
            .collect()
    }

    fn collect(&mut self) {
        let (w, h) = self.body();
        let (x, y) = (self.at.x.div_euclid(SUB), self.at.y.div_euclid(SUB));
        let r = items::R;
        let reach = |ix: i64, iy: i64| x < ix + r && x + w > ix - r && y < iy + r && y + h > iy - r;
        let mut got = Vec::new();
        self.items.retain(|i| {
            let taken = reach(i.x, i.y);
            if taken {
                got.push(i.what);
            }
            !taken
        });
        for (n, at) in self.road_coins(x - r, x + w + r) {
            if reach(at, items::ROAD_COIN_Y) {
                self.had.push(n);
                got.push(What::Coin);
            }
        }
        if self.lit > 0 && self.lit.is_multiple_of(STREAM_EVERY) {
            self.call_in(x);
        }
        let to = Pos { x: self.at.x + w * SUB / 2, y: self.at.y + h * SUB / 2 };
        self.flyers.retain_mut(|c| {
            c.was = c.at;
            c.speed = (c.speed + STREAM_GAIN).min(STREAM_FASTEST);
            c.at.x += (to.x - c.at.x).clamp(-c.speed, c.speed);
            c.at.y += (to.y - c.at.y).clamp(-c.speed, c.speed);
            let arrived = c.at == to;
            if arrived {
                got.push(What::Coin);
            }
            !arrived
        });
        for what in got {
            self.take(what);
        }
    }

    /// Send the nearest coin you have passed, if any, after you.
    fn call_in(&mut self, x: i64) {
        let missed = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| i.what == What::Coin && i.x + items::R <= x)
            .max_by_key(|(_, i)| i.x)
            .map(|(n, i)| (n, i.x, i.y));
        let road = self.road_coins(x - 600, x - items::R).into_iter().max_by_key(|c| c.1);
        let (from_x, from_y) = match (missed, road) {
            (Some((n, ix, iy)), road) if road.is_none_or(|(_, at)| at <= ix) => {
                self.items.remove(n);
                (ix, iy)
            }
            (_, Some((n, at))) => {
                self.had.push(n);
                (at, items::ROAD_COIN_Y)
            }
            _ => return,
        };
        let at = Pos { x: from_x.max(x - STREAM_FROM) * SUB, y: from_y * SUB };
        self.flyers.push(Flyer { at, was: at, speed: STREAM_START });
    }

    fn take(&mut self, what: What) {
        self.events.push(match what {
            What::Coin => Event::Coin,
            What::SantaHat | What::Star | What::Antlers => Event::Power,
            _ => Event::Part,
        });
        if what == What::Coin {
            self.coins += 1;
            self.growth += 1;
            self.pounds += COIN_POUNDS;
            return;
        }
        self.pounds += PRIZE_POUNDS;
        match what {
            What::SantaHat => {
                self.boost = BOOST;
                self.sliding = 0;
                self.stunned = 0;
            }
            What::Star => self.lit = LIT,
            part => {
                if part == What::Horn {
                    self.blasts = BLASTS;
                }
                if !self.worn.contains(&part) {
                    self.worn.push(part);
                }
            }
        }
    }

    /// A mishap costs the latest part, or else a size. Never money.
    fn spill(&mut self) {
        if self.worn.pop().is_none() {
            let size = items::size_for(self.growth, &self.prices);
            if size > 0 {
                self.growth = self.prices[size - 1];
            }
        }
    }

    fn overtake(&mut self) {
        let x = self.at.x.div_euclid(SUB);
        let behind = self.parade.entries.partition_point(|e| e.x + i64::from(KINDS[e.kind].length) <= x);
        if behind > self.passed {
            self.pounds += (behind - self.passed) as u32 * PLACE_POUNDS;
            self.passed = behind;
        }
    }

    /// Shrink at once; grow as soon as there is room to.
    fn resize(&mut self) {
        let want = items::size_for(self.growth, &self.prices);
        if want < self.size {
            self.size = want;
        } else if want > self.size {
            let next = &SIZES[self.size + 1];
            let (x, y) = (self.at.x.div_euclid(SUB), self.at.y.div_euclid(SUB));
            let room = |y| !self.blocked_at((next.w, next.h), x, y, false);
            // Beneath a vehicle, you must fit under all of it, not just the
            // part you are under now.
            let clear = !self.parade.entries.iter().zip(&self.lift).any(|(e, &lift)| {
                let under = underside(e.kind) + lift;
                x < e.x + i64::from(KINDS[e.kind].length) && x + next.w > e.x && y < under && y + next.h > under
            });
            if clear && room(y) && (self.at.y % SUB == 0 || room(y + 1)) {
                self.size += 1;
                self.events.push(Event::Grow);
            }
        }
    }

    /// The carol you can hear from the nearest tractor playing one, and how
    /// loud, to 15.
    pub fn carol(&self) -> Option<(usize, u8)> {
        let x = self.at.x.div_euclid(SUB) + self.body().0 / 2;
        self.parade
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| !KINDS[e.kind].towed)
            .step_by(CAROL_EVERY)
            .enumerate()
            .map(|(n, (_, e))| (n, (e.x + i64::from(KINDS[e.kind].length) / 2 - x).abs()))
            .min_by_key(|&(_, far)| far)
            .filter(|&(_, far)| far < EARSHOT)
            .map(|(n, far)| (n % crate::music::CAROLS, (2 + (EARSHOT - far) * 12 / EARSHOT) as u8))
    }

    /// How far the parade has gone along the road, in whole pixels.
    pub fn travelled(&self) -> i64 {
        self.ticks as i64 * PARADE / SUB
    }

    /// Whether the tractor overlaps a box: left edge, width, and the heights
    /// it fills, in whole pixels in the parade.
    fn touches(&self, left: i64, w: i64, low: i64, high: i64) -> bool {
        let (x, y) = (self.at.x.div_euclid(SUB), self.at.y.div_euclid(SUB));
        let (bw, bh) = self.body();
        x < left + w && x + bw > left && y < high && y + bh > low
    }

    /// Whether the tractor is in a belch of smoke.
    pub fn in_smoke(&self) -> bool {
        self.parade.entries.iter().zip(&self.lift).any(|(e, &lift)| {
            let Some((px, py)) = KINDS[e.kind].exhaust else { return false };
            hazards::belch(e.x, self.ticks).is_some()
                && self.touches(
                    e.x + i64::from(px) - hazards::SMOKE_BACK,
                    hazards::SMOKE_BACK,
                    i64::from(py) + lift,
                    i64::from(py) + lift + hazards::SMOKE_HIGH,
                )
        })
    }

    fn hazards(&mut self) {
        self.snow();
        // Nothing touches you while Santa's boost lasts.
        if self.boost > 0 {
            return;
        }
        if self.in_smoke() {
            self.drive(-SMOKE_PUSH);
        }
        self.marshals();
        if self.mercy > 0 {
            return;
        }
        let Some(seed) = self.road else { return };
        let travelled = self.travelled();
        let x = self.at.x.div_euclid(SUB) + travelled;
        let met = hazards::road(seed, self.stretch, x, x + self.body().0, self.ticks)
            .filter(|(s, _, n)| s.effect != Effect::Block && !self.cleared.contains(n))
            .find(|(s, left, _)| self.touches(left - travelled, s.w, s.low, s.high))
            .map(|(s, ..)| (s.what, s.effect));
        if let Some((what, effect)) = met {
            // Only the road itself jolts: bumps are nothing to a roof rider.
            if !matches!(what, Road::Pothole | Road::Bump) || self.grounded {
                self.suffer(effect);
                return;
            }
        }
        if self.rise <= 0 && self.on_inflatable() {
            // Always up; every third time, back as well.
            self.bounces += 1;
            self.rise = BOING;
            self.jumping = false;
            self.from_road = false;
            self.grounded = false;
            self.events.push(Event::Boing);
            if self.bounces.is_multiple_of(3) {
                self.slide_back(REBOUND);
            }
        }
    }

    /// A marshal is a wall unless you are clear above him. He comes with the
    /// road, so if you run into him you are carried back.
    fn marshals(&mut self) {
        let Some(seed) = self.road else { return };
        let travelled = self.travelled();
        let x = self.at.x.div_euclid(SUB) + travelled;
        let width = self.body().0;
        let wall = hazards::road(seed, self.stretch, x, x + width, self.ticks)
            .filter(|(s, _, n)| s.effect == Effect::Block && !self.cleared.contains(n))
            .find(|(s, left, _)| self.touches(left - travelled, s.w, s.low, s.high))
            .map(|(_, left, _)| left - travelled);
        if wall.is_some() && !self.walled {
            self.events.push(Event::Whistle);
        }
        self.walled = wall.is_some();
        if let Some(left) = wall {
            // Quickly, but not in one leap if you came down on top of him.
            self.drive(((left - width) * SUB - self.at.x).max(-MARSHAL_PUSH));
        }
    }

    fn slide_back(&mut self, (ticks, speed): (u32, i64)) {
        self.sliding = ticks;
        self.slide = speed;
        // Only the slide itself is safe: meet it again and back you go.
        self.mercy = ticks;
    }

    fn on_inflatable(&self) -> bool {
        self.parade.entries.iter().zip(&self.lift).any(|(e, &lift)| {
            KINDS[e.kind].props.iter().any(|&(prop, px, low)| {
                hazards::inflatable(prop).is_some_and(|(dx, w, h)| {
                    let low = i64::from(low) + lift;
                    self.touches(e.x + i64::from(px) + dx, w, low, low + h)
                })
            })
        })
    }

    fn snow(&mut self) {
        if let Some(mut ball) = self.snowball {
            ball.age += 1;
            let (x, y) = ball.at();
            if self.mercy == 0 && self.touches(x - 2, 5, y - 2, y + 3) {
                self.stunned = STUNNED;
                self.events.push(Event::Snow);
                self.snowball = None;
            } else {
                self.snowball = (ball.age < hazards::FLIGHT + 20 && y > -4).then_some(ball);
            }
        }
        self.next_throw = self.next_throw.saturating_sub(1);
        if self.next_throw == 0 {
            self.next_throw = THROW.0 + self.rng.below(THROW.1);
            self.snowball = Some(Snowball {
                x: self.at.x.div_euclid(SUB) + self.body().0 / 2,
                y: self.at.y.div_euclid(SUB) + self.body().1 / 2,
                age: 0,
            });
        }
    }

    fn suffer(&mut self, effect: Effect) {
        match effect {
            Effect::Jolt => self.events.push(Event::Jolt),
            Effect::Shove | Effect::Knock => self.events.push(Event::Hit),
            Effect::Block => {}
        }
        match effect {
            Effect::Jolt => {
                self.slide_back(JOLT);
                self.crawling = CRAWL;
                self.rise = HOP;
                self.jumping = false;
                self.grounded = false;
            }
            Effect::Shove => {
                // The bigger you are, the less an animal moves you.
                self.slide_back((SHOVE.0 * SIZES[self.size].shoved as u32 / 4, SHOVE.1));
                self.spill();
            }
            Effect::Knock => {
                self.spill();
                self.slide_back(KNOCK);
                // Knocked off whatever you were doing.
                self.rise = self.rise.min(0);
            }
            // Dealt with as a wall.
            Effect::Block => {}
        }
    }

    /// With the antlers on, a vehicle you come to on the road rises until you
    /// fit beneath it. It settles once it can do so without landing on you.
    fn lift_vehicles(&mut self) {
        let (w, h) = self.body();
        let (x, y) = (self.at.x.div_euclid(SUB), self.at.y.div_euclid(SUB));
        let antlers = self.worn.contains(&What::Antlers);
        for i in 0..self.lift.len() {
            let e = self.parade.entries[i];
            let kind = KINDS[e.kind];
            let near = x < e.x + i64::from(kind.length) + LIFT_AHEAD && x + w > e.x - LIFT_AHEAD;
            if !near && self.lift[i] == 0 {
                continue;
            }
            let under = underside(e.kind);
            let room = (h + 1 - under).max(0);
            // Stay up while you are still beneath, antlers or not: settling
            // part of the way would wall you in with its lower parts.
            let across = x < e.x + i64::from(kind.length) && x + w > e.x;
            let beneath = self.lift[i] > 0 && across && y + h <= under + self.lift[i];
            let want = if antlers && near && (self.at.y == 0 || beneath) {
                room
            } else if beneath {
                self.lift[i]
            } else {
                0
            };
            if self.lift[i] < want {
                self.lift[i] = (self.lift[i] + LIFT_SPEED).min(want);
            } else if self.lift[i] > want {
                let was = self.lift[i];
                self.lift[i] = (was - LIFT_SPEED).max(want);
                if self.hits(x, self.at.y, false) {
                    self.lift[i] = was;
                }
            }
        }
    }

    /// The stretch of road whose sheep wears the antlers: one a parade, well
    /// along the way.
    pub fn antler_sheep(&self) -> Option<i64> {
        let seed = self.road?;
        let length = self.parade.length;
        hazards::road(seed, self.stretch, length / 2, length * 2, 0)
            .find(|(s, ..)| s.what == Road::Sheep)
            .map(|(.., n)| n)
    }

    /// Jumping over the sheep from the road takes its antlers.
    fn steal(&mut self) {
        let (Some(seed), Some(sheep)) = (self.road, self.antler_sheep()) else { return };
        if self.stolen || !self.from_road || self.grounded {
            return;
        }
        let travelled = self.travelled();
        let x = self.at.x.div_euclid(SUB) + travelled;
        let over = hazards::road(seed, self.stretch, x, x + self.body().0, self.ticks)
            .any(|(s, _, n)| n == sheep && self.at.y.div_euclid(SUB) >= s.high);
        if over {
            self.stolen = true;
            self.take(What::Antlers);
        }
    }

    fn drive(&mut self, by: i64) {
        if by == 0 {
            return;
        }
        let most = (self.parade.length + BEYOND) * SUB;
        let to = (self.at.x + by).clamp(START * SUB, most);
        let (x, y) = (to.div_euclid(SUB), self.at.y.div_euclid(SUB));
        if !self.hits(x, self.at.y, false) {
            self.at.x = to;
        } else if self.grounded {
            // Up and over a small ledge.
            if let Some(up) = (1..=STEP).find(|up| !self.blocked(x, y + up, false)) {
                self.at = Pos { x: to, y: (y + up) * SUB };
            }
        }
    }

    /// Whether the tractor at column `x` and exact height `y` would overlap.
    fn hits(&self, x: i64, y: i64, falling: bool) -> bool {
        let low = y.div_euclid(SUB);
        self.blocked(x, low, falling) || (y % SUB != 0 && self.blocked(x, low + 1, falling))
    }

    fn fall(&mut self) {
        if self.rise <= 0 && self.standing() {
            return;
        }
        self.rise = (self.rise - GRAVITY).max(-FASTEST_FALL);
        let x = self.at.x.div_euclid(SUB);
        let mut left = self.rise;
        // A pixel at a time, so nothing is passed through.
        while left != 0 {
            let step = left.clamp(-SUB, SUB);
            let to = self.at.y + step;
            if self.hits(x, to, step < 0) {
                // Rest on top, or stop under what was bumped.
                self.at.y = if step < 0 {
                    (to.div_euclid(SUB) + 1) * SUB
                } else {
                    self.at.y.div_euclid(SUB) * SUB
                };
                // The tyres give a hard landing a bounce.
                self.rise = if step < 0 && self.rise < -BOUNCE_FROM {
                    -self.rise * BOUNCE_KEEPS.0 / BOUNCE_KEEPS.1
                } else {
                    0
                };
                return;
            }
            self.at.y = to;
            left -= step;
        }
    }

    /// The place to draw, `alpha` of the way through the last tick.
    pub fn at_alpha(&self, alpha: f32) -> Pos {
        let mix = |a: i64, b: i64| a + ((b - a) as f64 * f64::from(alpha)) as i64;
        Pos { x: mix(self.was.x, self.at.x), y: mix(self.was.y, self.at.y) }
    }

    /// How far from the back of the parade to the front the tractor is, 0..1.
    pub fn progress(&self) -> f32 {
        let along = (self.at.x / SUB - START) as f32 / (self.parade.length - START) as f32;
        along.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY_W: i64 = SIZES[0].w;
    const TINY_H: i64 = SIZES[0].h;
    use crate::rng::Rng;
    use crate::hazards::CLEARANCE;
    use crate::vehicles::Entry;

    const IDLE: Stick = Stick { up: false, down: false, left: false, right: false, fire: false };
    const RIGHT: Stick = Stick { right: true, ..IDLE };
    const FIRE: Stick = Stick { fire: true, ..IDLE };

    /// One vehicle of kind `kind` at the origin.
    fn single(kind: usize) -> World {
        World::new(Parade { entries: vec![Entry { x: 0, kind, paint: 0 }], length: 100 })
    }

    fn put(w: &mut World, x: i64, y: i64) {
        w.at = Pos { x: x * SUB, y: y * SUB };
        w.was = w.at;
    }

    #[test]
    fn the_tiny_tractor_drives_under_every_kind() {
        for kind in 0..KINDS.len() {
            let mut w = single(kind);
            for _ in 0..200 {
                w.tick(RIGHT);
                assert_eq!(w.at.y, 0);
            }
            assert!(w.at.x / SUB > 100, "stopped under kind {kind} at {}", w.at.x / SUB);
        }
    }

    #[test]
    fn a_full_jump_is_about_45_pixels_and_a_tap_is_less() {
        let peak = |held: u32| {
            let mut w = single(0);
            put(&mut w, -50, 0);
            let mut top = 0;
            for t in 0..80 {
                w.tick(if t < held { FIRE } else { IDLE });
                top = top.max(w.at.y / SUB);
            }
            assert!(w.grounded && w.at.y == 0);
            top
        };
        assert!((42..=46).contains(&peak(60)), "{}", peak(60));
        assert!(peak(2) < 14, "{}", peak(2));
    }

    #[test]
    fn a_hard_landing_bounces_once_and_settles() {
        let mut w = single(0);
        put(&mut w, -50, 40);
        let heights: Vec<i64> = (0..90)
            .map(|_| {
                w.tick(IDLE);
                w.at.y
            })
            .collect();
        let landed = heights.iter().position(|&y| y == 0).unwrap();
        let rebound = heights[landed..].iter().max().unwrap() / SUB;
        assert!((2..=8).contains(&rebound), "{rebound}");
        assert!(w.grounded && w.at.y == 0);
    }

    #[test]
    fn jumping_lands_on_a_trailer_and_rides_there() {
        // The Santa trailer's bed is 24 high.
        let mut w = single(2);
        put(&mut w, -26, 0);
        for t in 0..60 {
            w.tick(Stick { right: t < 50, fire: t < 30, ..IDLE });
        }
        assert!(w.grounded, "{:?}", w.at);
        assert_eq!(w.at.y, 24 * SUB);
    }

    #[test]
    fn the_underside_stops_a_jump() {
        let mut w = single(0);
        put(&mut w, 28, 0);
        for _ in 0..40 {
            w.tick(FIRE);
            assert!(w.at.y <= (18 - TINY_H) * SUB, "{:?}", w.at);
        }
    }

    #[test]
    fn the_cab_overhang_does_not_catch_a_jump_from_behind() {
        for kind in 0..2 {
            let k = KINDS[kind];
            let roof = k.parts.iter().find(|p| p.material == Material::Roof).unwrap();
            // The cab's back wall, and the deck behind it.
            let cab = k.parts.iter().find(|p| p.high == roof.low).unwrap();
            let mut w = single(kind);
            put(&mut w, i64::from(cab.x) - TINY_W, i64::from(cab.low));
            for _ in 0..90 {
                w.tick(Stick { right: w.at.y > i64::from(roof.high) * SUB, fire: true, ..IDLE });
                if w.grounded && w.at.y > i64::from(cab.low) * SUB {
                    break;
                }
            }
            assert_eq!(w.at.y, i64::from(roof.high) * SUB, "kind {kind}: {:?}", w.at);
        }
    }

    #[test]
    fn driving_off_the_edge_falls_to_the_road() {
        let mut w = single(2);
        put(&mut w, 40, 24);
        for _ in 0..80 {
            w.tick(RIGHT);
        }
        assert_eq!(w.at.y, 0);
    }

    /// A hazardous run with no vehicles in the way, `ticks` on, with the
    /// tractor just where the first road hazard of kind `what` is.
    fn meeting(what: Road, y: i64) -> World {
        let mut w = World::with_hazards(Parade { entries: Vec::new(), length: 20_000 }, 5);
        let (_, left, _) = hazards::road(5, hazards::STRETCH, 0, 20_000, 1).find(|(s, ..)| s.what == what).unwrap();
        put(&mut w, left, y);
        w.grounded = y == 0;
        w.tick(IDLE);
        w
    }

    const DOWN: Stick = Stick { down: true, ..IDLE };

    #[test]
    fn coins_buy_size_and_a_hit_shrinks_you_but_keeps_the_money() {
        let mut w = single(0);
        put(&mut w, -50, 0);
        let coins = SIZES[2].coins;
        for _ in 0..coins {
            w.take(What::Coin);
        }
        for _ in 0..3 {
            w.tick(IDLE);
        }
        assert_eq!(w.size, 2);
        for smaller in [1, 0, 0] {
            w.suffer(Effect::Knock);
            w.tick(IDLE);
            assert_eq!((w.size, w.coins, w.pounds), (smaller, coins, coins * COIN_POUNDS));
        }
    }

    #[test]
    fn a_hit_takes_the_latest_part_before_any_size() {
        let mut w = single(0);
        w.growth = 20;
        w.take(What::Lights);
        w.take(What::Horn);
        w.suffer(Effect::Shove);
        assert_eq!((w.worn.clone(), w.growth), (vec![What::Lights], 20));
    }

    #[test]
    fn you_grow_only_where_there_is_room() {
        // Under the bale trailer, which a small tractor cannot be.
        let mut w = single(3);
        put(&mut w, 24, 0);
        w.growth = SIZES[1].coins;
        w.tick(IDLE);
        assert_eq!(w.size, 0);
        put(&mut w, -50, 0);
        w.tick(IDLE);
        assert_eq!(w.size, 1);
    }

    #[test]
    fn only_the_tiny_tractor_gets_under_everything() {
        let under = |size: usize, kind: usize| {
            let mut w = single(kind);
            w.size = size;
            w.growth = SIZES[size].coins;
            for _ in 0..220 {
                w.tick(RIGHT);
            }
            w.at.x / SUB > 100
        };
        for kind in 0..KINDS.len() {
            assert!(under(0, kind), "{kind}");
            assert!(!under(3, kind), "{kind}");
        }
    }

    #[test]
    fn every_size_can_get_from_the_back_to_the_front() {
        for (year, size) in crate::levels::YEARS.iter().flat_map(|y| (0..SIZES.len()).map(move |s| (y, s))) {
            let mut w = World::new(Parade::of_vehicles(year.seed, year.vehicles));
            w.growth = SIZES[size].coins;
            w.size = size;
            let mut rng = Rng::new(5);
            let (mut stick, mut best, mut since, mut backing) = (RIGHT, 0, 0, 0);
            for t in 0..600_000 {
                // Drive on, hopping at odd moments; now and then reverse out of
                // a dead end, sometimes a long way.
                if t % 20 == 0 {
                    if backing == 0 && rng.below(30) == 0 {
                        backing = 1 + rng.below(12);
                    }
                    let back = backing > 0;
                    backing = backing.saturating_sub(1);
                    stick = Stick { right: !back, left: back, fire: rng.below(3) > 0, ..IDLE };
                }
                w.tick(stick);
                since += 1;
                if w.at.x > best {
                    (best, since) = (w.at.x, 0);
                }
                assert!(since < 100_000, "size {size} is stuck at {}", best / SUB);
                if best / SUB >= w.parade.length {
                    break;
                }
            }
            assert!(best / SUB >= w.parade.length, "size {size}");
        }
    }

    #[test]
    fn jumping_the_antlered_sheep_steals_them_and_only_that_sheep() {
        let mut w = World::with_hazards(Parade { entries: Vec::new(), length: 4000 }, 5);
        let sheep = w.antler_sheep().unwrap();
        let (_, left, _) = hazards::road(5, w.stretch, 0, 20_000, 0).find(|&(.., n)| n == sheep).unwrap();
        put(&mut w, left, 30);
        w.grounded = false;
        w.from_road = false;
        w.tick(IDLE);
        assert!(!w.stolen, "from a vehicle does not count");
        let left = left - w.travelled();
        put(&mut w, left, 30);
        w.from_road = true;
        w.tick(IDLE);
        assert!(w.stolen && w.worn == [What::Antlers]);
    }

    #[test]
    fn with_antlers_every_size_goes_under_every_kind_and_it_settles_after() {
        for kind in 0..KINDS.len() {
            for size in 0..SIZES.len() {
                let mut w = single(kind);
                w.size = size;
                w.growth = SIZES[size].coins;
                w.worn = vec![What::Antlers];
                for _ in 0..300 {
                    w.tick(RIGHT);
                    assert_eq!(w.at.y, 0, "kind {kind} size {size}");
                    assert!(!w.hits(w.at.x.div_euclid(SUB), w.at.y, false));
                }
                assert!(w.at.x / SUB > 140, "kind {kind} size {size}: {}", w.at.x / SUB);
                assert_eq!(w.lift, [0]);
            }
        }
    }

    #[test]
    fn losing_the_antlers_underneath_does_not_drop_the_vehicle_on_you() {
        let mut w = single(3);
        w.size = 3;
        w.growth = SIZES[3].coins;
        w.worn = vec![What::Antlers];
        put(&mut w, -50, 0);
        while w.at.x / SUB < 20 {
            w.tick(RIGHT);
        }
        w.worn.clear();
        for _ in 0..30 {
            w.tick(IDLE);
            assert!(w.lift[0] > 0 || w.size < 3);
            assert!(!w.hits(w.at.x.div_euclid(SUB), w.at.y, false));
        }
    }

    #[test]
    fn losing_the_antlers_anywhere_underneath_never_traps_you() {
        for kind in 0..KINDS.len() {
            for size in 1..SIZES.len() {
                for lost_at in (-10..KINDS[kind].length as i64).step_by(3) {
                    for onwards in [true, false] {
                        let mut w = single(kind);
                        w.size = size;
                        w.growth = SIZES[size].coins;
                        w.worn = vec![What::Antlers];
                        put(&mut w, -60, 0);
                        while w.at.x / SUB < lost_at {
                            w.tick(RIGHT);
                        }
                        w.worn.clear();
                        let stick = Stick { right: onwards, left: !onwards, ..IDLE };
                        for _ in 0..300 {
                            w.tick(stick);
                        }
                        let x = w.at.x.div_euclid(SUB);
                        let out = if onwards { x > i64::from(KINDS[kind].length) } else { x < -30 };
                        assert!(out, "kind {kind} size {size} lost at {lost_at}, stuck at {x}");
                    }
                }
            }
        }
    }

    #[test]
    fn you_never_grow_where_part_of_the_vehicle_would_wall_you_in() {
        for kind in 0..KINDS.len() {
            for size in 1..SIZES.len() {
                for at in 0..KINDS[kind].length as i64 {
                    let mut w = single(kind);
                    w.size = size - 1;
                    w.growth = SIZES[size - 1].coins;
                    put(&mut w, at, 0);
                    if w.hits(at, 0, false) {
                        continue;
                    }
                    w.growth = SIZES[size].coins;
                    w.tick(IDLE);
                    if w.size == size {
                        for _ in 0..300 {
                            w.tick(Stick { left: true, ..IDLE });
                        }
                        assert!(w.at.x / SUB < -30, "kind {kind} size {size} grew at {at}");
                    }
                }
            }
        }
    }

    #[test]
    fn touching_a_vehicle_even_for_a_bounce_gets_you_past_marshals() {
        // A hard landing on the bale trailer, and straight off again.
        let mut w = single(3);
        put(&mut w, 2, 90);
        w.grounded = false;
        w.from_road = true;
        while w.rise <= 0 {
            w.tick(IDLE);
        }
        assert!(!w.grounded || w.at.y > 0);
        w.tick(FIRE);
        assert!(!w.from_road, "after bouncing off a trailer");
        // Thrown up by the snowman.
        let mut w = World { road: Some(5), ..single(3) };
        put(&mut w, 15, 64);
        w.grounded = false;
        w.from_road = true;
        for _ in 0..20 {
            w.tick(IDLE);
        }
        assert!(!w.from_road, "after bouncing off an inflatable");
    }

    #[test]
    fn what_happens_can_be_heard() {
        let mut w = single(0);
        put(&mut w, -50, 0);
        w.tick(FIRE);
        assert_eq!(w.events, [Event::Jump]);
        let heard: Vec<Event> = (0..80).flat_map(|_| {
            w.tick(IDLE);
            w.events.clone()
        })
        .collect();
        assert!(heard.contains(&Event::Land));
    }

    #[test]
    fn carols_are_loudest_close_to() {
        let w0 = World::new(Parade::of_vehicles(1987, 40));
        let e = w0.parade.entries.iter().find(|e| !KINDS[e.kind].towed).unwrap();
        let heard = |away: i64| {
            let mut w = w0.clone();
            put(&mut w, e.x + i64::from(KINDS[e.kind].length) / 2 - 9 - away, 0);
            w.carol()
        };
        assert!(heard(0).unwrap().1 > heard(100).unwrap().1);
        assert_eq!(heard(400), None);
    }

    #[test]
    fn the_horn_clears_the_road_ahead() {
        let mut w = World::with_hazards(Parade { entries: Vec::new(), length: 20_000 }, 5);
        let (_, left, n) = hazards::road(5, hazards::STRETCH, 0, 20_000, 0).find(|(s, ..)| s.what == Road::Marshal).unwrap();
        put(&mut w, left - 100, 0);
        w.take(What::Horn);
        w.tick(DOWN);
        assert!(w.cleared.contains(&n));
        assert_eq!(w.blasts, BLASTS - 1);
        for _ in 0..120 {
            w.tick(RIGHT);
        }
        assert!(w.at.x / SUB > left - w.travelled());
    }

    #[test]
    fn santas_boost_is_fast_and_safe() {
        let mut w = meeting(Road::Sheep, 0);
        w.take(What::SantaHat);
        let x = w.at.x;
        w.tick(RIGHT);
        assert_eq!(w.at.x - x, BOOSTED);
        assert_eq!(w.sliding, 0);
    }

    #[test]
    fn full_lights_stream_in_only_the_coins_you_have_passed() {
        let mut w = single(0);
        put(&mut w, 1000, 0);
        let coin = |x| Item { what: What::Coin, x, y: 80 };
        w.items = vec![coin(200), coin(900), coin(990), coin(1060)];
        w.take(What::Star);
        for _ in 0..LIT {
            w.tick(IDLE);
        }
        assert_eq!(w.coins, 3);
        assert_eq!(w.items.iter().map(|i| i.x).collect::<Vec<_>>(), [1060]);
        assert!(w.flyers.is_empty());
    }

    #[test]
    fn road_coins_move_with_the_dotted_line_and_can_be_had() {
        let mut w = World::with_hazards(Parade { entries: Vec::new(), length: 20_000 }, 5);
        w.mercy = 100_000;
        let first = |w: &World| w.road_coins(-200, 2000)[0];
        let (n, before) = first(&w);
        for _ in 0..100 {
            w.tick(IDLE);
        }
        // The parade goes 50 pixels, and the line four fifths of that.
        assert_eq!(first(&w), (n, before - 40));
        // Drive at it; never mind the marshals.
        for _ in 0..2000 {
            w.from_road = false;
            w.tick(RIGHT);
            if w.had.contains(&n) {
                break;
            }
        }
        assert!(w.had.contains(&n), "{:?}", w.had);
        assert!(w.coins > 0);
    }

    #[test]
    fn each_road_hazard_has_its_effect() {
        assert!(meeting(Road::Sheep, 0).sliding > 0);
        assert!(meeting(Road::Dog, 0).sliding > 0);
        assert!(meeting(Road::Lamp, CLEARANCE).sliding > 0);
        // The road is clear under a lamp's arm.
        assert_eq!(meeting(Road::Lamp, 0).mercy, 0);
    }

    #[test]
    fn a_hazard_knocks_you_back_every_time() {
        let mut w = meeting(Road::Sheep, 0);
        let hit = w.at;
        while w.sliding > 0 {
            w.tick(IDLE);
        }
        w.tick(IDLE);
        // Straight back to it.
        let travelled = w.travelled();
        let seed = w.road.unwrap();
        let (_, left, _) = hazards::road(seed, w.stretch, 0, 20_000, w.ticks).find(|(s, ..)| s.what == Road::Sheep).unwrap();
        put(&mut w, left - travelled, 0);
        w.tick(IDLE);
        assert!(w.sliding > 0, "{hit:?}");
    }

    #[test]
    fn a_pothole_slows_you_only_on_the_road() {
        assert!(meeting(Road::Pothole, 0).crawling > 0);
        assert_eq!(meeting(Road::Pothole, 5).crawling, 0);
    }

    #[test]
    fn a_knock_slides_you_back_whatever_you_press() {
        let mut w = single(0);
        put(&mut w, 200, 0);
        w.suffer(Effect::Knock);
        for _ in 0..KNOCK.0 {
            w.tick(RIGHT);
        }
        assert_eq!(w.at.x / SUB, 200 - 80);
        w.tick(RIGHT);
        assert_eq!(w.at.x / SUB, 200 - 79);
    }

    #[test]
    fn a_marshal_stops_you_on_the_road_but_can_be_jumped_clear() {
        // Whether you get past, jumping when `gap` short of him.
        let run = |size: usize, gap: Option<i64>| {
            let mut w = World::with_hazards(Parade { entries: Vec::new(), length: 20_000 }, 5);
            let (_, left, n) = hazards::road(5, hazards::STRETCH, 0, 20_000, 0)
                .find(|(s, ..)| s.what == Road::Marshal)
                .unwrap();
            // Nothing else on the road matters here.
            w.cleared = hazards::road(5, hazards::STRETCH, 0, 20_000, 0).map(|c| c.2).filter(|&o| o != n).collect();
            w.size = size;
            w.growth = items::prices(20_000)[size];
            w.coins = 0;
            put(&mut w, left - 80, 0);
            for _ in 0..90 {
                let near = left - w.travelled() - (w.at.x / SUB + w.body().0);
                let fire = gap.is_some_and(|g| near <= g) && (w.grounded || w.rise > 0);
                w.tick(Stick { right: true, fire, ..IDLE });
            }
            w.at.x / SUB > left - w.travelled()
        };
        for size in 0..SIZES.len() {
            assert!(!run(size, None), "size {size} drove through");
            assert!(run(size, Some(20)), "size {size} could not jump him");
        }
    }

    #[test]
    fn an_inflatable_bounces_you() {
        // The bale trailer's snowman stands 45 up, 24 along.
        let mut w = World { road: Some(5), ..single(3) };
        put(&mut w, 15, 64);
        let mut top = 0;
        for _ in 0..60 {
            w.tick(IDLE);
            top = top.max(w.at.y / SUB);
        }
        assert!(top > 80, "{top}");
    }

    #[test]
    fn a_snowball_stuns_if_you_stay_put_and_misses_if_you_move() {
        let run = |stick: Stick| {
            let mut w = World::with_hazards(Parade { entries: Vec::new(), length: 20_000 }, 5);
            put(&mut w, 40, 0);
            w.mercy = 0;
            w.snowball = Some(Snowball { x: 49, y: 6, age: 0 });
            (0..100).any(|_| {
                w.tick(stick);
                w.stunned > 0
            })
        };
        assert!(run(IDLE));
        assert!(!run(Stick { left: true, ..IDLE }));
    }

    #[test]
    fn random_play_with_hazards_stays_out_of_vehicles() {
        let mut w = World::with_hazards(Parade::new(3, 30), 4);
        let mut rng = Rng::new(11);
        let mut stick = IDLE;
        for t in 0..40_000 {
            if t % 12 == 0 {
                let right = rng.below(4) > 0;
                stick = Stick { right, left: !right, fire: rng.below(2) == 0, ..IDLE };
            }
            w.tick(stick);
            assert!(!w.hits(w.at.x.div_euclid(SUB), w.at.y, false), "tick {t}: {:?}", w.at);
        }
    }

    #[test]
    fn random_play_never_gets_inside_a_vehicle() {
        let mut w = World::new(Parade::new(3, 30));
        let mut rng = Rng::new(9);
        let mut stick = IDLE;
        let mut climbed = 0;
        for t in 0..40_000 {
            if t % 12 == 0 {
                let right = rng.below(3) > 0;
                stick = Stick { right, left: !right, fire: rng.below(2) == 0, ..IDLE };
            }
            w.tick(stick);
            assert!(!w.hits(w.at.x.div_euclid(SUB), w.at.y, false), "tick {t}: {:?}", w.at);
            climbed = climbed.max(w.at.y / SUB);
        }
        assert!(climbed > 40, "never got high: {climbed}");
    }
}
