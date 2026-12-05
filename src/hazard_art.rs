//! Drawing the hazards. Road things go on a sliding layer, so they use only
//! solid pixels: blending there would not see the vehicles behind.

use crate::hazards::{self, CLEARANCE, RAKE_R, Road, Spec};
use crate::tractors::bulb;
use crate::vehicles::{Entry, KINDS};
use crate::video::{Frame, rgb};

/// A road hazard with its left edge at `x`.
pub fn road(f: &mut Frame, spec: &Spec, x: i32, ground: i32, ticks: u64) {
    let w = spec.w as i32;
    let step = i32::from(ticks % 16 < 8);
    let dark = rgb(24, 20, 28);
    let skin = rgb(230, 170, 130);
    match spec.what {
        Road::Pothole => {
            f.rect(x + 1, ground, w - 2, 3, rgb(6, 5, 10));
            f.rect(x, ground, w, 1, rgb(130, 125, 140));
            // Water catching the lights.
            f.rect(x + 3, ground + 1, 4, 1, rgb(80, 110, 170));
        }
        Road::Bump => {
            for n in 0..w {
                let high = 1 + n.min(w - 1 - n).min(2);
                let stripe = if (n / 2) % 2 == 0 { rgb(255, 215, 0) } else { dark };
                f.rect(x + n, ground - high + 1, 1, high, stripe);
            }
        }
        Road::Sheep => {
            let wool = rgb(225, 222, 212);
            let face = rgb(40, 34, 40);
            f.rect(x + 3, ground - 11, 12, 8, wool);
            f.rect(x + 2, ground - 10, 14, 6, wool);
            // It faces you, coming the other way.
            f.rect(x, ground - 11, 4, 5, face);
            f.put(x + 1, ground - 10, rgb(255, 255, 210));
            f.rect(x + 3, ground - 12, 2, 2, face);
            for (n, leg) in [4, 7, 11, 13].into_iter().enumerate() {
                let lift = i32::from(n as i32 % 2 == step);
                f.rect(x + leg, ground - 3, 1, 3 - lift, face);
            }
        }
        Road::Dog => {
            let coat = rgb(190, 120, 50);
            let bound = i32::from(ticks % 12 < 6);
            let y = ground - bound;
            f.rect(x + 2, y - 6, 8, 3, coat);
            f.rect(x, y - 8, 4, 4, coat);
            f.put(x + 1, y - 7, dark);
            f.rect(x + 3, y - 9, 1, 2, rgb(110, 70, 30));
            f.rect(x + 10, y - 8 - bound, 1, 3, coat);
            f.rect(x + 2 - bound, y - 3, 1, 3, coat);
            f.rect(x + 9 + bound, y - 3, 1, 3, coat);
            f.rect(x + 3, y - 4, 1, 1, rgb(230, 30, 50));
        }
        Road::Marshal => {
            let vest = rgb(215, 255, 40);
            f.rect(x + 2, ground - 20, 5, 2, vest);
            f.rect(x + 2, ground - 18, 5, 4, skin);
            f.put(x + 3, ground - 17, dark);
            f.rect(x + 1, ground - 14, 7, 8, vest);
            f.rect(x + 1, ground - 10, 7, 1, rgb(210, 210, 225));
            f.rect(x + 2, ground - 6, 2, 6, dark);
            f.rect(x + 5, ground - 6, 2, 6, dark);
            // A stop board, waved.
            f.rect(x - 2, ground - 18 - step, 1, 9, rgb(160, 160, 175));
            f.rect(x - 4, ground - 22 - step, 5, 5, rgb(235, 30, 40));
            f.rect(x - 3, ground - 20 - step, 3, 1, rgb(255, 255, 255));
        }
        Road::Bridge => {
            let under = ground - CLEARANCE as i32;
            let stone = rgb(118, 104, 96);
            // Slim iron posts at each end, down to the road.
            for post in [x + 1, x + w - 3] {
                f.rect(post, under, 2, CLEARANCE as i32, rgb(66, 60, 72));
            }
            f.rect(x, under - 12, w, 12, stone);
            f.rect(x, under - 1, w, 1, rgb(60, 50, 50));
            // A snowy parapet and courses of stone.
            f.rect(x - 1, under - 14, w + 2, 2, rgb(225, 232, 250));
            for row in 0..3 {
                for n in (row * 4..w).step_by(9) {
                    f.rect(x + n, under - 12 + row * 4, 1, 4, rgb(80, 70, 66));
                }
                f.rect(x, under - 9 + row * 4, w, 1, rgb(80, 70, 66));
            }
            // Warning stripes along the edge that will catch you.
            for n in 0..w {
                let stripe = if (n / 3) % 2 == 0 { rgb(255, 215, 0) } else { dark };
                f.rect(x + n, under - 3, 1, 3, stripe);
            }
        }
        Road::Branch => {
            let under = ground - spec.low as i32;
            let bark = rgb(92, 62, 40);
            // A limb reaching out from a bare tree by the road.
            let top = under - 5 - (w - 1) * 3 / 4;
            f.rect(x + w - 1, top - 8, 3, ground - top + 8, bark);
            for n in 0..w {
                let y = under - 5 - n * 3 / 4;
                f.rect(x + n, y, 1, 3 + n / 8, bark);
            }
            for n in (0..w - 3).step_by(5) {
                let y = under - 5 - n * 3 / 4;
                let drop = 3 + n % 3;
                f.rect(x + n, y + 2, 1, drop, bark);
                f.rect(x + n - 2, y + drop, 5, 3, rgb(26, 96, 52));
                f.rect(x + n - 1, y + drop - 1, 3, 1, rgb(225, 232, 250));
            }
            bulb(f, x + 4, under - 6, 2, ticks);
        }
    }
}

