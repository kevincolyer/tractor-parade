// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! What can go wrong: where each hazard is and what it does. Pure.
//!
//! Road hazards stand on the road, so in the parade's frame they drift towards
//! the back. They are placed in "road" coordinates: the parade position plus
//! how far the parade has travelled.

use crate::rng::Rng;
use crate::vehicles::Prop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    Pothole,
    Bump,
    Sheep,
    Dog,
    Marshal,
    Lamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Hop back, then crawl for a while.
    Jolt,
    /// Cannot be passed from the road at all.
    Block,
    /// Pushed well back.
    Shove,
    /// Knocked a long way back.
    Knock,
}

pub struct Spec {
    pub what: Road,
    pub w: i64,
    /// The heights above the road that it fills.
    pub low: i64,
    pub high: i64,
    pub effect: Effect,
}

const fn spec(what: Road, w: i64, low: i64, high: i64, effect: Effect) -> Spec {
    Spec { what, w, low, high, effect }
}

/// Street lamps' arms clear every vehicle, but not someone riding the tall ones.
pub const CLEARANCE: i64 = 78;
const SKY: i64 = 400;

pub const ROAD: [Spec; 6] = [
    spec(Road::Pothole, 12, 0, 1, Effect::Jolt),
    spec(Road::Bump, 10, 0, 3, Effect::Jolt),
    spec(Road::Sheep, 16, 0, 11, Effect::Shove),
    spec(Road::Dog, 12, 0, 8, Effect::Shove),
    spec(Road::Marshal, 8, 0, 20, Effect::Block),
    spec(Road::Lamp, 20, CLEARANCE, SKY, Effect::Knock),
];

/// The first year's stretch of road, each holding one hazard.
pub const STRETCH: i64 = 170;
const CLEAR_UNTIL: i64 = 260;
/// How far the dog runs either side of its place.
const DOG_RUN: i64 = 24;

/// The hazard in stretch `n`: which, and its left edge on the road.
fn place(seed: u64, long: i64, n: i64) -> (usize, i64) {
    let mut rng = Rng::new(seed ^ (n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    rng.next();
    let which = rng.below(ROAD.len() as u32) as usize;
    (which, n * long + i64::from(rng.below((long - 80) as u32)))
}

/// Road hazards with any part between road positions `from` and `to`.
pub fn road(seed: u64, long: i64, from: i64, to: i64, ticks: u64) -> impl Iterator<Item = (&'static Spec, i64, i64)> {
    let first = (from.div_euclid(long) - 1).max(0);
    (first..=to.div_euclid(long) + 1).filter_map(move |n| {
        let (which, mut x) = place(seed, long, n);
        let spec = &ROAD[which];
        if x < CLEAR_UNTIL {
            return None;
        }
        if spec.what == Road::Dog {
            // To and fro, a pixel every other tick.
            let step = (ticks / 2) as i64 % (DOG_RUN * 4);
            x += (step - DOG_RUN * 2).abs() - DOG_RUN;
        }
        (x + spec.w > from && x < to).then_some((spec, x, n))
    })
}

/// An inflatable's solid part: its left edge from its place, width and height.
pub fn inflatable(prop: Prop) -> Option<(i64, i64, i64)> {
    match prop {
        Prop::Santa => Some((-5, 11, 19)),
        Prop::Reindeer => Some((-7, 16, 15)),
        Prop::Snowman => Some((-5, 11, 18)),
        Prop::Tree => None,
    }
}

/// Some exhausts belch thick smoke now and then. How far into a belch the
/// vehicle at `x` is, if it is in one.
pub fn belch(x: i64, ticks: u64) -> Option<u64> {
    if (x / 7) % 3 != 0 {
        return None;
    }
    let t = (ticks + x as u64) % 240;
    (t < SMOKE_TICKS).then_some(t)
}

pub const SMOKE_TICKS: u64 = 90;
/// The cloud, from the top of the pipe: it trails back and upwards.
pub const SMOKE_BACK: i64 = 40;
pub const SMOKE_HIGH: i64 = 24;

/// A snowball lobbed at where you were.
#[derive(Clone, Copy, Debug)]
pub struct Snowball {
    /// Where it is aimed, in whole pixels in the parade.
    pub x: i64,
    pub y: i64,
    pub age: i64,
}

/// Ticks from the throw to reaching the aim.
pub const FLIGHT: i64 = 70;

impl Snowball {
    /// Its centre: thrown from ahead, in an arc, and on past the aim.
    pub fn at(&self) -> (i64, i64) {
        let left = FLIGHT - self.age;
        let arc = left * self.age * 36 / (FLIGHT * FLIGHT / 4);
        (self.x + left * 2, self.y + arc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_is_clear_and_every_road_hazard_turns_up() {
        assert!(road(1, STRETCH, -400, CLEAR_UNTIL, 0).next().is_none());
        let all: Vec<_> = road(1, STRETCH, 0, 12_000, 0).map(|(s, ..)| s.what).collect();
        for s in &ROAD {
            assert!(all.contains(&s.what), "{:?}", s.what);
        }
    }

    #[test]
    fn road_hazards_never_overlap() {
        for (long, ticks) in [(170, 0), (170, 96), (135, 48), (135, 144)] {
            let all: Vec<_> = road(7, long, 0, 12_000, ticks).collect();
            for pair in all.windows(2) {
                assert!(pair[0].1 + pair[0].0.w < pair[1].1, "{ticks}");
            }
        }
    }

    #[test]
    fn a_snowball_arrives_where_it_was_aimed() {
        let s = Snowball { x: 100, y: 20, age: FLIGHT };
        assert_eq!(s.at(), (100, 20));
        assert!(Snowball { age: 0, ..s }.at().0 > 200);
    }
}
