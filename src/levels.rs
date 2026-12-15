// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The years: each is a longer parade with a busier road.

pub struct Year {
    /// How many years before the current one.
    pub ago: u32,
    /// Vehicles in the parade, the combine at the front included.
    pub vehicles: usize,
    /// Ticks until the parade reaches the farm entrance.
    pub limit: u64,
    /// One road hazard in each stretch of road this long.
    pub stretch: i64,
    pub seed: u64,
}

const fn seconds(s: u64) -> u64 {
    s * 60
}

pub const YEARS: [Year; 3] = [
    Year { ago: 2, vehicles: 40, limit: seconds(180), stretch: 170, seed: 1987 },
    Year { ago: 1, vehicles: 45, limit: seconds(190), stretch: 150, seed: 2027 },
    Year { ago: 0, vehicles: 50, limit: seconds(200), stretch: 135, seed: 2028 },
];

/// The calendar year it is now, so that the last parade is always this year's.
pub fn current_year() -> u32 {
    year_of(crate::clock::since_1970().as_secs())
}

/// The year, in UTC, `secs` after the start of 1970.
fn year_of(secs: u64) -> u32 {
    let mut days = secs / 86_400;
    let mut year = 1970;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let long = if leap { 366 } else { 365 };
        if days < long {
            return year;
        }
        days -= long;
        year += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::LEAD;
    use crate::input::Stick;
    use crate::vehicles::Parade;
    use crate::video::SUB;
    use crate::world::World;

    #[test]
    fn the_year_comes_from_the_date_and_the_last_parade_is_this_year() {
        assert_eq!(year_of(0), 1970);
        // The last second of 2024 and the first of 2025.
        assert_eq!((year_of(1_735_689_599), year_of(1_735_689_600)), (2024, 2025));
        assert_eq!(YEARS.map(|y| y.ago), [2, 1, 0]);
    }

    #[test]
    fn every_year_has_an_antlered_sheep_you_will_meet() {
        for y in &YEARS {
            let mut w = World::with_hazards(Parade::of_vehicles(y.seed, y.vehicles), y.seed);
            w.stretch = y.stretch;
            let sheep = w.antler_sheep().expect("a sheep");
            // It reaches you before the front of the parade can.
            let at = sheep * y.stretch;
            assert!(at < w.parade.length, "{} years ago: {at} of {}", y.ago, w.parade.length);
        }
    }

    #[test]
    fn each_year_is_longer_busier_and_can_be_driven_with_time_to_spare() {
        for pair in YEARS.windows(2) {
            assert!(pair[1].vehicles > pair[0].vehicles && pair[1].limit > pair[0].limit);
            assert!(pair[1].stretch < pair[0].stretch);
        }
        for y in &YEARS {
            let mut w = World::new(Parade::of_vehicles(y.seed, y.vehicles));
            let right = Stick { right: true, ..Stick::default() };
            while w.at.x < (w.parade.length + LEAD) * SUB {
                w.tick(right);
                assert!(w.ticks < y.limit * 3 / 4, "{} years ago takes too long: {}", y.ago, w.parade.length);
            }
        }
    }
}
