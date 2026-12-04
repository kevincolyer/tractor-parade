//! Lancashire behind the parade: moorland, stone terraces and local landmarks,
//! all drawn on the sliding middle layer.

use crate::tractors::BULBS;
use crate::video::{Frame, Rgb, WIDTH, rgb};

/// The row the buildings stand on, high enough to be seen over the tractors.
const BASE: i32 = 128;
const FOOT: i32 = 158;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Terrace,
    DarwenTower,
    DogInn,
    RankenArms,
    Chapel,
    TurtonTower,
    Viaduct,
    Moor,
}

impl Place {
    pub fn width(self) -> i64 {
        match self {
            Place::Terrace => 132,
            Place::DarwenTower => 150,
            Place::DogInn => 104,
            Place::RankenArms => 150,
            Place::Chapel => 120,
            Place::TurtonTower => 110,
            Place::Viaduct => 160,
            Place::Moor => 70,
        }
    }

    pub fn name(self) -> Option<&'static str> {
        match self {
            Place::DarwenTower => Some("DARWEN TOWER"),
            Place::DogInn => Some("THE DOG INN, BELTHORN"),
            Place::RankenArms => Some("THE RANKEN ARMS, HODDLESDEN"),
            Place::Chapel => Some("PICKUP BANK CHAPEL, HODDLESDEN"),
            Place::TurtonTower => Some("TURTON TOWER"),
            Place::Viaduct => Some("ENTWISTLE VIADUCT"),
            Place::Terrace | Place::Moor => None,
        }
    }
}

use Place::*;

/// The route, in order. It repeats.
pub const ROUTE: [Place; 15] = [
    Terrace, DogInn, Moor, Terrace, DarwenTower, Terrace, RankenArms, Terrace, Moor, Chapel,
    Terrace, TurtonTower, Moor, Viaduct, Moor,
];

pub fn route_length() -> i64 {
    ROUTE.iter().map(|p| p.width()).sum()
}

/// The places on screen when the route has scrolled `offset` pixels, each with
/// the screen column of its left edge.
pub fn on_screen(offset: i64) -> Vec<(Place, i32)> {
    let total = route_length();
    let mut x = -offset.rem_euclid(total);
    let mut seen = Vec::new();
    for place in ROUTE.iter().cycle() {
        if x > WIDTH as i64 {
            break;
        }
        if x + place.width() > 0 {
            seen.push((*place, x as i32));
        }
        x += place.width();
    }
    seen
}

const STONE: Rgb = rgb(92, 76, 70);
const STONE_DARK: Rgb = rgb(66, 54, 54);
const SLATE: Rgb = rgb(44, 42, 62);
const LIT: Rgb = rgb(255, 196, 96);
const FRAME: Rgb = rgb(200, 190, 180);

fn r(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    f.mid_rect(x, y, w, h, c);
}

/// A wall with courses of stone picked out.
fn stonework(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
    r(f, x, y, w, h, c);
    for row in (2..h).step_by(4) {
        for col in ((row / 4 % 2) * 4..w).step_by(9) {
            r(f, x + col, y + row, 4.min(w - col), 1, STONE_DARK);
        }
    }
}

/// A sash window, lit or dark.
fn window(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, lit: bool) {
    r(f, x - 1, y - 1, w + 2, h + 2, FRAME);
    r(f, x, y, w, h, if lit { LIT } else { rgb(30, 34, 56) });
    r(f, x + w / 2, y, 1, h, FRAME);
    r(f, x, y + h / 2, w, 1, FRAME);
}

/// A pitched roof over `w` columns, its eaves at `y`.
fn roof(f: &mut Frame, x: i32, y: i32, w: i32, h: i32) {
    for row in 0..h {
        let inset = (h - row) / 2;
        r(f, x - 2 + inset, y - h + row, w + 4 - inset * 2, 1, if row % 3 == 2 { rgb(60, 58, 82) } else { SLATE });
    }
}

