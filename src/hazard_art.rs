// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing the hazards. Road things go on a sliding layer, so they use only
//! solid pixels: blending there would not see the vehicles behind.

use crate::hazards::{self, Road, Spec};
use crate::tractors::{antler, bulb};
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
        Road::Lamp => {
            // The arm reaches back from a post at the right.
            let under = ground - spec.low as i32;
            let iron = rgb(92, 96, 112);
            let post = x + w - 2;
            f.rect(post, under - 8, 2, ground - under + 8, iron);
            f.rect(post - 2, ground - 5, 6, 5, iron);
            f.rect(x + 4, under - 8, w - 4, 2, iron);
            // The lantern, hanging down to the height that catches you.
            f.rect(x + 1, under - 6, 8, 2, iron);
            f.rect(x + 2, under - 4, 6, 4, rgb(255, 214, 110));
            f.rect(x + 3, under - 3, 4, 2, rgb(255, 250, 205));
            bulb(f, post, under - 10, 3, ticks);
        }
    }
}

/// Rudolph's antlers on the sheep with its left edge at `x`, with a red nose
/// and twinkles so that you cannot miss it.
pub fn antlered(f: &mut Frame, x: i32, ground: i32, ticks: u64) {
    antler(f, x, ground - 12, -1);
    antler(f, x + 4, ground - 12, 1);
    f.rect(x - 2, ground - 9, 3, 3, rgb(255, 40, 40));
    for (n, (dx, dy)) in [(-7, -18), (11, -20), (2, -25)].into_iter().enumerate() {
        if (ticks + n as u64 * 13) % 40 < 16 {
            f.rect(x + dx - 2, ground + dy, 5, 1, rgb(255, 255, 255));
            f.rect(x + dx, ground + dy - 2, 1, 5, rgb(255, 255, 255));
        }
    }
}

/// The thick cloud from a belching exhaust.
pub fn smoke(f: &mut Frame, e: &Entry, left: i32, ground: i32, ticks: u64) {
    let Some((px, py)) = KINDS[e.kind].exhaust else { return };
    let Some(t) = hazards::belch(e.x, ticks) else { return };
    let (x, y) = (left + px, ground - py);
    // Thickening quickly, then clearing.
    let thick = (t.min(hazards::SMOKE_TICKS - t) as f32 / 8.0).min(1.0);
    // Dark edges first, then pale billows on them, so that it stands out
    // against both the sky and the lit houses.
    for (grow, colour, solid) in [(2, rgb(66, 62, 76), 0.8), (0, rgb(196, 192, 204), 0.92)] {
        for puff in 0..6 {
            let roll = ((t / 3) as i32 + puff * 3) % 6;
            let (cx, cy) = (x - 3 - puff * 7, y - 7 - puff * 2 + (roll - 3).abs());
            let r = 6 + puff + grow;
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dy * dy <= r * r {
                        f.blend(cx + dx, cy + dy, colour, thick * solid);
                    }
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

/// Circling stars over a stunned tractor.
pub fn dazed(f: &mut Frame, left: i32, ground: i32, ticks: u64) {
    for n in 0..3 {
        let a = ticks as f32 * 0.15 + n as f32 * 2.1;
        let (x, y) = (left + 9 + (a.cos() * 8.0) as i32, ground - 18 + (a.sin() * 3.0) as i32);
        f.rect(x - 1, y, 3, 1, rgb(255, 240, 90));
        f.rect(x, y - 1, 1, 3, rgb(255, 240, 90));
    }
}
