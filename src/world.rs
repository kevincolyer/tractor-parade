//! The simulation: your tractor among the vehicles. Pure and deterministic.
//!
//! Positions are in the parade's own frame, in 1/SUB of a pixel: `x` towards
//! the front, `y` up from the road. The vehicles do not move in this frame;
//! the road does.

use crate::hazards::{self, Effect, Road, Snowball};
use crate::input::Stick;
use crate::rng::Rng;
use crate::vehicles::{KINDS, Material, Parade};
use crate::video::SUB;

/// The tiny tractor's size, in pixels. It fits under every vehicle.
pub const TINY_W: i64 = 18;
pub const TINY_H: i64 = 13;

/// How fast the parade moves along its route, per tick: half a pixel.
pub const PARADE: i64 = SUB / 2;

/// A jolt's hop and push back, and how long you crawl after it.
const HOP: i64 = SUB * 3 / 2;
const CRAWL: u32 = 60;
const JOLT: (u32, i64) = (20, SUB * 3 / 2);
/// How long a snowball stuns you.
const STUNNED: u32 = 40;
/// Ticks and speed of being pushed back.
const SHOVE: (u32, i64) = (45, SUB * 2);
/// An inflatable's backward bounce.
const REBOUND: (u32, i64) = (20, SUB * 3 / 2);
const KNOCK: (u32, i64) = (40, SUB * 2);
/// Ticks after a mishap in which nothing else can happen.
const MERCY: u32 = 90;
/// How hard an inflatable throws you up.
const BOING: i64 = SUB * 3;
/// How hard smoke pushes you back.
const SMOKE_PUSH: i64 = SUB / 2;
/// Ticks between snowballs: the least, and how many more it may be.
const THROW: (u32, u32) = (360, 360);

/// Speed along the parade, each way.
const DRIVE: i64 = SUB;
/// Take-off speed and gravity: a jump of about 45 pixels lasting 54 ticks.
const JUMP: i64 = SUB * 27 / 8;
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