/// A chimney with smoke drifting off it.
fn chimney(f: &mut Frame, x: i32, y: i32, ticks: u64) {
    r(f, x, y, 6, 10, STONE_DARK);
    r(f, x + 1, y - 3, 2, 3, rgb(130, 70, 50));
    r(f, x + 4, y - 3, 2, 3, rgb(130, 70, 50));
    for puff in 0..4 {
        let age = ((ticks / 3 + puff * 12 + x.unsigned_abs() as u64) % 48) as i32;
        let shade = 70 - age as u8;
        let size = 1 + age / 16;
        r(f, x + 1 + age / 3, y - 5 - age / 3, size, size, rgb(shade, shade, shade + 20));
    }
}

/// A string of bulbs that twinkle in turn.
fn lights(f: &mut Frame, x: i32, y: i32, w: i32, ticks: u64) {
    for n in 0..w / 4 {
        let on = (n as u64 + ticks / 12) % 3 != 0;
        let colour = BULBS[n as usize % 5];
        r(f, x + n * 4, y + n % 2, 1, 1, if on { colour } else { rgb(90, 80, 90) });
    }
}

/// Letters three pixels wide and five tall, for signs: just those needed.
fn tiny(c: char) -> [u8; 5] {
    match c {
        'A' => [2, 5, 7, 5, 5],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'K' => [5, 5, 6, 5, 5],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        _ => [0; 5],
    }
}

fn sign(f: &mut Frame, x: i32, y: i32, text: &str, colour: Rgb) {
    for (i, c) in text.chars().enumerate() {
        for (row, bits) in tiny(c).iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) != 0 {
                    r(f, x + i as i32 * 4 + col, y + row as i32, 1, 1, colour);
                }
            }
        }
    }
}

/// The rolling moor under everything. `world` is the column along the route.
fn hills(f: &mut Frame, offset: i64) {
    for x in 0..=WIDTH as i32 {
        let world = (offset + i64::from(x)).rem_euclid(route_length()) as f32;
        // Whole waves per route, so the skyline joins up where it repeats.
        let turn = world / route_length() as f32 * std::f32::consts::TAU;
        let top = 112.0 - 12.0 * (turn * 5.0).sin() - 5.0 * (turn * 13.0).sin();
        r(f, x, top as i32, 1, FOOT - top as i32, rgb(16, 20, 38));
        r(f, x, top as i32, 1, 1, rgb(40, 48, 76));
        r(f, x, BASE, 1, FOOT - BASE, rgb(18, 26, 34));
        // A dry-stone wall along the roadside.
        r(f, x, 148, 1, 10, if (world as i32 / 5 + x % 2) % 3 == 0 { rgb(40, 38, 46) } else { rgb(56, 52, 58) });
    }
}

fn terrace(f: &mut Frame, x: i32, ticks: u64) {
    // Four stone cottages stepping along, as in Hoddlesden.
    for house in 0..4 {
        let hx = x + 2 + house * 32;
        let step = house % 2 * 2;
        let top = BASE - 38 + step;
        stonework(f, hx, top, 32, 38 - step, STONE);
        roof(f, hx, top, 32, 11);
        chimney(f, hx + 3, top - 17, ticks);
        window(f, hx + 5, top + 5, 8, 11, house != 2);
        window(f, hx + 20, top + 5, 8, 11, house % 2 == 0);
        window(f, hx + 18, top + 22, 10, 11, house != 1);
        // Door in a pale stone surround, with a wreath.
        r(f, hx + 4, top + 20, 10, BASE - top - 20, FRAME);
        r(f, hx + 5, top + 22, 8, BASE - top - 22, [rgb(90, 90, 110), rgb(140, 70, 30), rgb(40, 90, 70)][house as usize % 3]);
        r(f, hx + 7, top + 25, 4, 4, rgb(40, 130, 60));
        r(f, hx + 8, top + 26, 2, 2, rgb(220, 40, 50));
        lights(f, hx, top + 1, 32, ticks + house as u64 * 7);
    }
}

