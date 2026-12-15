// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing the parade: paintwork, turning wheels, fairy lights, beacons,
//! exhaust and decorations. Everything moves.

use crate::items::What;
use crate::palette::{self, PAINT, Ramp};
use crate::vehicles::{COMBINE, Entry, GREEN, HITCH, KINDS, Kind, Material, Prop, Wheel};
use crate::video::{Frame, Rgb, WIDTH, rgb};
use crate::world::World;

pub const BULBS: [Rgb; 5] = [
    rgb(255, 80, 80),
    rgb(90, 255, 120),
    rgb(90, 170, 255),
    rgb(255, 220, 80),
    rgb(255, 110, 230),
];

/// A fairy light with a soft halo. `n` is its place along the string.
pub fn bulb(f: &mut Frame, x: i32, y: i32, n: i32, ticks: u64) {
    let colour = BULBS[n.rem_euclid(5) as usize];
    // A bright wave runs along each string.
    let bright = (n as i64 - (ticks / 8) as i64).rem_euclid(4) == 0;
    f.put(x, y, if bright { palette::lerp(colour, 0xFFFFFF, 0.55) } else { palette::scale(colour, 0.75) });
    let halo = palette::scale(colour, if bright { 0.35 } else { 0.14 });
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        f.add(x + dx, y + dy, halo);
    }
}

fn body(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, ramp: Ramp) {
    for row in 0..h {
        let colour = palette::lerp(ramp.top, ramp.bottom, row as f32 / (h - 1).max(1) as f32);
        f.rect(x, y + row, w, 1, colour);
    }
    f.rect(x, y, w, 1, palette::lerp(ramp.top, 0xFFFFFF, 0.35));
    f.rect(x, y + h - 1, w, 1, palette::scale(ramp.bottom, 0.6));
}

/// The colours of a wheel's centre: light and shaded.
type Rim = (Rgb, Rgb);
const CREAM: Rim = (rgb(215, 195, 130), rgb(130, 110, 70));
/// Green tractors have yellow wheels.
const YELLOW: Rim = (rgb(255, 224, 30), rgb(180, 140, 0));

fn rim(paint: usize) -> Rim {
    if paint == GREEN { YELLOW } else { CREAM }
}

/// `turned` is how far the wheel's rim has travelled.
fn wheel(f: &mut Frame, cx: i32, ground: i32, w: Wheel, turned: i64, rim: Rim) {
    let (cy, r) = (ground - w.r, w.r);
    let angle = (turned.rem_euclid(100_000) as f32) / w.r as f32;
    let hub = r * r * 3 / 8;
    for y in -r..=r {
        for x in -r..=r {
            let d = x * x + y * y;
            if d > r * r + r / 2 {
                continue;
            }
            // Which eighth of the turning wheel this pixel is in.
            let a = ((y as f32).atan2(x as f32) - angle).rem_euclid(std::f32::consts::TAU);
            let sector = (a / std::f32::consts::FRAC_PI_4) as i32;
            let colour = if d > hub {
                if sector % 2 == 0 && d > r * r * 5 / 8 { rgb(44, 42, 50) } else { rgb(16, 15, 20) }
            } else if d <= 2 {
                rgb(80, 70, 60)
            } else if sector % 4 == 0 {
                rim.1
            } else {
                rim.0
            };
            f.put_tyre(cx + x, cy + y, colour);
        }
    }
}

