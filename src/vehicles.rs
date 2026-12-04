//! The parade's vehicles. Each is a list of boxes and wheels, so what is drawn
//! is also what will be solid when the player climbs and drives underneath.
//!
//! Vehicles face right, towards the front of the parade. `x` runs from the back
//! of the vehicle and heights are measured up from the road.

use crate::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Paint,
    Glass,
    Metal,
    Wood,
    Bale,
}

/// A box from `x` rightwards, between `low` and `high` above the road.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub x: i32,
    pub low: i32,
    pub w: i32,
    pub high: i32,
    pub material: Material,
}

#[derive(Clone, Copy, Debug)]
pub struct Wheel {
    pub x: i32,
    pub r: i32,
}

/// Decorations, standing at `x` on top of something `low` above the road.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    Santa,
    Reindeer,
    Tree,
    Snowman,
}

pub struct Kind {
    pub length: i32,
    pub parts: &'static [Part],
    pub wheels: &'static [Wheel],
    pub props: &'static [(Prop, i32, i32)],
    /// Where the exhaust pipe ends, and the beacon sits.
    pub exhaust: Option<(i32, i32)>,
    pub beacon: Option<(i32, i32)>,
}

const fn part(x: i32, low: i32, w: i32, high: i32, material: Material) -> Part {
    Part { x, low, w, high, material }
}

const fn wheel(x: i32, r: i32) -> Wheel {
    Wheel { x, r }
}

use Material::{Bale, Glass, Metal, Paint, Wood};

/// A classic tractor.
const CLASSIC: Kind = Kind {
    length: 62,
    parts: &[
        part(4, 18, 54, 30, Paint),
        part(10, 30, 24, 56, Paint),
        part(13, 36, 18, 51, Glass),
        part(8, 56, 28, 59, Metal),
        part(56, 20, 4, 28, Metal),
    ],
    wheels: &[wheel(16, 15), wheel(50, 9)],
    props: &[],
    exhaust: Some((44, 48)),
    beacon: Some((20, 60)),
};

/// A big modern tractor, high off the road.
const GIANT: Kind = Kind {
    length: 82,
    parts: &[
        part(6, 26, 70, 40, Paint),
        part(44, 40, 30, 44, Paint),
        part(14, 40, 30, 70, Paint),
        part(17, 44, 24, 66, Glass),
        part(12, 70, 34, 74, Metal),
        part(76, 24, 5, 38, Metal),
    ],
    wheels: &[wheel(21, 21), wheel(65, 14)],
    props: &[],
    exhaust: Some((48, 64)),
    beacon: Some((28, 75)),
};

/// A flat trailer carrying Santa and a tree.
const SANTA_TRAILER: Kind = Kind {
    length: 76,
    parts: &[
        part(2, 18, 68, 24, Wood),
        part(2, 24, 3, 30, Wood),
        part(67, 24, 3, 30, Wood),
        part(70, 19, 6, 21, Metal),
    ],
    wheels: &[wheel(22, 9), wheel(42, 9)],
    props: &[(Prop::Santa, 26, 24), (Prop::Tree, 52, 24)],
    exhaust: None,
    beacon: None,
};

/// A trailer stacked with bales, with inflatables on top.
const BALE_TRAILER: Kind = Kind {
    length: 72,
    parts: &[
        part(2, 16, 64, 21, Wood),
        part(4, 21, 20, 33, Bale),
        part(24, 21, 20, 33, Bale),
        part(44, 21, 20, 33, Bale),
        part(14, 33, 20, 45, Bale),
        part(34, 33, 20, 45, Bale),
        part(66, 17, 6, 19, Metal),
    ],
    wheels: &[wheel(18, 8), wheel(50, 8)],
    props: &[(Prop::Snowman, 24, 45), (Prop::Reindeer, 46, 45)],
    exhaust: None,
    beacon: None,
};

/// A loader with its arm up, holding a tree aloft.
const LOADER: Kind = Kind {
    length: 80,
    parts: &[
        part(4, 16, 50, 28, Paint),
        part(8, 28, 24, 50, Paint),
        part(11, 33, 18, 46, Glass),
        part(32, 40, 30, 44, Metal),
        part(60, 28, 4, 44, Metal),
        part(60, 26, 18, 30, Metal),
    ],
    wheels: &[wheel(14, 11), wheel(46, 11)],
    props: &[(Prop::Tree, 69, 30)],
    exhaust: Some((36, 38)),
    beacon: Some((18, 51)),
};

pub const KINDS: [&Kind; 5] = [&CLASSIC, &GIANT, &SANTA_TRAILER, &BALE_TRAILER, &LOADER];

/// A vehicle's place in the parade.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub x: i64,
    pub kind: usize,
    pub paint: usize,
}

/// A line of vehicles, the first at the back, `length` pixels from end to end.
pub struct Parade {
    pub entries: Vec<Entry>,
    pub length: i64,
}

impl Parade {
    pub fn new(seed: u64, count: usize) -> Self {
        let mut rng = Rng::new(seed);
        let mut x = 0;
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            // Every kind turns up early; after that, any may follow.
            let kind = if i < KINDS.len() { i } else { rng.below(KINDS.len() as u32) as usize };
            entries.push(Entry { x, kind, paint: rng.below(5) as usize });
            x += i64::from(KINDS[kind].length + 14 + rng.below(30) as i32);
        }
        Self { entries, length: x }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_and_wheels_fit_within_their_vehicle() {
        for k in KINDS {
            for p in k.parts {
                assert!(p.x >= 0 && p.x + p.w <= k.length && p.low < p.high, "{p:?}");
            }
            for w in k.wheels {
                assert!(w.x - w.r >= 0 && w.x + w.r <= k.length, "{w:?}");
            }
        }
    }

    #[test]
    fn vehicles_never_overlap() {
        let p = Parade::new(1, 100);
        for pair in p.entries.windows(2) {
            assert!(pair[0].x + i64::from(KINDS[pair[0].kind].length) < pair[1].x);
        }
    }
}
