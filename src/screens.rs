// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The words over the parade: title, year cards, results and the table.

use crate::font::Font;
use crate::game::{Game, Mode, PAGE_TICKS, SCORES_TICKS, TITLE_TICKS, VEHICLE_TICKS};
use crate::hazard_art;
use crate::hazards::{self, Road};
use crate::item_art;
use crate::items::What;
use crate::levels::{YEARS, current_year};
use crate::palette::{AMBER, Ramp, WHITE, lerp};
use crate::tractors::{self, BULBS};
use crate::vehicles::{COMBINE, Entry, GREEN, KINDS};
use crate::video::{Frame, HEIGHT, NEAR, SUB, WIDTH, rgb};
use crate::world::PARADE;

const W: i32 = WIDTH as i32;
/// The nearest layer, for the message: it goes in front of the crowd.
const SCROLL_LAYER: usize = NEAR - 1;

fn centre(f: &mut Frame, font: &Font, y: i32, s: &str, ramp: Ramp) {
    f.text(font, W / 2 - s.chars().count() as i32 * 4, y, s, ramp);
}

/// A dark panel with a lit edge, `rows` of the picture from `top`.
fn panel(f: &mut Frame, top: i32, rows: i32, wide: i32) {
    let x = (W - wide) / 2;
    f.rect(x, top, wide, rows, rgb(10, 10, 28));
    for edge in [top, top + rows - 1] {
        f.rect(x, edge, wide, 1, rgb(120, 130, 210));
    }
    for edge in [x, x + wide - 1] {
        f.rect(edge, top, 1, rows, rgb(120, 130, 210));
    }
}

pub fn draw(f: &mut Frame, font: &Font, game: &Game, alpha: f32) {
    let blink = game.ticks % 60 < 40;
    let prompt = |f: &mut Frame, y: i32| {
        if blink {
            centre(f, font, y, "PRESS FIRE", WHITE);
        }
    };
    let year = current_year() - game.this_year().ago;
    // One message runs on through the title, scores and cast.
    let before = match game.mode {
        Mode::Title => Some(0),
        Mode::Scores => Some(TITLE_TICKS),
        Mode::Cast => Some(TITLE_TICKS + SCORES_TICKS),
        _ => None,
    };
    if let Some(before) = before {
        scroller(f, font, before + game.since, alpha);
    }
    match game.mode {
        Mode::Playing => {}
        Mode::Title => {
            panel(f, 40, 84, 264);
            big(f, font, 52, "TRACTOR", game.ticks);
            big(f, font, 72, "PARADE", game.ticks + 20);
            centre(f, font, 94, "A CHRISTMAS DASH TO THE FRONT", WHITE);
            prompt(f, 110);
        }
        Mode::Scores => {
            table(f, font, game);
            prompt(f, 155);
        }
        Mode::Cast => cast(f, font, game),
        Mode::Demo => {
            if blink {
                centre(f, font, 31, "DEMO - PRESS FIRE", AMBER);
            }
        }
        Mode::Ready => {
            panel(f, 56, 56, 220);
            centre(f, font, 64, &format!("THE {year} PARADE"), AMBER);
            let limit = game.this_year().limit / 60;
            let vehicles = game.this_year().vehicles;
            centre(f, font, 82, &format!("{vehicles} VEHICLES"), WHITE);
            centre(f, font, 96, &format!("{}:{:02} TO THE FARM", limit / 60, limit % 60), WHITE);
        }
        Mode::Won { worn, spare } => {
            panel(f, 40, 100, 240);
            centre(f, font, 48, "YOU LEAD THE PARADE!", AMBER);
            let rows = [("COLLECTED", game.world.pounds), ("PARTS WORN", worn), ("TIME TO SPARE", spare)];
            for (n, (what, pounds)) in rows.into_iter().enumerate() {
                f.text(font, 92, 66 + n as i32 * 12, what, WHITE);
                f.text(font, 244, 66 + n as i32 * 12, &format!("£{pounds}"), WHITE);
            }
            let total = game.total() + worn + spare;
            centre(f, font, 108, &format!("RAISED SO FAR £{total}"), AMBER);
            prompt(f, 124);
        }
        Mode::TimeUp => {
            panel(f, 52, 68, 264);
            centre(f, font, 60, "THE PARADE HAS REACHED THE FARM", AMBER);
            centre(f, font, 80, &format!("YOU RAISED £{}", game.total()), WHITE);
            prompt(f, 104);
        }
        Mode::Naming => {
            panel(f, 48, 80, 240);
            let all = if game.year + 1 == YEARS.len() { "WHAT A PARADE!" } else { "WELL RAISED!" };
            centre(f, font, 56, all, AMBER);
            centre(f, font, 72, &format!("£{} - TYPE YOUR NAME", game.total()), WHITE);
            let cursor = if blink { "_" } else { " " };
            centre(f, font, 92, &format!("{}{cursor}", game.name), AMBER);
            centre(f, font, 112, "THEN PRESS ENTER", WHITE);
        }
        Mode::Table => {
            table(f, font, game);
            prompt(f, 155);
        }
    }
}