/// A figure or decoration standing on `(x, y)`.
fn prop(f: &mut Frame, kind: Prop, x: i32, y: i32, ticks: u64, seed: i32) {
    let beat = ((ticks / 20) as i32 + seed) % 2;
    let red = rgb(220, 30, 50);
    let white = rgb(240, 240, 250);
    let skin = rgb(240, 180, 140);
    match kind {
        Prop::Santa => {
            f.rect(x - 5, y - 11, 11, 11, red);
            f.rect(x - 5, y - 6, 11, 2, rgb(20, 16, 20));
            f.rect(x - 3, y - 17, 7, 6, skin);
            f.rect(x - 3, y - 13, 7, 4, white);
            // Eyes, with a blink now and then.
            if (ticks + seed.unsigned_abs() as u64) % 170 > 7 {
                f.rect(x - 2, y - 15, 1, 2, rgb(20, 16, 30));
                f.rect(x + 2, y - 15, 1, 2, rgb(20, 16, 30));
            }
            f.rect(x - 4, y - 19, 8, 3, red);
            f.rect(x + 4, y - 19 + beat, 2, 2, white);
            // The waving arm.
            f.rect(x + 6, y - 12 - beat * 4, 2, 6, red);
            f.rect(x + 6, y - 14 - beat * 4, 2, 2, white);
        }
        Prop::Tree => {
            f.rect(x - 1, y - 3, 3, 3, rgb(100, 60, 30));
            for row in 0..16 {
                let half = 1 + row % 6 / 2 + row / 3;
                f.rect(x - half, y - 19 + row, half * 2 + 1, 1, rgb(20, 110 - row as u8 * 2, 60));
            }
            for n in 0..6 {
                bulb(f, x + (n * 5 % 9) - 4, y - 15 + n * 2, n + seed, ticks);
            }
            f.put(x, y - 20, rgb(255, 240, 140));
            for (dx, dy) in [(1, 0), (-1, 0), (0, -1), (0, 1)] {
                f.add(x + dx, y - 20 + dy, if beat == 0 { rgb(120, 100, 30) } else { rgb(60, 50, 10) });
            }
        }
        Prop::Reindeer => {
            let nod = beat;
            let brown = rgb(150, 95, 55);
            f.rect(x - 7, y - 9, 11, 5, brown);
            for leg in [-7, -4, 0, 3] {
                f.rect(x + leg, y - 4, 1, 4, brown);
            }
            f.rect(x + 3, y - 13 + nod, 3, 6, brown);
            f.rect(x + 3, y - 15 + nod, 6, 4, brown);
            for (dx, dy) in [(3, -17), (2, -19), (5, -17), (6, -19), (4, -18)] {
                f.put(x + dx, y + dy + nod, rgb(220, 190, 140));
            }
            f.put(x + 9, y - 13 + nod, rgb(255, 40, 40));
            f.add(x + 10, y - 13 + nod, rgb(110, 0, 0));
        }
        Prop::Snowman => {
            let sway = beat;
            f.rect(x - 5, y - 9, 11, 9, white);
            f.rect(x - 3 + sway, y - 16, 7, 7, white);
            f.rect(x - 4 + sway, y - 17, 9, 2, rgb(30, 26, 36));
            f.rect(x - 2 + sway, y - 20, 5, 3, rgb(30, 26, 36));
            f.put(x - 1 + sway, y - 13, rgb(20, 20, 30));
            f.put(x + 2 + sway, y - 13, rgb(20, 20, 30));
            f.rect(x + 1 + sway, y - 12, 3, 1, rgb(255, 140, 30));
            f.rect(x - 4, y - 10, 9, 2, red);
        }
    }
}

/// A vehicle's wheels alone, to draw over a tractor passing underneath.
pub fn wheels(f: &mut Frame, e: &Entry, left: i32, ground: i32, rolled: u64) {
    for &w in KINDS[e.kind].wheels {
        wheel(f, left + w.x, ground, w, (rolled / 2) as i64, rim(e.paint));
    }
}

/// One antler rising from `(x, y)` and spreading to `side` (-1 or 1).
pub fn antler(f: &mut Frame, x: i32, y: i32, side: i32) {
    let horn = rgb(230, 190, 130);
    for (dx, dy) in [(0, 0), (0, -1), (1, -2), (1, -3), (2, -4), (2, -5), (3, -3), (4, -4), (0, -4), (0, -5)] {
        f.put(x + dx * side, y + dy, horn);
    }
}

