//! Cave colour schemes (top-to-bottom gradients) and shading helpers.

#![allow(dead_code)] // some helpers are first used by later stages

use crate::cave::ThemeKind;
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

/// The flea's colours.
pub const FLEA_BODY: Ramp = ramp(rgb(255, 252, 150), rgb(235, 165, 10));
pub const FLEA_EYE: Rgb = rgb(230, 40, 110);
pub const FLEA_EDGE: Rgb = rgb(40, 16, 8);

pub const DRAKE_HIDE: Ramp = ramp(rgb(244, 58, 40), rgb(160, 12, 22));
pub const DRAKE_WING: Ramp = ramp(rgb(196, 28, 34), rgb(122, 6, 30));
pub const DRAKE_EYE: Ramp = ramp(rgb(255, 255, 170), rgb(255, 180, 20));
pub const DRAKE_MOUTH: Ramp = ramp(rgb(70, 0, 12), rgb(34, 0, 8));
pub const FANG: u32 = rgb(255, 250, 230);
pub const PLANT_STALK: Ramp = ramp(rgb(110, 210, 90), rgb(20, 100, 50));
pub const PLANT_JAW: Ramp = ramp(rgb(210, 255, 100), rgb(220, 40, 110));
pub const DANGER: Ramp = ramp(rgb(255, 130, 110), rgb(220, 20, 40));

/// One cave's colour scheme.
pub struct Theme {
    /// Behind everything, top and bottom of the screen.
    pub sky: Ramp,
    /// Rock joined to the edge of the cave.
    pub wall: Ramp,
    /// Free-floating rocks take these in turn.
    pub ledges: &'static [Ramp],
    pub cap: Ramp,
    pub small_cap: Ramp,
    pub stem: Ramp,
    pub weed: Ramp,
    pub glow: Rgb,
}

pub fn theme(kind: ThemeKind) -> &'static Theme {
    match kind {
        ThemeKind::Spore => &SPORE,
        ThemeKind::Garden => &GARDEN,
        ThemeKind::Weep => &WEEP,
        ThemeKind::Glass => &GLASS,
        ThemeKind::Maw => &MAW,
    }
}

const GARDEN: Theme = Theme {
    sky: ramp(rgb(2, 12, 10), rgb(8, 24, 14)),
    wall: ramp(rgb(70, 140, 80), rgb(20, 62, 50)),
    ledges: &[
        ramp(rgb(214, 90, 120), rgb(102, 26, 70)),
        ramp(rgb(226, 158, 60), rgb(116, 62, 22)),
        ramp(rgb(150, 104, 206), rgb(62, 36, 112)),
        ramp(rgb(150, 190, 70), rgb(60, 92, 26)),
        ramp(rgb(190, 112, 84), rgb(92, 44, 42)),
    ],
    cap: ramp(rgb(255, 214, 90), rgb(200, 96, 10)),
    small_cap: ramp(rgb(255, 150, 220), rgb(170, 40, 150)),
    stem: ramp(rgb(236, 240, 214), rgb(130, 150, 120)),
    weed: ramp(rgb(200, 255, 140), rgb(40, 150, 90)),
    glow: rgb(255, 236, 130),
};

const WEEP: Theme = Theme {
    sky: ramp(rgb(2, 8, 18), rgb(6, 18, 34)),
    wall: ramp(rgb(60, 112, 156), rgb(20, 40, 78)),
    ledges: &[
        ramp(rgb(90, 160, 170), rgb(28, 66, 88)),
        ramp(rgb(128, 128, 176), rgb(50, 44, 92)),
        ramp(rgb(80, 138, 120), rgb(24, 58, 58)),
        ramp(rgb(160, 120, 150), rgb(70, 42, 78)),
    ],
    cap: ramp(rgb(160, 220, 255), rgb(40, 110, 200)),
    small_cap: ramp(rgb(200, 255, 240), rgb(60, 180, 170)),
    stem: ramp(rgb(210, 224, 240), rgb(100, 120, 150)),
    weed: ramp(rgb(150, 230, 190), rgb(30, 110, 110)),
    glow: rgb(150, 210, 255),
};

