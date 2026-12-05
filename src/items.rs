//! What there is to collect, and where it is. Pure.

use crate::rng::Rng;
use crate::vehicles::{Entry, KINDS, Parade};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Coin,
    /// Parts to steal and wear.
    Lights,
    Horn,
    Tree,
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

/// The tractor sizes, smallest first: width, height, and the coins that buy it.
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
    [size(18, 13, 0, 27, 4), size(20, 17, 15, 29, 3), size(24, 22, 40, 31, 2), size(28, 28, 75, 33, 1)];

pub fn size_for(coins: u32) -> usize {
    SIZES.iter().rposition(|s| coins >= s.coins).unwrap_or(0)
}

/// The height of the highest solid thing across `from..to` of a kind.
fn top(kind: usize, from: i32, to: i32) -> i64 {
    let over = KINDS[kind].parts.iter().filter(|p| p.x < to && p.x + p.w > from);
    i64::from(over.map(|p| p.high).max().unwrap_or(0))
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
        if let Some(what) = prize {
            let y = top(e.kind, middle - 5, middle + 5) + 9;
            all.push(Item { what, x: e.x + i64::from(middle), y });
        }
        // Coins on the road underneath, along the top, or in an arc ahead.
        let coin = |x: i64, y: i64| Item { what: What::Coin, x, y };
        match rng.below(3) {
            0 => all.extend((0..3).map(|n| coin(e.x + i64::from(middle - 14 + n * 14), 6))),
            1 => all.extend((0..3).map(|n| {
                let x = 8 + n * (length - 16) / 2;
                let clear = if prize.is_some() && n == 1 { 21 } else { 7 };
                coin(e.x + i64::from(x), top(e.kind, x - 4, x + 4) + clear)
            })),
            _ => {
                let end = e.x + i64::from(length);
                all.extend([(-2, 30), (8, 40), (18, 30)].map(|(dx, y)| coin(end + dx, y)));
            }
        }
    }
    // Drop any that would be buried in the vehicle next along.
    all.retain(|item| !parade.entries.iter().any(|e| buried(item, e)));
    all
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
        assert_eq!([0, 14, 15, 40, 74, 75].map(size_for), [0, 0, 1, 2, 2, 3]);
    }

    #[test]
    fn nothing_is_laid_inside_a_vehicle() {
        let p = Parade::new(1987, 100);
        for item in lay(&p, 1987) {
            assert!(!p.entries.iter().any(|e| buried(&item, e)), "{item:?}");
        }
    }

    #[test]
    fn there_are_coins_enough_to_grow_big_and_every_prize() {
        let all = lay(&Parade::new(1987, 100), 1987);
        assert!(all.iter().filter(|i| i.what == What::Coin).count() > 3 * SIZES[3].coins as usize);
        for what in [What::Lights, What::Horn, What::Tree, What::SantaHat, What::Star] {
            assert!(all.iter().any(|i| i.what == what), "{what:?}");
        }
    }
}
