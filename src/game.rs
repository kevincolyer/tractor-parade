//! Game state. For now a motion test: a scroll position that drifts forward
//! and can be driven with left and right.

use crate::input::Input;

/// Scroll positions are in 1/256 of a pixel.
pub const SUB: i64 = 256;

/// The parade's own pace, and the extra from driving, per tick.
const PARADE: i64 = SUB / 2;
const DRIVE: i64 = SUB * 3 / 2;

#[derive(Default)]
pub struct Game {
    pub scroll: i64,
    pub prev_scroll: i64,
    pub ticks: u64,
    pub paused: bool,
    pub quit: bool,
}

impl Game {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&mut self, input: &Input) {
        if input.back_pressed() {
            self.quit = true;
        }
        if input.pause_pressed() {
            self.paused = !self.paused;
        }
        self.prev_scroll = self.scroll;
        if self.paused {
            return;
        }
        let stick = input.stick();
        let drive = i64::from(stick.right) - i64::from(stick.left);
        self.scroll += PARADE + drive * DRIVE;
        self.ticks += 1;
    }

    /// The scroll position to draw, `alpha` of the way through the last tick.
    pub fn scroll_at(&self, alpha: f32) -> i64 {
        self.prev_scroll + ((self.scroll - self.prev_scroll) as f64 * f64::from(alpha)) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    #[test]
    fn scrolls_evenly_and_interpolates_between_ticks() {
        let mut g = Game::new();
        let input = Input::keyboard_only();
        for n in 1..=10 {
            g.tick(&input);
            assert_eq!(g.scroll, n * PARADE);
        }
        assert_eq!(g.scroll_at(0.5), g.scroll - PARADE / 2);
    }

    #[test]
    fn pause_holds_the_picture_still() {
        let mut g = Game::new();
        let mut input = Input::keyboard_only();
        g.tick(&input);
        input.key(KeyCode::KeyP, true);
        g.tick(&input);
        assert_eq!(g.scroll_at(0.0), g.scroll_at(1.0));
    }
}
