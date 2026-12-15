// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! A player for the demo. Every few ticks it tries some moves on a copy of the
//! world and takes whichever gets furthest without mishap.

use crate::input::Stick;
use crate::video::SUB;
use crate::world::World;

/// Ticks between choices, and how far ahead each move is tried.
const CHOOSE_EVERY: u32 = 8;
const AHEAD: u32 = 80;
/// When stuck, moves are tried in pairs, the first lasting this long.
const FIRST: u32 = 40;

/// Drive one way (-1, 0 or 1), perhaps jumping after a wait.
#[derive(Clone, Copy)]
struct Move {
    way: i8,
    jump_after: Option<u32>,
}

const fn go(way: i8, jump_after: Option<u32>) -> Move {
    Move { way, jump_after }
}

const MOVES: [Move; 10] = [
    go(1, None),
    go(1, Some(1)),
    go(1, Some(12)),
    go(1, Some(28)),
    go(0, Some(1)),
    go(0, None),
    go(-1, Some(1)),
    go(-1, Some(28)),
    go(-1, None),
    go(1, Some(48)),
];

impl Move {
    fn stick(self, t: u32) -> Stick {
        Stick {
            right: self.way > 0,
            left: self.way < 0,
            // Held long enough for a full jump.
            fire: self.jump_after.is_some_and(|from| (from..from + 30).contains(&t)),
            ..Stick::default()
        }
    }
}

pub struct Bot {
    chosen: Move,
    since: u32,
    /// Ticks the chosen move runs before choosing again.
    lasting: u32,
    /// The furthest reached, and choices since it last got further.
    best: i64,
    stuck: u32,
}

impl Bot {
    pub fn new() -> Self {
        Self { chosen: MOVES[0], since: 0, lasting: CHOOSE_EVERY, best: i64::MIN, stuck: 0 }
    }

    /// How good `world` would be after `first`, and then `next` if given.
    fn score(&self, world: &World, first: Move, next: Option<Move>) -> i64 {
        let mut w = world.clone();
        let mut mishaps = 0;
        let mut highest = 0;
        let long = if next.is_some() { FIRST + AHEAD } else { AHEAD };
        for t in 0..long {
            let was = w.sliding + w.stunned;
            let stick = match next {
                Some(next) if t >= FIRST => next.stick(t - FIRST),
                _ => first.stick(t),
            };
            w.tick(stick);
            if w.sliding + w.stunned > was {
                mishaps += 1;
            }
            highest = highest.max(w.at.y / SUB);
        }
        // Height counts a little, and for more when getting nowhere: the way
        // past a marshal or a dead end is up.
        let climbing = if self.stuck > 20 { 4 } else { 1 };
        w.at.x / SUB + w.at.y / SUB * climbing / 2 + highest / 4 - mishaps * 120
    }

    pub fn stick(&mut self, world: &World) -> Stick {
        // A jump in progress is seen through.
        let jumping = self.chosen.jump_after.is_some_and(|from| self.since >= from) && !world.grounded;
        if self.since >= self.lasting && !jumping || self.since >= AHEAD {
            if world.at.x > self.best + 8 * SUB {
                (self.best, self.stuck) = (world.at.x, 0);
            } else {
                self.stuck += 1;
            }
            // The first of equals wins, so that it does not dither.
            let moves = || MOVES.iter().rev().copied();
            (self.chosen, self.lasting) = if self.stuck > 6 {
                let pairs = moves().flat_map(|a| moves().map(move |b| (a, b)));
                let best = pairs.max_by_key(|&(a, b)| self.score(world, a, Some(b)));
                (best.map_or(MOVES[0], |p| p.0), FIRST)
            } else {
                let best = moves().max_by_key(|&m| self.score(world, m, None));
                (best.unwrap_or(MOVES[0]), CHOOSE_EVERY)
            };
            self.since = 0;
        }
        let stick = self.chosen.stick(self.since);
        self.since += 1;
        stick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{LEAD, world_for};
    use crate::levels::YEARS;

    #[test]
    fn the_demo_player_gets_well_along_the_first_parade() {
        let mut w = world_for(&YEARS[0]);
        let mut bot = Bot::new();
        for _ in 0..1500 {
            let stick = bot.stick(&w);
            w.tick(stick);
        }
        assert!(w.at.x / SUB > 600, "only {}", w.at.x / SUB);
    }

    #[test]
    #[ignore = "a report, run by hand: how each year goes for the demo player"]
    fn report_each_year() {
        for y in &YEARS {
            let mut w = world_for(y);
            let mut bot = Bot::new();
            let goal = (w.parade.length + LEAD) * SUB;
            while w.at.x < goal && w.ticks < y.limit * 2 {
                let stick = bot.stick(&w);
                w.tick(stick);
            }
            println!(
                "{} ago: at {} of {} after {} s (limit {} s)",
                y.ago,
                w.at.x / SUB,
                goal / SUB,
                w.ticks / 60,
                y.limit / 60
            );
        }
    }
}