/// A spinning hay rake whose lowest tine is `low` above the road.
pub fn rake(f: &mut Frame, cx: i32, ground: i32, low: i32, ticks: u64) {
    let r = RAKE_R as i32;
    let cy = ground - low - r;
    let steel = rgb(185, 190, 210);
    // The arm it hangs from.
    f.rect(cx - 1, cy - 14, 2, 14, rgb(200, 60, 40));
    f.rect(cx - 5, cy - 15, 11, 2, rgb(200, 60, 40));
    let turn = ticks as f32 * 0.17;
    for spoke in 0..6 {
        let a = turn + spoke as f32 * std::f32::consts::TAU / 6.0;
        for n in 2..=r {
            let (x, y) = (a.cos() * n as f32, a.sin() * n as f32);
            let colour = if n >= r - 1 { rgb(255, 255, 255) } else { steel };
            f.put(cx + x.round() as i32, cy + y.round() as i32, colour);
        }
    }
    f.rect(cx - 1, cy - 1, 3, 3, rgb(255, 170, 0));
}

/// The thick cloud from a belching exhaust.
pub fn smoke(f: &mut Frame, e: &Entry, left: i32, ground: i32, ticks: u64) {
    let Some((px, py)) = KINDS[e.kind].exhaust else { return };
    let Some(t) = hazards::belch(e.x, ticks) else { return };
    let (x, y) = (left + px, ground - py);
    // Thickening, then clearing.
    let thick = (t.min(hazards::SMOKE_TICKS - t) as f32 / 15.0).min(1.0);
    for puff in 0..6 {
        let roll = ((t / 3) as i32 + puff * 3) % 6;
        let (cx, cy) = (x - 3 - puff * 5, y - 6 - puff * 2 + (roll - 3).abs());
        let r = 5 + puff;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    f.blend(cx + dx, cy + dy, rgb(112, 108, 124), thick * (0.75 - puff as f32 * 0.07));
                }
            }
        }
    }
}

pub fn snowball(f: &mut Frame, x: i32, y: i32) {
    f.rect(x - 2, y - 1, 5, 3, rgb(240, 245, 255));
    f.rect(x - 1, y - 2, 3, 5, rgb(240, 245, 255));
    f.put(x + 1, y + 1, rgb(170, 190, 230));
    for n in 1..5 {
        f.add(x + 2 + n * 2, y - (n % 2), rgb(80, 80, 100));
    }
}

/// Over a stunned tractor, circling stars; over a held one, a stop sign.
pub fn dazed(f: &mut Frame, left: i32, ground: i32, stunned: bool, ticks: u64) {
    if stunned {
        for n in 0..3 {
            let a = ticks as f32 * 0.15 + n as f32 * 2.1;
            let (x, y) = (left + 9 + (a.cos() * 8.0) as i32, ground - 18 + (a.sin() * 3.0) as i32);
            f.rect(x - 1, y, 3, 1, rgb(255, 240, 90));
            f.rect(x, y - 1, 1, 3, rgb(255, 240, 90));
        }
    } else {
        f.rect(left + 5, ground - 24, 9, 7, rgb(235, 30, 40));
        f.rect(left + 7, ground - 21, 5, 1, rgb(255, 255, 255));
    }
}
