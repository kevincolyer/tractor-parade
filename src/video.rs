// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The 384×216 true-colour framebuffer and its scaling to the window.

#![allow(dead_code)] // some drawing calls are first used by later stages

pub const WIDTH: usize = 384;
pub const HEIGHT: usize = 216;

use crate::font::Font;
use crate::palette::{self, Ramp};

pub type Rgb = u32;

pub const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

/// The picture's size in an `ow`×`oh` window, keeping the aspect ratio. A whole
/// number of screen pixels per game pixel is used unless that would waste more
/// than half a step, because uneven pixel widths make scrolling shimmer.
fn fit(ow: usize, oh: usize) -> (usize, usize) {
    let f = (ow as f32 / WIDTH as f32).min(oh as f32 / HEIGHT as f32);
    let int = f.floor();
    let f = if int >= 1.0 && f - int <= 0.5 { int } else { f };
    let dw = ((WIDTH as f32 * f) as usize).clamp(1, ow);
    let dh = ((HEIGHT as f32 * f) as usize).clamp(1, oh);
    (dw, dh)
}

/// A pixel of the front or middle layer that lets what is behind show through.
pub const CLEAR: Rgb = 0xFF00_0000;

/// Steps in a game pixel, for placing the middle layer. A multiple of 5, so
/// that a screen pixel at 5× is a whole number of steps.
pub const SUB: i64 = 1280;

/// The middle layer is a column wider than the picture, so it can slide.
const MID_W: usize = WIDTH + 1;

/// A front-layer pixel that shows the dashed road line, which is placed as the
/// picture is scaled so that it too moves by screen pixels.
pub const DASH: Rgb = 0xFE00_0000;
/// The line repeats every this many game pixels, the first of them painted.
const DASH_EVERY: usize = 32;
const DASH_LONG: usize = 14;
const PAINTED: Rgb = rgb(120, 118, 100);

/// Sliding layers in front of the front layer: road coins, road hazards, one
/// for each row of the crowd, and the title's message.
pub const NEAR: usize = 5;

/// Layers put together as they are scaled to the window. The middle and near
/// ones slide by whole *screen* pixels, so they move without juddering.
pub struct Frame {
    /// The front layer, which most drawing goes to.
    pub pix: Vec<Rgb>,
    pub back: Vec<Rgb>,
    mid: Vec<Rgb>,
    /// How far left the middle layer is slid, in 1/SUB of a game pixel.
    pub shift: i64,
    near: [Vec<Rgb>; NEAR],
    near_shift: [i64; NEAR],
    /// Front-layer pixels that near layer 0 passes behind: the tyres.
    tyre: Vec<bool>,
    /// How far the road line has moved left, in 1/SUB of a game pixel.
    pub dash_shift: i64,
    /// The road's colour between the dashes.
    pub tarmac: Rgb,
}

impl Frame {
    pub fn new() -> Self {
        Self {
            pix: vec![0; WIDTH * HEIGHT],
            back: vec![0; WIDTH * HEIGHT],
            mid: vec![CLEAR; MID_W * HEIGHT],
            shift: 0,
            near: std::array::from_fn(|_| vec![CLEAR; WIDTH * HEIGHT]),
            near_shift: [0; NEAR],
            tyre: vec![false; WIDTH * HEIGHT],
            dash_shift: 0,
            tarmac: 0,
        }
    }

    /// Empty the front and middle layers.
    pub fn clear_layers(&mut self) {
        self.pix.fill(CLEAR);
        self.mid.fill(CLEAR);
        self.tyre.fill(false);
        self.near.iter_mut().for_each(|l| l.fill(CLEAR));
    }

    /// Draw on near layer `n` (higher is nearer), slid left by `shift`, which
    /// is under one game pixel, in 1/SUB.
    pub fn on_near(&mut self, n: usize, shift: i64, draw: impl FnOnce(&mut Self)) {
        self.near_shift[n] = shift;
        std::mem::swap(&mut self.pix, &mut self.near[n]);
        draw(self);
        std::mem::swap(&mut self.pix, &mut self.near[n]);
    }

