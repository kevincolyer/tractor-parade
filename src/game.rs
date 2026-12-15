// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Game flow: title, the three years, the finish and the high scores.

use crate::keys::KeyCode;

use crate::demo::Bot;
use crate::input::Input;
use crate::levels::{YEARS, Year};
use crate::music::Track;
use crate::records::{NAME, Records, Score};
use crate::sound::{Cue, Sfx};
use crate::vehicles::{KINDS, Parade};
use crate::video::SUB;
use crate::world::{PARADE, World};
use crate::items::HOLD;

/// How far past the front of the combine you must get to lead the parade.
pub const LEAD: i64 = 50;
/// Bonuses at the farm: for each part still worn, and each second to spare.
pub const WORN_POUNDS: u32 = 50;
pub const SPARE_POUNDS: u32 = 5;
/// How long the year's card shows, and the shortest time a result stays.
const READY: u32 = 180;
const SETTLE: u32 = 60;
/// How long each part of the attract mode lasts.
pub const TITLE_TICKS: u32 = 720;
pub const SCORES_TICKS: u32 = 420;
pub const DEMO_TICKS: u32 = 1500;
/// The cast's pages: prizes, hazards, then each vehicle in turn.
pub const PAGE_TICKS: u32 = 420;
pub const VEHICLE_TICKS: u32 = 150;
pub const CAST_TICKS: u32 = PAGE_TICKS * 2 + VEHICLE_TICKS * KINDS.len() as u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The attract mode: title, scores, cast and demo in turn.
    Title,
    Scores,
    Cast,
    Demo,
    /// The card before a year starts.
    Ready,
    Playing,
    /// Reached the front in time, with these bonuses.
    Won { worn: u32, spare: u32 },
    /// The parade got to the farm first.
    TimeUp,
    /// Typing a name for the table.
    Naming,
    Table,
}

pub struct Game {
    pub world: World,
    pub mode: Mode,
    /// Which of `YEARS`.
    pub year: usize,
    /// Ticks since the game started, for animation, and in this mode.
    pub ticks: u64,
    pub since: u32,
    /// Raised in the years already finished.
    pub banked: u32,
    pub name: String,
    pub records: Records,
    pub paused: bool,
    pub quit: bool,
    fire_was: bool,
    bot: Bot,
    /// Effects to play for this tick.
    pub sounds: Vec<Sfx>,
    pub muted: bool,
}

pub fn world_for(year: &Year) -> World {
    let mut world = World::with_hazards(Parade::of_vehicles(year.seed, year.vehicles), year.seed);
    world.stretch = year.stretch;
    world
}

impl Game {
    /// Straight into the first year, with nothing saved: for tests and shots.
    pub fn new() -> Self {
        Self {
            world: world_for(&YEARS[0]),
            mode: Mode::Playing,
            year: 0,
            ticks: 0,
            since: 0,
            banked: 0,
            name: String::new(),
            records: Records::in_memory(),
            paused: false,
            quit: false,
            fire_was: false,
            bot: Bot::new(),
            sounds: Vec::new(),
            muted: false,
        }
    }

    /// At the title screen.
    pub fn title(records: Records) -> Self {
        let mut game = Self { records, ..Self::new() };
        game.to_title();
        game
    }