fn darwen_tower(f: &mut Frame, x: i32, ticks: u64) {
    let cx = x + 75;
    // Lowered so that the weathervane clears the name above.
    const D: i32 = 15;
    // The hill it stands on.
    for row in 0..30 {
        let half = 30 + row * 3 / 2;
        r(f, cx - half, 98 + row + D, half * 2, 1, if row < 2 { rgb(70, 66, 70) } else { rgb(30, 30, 40) });
    }
    // Eight-sided base with three open arches.
    stonework(f, cx - 19, 76 + D, 38, 22, STONE);
    r(f, cx - 21, 74 + D, 42, 3, rgb(120, 102, 90));
    for (ax, aw) in [(cx - 17, 6), (cx - 6, 12), (cx + 11, 6)] {
        r(f, ax, 85 + D, aw, 13, rgb(12, 10, 18));
        r(f, ax + 1, 83 + D, aw - 2, 2, rgb(12, 10, 18));
        r(f, ax + aw / 2 - 1, 92 + D, 2, 6, rgb(130, 90, 40));
    }
    // Shaft, floodlit from the left, with slit windows.
    stonework(f, cx - 9, 40 + D, 18, 34, STONE);
    r(f, cx - 9, 40 + D, 5, 34, rgb(130, 112, 92));
    for y in [47, 57, 66] {
        r(f, cx - 1, y + D, 2, 4, LIT);
    }
    // Battlements, then the domed lantern and weathervane.
    r(f, cx - 11, 37 + D, 22, 4, rgb(120, 102, 90));
    for n in 0..6 {
        r(f, cx - 11 + n * 4, 34 + D, 2, 3, rgb(120, 102, 90));
    }
    let glow = if ticks % 90 < 60 { rgb(255, 240, 170) } else { rgb(220, 180, 90) };
    r(f, cx - 4, 32 + D, 8, 5, glow);
    r(f, cx - 5, 30 + D, 10, 2, rgb(150, 130, 140));
    r(f, cx - 3, 28 + D, 6, 2, rgb(150, 130, 140));
    r(f, cx, 23 + D, 1, 5, rgb(160, 160, 180));
    let swing = [-4, -2, 1, -2][(ticks / 45 % 4) as usize];
    r(f, cx.min(cx + swing), 24 + D, swing.abs().max(1) + 1, 1, rgb(200, 200, 220));
}

fn dog_inn(f: &mut Frame, x: i32, ticks: u64) {
    let top = BASE - 48;
    stonework(f, x + 8, top, 88, 48, rgb(76, 68, 66));
    roof(f, x + 8, top, 88, 17);
    chimney(f, x + 72, top - 24, ticks);
    lights(f, x + 8, top + 1, 88, ticks);
    sign(f, x + 13, top + 7, "DOG", rgb(235, 225, 190));
    sign(f, x + 13, top + 14, "INN", rgb(235, 225, 190));
    window(f, x + 38, top + 7, 16, 14, true);
    window(f, x + 79, top + 9, 10, 12, true);
    window(f, x + 36, top + 30, 17, 13, true);
    // The gabled porch, blue-grey door and its own window.
    stonework(f, x + 60, top + 28, 34, 20, STONE);
    for row in 0..10 {
        r(f, x + 75 - row * 2, top + 18 + row, 4 + row * 4, 1, SLATE);
        r(f, x + 75 - row * 2, top + 18 + row, 2, 1, FRAME);
    }
    r(f, x + 62, top + 30, 10, 18, rgb(80, 120, 160));
    window(f, x + 79, top + 32, 10, 11, true);
    // Lanterns.
    for (lx, ly) in [(x + 18, top + 25), (x + 95, top + 25)] {
        r(f, lx, ly, 4, 6, rgb(30, 40, 30));
        r(f, lx + 1, ly + 1, 2, 4, rgb(255, 225, 140));
    }
}