    /// Fill a rectangle of the middle layer, clipped.
    pub fn mid_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        let (x0, x1) = (x.clamp(0, MID_W as i32), (x + w).clamp(0, MID_W as i32));
        for row in y.max(0)..(y + h).min(HEIGHT as i32) {
            let start = row as usize * MID_W;
            self.mid[start + x0 as usize..start + x1.max(x0) as usize].fill(c);
        }
    }

    /// What shows at a place in the front layer, looking through clear pixels.
    fn seen(&self, x: usize, y: usize) -> Rgb {
        [self.pix[y * WIDTH + x], self.mid[y * MID_W + x]]
            .into_iter()
            .find(|&c| c != CLEAR)
            .unwrap_or(self.back[y * WIDTH + x])
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            self.pix[y as usize * WIDTH + x as usize] = c;
        }
    }

    /// Put a pixel of a tyre, which things on near layer 0 go behind.
    pub fn put_tyre(&mut self, x: i32, y: i32, c: Rgb) {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            self.tyre[y as usize * WIDTH + x as usize] = true;
            self.put(x, y, c);
        }
    }

    /// Fill a rectangle, clipped to the frame.
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        let (x0, x1) = (x.clamp(0, WIDTH as i32), (x + w).clamp(0, WIDTH as i32));
        for row in y.max(0)..(y + h).min(HEIGHT as i32) {
            let start = row as usize * WIDTH;
            self.pix[start + x0 as usize..start + x1.max(x0) as usize].fill(c);
        }
    }

    /// Alpha-blend `c` over the pixel (a in 0..1).
    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            let i = y as usize * WIDTH + x as usize;
            // The road line is only a marker here: tinting it would black it out.
            if self.pix[i] == DASH {
                return;
            }
            self.pix[i] = palette::lerp(self.seen(x as usize, y as usize), c, a);
        }
    }

    /// Darken rows `y0..y1` to `keep`/256 of their brightness.
    pub fn darken_rows(&mut self, y0: usize, y1: usize, keep: u32) {
        for p in &mut self.pix[y0 * WIDTH..y1.min(HEIGHT) * WIDTH] {
            let rb = (((*p & 0xff00ff) * keep) >> 8) & 0xff00ff;
            let g = (((*p & 0x00ff00) * keep) >> 8) & 0x00ff00;
            *p = rb | g;
        }
    }

    /// Additive blend, for glows and particles.
    #[inline]
    pub fn add(&mut self, x: i32, y: i32, c: Rgb) {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            let i = y as usize * WIDTH + x as usize;
            if self.pix[i] == DASH {
                return;
            }
            self.pix[i] = palette::add(self.seen(x as usize, y as usize), c);
        }
    }

    /// Draw the set pixels of an 8×8 glyph, colouring each with `f(row, col)`.
    pub fn glyph_with(&mut self, x: i32, y: i32, g: &[u8; 8], mut f: impl FnMut(usize, usize) -> Rgb) {
        for (r, &bits) in g.iter().enumerate() {
            for c in 0..8 {
                if bits & (0x80 >> c) != 0 {
                    let col = f(r, c);
                    self.put(x + c as i32, y + r as i32, col);
                }
            }
        }
    }

    /// Draw a glyph with a vertical gradient, bevel highlights on exposed top
    /// edges, darker exposed bottom edges, and an optional soft drop shadow.
    pub fn glyph_shaded(&mut self, x: i32, y: i32, g: &[u8; 8], ramp: Ramp, shadow: bool) {
        let on = |r: i32, c: i32| -> bool {
            (0..8).contains(&r) && (0..8).contains(&c) && g[r as usize] & (0x80 >> c) != 0
        };
        if shadow {
            for r in 0..8 {
                for c in 0..8 {
                    if on(r, c) && !on(r + 1, c + 1) {
                        self.blend(x + c + 1, y + r + 1, 0, 0.55);
                    }
                }
            }
        }
        self.glyph_with(x, y, g, |r, c| {
            let (r, c) = (r as i32, c as i32);
            let mut col = palette::lerp(ramp.top, ramp.bottom, r as f32 / 7.0);
            if !on(r - 1, c) {
                col = palette::lerp(col, 0xFFFFFF, 0.35);
            } else if !on(r + 1, c) {
                col = palette::scale(col, 0.7);
            } else if !on(r, c - 1) {
                col = palette::lerp(col, 0xFFFFFF, 0.12);
            } else if !on(r, c + 1) {
                col = palette::scale(col, 0.85);
            }
            col
        });
    }

    pub fn text(&mut self, font: &Font, x: i32, y: i32, s: &str, ramp: Ramp) {
        for (i, ch) in s.chars().enumerate() {
            if ch != ' ' {
                self.glyph_shaded(x + i as i32 * 8, y, font.glyph(ch), ramp, true);
            }
        }
    }

    /// Nearest-neighbour scale into a window buffer, letterboxed to the size
    /// chosen by [`fit`].
    pub fn scale_into(&self, out: &mut [u32], ow: usize, oh: usize) {
        let (dw, dh) = fit(ow, oh);
        let ox = (ow - dw) / 2;
        let oy = (oh - dh) / 2;
        // Clear only the letterbox borders.
        out[..oy * ow].fill(0);
        out[(oy + dh) * ow..].fill(0);
        for y in oy..oy + dh {
            out[y * ow..y * ow + ox].fill(0);
            out[y * ow + ox + dw..(y + 1) * ow].fill(0);
        }
        // Which game column each screen column shows, in the still layers and
        // in the middle one, which is slid by whole screen pixels.
        let screen = |shift: i64| (shift * dw as i64 / (WIDTH as i64 * SUB)) as usize;
        let slide = screen(self.shift);
        let dash = screen(self.dash_shift.rem_euclid(DASH_EVERY as i64 * SUB));
        let line: Vec<Rgb> = (0..dw)
            .map(|x| {
                let along = (x + dash) * WIDTH / dw % DASH_EVERY;
                if along < DASH_LONG { PAINTED } else { self.tarmac }
            })
            .collect();
        let near_maps: [Vec<usize>; NEAR] = std::array::from_fn(|n| {
            let slide = screen(self.near_shift[n]);
            (0..dw).map(|x| ((x + slide) * WIDTH / dw).min(WIDTH - 1)).collect()
        });
        let xmap: Vec<(usize, usize)> = (0..dw)
            .map(|x| (x * WIDTH / dw, ((x + slide) * WIDTH / dw).min(WIDTH)))
            .collect();
        // Compose each source row once, then copy it down for the repeated rows.
        let mut y = 0;
        while y < dh {
            let sy = y * HEIGHT / dh;
            let front = &self.pix[sy * WIDTH..(sy + 1) * WIDTH];
            let back = &self.back[sy * WIDTH..(sy + 1) * WIDTH];
            let mid = &self.mid[sy * MID_W..(sy + 1) * MID_W];
            let row = (oy + y) * ow + ox;
            let near: [&[Rgb]; NEAR] = std::array::from_fn(|n| &self.near[n][sy * WIDTH..(sy + 1) * WIDTH]);
            // Most rows of most of these layers are empty; skip them.
            let busy: Vec<usize> =
                (0..NEAR).rev().filter(|&n| near[n].iter().any(|&c| c != CLEAR)).collect();
            for (i, (d, &(x, mx))) in out[row..row + dw].iter_mut().zip(&xmap).enumerate() {
                let nearest = busy
                    .iter()
                    .copied()
                    .filter(|&n| n > 0 || !self.tyre[sy * WIDTH + x])
                    .map(|n| near[n][near_maps[n][i]])
                    .find(|&c| c != CLEAR);
                *d = if let Some(c) = nearest {
                    c
                } else if front[x] == DASH {
                    line[i]
                } else if front[x] != CLEAR {
                    front[x]
                } else if mid[mx] != CLEAR {
                    mid[mx]
                } else {
                    back[x]
                };
            }
            let mut y2 = y + 1;
            while y2 < dh && y2 * HEIGHT / dh == sy {
                out.copy_within(row..row + dw, (oy + y2) * ow + ox);
                y2 += 1;
            }
            y = y2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_hd_is_filled_exactly_at_five_times() {
        assert_eq!(fit(1920, 1080), (1920, 1080));
        assert_eq!(fit(1152, 648), (1152, 648));
        assert_eq!(fit(1280, 720), (1152, 648)); // 3×, not 3.33×
        assert_eq!(fit(3840, 2160), (3840, 2160));
    }

    #[test]
    fn a_large_gap_falls_back_to_fractional_scaling() {
        assert_eq!(fit(2560, 1440), (2560, 1440)); // 6.67×
        assert_eq!(fit(192, 200), (192, 108)); // smaller than native
    }

    #[test]
    fn the_picture_is_centred_with_black_borders() {
        let mut f = Frame::new();
        f.pix.fill(0xFFFFFF);
        let mut out = vec![1u32; 1280 * 720];
        f.scale_into(&mut out, 1280, 720);
        let at = |x: usize, y: usize| out[y * 1280 + x];
        assert_eq!([at(63, 360), at(64, 360), at(1215, 360), at(1216, 360)], [0, 0xFFFFFF, 0xFFFFFF, 0]);
        assert_eq!([at(640, 35), at(640, 36), at(640, 683), at(640, 684)], [0, 0xFFFFFF, 0xFFFFFF, 0]);
    }

    #[test]
    fn the_middle_layer_slides_one_screen_pixel_at_a_time() {
        let mut f = Frame::new();
        f.clear_layers();
        f.mid_rect(100, 0, 50, HEIGHT as i32, 7);
        let mut out = vec![0u32; 1920 * 1080];
        // A fifth of a game pixel a step is one screen pixel at 5×.
        for step in 0..=5 {
            f.shift = step * SUB / 5;
            f.scale_into(&mut out, 1920, 1080);
            let edge = out[..1920].iter().position(|&p| p == 7);
            assert_eq!(edge, Some(500 - step as usize));
        }
    }

    #[test]
    fn near_layers_cover_the_front_and_slide_by_screen_pixels() {
        let mut f = Frame::new();
        f.clear_layers();
        f.pix.fill(1);
        let mut out = vec![0u32; 1920 * 1080];
        // Three fifths of a game pixel is three screen pixels at 5×.
        f.on_near(0, SUB * 3 / 5, |f| f.rect(100, 0, 50, HEIGHT as i32, 7));
        f.scale_into(&mut out, 1920, 1080);
        assert_eq!(out[..1920].iter().position(|&p| p == 7), Some(497));
        assert_eq!(out[0], 1);
    }

    #[test]
    fn the_lowest_near_layer_passes_behind_tyres() {
        let mut f = Frame::new();
        f.clear_layers();
        f.put_tyre(10, 0, 3);
        f.on_near(0, 0, |f| f.rect(0, 0, 20, 1, 7));
        let mut out = vec![0u32; WIDTH * HEIGHT];
        f.scale_into(&mut out, WIDTH, HEIGHT);
        assert_eq!(out[9..12], [7, 3, 7]);
    }

    #[test]
    fn the_road_line_moves_left_by_screen_pixels() {
        let mut f = Frame::new();
        f.pix.fill(DASH);
        let mut out = vec![0u32; 1920 * 1080];
        for step in 0..4 {
            // Two fifths of a game pixel is two screen pixels at 5×.
            f.dash_shift = step * SUB * 2 / 5;
            f.scale_into(&mut out, 1920, 1080);
            let end = out[..1920].iter().position(|&p| p != PAINTED);
            assert_eq!(end, Some(DASH_LONG * 5 - step as usize * 2));
        }
    }

    #[test]
    fn rectangles_are_clipped_to_the_frame() {
        let mut f = Frame::new();
        f.rect(-5, -5, 7, 7, 1);
        f.rect(WIDTH as i32 - 1, HEIGHT as i32 - 1, 9, 9, 2);
        assert_eq!(f.pix.iter().filter(|&&p| p == 1).count(), 4);
        assert_eq!(f.pix.iter().filter(|&&p| p == 2).count(), 1);
    }
}