fn table(f: &mut Frame, font: &Font, game: &Game) {
    panel(f, 30, 122, 200);
    centre(f, font, 36, "MOST RAISED", AMBER);
    for (n, s) in game.records.scores.iter().enumerate() {
        let line = format!("{:>2} {:<8} {:>7}", n + 1, s.name, format!("£{}", s.pounds));
        centre(f, font, 50 + n as i32 * 10, &line, WHITE);
    }
    if game.records.scores.is_empty() {
        centre(f, font, 80, "NOTHING YET", WHITE);
    }
}

/// Twice-size lettering with a coloured wave through it.
fn big(f: &mut Frame, font: &Font, y: i32, s: &str, ticks: u64) {
    let left = W / 2 - s.len() as i32 * 8;
    for (i, c) in s.chars().enumerate() {
        let glyph = font.glyph(c);
        let colour = BULBS[(i + (ticks / 12) as usize) % BULBS.len()];
        for (row, &bits) in glyph.iter().enumerate() {
            for col in 0..8 {
                if bits & (0x80 >> col) != 0 {
                    let (x, y) = (left + i as i32 * 16 + col * 2, y + row as i32 * 2);
                    f.rect(x, y, 2, 2, lerp(colour, 0xFFFFFF, 0.6 - row as f32 * 0.08));
                }
            }
        }
    }
}

const MESSAGE: &str = "GET FROM THE BACK OF THE PARADE TO THE FRONT BEFORE IT REACHES THE FARM.     \
    ARROWS DRIVE, SPACE JUMPS, DOWN SOUNDS A STOLEN HORN, P PAUSES.     COINS MAKE YOU BIGGER, \
    BUT BIG TRACTORS DO NOT FIT UNDERNEATH.     NEVER MIND A KNOCK, THE MONEY IS SAFE.     \
    RAISE ALL YOU CAN FOR CHARITY.     ";

/// The message moves as fast as the front row of the crowd, which goes by at
/// eight fifths of the parade's pace.
const CREEP: i64 = PARADE * 8 / 5;
/// The first row of the strip it runs in, at the foot of the screen.
const FOOT: i32 = HEIGHT as i32 - 12;

/// The message sliding along the foot of the screen, on the nearest layer so
/// that it moves by screen pixels.
fn scroller(f: &mut Frame, font: &Font, since: u32, alpha: f32) {
    let along = (i64::from(since) * CREEP - ((1.0 - f64::from(alpha)) * CREEP as f64) as i64).max(0);
    let whole = along.div_euclid(SUB) as i32;
    let long = MESSAGE.chars().count() as i32 * 8;
    f.on_near(SCROLL_LAYER, along.rem_euclid(SUB), |f| {
        f.rect(0, FOOT, W, HEIGHT as i32 - FOOT, rgb(10, 10, 28));
        f.rect(0, FOOT, W, 1, rgb(120, 130, 210));
        // It enters from the right, and goes round again.
        let round = long.max(W + 8);
        for (i, c) in MESSAGE.chars().enumerate() {
            let unwrapped = i as i32 * 8 + W - whole;
            let x = if unwrapped > W { unwrapped } else { (unwrapped + 8).rem_euclid(round) - 8 };
            if (-8..W + 1).contains(&x) {
                f.glyph_with(x, FOOT + 3, font.glyph(c), |row, _| lerp(AMBER.top, AMBER.bottom, row as f32 / 7.0));
            }
        }
    });
}

