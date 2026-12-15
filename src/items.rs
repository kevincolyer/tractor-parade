// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! What there is to collect, and where it is. Pure.

use crate::hazards;
use crate::rng::Rng;
use crate::vehicles::{Entry, KINDS, Material, Parade};
use crate::video::SUB;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Coin,
    /// Parts to steal and wear.
    Lights,
    Horn,
    Tree,
    /// Rudolph's antlers, worn by one sheep: with them you fit under anything.
    Antlers,
    /// Power-ups.
    SantaHat,
    Star,
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub what: What,
    /// Its centre in the parade, in whole pixels.
    pub x: i64,
    pub y: i64,
}

/// An item is this far from its centre to its edge.
pub const R: i64 = 4;

/// The tractor sizes, smallest first: width, height, and the coins that buy it
/// in a parade `USUAL_LENGTH` long.
pub struct Size {
    pub w: i64,
    pub h: i64,
    pub coins: u32,
    /// Take-off speed, in eighths of a pixel a tick.
    pub jump: i64,
    /// How much of an animal's shove it feels, in quarters.
    pub shoved: i64,
}

const fn size(w: i64, h: i64, coins: u32, jump: i64, shoved: i64) -> Size {
    Size { w, h, coins, jump, shoved }
}

/// Tiny fits under everything; small not under bales or the loader; medium only
/// under the big tractor; big under nothing.
pub const SIZES: [Size; 4] =
    [size(18, 13, 0, 27, 4), size(20, 17, 10, 29, 3), size(24, 22, 25, 31, 2), size(28, 28, 45, 33, 1)];

/// About the length of a hundred outfits.
const USUAL_LENGTH: i64 = 17_000;

/// The coins that buy each size: a longer parade asks for more.
pub fn prices(length: i64) -> [u32; 4] {
    std::array::from_fn(|n| (i64::from(SIZES[n].coins) * length / USUAL_LENGTH) as u32)
}

pub fn size_for(coins: u32, prices: &[u32; 4]) -> usize {
    prices.iter().rposition(|&p| coins >= p).unwrap_or(0)
}

/// The height of the highest solid thing across `from..to` of a kind.
fn top(kind: usize, from: i32, to: i32) -> i64 {
    let over = KINDS[kind].parts.iter().filter(|p| p.x < to && p.x + p.w > from);
    i64::from(over.map(|p| p.high).max().unwrap_or(0))
}

/// The height of the tallest inflatable across `from..to` of a kind, or 0.
fn inflated(kind: usize, from: i32, to: i32) -> i64 {
    KINDS[kind]
        .props
        .iter()
        .filter_map(|&(prop, x, low)| {
            let (dx, w, h) = hazards::inflatable(prop)?;
            let left = i64::from(x) + dx;
            (left < i64::from(to) && left + w > i64::from(from)).then_some(i64::from(low) + h)
        })
        .max()
        .unwrap_or(0)
}

/// Lay coins, parts and power-ups along the parade.
pub fn lay(parade: &Parade, seed: u64) -> Vec<Item> {
    let mut rng = Rng::new(seed ^ 0xC011);
    let mut all = Vec::new();
    for (i, e) in parade.entries.iter().enumerate() {
        let length = KINDS[e.kind].length;
        let middle = length / 2;
        // A part or a power-up sits on top of every third vehicle.
        let prize = (i % 3 == 1).then(|| match (i / 3) % 6 {
            0 => What::Lights,
            1 => What::Horn,
            2 => What::SantaHat,
            3 => What::Tree,
            4 => What::Lights,
            _ => What::Star,
        });
        // It floats clear of any inflatables, which would bounce you off it.
        let prize_y = (top(e.kind, middle - 5, middle + 5)).max(inflated(e.kind, middle - 14, middle + 14)) + 9;
        if let Some(what) = prize {
            let y = prize_y;
            all.push(Item { what, x: e.x + i64::from(middle), y });
        }
        // Coins along the top, or in an arc over the gap ahead. Not over a
        // hitch, which is too narrow to get into.
        let coin = |x: i64, y: i64| Item { what: What::Coin, x, y };
        let next = parade.entries.get(i + 1);
        match next {
            Some(next) if !KINDS[e.kind].towed && rng.below(2) == 0 => {
                let end = e.x + i64::from(length);
                let middle = (end + next.x) / 2;
                all.extend([(-10, 30), (0, 40), (10, 30)].map(|(dx, y)| coin(middle + dx, y)));
            }
            _ => all.extend((0..3).map(|n| {
                let x = 8 + n * (length - 16) / 2;
                let y = if prize.is_some() && n == 1 { prize_y + 12 } else { top(e.kind, x - 4, x + 4) + 7 };
                coin(e.x + i64::from(x), y)
            })),
        }
    }
    // Drop any that are buried, or that you could grow too big to get at.
    all.retain(|item| !parade.entries.iter().any(|e| buried(item, e)) && reachable(item, parade));
    all
}

