//! The years: each is a longer parade with a busier road.

pub struct Year {
    pub year: u32,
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
    Year { year: 2026, vehicles: 80, limit: seconds(240), stretch: 170, seed: 1987 },
    Year { year: 2027, vehicles: 90, limit: seconds(260), stretch: 150, seed: 2027 },
    Year { year: 2028, vehicles: 100, limit: seconds(275), stretch: 135, seed: 2028 },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Stick;
    use crate::vehicles::Parade;
    use crate::video::SUB;
    use crate::world::World;

    #[test]
    fn each_year_is_longer_busier_and_can_be_driven_with_time_to_spare() {
        for pair in YEARS.windows(2) {
            assert!(pair[1].vehicles > pair[0].vehicles && pair[1].limit > pair[0].limit);
            assert!(pair[1].stretch < pair[0].stretch);
        }
        for y in &YEARS {
            let mut w = World::new(Parade::of_vehicles(y.seed, y.vehicles));
            let right = Stick { right: true, ..Stick::default() };
            while w.at.x < w.parade.length * SUB {
                w.tick(right);
                assert!(w.ticks < y.limit * 3 / 4, "{} takes too long: {}", y.year, w.parade.length);
            }
        }
    }
}