const PRIZES: [(What, &str); 7] = [
    (What::Coin, "COIN - GROW BIGGER"),
    (What::Lights, "LIGHTS - WEAR THEM"),
    (What::Horn, "AIR HORN - PRESS DOWN"),
    (What::Tree, "TREE - WEAR IT"),
    (What::SantaHat, "SANTA HAT - FAST AND SAFE"),
    (What::Star, "STAR - CALLS MISSED COINS"),
    (What::Antlers, "ANTLERS - FIT UNDER ALL"),
];

const HAZARDS: [(Road, &str); 5] = [
    (Road::Pothole, "POTHOLE - JUMP IT"),
    (Road::Bump, "SPEED BUMP - JUMP IT"),
    (Road::Sheep, "SHEEP - SHOVES YOU BACK"),
    (Road::Dog, "LOOSE DOG - SHOVES YOU BACK"),
    (Road::Marshal, "MARSHAL - JUMP HIGH"),
];

const VEHICLES: [&str; 6] =
    ["CLASSIC TRACTOR", "BIG TRACTOR", "SANTA TRAILER", "BALE TRAILER", "LOADER", "THE COMBINE"];

fn cast(f: &mut Frame, font: &Font, game: &Game) {
    let t = game.since;
    panel(f, 29, 138, 300);
    if t < PAGE_TICKS {
        centre(f, font, 35, "GRAB THESE", AMBER);
        for (n, (what, name)) in PRIZES.into_iter().enumerate() {
            let y = 55 + n as i32 * 15;
            item_art::item(f, what, 64, y, game.ticks, n as u64);
            f.text(font, 84, y - 3, name, WHITE);
        }
    } else if t < PAGE_TICKS * 2 {
        centre(f, font, 35, "LOOK OUT FOR", AMBER);
        for (n, (what, name)) in HAZARDS.into_iter().enumerate() {
            // The taller ones get more room.
            let ground = [56, 74, 94, 108, 139][n];
            f.rect(52, ground, 28, 3, rgb(70, 66, 82));
            if let Some(spec) = hazards::ROAD.iter().find(|s| s.what == what) {
                hazard_art::road(f, spec, 60, ground, game.ticks);
            }
            f.text(font, 88, ground - 8, name, WHITE);
        }
        centre(f, font, 152, "LAMPS, SMOKE AND SNOWBALLS", AMBER);
    } else {
        let kind = ((t - PAGE_TICKS * 2) / VEHICLE_TICKS) as usize % KINDS.len();
        centre(f, font, 35, "IN THE PARADE", AMBER);
        centre(f, font, 150, VEHICLES[kind], WHITE);
        let e = Entry { x: 0, kind, paint: if kind == COMBINE { GREEN } else { kind % 5 } };
        let left = W / 2 - KINDS[kind].length / 2;
        f.rect(70, 138, W - 140, 1, rgb(80, 76, 90));
        tractors::vehicle(f, &e, left, 136, 0, game.ticks, game.ticks, (left - 100, 90));
    }
}

/// The farm entrance, its left post at `x`. Solid pixels only, as it goes on a
/// sliding layer.
pub fn farm(f: &mut Frame, font: &Font, x: i32, ground: i32, ticks: u64) {
    let stone = rgb(130, 116, 104);
    for post in [x, x + 56] {
        f.rect(post, ground - 100, 7, 103, stone);
        f.rect(post - 1, ground - 103, 9, 3, rgb(225, 232, 250));
        for row in (ground - 96..ground).step_by(7) {
            f.rect(post, row, 7, 1, rgb(80, 70, 66));
        }
    }
    f.rect(x + 7, ground - 98, 49, 14, rgb(96, 60, 34));
    for (n, c) in "FARM".chars().enumerate() {
        f.glyph_with(x + 16 + n as i32 * 8, ground - 95, font.glyph(c), |_, _| rgb(255, 235, 140));
    }
    for n in 0..16 {
        let colour = crate::tractors::BULBS[(n + (ticks / 10) as usize) % 5];
        f.rect(x + 2 + n as i32 * 4, ground - 82 + [0, 1, 2, 1][n % 4], 2, 2, colour);
    }
}