    pub fn this_year(&self) -> &'static Year {
        &YEARS[self.year]
    }

    /// Everything raised in this run.
    pub fn total(&self) -> u32 {
        self.banked + self.world.pounds
    }

    /// Ticks until the parade reaches the farm.
    pub fn left(&self) -> u64 {
        self.this_year().limit.saturating_sub(self.world.ticks)
    }

    fn enter(&mut self, mode: Mode) {
        self.mode = mode;
        self.since = 0;
        self.paused = false;
        // Hold the picture where it is.
        self.world.was = self.world.at;
    }

    fn to_title(&mut self) {
        // The parade rolls by behind the title.
        self.world = World::new(Parade::of_vehicles(YEARS[0].seed, YEARS[0].vehicles));
        self.year = 0;
        self.banked = 0;
        self.enter(Mode::Title);
    }

    fn start_year(&mut self, year: usize) {
        self.year = year;
        self.world = world_for(&YEARS[year]);
        self.enter(Mode::Ready);
    }

    /// The run is over: to the table, by way of a name if it earned a place.
    fn finish(&mut self) {
        self.name.clear();
        let mode = if self.records.rank(self.total()).is_some() { Mode::Naming } else { Mode::Table };
        self.enter(mode);
    }

    /// What should be heard now.
    pub fn cue(&self) -> Cue<'_> {
        let (track, carol) = match self.mode {
            Mode::Title | Mode::Scores | Mode::Cast | Mode::Table | Mode::Naming => (Some(Track::Title), None),
            // The demo plays on under the title tune.
            Mode::Demo => (Some(Track::Title), None),
            Mode::Playing => (Some(Track::Play), self.world.carol()),
            Mode::Ready | Mode::Won { .. } | Mode::TimeUp => (None, None),
        };
        Cue { track, carol, effects: &self.sounds, paused: self.paused }
    }

    pub fn tick(&mut self, input: &Input) {
        self.sounds.clear();
        // M mutes, except when it is a letter of your name.
        if self.mode != Mode::Naming && input.mute_pressed() {
            self.muted = !self.muted;
        }
        let fire = input.stick().fire;
        let pressed = fire && !self.fire_was;
        self.fire_was = fire;
        if input.back_pressed() {
            if self.mode == Mode::Title {
                self.quit = true;
            } else {
                self.to_title();
            }
            return;
        }
        if self.mode == Mode::Playing && input.pause_pressed() {
            self.paused = !self.paused;
        }
        if self.paused {
            self.world.was = self.world.at;
            return;
        }
        self.ticks += 1;
        self.since += 1;
        let go = pressed && self.since > SETTLE;
        match self.mode {
            Mode::Title | Mode::Scores | Mode::Cast | Mode::Demo => self.attract(pressed),
            Mode::Ready => {
                if self.since >= READY || (pressed && self.since > 20) {
                    self.enter(Mode::Playing);
                }
            }
            Mode::Playing => self.play(input),
            Mode::Won { worn, spare } => {
                if go {
                    self.banked += self.world.pounds + worn + spare;
                    self.world.pounds = 0;
                    if self.year + 1 < YEARS.len() {
                        self.start_year(self.year + 1);
                    } else {
                        self.finish();
                    }
                }
            }
            Mode::TimeUp => {
                if go {
                    self.finish();
                }
            }
            Mode::Naming => self.type_name(input),
            Mode::Table => {
                if go || self.since > TITLE_TICKS {
                    self.to_title();
                }
            }
        }
    }

    /// Fire starts a game; otherwise each part gives way to the next.
    fn attract(&mut self, pressed: bool) {
        if pressed {
            self.banked = 0;
            self.sounds.push(Sfx::Start);
            self.start_year(0);
            return;
        }
        let stick = if self.mode == Mode::Demo { self.bot.stick(&self.world) } else { Default::default() };
        self.world.tick(stick);
        match self.mode {
            Mode::Title if self.since >= TITLE_TICKS => self.enter(Mode::Scores),
            Mode::Scores if self.since >= SCORES_TICKS => self.enter(Mode::Cast),
            Mode::Cast if self.since >= CAST_TICKS => {
                self.world = world_for(&YEARS[0]);
                self.bot = Bot::new();
                self.enter(Mode::Demo);
            }
            Mode::Demo if self.since >= DEMO_TICKS => self.to_title(),
            _ => {}
        }
    }

    fn play(&mut self, input: &Input) {
        self.world.tick(input.stick());
        self.sounds.extend(self.world.events.iter().map(|&e| Sfx::from(e)));
        if self.world.at.x >= (self.world.parade.length + LEAD) * SUB {
            let worn = self.world.worn.len() as u32 * WORN_POUNDS;
            let spare = (self.left() / 60) as u32 * SPARE_POUNDS;
            self.sounds.push(Sfx::Cheer);
            self.enter(Mode::Won { worn, spare });
        } else if self.left() == 0 {
            self.sounds.push(Sfx::TimeUp);
            self.enter(Mode::TimeUp);
        }
    }

    fn type_name(&mut self, input: &Input) {
        for &key in input.typed() {
            if key == KeyCode::Backspace {
                self.name.pop();
            } else if let Some(c) = letter(key)
                && self.name.len() < NAME
            {
                self.name.push(c);
            }
        }
        if input.confirm_pressed() && self.since > 20 {
            let name = self.name.trim();
            let name = if name.is_empty() { "FARMER" } else { name }.to_string();
            let pounds = self.total();
            self.records.add(Score { name, pounds });
            self.enter(Mode::Table);
        }
    }

    /// Whether the parade is on the move.
    fn rolling(&self) -> bool {
        !self.paused
            && matches!(self.mode, Mode::Title | Mode::Scores | Mode::Cast | Mode::Demo | Mode::Playing)
    }

    /// The left edge of the view in the parade, and how far the road has gone
    /// by, both in 1/SUB, `alpha` of the way through the last tick.
    pub fn view(&self, alpha: f32) -> (i64, i64) {
        let camera = self.world.at_alpha(alpha).x - HOLD * SUB;
        let mut travelled = self.world.ticks as i64 * PARADE;
        if self.rolling() && self.world.ticks > 0 {
            travelled -= ((1.0 - f64::from(alpha)) * PARADE as f64) as i64;
        }
        (camera, travelled + camera)
    }
}