/// Whether even the biggest tractor has somewhere to be that touches `item`.
fn reachable(item: &Item, parade: &Parade) -> bool {
    let big = &SIZES[SIZES.len() - 1];
    let near: Vec<&Entry> = parade.entries.iter().filter(|e| (e.x - item.x).abs() < 150).collect();
    let free = |x: i64, y: i64| {
        !near.iter().any(|e| {
            KINDS[e.kind].parts.iter().filter(|p| p.material != Material::Roof).any(|p| {
                let left = e.x + i64::from(p.x);
                x < left + i64::from(p.w)
                    && x + big.w > left
                    && y < i64::from(p.high)
                    && y + big.h > i64::from(p.low)
            })
        })
    };
    (item.x - R - big.w + 1..item.x + R)
        .any(|x| ((item.y - R - big.h + 1).max(0)..item.y + R).any(|y| free(x, y)))
}

/// Where the tractor's back is held on screen, so where the view starts.
pub const HOLD: i64 = 120;

/// Coins on the road travel with the dotted line, which moves at four fifths of
/// the view's pace. How far it has gone, in 1/SUB, with the tractor at `x` and
/// the parade `travelled` along (both in 1/SUB).
pub fn line(x: i64, travelled: i64) -> i64 {
    (x - HOLD * SUB + travelled) * 4 / 5
}

/// A run of three road coins every so often along the line, after a clear start.
const RUN_EVERY: i64 = 230;
const RUN_FROM: i64 = 1;
pub const ROAD_COIN_Y: i64 = 6;

/// Road coins from `from` to `to` along the line: a number for each, and where.
pub fn road_coins(seed: u64, from: i64, to: i64) -> impl Iterator<Item = (i64, i64)> {
    let first = (from.div_euclid(RUN_EVERY) - 1).max(RUN_FROM);
    (first..=to.div_euclid(RUN_EVERY)).flat_map(move |n| {
        let mut rng = Rng::new(seed ^ (n as u64).wrapping_mul(0xA24B_AED4_963E_E407));
        rng.next();
        let start = n * RUN_EVERY + i64::from(rng.below(120));
        (0..3).map(move |k| (n * 3 + k, start + k * 14))
    })
    .filter(move |&(_, at)| at >= from && at < to)
}

fn buried(item: &Item, e: &Entry) -> bool {
    KINDS[e.kind].parts.iter().any(|p| {
        let left = e.x + i64::from(p.x);
        item.x >= left
            && item.x < left + i64::from(p.w)
            && item.y >= i64::from(p.low)
            && item.y < i64::from(p.high)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_bought_in_order() {
        let usual = prices(USUAL_LENGTH);
        assert_eq!([0, 9, 10, 25, 44, 45].map(|c| size_for(c, &usual)), [0, 0, 1, 2, 2, 3]);
        assert_eq!(prices(USUAL_LENGTH * 2), [0, 20, 50, 90]);
    }

    #[test]
    fn nothing_is_laid_inside_a_vehicle() {
        let p = Parade::new(1987, 100);
        for item in lay(&p, 1987) {
            assert!(!p.entries.iter().any(|e| buried(&item, e)), "{item:?}");
        }
    }

    #[test]
    fn the_biggest_tractor_can_reach_everything_and_none_is_on_the_road() {
        let p = Parade::new(1987, 100);
        for item in lay(&p, 1987) {
            assert!(reachable(&item, &p), "{item:?}");
            assert!(item.y > ROAD_COIN_Y, "{item:?}");
        }
    }

    #[test]
    fn road_coins_come_in_threes_and_keep_their_numbers() {
        let all: Vec<_> = road_coins(3, 0, 5000).collect();
        assert!(all.len() > 40);
        assert!(road_coins(3, 1000, 2000).all(|c| all.contains(&c)));
    }

    #[test]
    fn prizes_float_above_the_inflatables() {
        let p = Parade::new(1987, 100);
        for item in lay(&p, 1987).iter().filter(|i| i.what != What::Coin) {
            for e in &p.entries {
                let at = (item.x - e.x) as i32;
                if (0..KINDS[e.kind].length).contains(&at) {
                    assert!(item.y - R > inflated(e.kind, at - 9, at + 9), "{item:?}");
                }
            }
        }
    }

    #[test]
    fn there_are_coins_enough_to_grow_big_and_every_prize() {
        let all = lay(&Parade::new(1987, 100), 1987);
        assert!(all.iter().filter(|i| i.what == What::Coin).count() > 2 * SIZES[3].coins as usize);
        for what in [What::Lights, What::Horn, What::Tree, What::SantaHat, What::Star] {
            assert!(all.iter().any(|i| i.what == what), "{what:?}");
        }
    }
}
