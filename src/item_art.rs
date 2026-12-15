// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing coins, parts, power-ups and the horn's blast.

use crate::items::What;
use crate::tractors::{antler, bulb};
use crate::video::{Frame, rgb};

/// A prize waiting to be had: it bobs, glows and twinkles. `seed` sets its
/// place in the cycle.
pub fn prize(f: &mut Frame, what: What, x: i32, y: i32, ticks: u64, seed: u64) {
    let t = ticks + seed * 7;
    let y = y + ((t as f32 * 0.11).sin() * 2.5).round() as i32;
    // A pulsing halo behind it.
    let pulse = 0.5 + 0.5 * (t as f32 * 0.14).sin();
    for dy in -10..=10 {
        for dx in -10..=10 {
            let d = ((dx * dx + dy * dy) as f32).sqrt() / 10.0;
            if d < 1.0 {
                f.blend(x + dx, y + dy, rgb(255, 235, 150), (1.0 - d) * (0.25 + 0.4 * pulse));
            }
        }
    }
    item(f, what, x, y, ticks, seed);
    // Sparkles open and close at points around it, one after another.
    for (n, (dx, dy)) in [(-8, -6), (8, -3), (-6, 6), (6, 7)].into_iter().enumerate() {
        let phase = (t + n as u64 * 12) % 48;
        if phase < 18 {
            let arm = 3 - (phase as i32 - 9).abs() / 3;
            f.rect(x + dx - arm, y + dy, arm * 2 + 1, 1, rgb(255, 255, 255));
            f.rect(x + dx, y + dy - arm, 1, arm * 2 + 1, rgb(255, 255, 255));
        }
    }
}

/// A coin streaming in, with a tail back to where it was.
pub fn flyer(f: &mut Frame, x: i32, y: i32, tail: (i32, i32), ticks: u64) {
    for n in 1..=4 {
        let (tx, ty) = (x - tail.0 * n, y - tail.1 * n);
        let fade = 1.0 - n as f32 * 0.2;
        f.rect(tx, ty, 2, 2, crate::palette::scale(rgb(255, 220, 90), fade));
    }
    // Spinning faster than a waiting coin.
    item(f, What::Coin, x, y, ticks * 3, 0);
}

/// An item centred on `(x, y)`.
pub fn item(f: &mut Frame, what: What, x: i32, y: i32, ticks: u64, seed: u64) {
    let white = rgb(245, 248, 255);
    let red = rgb(225, 30, 50);
    let gold = rgb(255, 205, 40);
    match what {
        What::Coin => {
            // Spinning, from face on to edge on and back.
            let half = [3, 3, 2, 1, 0, 1, 2, 3][((ticks / 4 + seed) % 8) as usize];
            f.rect(x - half, y - 2, half * 2 + 1, 5, gold);
            f.rect(x - (half - 1).max(0), y - 3, (half - 1).max(0) * 2 + 1, 7, gold);
            f.rect(x - half / 2, y - 2, 1, 4, rgb(255, 250, 190));
        }
        What::Lights => {
            f.rect(x - 5, y, 11, 1, rgb(90, 90, 110));
            for n in 0..3 {
                bulb(f, x - 4 + n * 4, y + 1, n, ticks);
                bulb(f, x - 2 + n * 3, y - 2, n + 3, ticks);
            }
        }
        What::Horn => {
            f.rect(x - 5, y - 1, 7, 3, rgb(190, 195, 215));
            f.rect(x + 2, y - 3, 2, 7, white);
            f.rect(x + 4, y - 4, 1, 9, white);
            f.rect(x - 4, y + 2, 2, 3, red);
        }
        What::Tree => {
            for row in 0..9 {
                f.rect(x - row / 2, y - 5 + row, row / 2 * 2 + 1, 1, rgb(40, 175, 80));
            }
            f.rect(x, y + 4, 1, 2, rgb(150, 95, 50));
            bulb(f, x, y - 6, 3, ticks);
        }
        What::Antlers => {
            antler(f, x - 2, y + 3, -1);
            antler(f, x + 2, y + 3, 1);
            f.rect(x - 1, y + 3, 3, 2, red);
        }
        What::SantaHat => {
            for row in 0..7 {
                f.rect(x - row / 2 - 1, y - 4 + row, row / 2 * 2 + 3, 1, red);
            }
            f.rect(x - 6, y + 3, 13, 2, white);
            f.rect(x + 2, y - 6, 3, 3, white);
        }
        What::Star => {
            let pulse = if ticks % 30 < 15 { gold } else { rgb(255, 250, 170) };
            for (row, (from, wide)) in [(0, 1), (-1, 3), (-5, 11), (-3, 7), (-2, 5), (-3, 7), (-4, 2)].into_iter().enumerate() {
                f.rect(x + from, y - 4 + row as i32, wide, 1, pulse);
            }
            f.rect(x + 3, y + 2, 2, 1, pulse);
        }
    }
}

/// Sound rings spreading forward from the horn; `left` counts down from 30.
pub fn blast(f: &mut Frame, x: i32, y: i32, left: u32) {
    let spread = 30 - left as i32;
    for ring in 0..3 {
        let r = spread * 4 - ring * 14;
        if r <= 4 {
            continue;
        }
        for step in -20..=20 {
            let a = step as f32 / 28.0;
            let (px, py) = (x + (a.cos() * r as f32) as i32, y + (a.sin() * r as f32) as i32);
            f.rect(px, py, 2, 2, rgb(255, 250, 200));
        }
    }
}
