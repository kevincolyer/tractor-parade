//! Game state: the world, and pause and quit around it.

use crate::input::Input;
use crate::vehicles::Parade;
use crate::video::SUB;
use crate::world::World;

/// How fast the parade moves along its route, per tick: half a pixel.
const PARADE: i64 = SUB / 2;
/// The screen column the tractor's back is held at.
pub const HOLD: i64 = 120;

pub struct Game {
    pub world: World,
    pub ticks: u64,
    pub paused: bool,
    pub quit: bool,
}

impl Game {
    pub fn new() -> Self {
        Self { world: World::new(Parade::new(1987, 100)), ticks: 0, paused: false, quit: false }
    }

    pub fn tick(&mut self, input: &Input) {
        if input.back_pressed() {
            self.quit = true;
        }
        if input.pause_pressed() {
            self.paused = !self.paused;
        }
        if self.paused {
            self.world.was = self.world.at;
            return;
        }
        self.world.tick(input.stick());
        self.ticks += 1;
    }

    /// The left edge of the view in the parade, and how far the road has gone
    /// by, both in 1/SUB, `alpha` of the way through the last tick.
    pub fn view(&self, alpha: f32) -> (i64, i64) {
        let camera = self.world.at_alpha(alpha).x - HOLD * SUB;
        let mut travelled = self.ticks as i64 * PARADE;
        if !self.paused && self.ticks > 0 {
            travelled -= ((1.0 - f64::from(alpha)) * PARADE as f64) as i64;
        }
        (camera, travelled + camera)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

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
