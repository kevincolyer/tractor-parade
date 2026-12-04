//! The simulation: your tractor among the vehicles. Pure and deterministic.
//!
//! Positions are in the parade's own frame, in 1/SUB of a pixel: `x` towards
//! the front, `y` up from the road. The vehicles do not move in this frame;
//! the road does.

use crate::input::Stick;
use crate::vehicles::{KINDS, Material, Parade};
use crate::video::SUB;

/// The tiny tractor's size, in pixels. It fits under every vehicle.
pub const TINY_W: i64 = 18;
pub const TINY_H: i64 = 13;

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
    jump_wanted: u32,
    fire_was: bool,
}

impl World {
    pub fn new(parade: Parade) -> Self {
        let at = Pos { x: START * SUB, y: 0 };
        Self { parade, at, was: at, rise: 0, grounded: true, airborne_for: 0, jump_wanted: 0, fire_was: false }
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
        if stick.fire && !self.fire_was {
            self.jump_wanted = BUFFER;
        }
        self.fire_was = stick.fire;

        if self.jump_wanted > 0 && (self.grounded || self.airborne_for < GRACE) {
            self.rise = JUMP;
            self.jump_wanted = 0;
            self.grounded = false;
            self.airborne_for = GRACE;
        }
        self.jump_wanted = self.jump_wanted.saturating_sub(1);
        if !stick.fire && self.rise > CUT {
            self.rise = CUT;
        }

        let drive = (i64::from(stick.right) - i64::from(stick.left)) * DRIVE;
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
        } else {
            self.airborne_for = self.airborne_for.saturating_add(1);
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
