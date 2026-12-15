// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Soft light added around the things that shine.

use crate::cave::Decor;
use crate::palette::{self, Theme};
use crate::scenery::{Kind, Prop};
use crate::video::Rgb;
use crate::world::CELL;

/// Add a round glow of `radius` pixels, strongest at `(x, y)`, through `add`.
pub fn halo((x, y): (i32, i32), radius: i32, colour: Rgb, strength: f32, add: &mut dyn FnMut(i32, i32, Rgb)) {
    let reach = (radius * radius) as f32;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let near = 1.0 - (dx * dx + dy * dy) as f32 / reach;
            if near > 0.0 {
                add(x + dx, y + dy, palette::scale(colour, near * near * strength));
            }
        }
    }
}

/// The light of a piece of scenery, if it gives any, as it is `t` ticks into
/// the cave. `(x, y)` is the top left of its cell.
pub fn prop(prop: &Prop, (x, y): (i32, i32), t: f32, theme: &Theme, add: &mut dyn FnMut(i32, i32, Rgb)) {
    // Each breathes in its own time.
    let phase = (prop.seed % 628) as f32 / 100.0;
    let pulse = 0.75 + 0.25 * (t * 0.045 + phase).sin();
    let floor = y + CELL;
    let mid = x + CELL / 2;
    let (at, radius, colour, strength) = match prop.kind {
        Kind::Decor(Decor::Mushroom) => ((mid, floor - 10), 18, theme.cap.top, 0.28),
        Kind::Decor(Decor::Fungus) => ((mid, floor - 8), 12, theme.small_cap.top, 0.34),
        Kind::Decor(Decor::Motes) => ((mid, y + CELL / 2), 10, theme.glow, 0.2),
        // The way out spills light.
        Kind::Spark => ((mid, y + CELL / 2), 16, theme.glow, 0.14),
        _ => return,
    };
    halo(at, radius, colour, strength * pulse, add);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glow_fades_out_from_its_middle() {
        let mut seen = std::collections::HashMap::new();
        halo((0, 0), 8, 0xFFFFFF, 0.5, &mut |x, y, c| {
            seen.insert((x, y), c & 255);
        });
        assert!(seen[&(0, 0)] > seen[&(4, 0)] && seen[&(4, 0)] > seen[&(7, 0)]);
        assert!(!seen.contains_key(&(8, 0)));
    }
}