/// Your tractor, its back at `left` and its wheels standing on `ground`.
/// `turned` is how far it has rolled along the road.
pub fn player(f: &mut Frame, left: i32, ground: i32, world: &World, turned: i64, ticks: u64) {
    let gold = Ramp { top: rgb(255, 245, 170), bottom: rgb(255, 140, 0) };
    let (w, h) = world.body();
    let (w, h) = (w as i32, h as i32);
    // Shapes are laid out for the tiny one, 18 by 13, and stretched.
    let across = |n: i32| (n * w + 9) / 18;
    let up = |n: i32| (n * h + 6) / 13;
    let block = |f: &mut Frame, x: i32, high: i32, wide: i32, tall: i32, c: Rgb| {
        f.rect(left + across(x), ground - up(high), across(x + wide) - across(x), up(high) - up(high - tall), c);
    };
    // A soft light around it, so that you stand out; bright while boosted.
    let strength = if world.boost > 0 { 0.7 } else { 0.35 };
    let glow = if world.boost > 0 { rgb(255, 90, 90) } else { rgb(255, 220, 130) };
    let (rx, ry) = (w / 2 + 5, h / 2 + 5);
    for y in -ry..=ry {
        for x in -rx..=rx {
            let d = ((x * x) as f32 / (rx * rx) as f32 + (y * y) as f32 / (ry * ry) as f32).sqrt();
            if d < 1.0 {
                f.blend(left + w / 2 + x, ground - h / 2 + y, glow, (1.0 - d) * strength);
            }
        }
    }
    // A shadow right under the wheels, on whatever you are standing on.
    if world.grounded {
        for x in left + 1..left + w - 1 {
            f.blend(x, ground, 0, 0.6);
            f.blend(x, ground + 1, 0, 0.4);
        }
    }
    // For the first few seconds, an arrow points you out.
    if ticks < 300 {
        let bob = i32::from(ticks % 30 < 15);
        for row in 0..5 {
            f.rect(left + 5 + row, ground - h - 11 + row + bob, 9 - row * 2, 1, rgb(255, 240, 120));
        }
    }
    // Cab frame and driver.
    block(f, 3, 13, 8, 1, rgb(230, 230, 245));
    block(f, 3, 12, 1, 6, rgb(200, 200, 215));
    block(f, 10, 12, 1, 6, rgb(200, 200, 215));
    block(f, 5, 11, 4, 4, rgb(240, 180, 140));
    block(f, 5, 12, 4, 2, rgb(230, 30, 50));
    block(f, 8, 10, 1, 1, rgb(30, 20, 30));
    // Body, bonnet and exhaust.
    body(f, left + across(1), ground - up(7), across(16), up(4), gold);
    body(f, left + across(10), ground - up(9), across(7), up(3), gold);
    block(f, 13, 12, 1, 3, rgb(150, 150, 165));
    wheel(f, left + across(5), ground, Wheel { x: 0, r: up(4) }, turned, CREAM);
    wheel(f, left + across(14), ground, Wheel { x: 0, r: up(3) }, turned, CREAM);
    // A headlamp, and one flashing light so that you can be found.
    let lamp = ground - up(7);
    f.put(left + w - 1, lamp, rgb(255, 255, 210));
    for n in 1..7 {
        f.add(left + w - 1 + n, lamp, rgb(60 - n as u8 * 8, 55 - n as u8 * 8, 30 - n as u8 * 4));
    }
    bulb(f, left + across(7), ground - h - 1, 1, ticks);
    // What you have stolen.
    if world.worn.contains(&What::Lights) || world.lit > 0 {
        for n in 0..w / 3 {
            bulb(f, left + 2 + n * 3, ground - up(7) - 1, n, ticks);
            bulb(f, left + 2 + n * 3, ground - up(3), n + 2, ticks);
        }
    }
    if world.worn.contains(&What::Horn) {
        let (x, y) = (left + across(10), ground - h - 2);
        f.rect(x, y, 5, 2, rgb(210, 215, 230));
        f.rect(x + 5, y - 1, 2, 4, rgb(240, 245, 255));
    }
    if world.worn.contains(&What::Antlers) {
        let (x, y) = (left + across(7), ground - h - 1);
        for side in [-1, 1] {
            antler(f, x + side * 3, y, side);
        }
        // And the red nose.
        let nose = ground - up(7);
        f.rect(left + w - 1, nose - 1, 3, 3, rgb(255, 40, 40));
        f.add(left + w + 2, nose, rgb(140, 0, 0));
    }
    if world.worn.contains(&What::Tree) {
        let x = left + across(2);
        for row in 0..7 {
            f.rect(x - row / 2, ground - up(7) - 8 + row, row / 2 * 2 + 1, 1, rgb(30, 150, 70));
        }
        bulb(f, x, ground - up(7) - 9, 3, ticks);
    }
}