pub struct World {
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
    pub snowball: Option<Snowball>,
    next_throw: u32,
    rng: Rng,
    bounces: u32,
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
        Self {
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
            snowball: None,
            next_throw: THROW.0,
            rng: Rng::new(1),
            bounces: 0,
            stunned: 0,
            sliding: 0,
            slide: 0,
            crawling: 0,
            mercy: 0,
        }
    }

    /// A run with all the hazards, laid out from `seed`.
    pub fn with_hazards(parade: Parade, seed: u64) -> Self {
        Self { road: Some(seed), rng: Rng::new(seed), ..Self::new(parade) }
    }

    /// Whether a tractor with its back at `x` and wheels at `y` (whole pixels)
    /// would be inside any vehicle. A cab roof counts only for a tractor
    /// coming down on to its top (`falling`).
    pub fn blocked(&self, x: i64, y: i64, falling: bool) -> bool {
        if y < 0 {
            return true;
        }
        let entries = &self.parade.entries;
        // Vehicles are in order, so only those near need looking at.
        let from = entries.partition_point(|e| e.x + i64::from(KINDS[e.kind].length) <= x);
        entries[from..].iter().take_while(|e| e.x < x + TINY_W).any(|e| {
            KINDS[e.kind].parts.iter().any(|p| {
                let left = e.x + i64::from(p.x);
                let across = x < left + i64::from(p.w) && x + TINY_W > left;
                let up = if p.material == Material::Roof {
                    falling && y == i64::from(p.high) - 1
                } else {
                    y < i64::from(p.high) && y + TINY_H > i64::from(p.low)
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
        // Stunned or sliding, the controls do nothing.
        let helpless = self.stunned > 0 || self.sliding > 0;
        let stick = if helpless { Stick::default() } else { stick };
        let sliding = self.sliding > 0;
        for timer in [&mut self.stunned, &mut self.sliding, &mut self.crawling, &mut self.mercy] {
            *timer = timer.saturating_sub(1);
        }
        if stick.fire && !self.fire_was {
            self.jump_wanted = BUFFER;
        }
        self.fire_was = stick.fire;

        if self.jump_wanted > 0 && (self.grounded || self.airborne_for < GRACE) {
            self.rise = JUMP;
            self.jumping = true;
            self.jump_wanted = 0;
            self.grounded = false;
            self.airborne_for = GRACE;
        }
        self.jump_wanted = self.jump_wanted.saturating_sub(1);
        if self.jumping && !stick.fire && self.rise > CUT {
            self.rise = CUT;
        }

        let speed = if self.crawling > 0 { DRIVE / 2 } else { DRIVE };
        let mut drive = (i64::from(stick.right) - i64::from(stick.left)) * speed;
        if sliding {
            drive = -self.slide;
        }
        self.drive(drive);
        self.fall();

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
        if self.road.is_some() {
            self.hazards();
        }
    }

    /// How far the parade has gone along the road, in whole pixels.
    pub fn travelled(&self) -> i64 {
        self.ticks as i64 * PARADE / SUB
    }

    /// Whether the tractor overlaps a box: left edge, width, and the heights
    /// it fills, in whole pixels in the parade.
    fn touches(&self, left: i64, w: i64, low: i64, high: i64) -> bool {
        let (x, y) = (self.at.x.div_euclid(SUB), self.at.y.div_euclid(SUB));
        x < left + w && x + TINY_W > left && y < high && y + TINY_H > low
    }

    /// Whether the tractor is in a belch of smoke.
    pub fn in_smoke(&self) -> bool {
        self.parade.entries.iter().any(|e| {
            let Some((px, py)) = KINDS[e.kind].exhaust else { return false };
            hazards::belch(e.x, self.ticks).is_some()
                && self.touches(
                    e.x + i64::from(px) - hazards::SMOKE_BACK,
                    hazards::SMOKE_BACK,
                    i64::from(py),
                    i64::from(py) + hazards::SMOKE_HIGH,
                )
        })
    }

    fn hazards(&mut self) {
        self.snow();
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
        let met = hazards::road(seed, x, x + TINY_W, self.ticks)
            .filter(|(s, _)| s.effect != Effect::Block)
            .find(|(s, left)| self.touches(left - travelled, s.w, s.low, s.high))
            .map(|(s, _)| (s.what, s.effect));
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
            self.grounded = false;
            if self.bounces.is_multiple_of(3) {
                self.slide_back(REBOUND);
            }
        }
    }

    /// A marshal is a wall to anyone who has not climbed on to a vehicle,
    /// however high they jump. He comes with the road, so you must go back.
    fn marshals(&mut self) {
        let Some(seed) = self.road else { return };
        if !self.from_road {
            return;
        }
        let travelled = self.travelled();
        let x = self.at.x.div_euclid(SUB) + travelled;
        let wall = hazards::road(seed, x, x + TINY_W, self.ticks)
            .find(|(s, _)| s.effect == Effect::Block)
            .map(|(_, left)| left - travelled);
        if let Some(left) = wall {
            self.drive((left - TINY_W) * SUB - self.at.x);
        }
    }

    fn slide_back(&mut self, (ticks, speed): (u32, i64)) {
        self.sliding = ticks;
        self.slide = speed;
        self.mercy = ticks + MERCY;
    }

    fn on_inflatable(&self) -> bool {
        self.parade.entries.iter().any(|e| {
            KINDS[e.kind].props.iter().any(|&(prop, px, low)| {
                hazards::inflatable(prop).is_some_and(|(dx, w, h)| {
                    self.touches(e.x + i64::from(px) + dx, w, i64::from(low), i64::from(low) + h)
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
                self.mercy = STUNNED + MERCY;
                self.snowball = None;
            } else {
                self.snowball = (ball.age < hazards::FLIGHT + 20 && y > -4).then_some(ball);
            }
        }
        self.next_throw = self.next_throw.saturating_sub(1);
        if self.next_throw == 0 {
            self.next_throw = THROW.0 + self.rng.below(THROW.1);
            self.snowball = Some(Snowball {
                x: self.at.x.div_euclid(SUB) + TINY_W / 2,
                y: self.at.y.div_euclid(SUB) + TINY_H / 2,
                age: 0,
            });
        }
    }

    fn suffer(&mut self, effect: Effect) {
        match effect {
            Effect::Jolt => {
                self.slide_back(JOLT);
                self.crawling = CRAWL;
                self.rise = HOP;
                self.jumping = false;
                self.grounded = false;
            }
            Effect::Shove => self.slide_back(SHOVE),
            Effect::Knock => {
                self.slide_back(KNOCK);
                // Knocked off whatever you were doing.
                self.rise = self.rise.min(0);
            }
            // Dealt with as a wall.
            Effect::Block => {}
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
        let (_, left) = hazards::road(5, 0, 20_000, 1).find(|(s, _)| s.what == what).unwrap();
        put(&mut w, left, y);
        w.grounded = y == 0;
        w.tick(IDLE);
        w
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
    fn a_marshal_cannot_be_jumped_but_can_be_passed_from_a_vehicle() {
        let run = |from_road: bool| {
            let mut w = World::with_hazards(Parade { entries: Vec::new(), length: 20_000 }, 5);
            let (_, left) = hazards::road(5, 0, 20_000, 0).find(|(s, _)| s.what == Road::Marshal).unwrap();
            put(&mut w, left - 30, 0);
            w.from_road = from_road;
            if !from_road {
                put(&mut w, left - 30, 40);
                w.grounded = false;
            }
            for _ in 0..40 {
                w.tick(Stick { right: true, fire: from_road, ..IDLE });
            }
            let marshal = left - w.travelled();
            w.at.x / SUB > marshal
        };
        assert!(!run(true));
        assert!(run(false));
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
