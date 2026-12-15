// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Colour ramps (top-to-bottom gradients) and shading helpers.

#![allow(dead_code)] // some helpers are first used by later stages

use crate::video::{Rgb, rgb};

#[derive(Clone, Copy)]
pub struct Ramp {
    pub top: Rgb,
    pub bottom: Rgb,
}

const fn ramp(top: Rgb, bottom: Rgb) -> Ramp {
    Ramp { top, bottom }
}

/// Text and status colours.
pub const WHITE: Ramp = ramp(rgb(255, 255, 255), rgb(170, 190, 230));
pub const AMBER: Ramp = ramp(rgb(255, 250, 120), rgb(240, 170, 0));

/// The night sky behind the parade.
pub const SKY: Ramp = ramp(rgb(4, 6, 24), rgb(28, 26, 60));

/// Tractor paintwork, taken in turn.
pub const PAINT: [Ramp; 5] = [
    ramp(rgb(255, 92, 92), rgb(160, 16, 36)),
    ramp(rgb(86, 190, 56), rgb(22, 104, 30)),
    ramp(rgb(110, 160, 255), rgb(30, 50, 170)),
    ramp(rgb(255, 214, 80), rgb(200, 120, 10)),
    ramp(rgb(235, 235, 245), rgb(130, 135, 160)),
];

pub fn split(c: Rgb) -> (f32, f32, f32) {
    (
        ((c >> 16) & 255) as f32,
        ((c >> 8) & 255) as f32,
        (c & 255) as f32,
    )
}

pub fn pack(r: f32, g: f32, b: f32) -> Rgb {
    rgb(
        r.clamp(0.0, 255.0) as u8,
        g.clamp(0.0, 255.0) as u8,
        b.clamp(0.0, 255.0) as u8,
    )
}

pub fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let (ar, ag, ab) = split(a);
    let (br, bg, bb) = split(b);
    pack(ar + (br - ar) * t, ag + (bg - ag) * t, ab + (bb - ab) * t)
}

pub fn scale(c: Rgb, f: f32) -> Rgb {
    let (r, g, b) = split(c);
    pack(r * f, g * f, b * f)
}

pub fn add(c: Rgb, d: Rgb) -> Rgb {
    let (r, g, b) = split(c);
    let (dr, dg, db) = split(d);
    pack(r + dr, g + dg, b + db)
}

/// HSV to RGB, h in degrees, s and v in 0..1.
pub fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let h = h.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    pack((r + m) * 255.0, (g + m) * 255.0, (b + m) * 255.0)
}