/// How far behind and ahead of a driver's head you catch their eye: from just
/// behind their tractor until you are over the cab.
const NOTICED: std::ops::RangeInclusive<i32> = -60..=16;

/// A driver's eye, centred on their head at `(x, y)`. It looks ahead unless
/// `look` is close behind or going over, which it follows.
fn eye(f: &mut Frame, x: i32, y: i32, look: (i32, i32)) {
    // Which way to look: each of across and down is -1, 0 or 1.
    let (dx, dy) = if NOTICED.contains(&(look.0 - x)) { (look.0 - x, look.1 - y) } else { (1, 0) };
    let (dx, dy) = (dx as f32, dy as f32);
    let far = dx.hypot(dy).max(1.0);
    let (dx, dy) = ((dx / far).round() as i32, (dy / far).round() as i32);
    f.rect(x - 1, y - 1, 3, 3, rgb(255, 255, 255));
    f.put(x + dx, y + dy, rgb(15, 10, 30));
}

/// Draw one vehicle with its back at screen column `left`. You are at `look`
/// on screen, for its driver to see. `rolled` is the ticks the parade has been
/// on the move.
pub fn vehicle(
    f: &mut Frame,
    e: &Entry,
    left: i32,
    ground: i32,
    lift: i32,
    ticks: u64,
    rolled: u64,
    look: (i32, i32),
) {
    // The parade rolls at its own steady pace, however the view is moving.
    let turned = (rolled / 2) as i64;
    let kind: &Kind = KINDS[e.kind];
    if left > WIDTH as i32 + 8 || left + kind.length < -8 {
        return;
    }
    let seed = e.x as i32;
    // The engine's shudder moves the body, but not the wheels.
    let shake = i32::from((ticks + e.x as u64) % 22 < 4);
    // A shadow on the road.
    for x in left + 2..left + kind.length - 2 {
        f.blend(x, ground, 0, 0.5);
        f.blend(x, ground + 1, 0, 0.3);
    }
    // Everything but the shadow goes up if you are pushing it.
    let ground = ground - lift;
    if kind.towed {
        // The drawbar, reaching under the back of the tractor ahead.
        let from = left + kind.length - 2;
        f.rect(from, ground - 19 + shake, HITCH + 18, 2, rgb(150, 150, 170));
        f.rect(from, ground - 17 + shake, HITCH + 18, 1, rgb(70, 70, 90));
    }
    let paint = PAINT[e.paint];
    for p in kind.parts {
        let (x, y) = (left + p.x, ground - p.high + shake);
        let h = p.high - p.low;
        match p.material {
            Material::Paint => body(f, x, y, p.w, h, paint),
            Material::Metal | Material::Roof => body(f, x, y, p.w, h, PAINT[4]),
            Material::Glass => {
                f.rect(x, y, p.w, h, rgb(60, 90, 130));
                // The driver, lit from the dash, in a Santa hat.
                f.rect(x + p.w / 2 - 3, y + h - 7, 8, 7, rgb(40, 40, 70));
                f.rect(x + p.w / 2 - 2, y + h - 12, 5, 5, rgb(230, 170, 130));
                f.rect(x + p.w / 2 - 3, y + h - 14, 6, 2, rgb(220, 30, 50));
                f.put(x + p.w / 2 - 4, y + h - 13 + shake, rgb(240, 240, 250));
                eye(f, x + p.w / 2, y + h - 10, look);
                for n in 0..h.min(p.w) {
                    f.blend(x + n, y + h - 1 - n, 0xFFFFFF, 0.18);
                }
            }
            Material::Wood => {
                f.rect(x, y, p.w, h, rgb(110, 70, 44));
                f.rect(x, y, p.w, 1, rgb(170, 120, 70));
            }
            Material::Bale => {
                f.rect(x, y, p.w, h, rgb(180, 140, 50));
                f.rect(x, y, p.w, 1, rgb(240, 205, 100));
                f.rect(x, y + h - 1, p.w, 1, rgb(110, 80, 30));
                for n in (3..p.w).step_by(7) {
                    f.rect(x + n, y + 1, 1, h - 2, rgb(130, 90, 36));
                }
            }
        }
    }
    for &w in kind.wheels {
        wheel(f, left + w.x, ground, w, turned, rim(e.paint));
    }
    for (i, &(what, x, low)) in kind.props.iter().enumerate() {
        prop(f, what, left + x, ground - low + shake, ticks, seed + i as i32);
    }
    // Fairy lights along the top and bottom of the paint and the bed.
    for p in kind.parts.iter().filter(|p| matches!(p.material, Material::Paint | Material::Wood)) {
        for n in 0..p.w / 5 + 1 {
            let x = left + p.x + (n * 5).min(p.w - 1);
            bulb(f, x, ground - p.high + shake - 1, n + seed, ticks);
        }
    }
    if e.kind == COMBINE {
        // Lights everywhere, in swags down its sides, and the reel turning
        // over the header.
        for p in kind.parts.iter().filter(|p| p.material != Material::Glass) {
            for n in 0..p.w / 4 {
                bulb(f, left + p.x + n * 4 + 1, ground - p.low + shake, n + 2, ticks);
                bulb(f, left + p.x + n * 4 + 1, ground - p.high + shake, n, ticks);
            }
        }
        for n in 0..25 {
            let swag = [0, 3, 5, 3][n as usize % 4];
            bulb(f, left + 8 + n * 3, ground - 40 + swag + shake, n, ticks);
        }
        // A big star on the cab roof.
        let (x, y) = (left + 82, ground - 79 + shake);
        let gold = rgb(255, 230, 90);
        f.rect(x - 4, y, 9, 1, gold);
        f.rect(x, y - 4, 1, 9, gold);
        f.rect(x - 2, y - 2, 5, 5, if ticks % 30 < 15 { gold } else { rgb(255, 255, 210) });
        for arm in 0..5 {
            let a = ticks as f32 * 0.07 + arm as f32 * std::f32::consts::TAU / 5.0;
            let (x, y) = (left + 108 + (a.cos() * 10.0) as i32, ground - 26 + (a.sin() * 8.0) as i32);
            bulb(f, x, y, arm, ticks);
        }
    }
    if let Some((x, y)) = kind.beacon {
        let (x, y) = (left + x, ground - y + shake);
        f.rect(x - 1, y - 1, 3, 2, rgb(255, 150, 0));
        // A turning amber lamp sweeps a beam to each side in turn.
        let turn = (ticks + e.x as u64) % 40;
        if turn % 20 < 8 {
            let side = if turn < 20 { 1 } else { -1 };
            for n in 2..12 {
                f.add(x + side * n, y - 1, palette::scale(rgb(255, 160, 0), 0.6 - n as f32 * 0.045));
            }
        }
    }
    if let Some((x, y)) = kind.exhaust {
        let (x, y) = (left + x, ground - y);
        f.rect(x, y, 2, 14, rgb(70, 70, 84));
        for puff in 0..3 {
            let age = ((ticks + puff * 16 + e.x as u64) % 48) as i32;
            let size = 2 + age / 12;
            for dy in 0..size {
                for dx in 0..size {
                    f.blend(x - age / 3 + dx, y - 3 - age / 3 + dy, rgb(150, 150, 170), 0.4 - age as f32 / 130.0);
                }
            }
        }
    }
}
