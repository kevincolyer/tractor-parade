// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sparks, dust, debris and drops: little things thrown off by what happens in
//! a cave. They are cosmetic, kept in cave pixels, and drawn between ticks.

use crate::palette;
use crate::rng::Rng;
use crate::video::Rgb;

/// The most there can be at once; the oldest make way.
const MOST: usize = 700;

/// How one kind of particle behaves.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub colour: Rgb,
    /// Fastest it is thrown, in pixels a tick.
    pub speed: f32,
    /// Added to its fall each tick; negative rises.
    pub gravity: f32,
    /// Share of its speed kept each tick.
    pub drag: f32,
    /// Longest life in ticks.
    pub life: f32,
    /// Side in pixels.
    pub size: i32,
    /// Adds its light to what is behind, rather than covering it.
    pub glows: bool,
}

impl Style {
    /// A spark that flies out and fades.
    pub const fn spark(colour: Rgb) -> Self {
        Self { colour, speed: 1.6, gravity: 0.03, drag: 0.93, life: 28.0, size: 1, glows: true }
    }

    /// Dust that puffs up and hangs.
    pub const fn dust(colour: Rgb) -> Self {
        Self { colour, speed: 0.7, gravity: -0.004, drag: 0.9, life: 30.0, size: 1, glows: false }
    }

    /// Bits that drop.
    pub const fn debris(colour: Rgb) -> Self {
        Self { colour, speed: 1.1, gravity: 0.09, drag: 0.98, life: 45.0, size: 2, glows: false }
    }

    /// Light that drifts upwards.
    pub const fn ember(colour: Rgb) -> Self {
        Self { colour, speed: 0.5, gravity: -0.015, drag: 0.95, life: 50.0, size: 1, glows: true }
    }
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    style: Style,
}

pub struct Particles {
    list: Vec<Particle>,
    rng: Rng,
}

impl Particles {
    pub fn new(seed: u64) -> Self {
        Self { list: Vec::new(), rng: Rng::new(seed) }
    }

    /// Throw `count` particles out from within `spread` pixels of `(x, y)`.
    pub fn burst(&mut self, (x, y): (i32, i32), spread: (i32, i32), count: usize, style: Style) {
        for _ in 0..count {
            let turn = self.rng.f32() * std::f32::consts::TAU;
            let speed = style.speed * (0.25 + 0.75 * self.rng.f32());
            let (ox, oy) = (self.rng.f32() * 2.0 - 1.0, self.rng.f32() * 2.0 - 1.0);
            let life = style.life * (0.5 + 0.5 * self.rng.f32());
            self.list.push(Particle {
                x: x as f32 + ox * spread.0 as f32,
                y: y as f32 + oy * spread.1 as f32,
                vx: turn.cos() * speed,
                vy: turn.sin() * speed,
                age: 0.0,
                life,
                style,
            });
        }
        let over = self.list.len().saturating_sub(MOST);
        self.list.drain(..over);
    }

    /// A number from 0 to `n` less one, for choosing where things come off.
    pub fn below(&mut self, n: u32) -> u32 {
        self.rng.below(n)
    }

    pub fn tick(&mut self) {
        for p in &mut self.list {
            p.x += p.vx;
            p.y += p.vy;
            p.vx *= p.style.drag;
            p.vy = p.vy * p.style.drag + p.style.gravity;
            p.age += 1.0;
        }
        self.list.retain(|p| p.age < p.life);
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Plot each one `part` of a tick on from the last: its pixel in the cave,
    /// colour, how solid it is, and whether it glows.
    pub fn draw(&self, part: f32, put: &mut dyn FnMut(i32, i32, Rgb, f32, bool)) {
        for p in &self.list {
            let left = (1.0 - (p.age + part) / p.life).clamp(0.0, 1.0);
            // Full strength for the first half of its life.
            let strength = (left * 2.0).min(1.0);
            let (x, y) = ((p.x + p.vx * part).floor() as i32, (p.y + p.vy * part).floor() as i32);
            // Hot at the start.
            let colour = if p.style.glows {
                palette::lerp(p.style.colour, 0xFFFFFF, (left - 0.6).max(0.0))
            } else {
                p.style.colour
            };
            for dy in 0..p.style.size {
                for dx in 0..p.style.size {
                    put(x + dx, y + dy, colour, strength, p.style.glows);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_flies_out_and_dies_away() {
        let mut p = Particles::new(1);
        p.burst((100, 100), (2, 2), 40, Style::spark(0xFF0000));
        assert_eq!(p.len(), 40);
        for _ in 0..40 {
            p.tick();
        }
        assert_eq!(p.len(), 0);
    }

    #[test]
    fn there_are_never_too_many() {
        let mut p = Particles::new(1);
        p.burst((0, 0), (0, 0), MOST + 100, Style::debris(1));
        assert_eq!(p.len(), MOST);
    }

    #[test]
    fn debris_falls_and_embers_rise() {
        for (style, down) in [(Style::debris(1), true), (Style::ember(1), false)] {
            let mut p = Particles::new(2);
            p.burst((0, 0), (0, 0), 100, style);
            for _ in 0..20 {
                p.tick();
            }
            let mean = p.list.iter().map(|q| q.y).sum::<f32>() / p.len() as f32;
            assert_eq!(mean > 0.0, down, "{mean}");
        }
    }
}