fn ranken_arms(f: &mut Frame, x: i32, ticks: u64) {
    let top = BASE - 54;
    // White render above, red brick with stone dressings below.
    r(f, x + 8, top, 134, 26, rgb(176, 176, 190));
    r(f, x + 8, top + 26, 134, 28, rgb(120, 52, 44));
    r(f, x + 8, top + 25, 134, 2, rgb(180, 150, 90));
    roof(f, x + 8, top, 134, 13);
    chimney(f, x + 34, top - 21, ticks);
    chimney(f, x + 106, top - 19, ticks + 17);
    lights(f, x + 8, top + 1, 134, ticks);
    for (n, wx) in [20, 55, 81, 105, 126].into_iter().enumerate() {
        r(f, x + wx - 3, top + 5, 16, 16, rgb(180, 150, 90));
        window(f, x + wx, top + 7, 10, 12, n % 3 != 1);
    }
    sign(f, x + 80, top + 28, "THE RANKEN ARMS", rgb(255, 225, 130));
    // The wide arched window, then windows and the door.
    r(f, x + 15, top + 34, 34, 15, FRAME);
    r(f, x + 18, top + 32, 28, 2, FRAME);
    for n in 0..4 {
        r(f, x + 17 + n * 8, top + 35, 6, 13, LIT);
    }
    for wx in [56, 68, 116, 128] {
        window(f, x + wx, top + 37, 8, 12, true);
    }
    r(f, x + 91, top + 35, 14, 19, rgb(180, 150, 90));
    r(f, x + 93, top + 37, 10, 17, rgb(255, 220, 150));
    // The hanging sign swings.
    let swing = i32::from(ticks % 120 < 60);
    r(f, x + 44, top + 4, 8, 1, rgb(40, 36, 44));
    r(f, x + 45 + swing, top + 5, 6, 11, rgb(30, 30, 44));
    r(f, x + 46 + swing, top + 7, 4, 4, rgb(190, 50, 50));
}

fn chapel(f: &mut Frame, x: i32, ticks: u64) {
    let eaves = BASE - 32;
    // The long side wall with its tall arched windows.
    stonework(f, x + 6, eaves + 2, 24, 30, rgb(78, 66, 60));
    for n in 0..3 {
        r(f, x + 10 + n * 7, eaves + 10, 3, 14, LIT);
        r(f, x + 11 + n * 7, eaves + 9, 1, 1, LIT);
    }
    // The gable end: a low wide pitch topped by one chimney.
    stonework(f, x + 30, eaves, 70, 32, rgb(122, 102, 80));
    for row in 0..24 {
        let half = 2 + row * 35 / 23;
        stonework(f, x + 65 - half, eaves - 24 + row, half * 2, 1, rgb(122, 102, 80));
        r(f, x + 65 - half - 2, eaves - 24 + row, 3, 1, SLATE);
        r(f, x + 65 + half - 1, eaves - 24 + row, 3, 1, SLATE);
    }
    chimney(f, x + 62, eaves - 33, ticks);
    // Date stone and the arched doorway with its red door.
    r(f, x + 59, eaves - 1, 12, 8, rgb(20, 18, 26));
    r(f, x + 58, eaves + 12, 16, 20, rgb(16, 12, 20));
    r(f, x + 61, eaves + 9, 10, 3, rgb(16, 12, 20));
    r(f, x + 61, eaves + 17, 10, 15, rgb(160, 30, 40));
    r(f, x + 66, eaves + 17, 1, 15, rgb(90, 14, 26));
    let flicker = if (ticks / 9) % 3 == 0 { rgb(255, 170, 60) } else { rgb(255, 215, 120) };
    r(f, x + 55, eaves + 14, 2, 3, flicker);
    // Gravestones in the yard.
    for (gx, h) in [(102, 9), (110, 12), (17, 7)] {
        r(f, x + gx, BASE - h + 2, 6, h, rgb(104, 106, 120));
        r(f, x + gx + 1, BASE - h + 1, 4, 1, rgb(104, 106, 120));
    }
}