const GLASS: Theme = Theme {
    sky: ramp(rgb(10, 6, 22), rgb(24, 12, 40)),
    wall: ramp(rgb(120, 130, 200), rgb(52, 48, 108)),
    ledges: &[
        ramp(rgb(180, 150, 236), rgb(82, 52, 144)),
        ramp(rgb(120, 190, 220), rgb(40, 90, 132)),
        ramp(rgb(226, 150, 196), rgb(116, 52, 110)),
        ramp(rgb(170, 176, 196), rgb(78, 80, 110)),
    ],
    cap: ramp(rgb(240, 200, 255), rgb(150, 80, 220)),
    small_cap: ramp(rgb(180, 255, 255), rgb(30, 160, 210)),
    stem: ramp(rgb(240, 240, 255), rgb(140, 140, 180)),
    weed: ramp(rgb(190, 220, 255), rgb(90, 100, 200)),
    glow: rgb(210, 190, 255),
};

const MAW: Theme = Theme {
    sky: ramp(rgb(14, 2, 4), rgb(34, 6, 6)),
    wall: ramp(rgb(160, 50, 56), rgb(70, 14, 30)),
    ledges: &[
        ramp(rgb(208, 108, 60), rgb(100, 32, 24)),
        ramp(rgb(150, 90, 110), rgb(66, 30, 52)),
        ramp(rgb(190, 150, 80), rgb(94, 62, 28)),
        ramp(rgb(130, 106, 150), rgb(54, 36, 78)),
        ramp(rgb(124, 130, 110), rgb(50, 54, 48)),
    ],
    cap: ramp(rgb(255, 160, 80), rgb(190, 30, 10)),
    small_cap: ramp(rgb(255, 230, 120), rgb(220, 110, 20)),
    stem: ramp(rgb(240, 220, 200), rgb(150, 110, 100)),
    weed: ramp(rgb(255, 170, 90), rgb(150, 50, 30)),
    glow: rgb(255, 150, 80),
};

pub const SWIFT_HIDE: Ramp = ramp(rgb(80, 230, 200), rgb(10, 110, 130));
pub const SWIFT_WING: Ramp = ramp(rgb(200, 255, 230), rgb(60, 200, 170));
pub const ELDER_HIDE: Ramp = ramp(rgb(214, 90, 255), rgb(96, 10, 130));
pub const ELDER_WING: Ramp = ramp(rgb(255, 130, 170), rgb(200, 20, 80));
pub const ELDER_HORN: Ramp = ramp(rgb(255, 250, 220), rgb(190, 170, 130));

pub const SPORE: Theme = Theme {
    sky: ramp(rgb(4, 4, 14), rgb(12, 6, 24)),
    wall: ramp(rgb(92, 84, 206), rgb(46, 30, 112)),
    ledges: &[
        ramp(rgb(214, 130, 62), rgb(110, 48, 30)),
        ramp(rgb(188, 86, 196), rgb(86, 28, 112)),
        ramp(rgb(76, 176, 118), rgb(20, 82, 78)),
        ramp(rgb(204, 78, 104), rgb(104, 24, 62)),
        ramp(rgb(138, 144, 168), rgb(58, 56, 84)),
        ramp(rgb(70, 142, 204), rgb(26, 54, 118)),
    ],
    cap: ramp(rgb(255, 130, 140), rgb(170, 30, 80)),
    small_cap: ramp(rgb(140, 255, 235), rgb(0, 150, 180)),
    stem: ramp(rgb(240, 236, 220), rgb(150, 140, 160)),
    weed: ramp(rgb(220, 255, 120), rgb(70, 170, 70)),
    glow: rgb(120, 255, 200),
};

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
