//! The words over the parade: title, year cards, results and the table.

use crate::font::Font;
use crate::game::{Game, Mode};
use crate::levels::{YEARS, current_year};
use crate::palette::{AMBER, Ramp, WHITE};
use crate::video::{Frame, WIDTH, rgb};

const W: i32 = WIDTH as i32;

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

pub fn draw(f: &mut Frame, font: &Font, game: &Game) {
    let blink = game.ticks % 60 < 40;
    let prompt = |f: &mut Frame, y: i32| {
        if blink {
            centre(f, font, y, "PRESS FIRE", WHITE);
        }
    };
    let year = current_year() - game.this_year().ago;
    match game.mode {
        Mode::Playing => {}
        Mode::Title => {
            panel(f, 42, 76, 264);
            centre(f, font, 50, "TRACTOR PARADE", AMBER);
            centre(f, font, 66, "GET FROM THE BACK TO THE FRONT", WHITE);
            centre(f, font, 78, "BEFORE THE PARADE REACHES", WHITE);
            centre(f, font, 88, "THE FARM", WHITE);
            prompt(f, 104);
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
            panel(f, 30, 138, 200);
            centre(f, font, 36, "MOST RAISED", AMBER);
            for (n, s) in game.records.scores.iter().enumerate() {
                let line = format!("{:>2} {:<8} {:>7}", n + 1, s.name, format!("£{}", s.pounds));
                centre(f, font, 50 + n as i32 * 10, &line, WHITE);
            }
            if game.records.scores.is_empty() {
                centre(f, font, 80, "NOTHING YET", WHITE);
            }
            prompt(f, 155);
        }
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