fn turton_tower(f: &mut Frame, x: i32, ticks: u64) {
    let battlements = |f: &mut Frame, bx: i32, y: i32, w: i32| {
        for n in (0..w).step_by(6) {
            r(f, bx + n, y - 3, 3, 3, STONE);
        }
    };
    stonework(f, x + 20, 70, 28, 58, STONE);
    battlements(f, x + 20, 70, 28);
    stonework(f, x + 48, 90, 44, 38, rgb(120, 110, 110));
    battlements(f, x + 48, 90, 44);
    for (n, (wx, wy)) in [(26, 80), (36, 80), (26, 100), (36, 100), (54, 98), (66, 98), (78, 98), (66, 113)]
        .into_iter()
        .enumerate()
    {
        window(f, x + wx, wy, 6, 8, (n as u64 + ticks / 200) % 4 != 0);
    }
}

fn viaduct(f: &mut Frame, x: i32, ticks: u64) {
    r(f, x, 90, 160, 5, rgb(104, 88, 84));
    r(f, x, 88, 160, 2, rgb(130, 112, 100));
    for pier in 0..5 {
        let px = x + pier * 38;
        stonework(f, px, 95, 8, 33, STONE);
        for row in 0..7 {
            let reach = (7 - row) * (7 - row) / 4;
            r(f, px + 8, 95 + row, reach, 1, STONE);
            r(f, px + 38 - reach, 95 + row, reach, 1, STONE);
        }
    }
    // A lit train crosses now and then.
    let train = (ticks % 600) as i32 / 2 - 60;
    for car in 0..3 {
        let cx = train + car * 22;
        if (0..140).contains(&cx) {
            r(f, x + cx, 80, 20, 8, rgb(60, 40, 90));
            for w in 0..4 {
                r(f, x + cx + 2 + w * 5, 82, 3, 3, LIT);
            }
        }
    }
}

/// A bare tree on the open moor.
fn moor(f: &mut Frame, x: i32, ticks: u64) {
    let sway = i32::from(ticks % 140 < 70);
    r(f, x + 34, BASE - 22, 3, 22, rgb(44, 34, 40));
    for (dx, dy, w) in [(-8, -24, 10), (1, -28, 11), (-4, -32, 8), (2, -20, 9), (-1, -36, 4)] {
        r(f, x + 35 + dx + sway, BASE + dy, w, 1, rgb(44, 34, 40));
    }
}

/// Draw the scenery scrolled `offset` pixels along the route.
pub fn draw(f: &mut Frame, offset: i64, ticks: u64) {
    hills(f, offset);
    for (place, x) in on_screen(offset) {
        match place {
            Terrace => terrace(f, x, ticks),
            DarwenTower => darwen_tower(f, x, ticks),
            DogInn => dog_inn(f, x, ticks),
            RankenArms => ranken_arms(f, x, ticks),
            Chapel => chapel(f, x, ticks),
            TurtonTower => turton_tower(f, x, ticks),
            Viaduct => viaduct(f, x, ticks),
            Moor => moor(f, x, ticks),
        }
    }
}

/// The landmark nearest the middle of the screen, if one is well in view.
pub fn landmark(offset: i64) -> Option<&'static str> {
    on_screen(offset)
        .into_iter()
        .map(|(p, x)| (p, (i64::from(x) + p.width() / 2 - WIDTH as i64 / 2).abs()))
        .filter(|&(p, away)| p.name().is_some() && away < 100)
        .min_by_key(|&(_, away)| away)
        .and_then(|(p, _)| p.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_required_landmark_is_on_the_route_and_gets_named() {
        let named: Vec<&str> = (0..route_length()).filter_map(landmark).collect();
        for p in [DarwenTower, DogInn, RankenArms, Chapel] {
            assert!(named.contains(&p.name().unwrap()), "{p:?}");
        }
    }

    #[test]
    fn the_route_covers_the_screen_everywhere() {
        for offset in 0..route_length() {
            let seen = on_screen(offset);
            assert!(seen[0].1 <= 0);
            let (p, x) = seen[seen.len() - 1];
            assert!(i64::from(x) + p.width() >= WIDTH as i64);
        }
    }
}