/// What a key types in a name.
fn letter(key: KeyCode) -> Option<char> {
    use KeyCode::*;
    const KEYS: [KeyCode; 37] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO,
        KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Digit0, Digit1, Digit2,
        Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Space,
    ];
    let n = KEYS.iter().position(|&k| k == key)?;
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ".chars().nth(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(g: &mut Game, key: KeyCode) {
        let mut input = Input::keyboard_only();
        input.key(key, true);
        g.tick(&input);
        g.tick(&Input::keyboard_only());
    }

    fn wait(g: &mut Game, ticks: u32) {
        for _ in 0..ticks {
            g.tick(&Input::keyboard_only());
        }
    }

    fn reach_the_front(g: &mut Game) {
        // Just short of the line is not enough.
        g.world.road = None;
        g.world.at.y = 100 * SUB;
        g.world.at.x = (g.world.parade.length + LEAD - 1) * SUB;
        g.tick(&Input::keyboard_only());
        assert_eq!(g.mode, Mode::Playing);
        g.world.at.x = (g.world.parade.length + LEAD) * SUB;
        g.world.at.y = 100 * SUB;
        g.world.road = None;
        g.tick(&Input::keyboard_only());
    }

    #[test]
    fn three_years_won_lead_to_the_table() {
        let mut g = Game::title(Records::in_memory());
        press(&mut g, KeyCode::Space);
        for year in 0..YEARS.len() {
            assert_eq!((g.mode, g.year), (Mode::Ready, year));
            wait(&mut g, READY);
            assert_eq!(g.mode, Mode::Playing);
            reach_the_front(&mut g);
            let Mode::Won { spare, .. } = g.mode else { panic!("{:?}", g.mode) };
            assert!(spare > 500);
            wait(&mut g, SETTLE);
            press(&mut g, KeyCode::Space);
        }
        assert_eq!(g.mode, Mode::Naming);
        wait(&mut g, 20);
        for key in [KeyCode::KeyP, KeyCode::KeyA, KeyCode::KeyM, KeyCode::Backspace] {
            press(&mut g, key);
        }
        press(&mut g, KeyCode::Enter);
        assert_eq!(g.mode, Mode::Table);
        assert_eq!(g.records.scores[0].name, "PA");
        assert!(g.records.scores[0].pounds > 1500);
        wait(&mut g, SETTLE);
        press(&mut g, KeyCode::Space);
        assert_eq!((g.mode, g.total()), (Mode::Title, 0));
    }

    #[test]
    fn the_parade_reaching_the_farm_ends_the_run() {
        let mut g = Game::new();
        g.world.road = None;
        g.world.ticks = g.this_year().limit - 1;
        wait(&mut g, 1);
        assert_eq!(g.mode, Mode::TimeUp);
        wait(&mut g, SETTLE);
        press(&mut g, KeyCode::Space);
        // Nothing raised, so no name to type.
        assert_eq!(g.mode, Mode::Table);
    }

    #[test]
    fn the_attract_mode_goes_round_and_fire_starts_from_any_part() {
        let mut g = Game::title(Records::in_memory());
        for next in [Mode::Scores, Mode::Cast, Mode::Demo, Mode::Title] {
            let was = g.mode;
            while g.mode == was {
                g.tick(&Input::keyboard_only());
            }
            assert_eq!(g.mode, next);
        }
        for after in [0, TITLE_TICKS, SCORES_TICKS, CAST_TICKS] {
            wait(&mut g, after);
            let from = g.mode;
            press(&mut g, KeyCode::Space);
            assert_eq!((g.mode, g.year, g.total()), (Mode::Ready, 0, 0), "{from:?}");
            press(&mut g, KeyCode::Escape);
        }
    }

    #[test]
    fn escape_goes_to_the_title_and_then_quits() {
        let mut g = Game::new();
        press(&mut g, KeyCode::Escape);
        assert_eq!((g.mode, g.quit), (Mode::Title, false));
        press(&mut g, KeyCode::Escape);
        assert!(g.quit);
    }

    #[test]
    fn the_road_goes_by_evenly_while_the_tractor_sits_still() {
        let mut g = Game::new();
        let input = Input::keyboard_only();
        g.tick(&input);
        let (camera, road) = g.view(1.0);
        for n in 1..=10 {
            g.tick(&input);
            assert_eq!(g.view(1.0), (camera, road + n * PARADE));
        }
    }

    #[test]
    fn pause_holds_the_picture_still() {
        let mut g = Game::new();
        let mut input = Input::keyboard_only();
        input.key(KeyCode::ArrowRight, true);
        g.tick(&input);
        input.key(KeyCode::KeyP, true);
        g.tick(&input);
        assert_eq!(g.view(0.0), g.view(1.0));
    }
}
