// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The fixed 60 Hz logic clock: turns frame times into whole ticks.

use std::time::Duration;

/// Logic runs at a fixed rate, like the C64's 60 Hz jiffy interrupt.
pub const TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);

/// Frame times this close to one tick count as exactly one tick.
const SNAP: Duration = Duration::from_micros(1500);

/// Most ticks that can be owed after a stall (window drag, suspend).
const MAX_BACKLOG: u32 = 10;

/// The time since the start of 1970, in UTC.
pub fn since_1970() -> Duration {
    #[cfg(target_arch = "wasm32")]
    return Duration::from_secs_f64(crate::web::now_ms() / 1000.0);
    #[cfg(not(target_arch = "wasm32"))]
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default()
}

#[derive(Default)]
pub struct Clock {
    acc: Duration,
}

impl Clock {
    /// Add one frame's elapsed time and return how many ticks to run.
    pub fn advance(&mut self, mut dt: Duration) -> u32 {
        // On a 60 Hz display, jitter would otherwise give 0 or 2 ticks on
        // alternate frames and make scrolling judder.
        if dt.abs_diff(TICK) < SNAP {
            dt = TICK;
        }
        self.acc = (self.acc + dt).min(TICK * MAX_BACKLOG);
        let mut ticks = 0;
        while self.acc >= TICK {
            self.acc -= TICK;
            ticks += 1;
        }
        ticks
    }

    /// How far between the last tick and the next one, 0..1, for interpolation.
    pub fn alpha(&self) -> f32 {
        self.acc.as_secs_f32() / TICK.as_secs_f32()
    }

    /// Time left until the next tick is due.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn until_next(&self) -> Duration {
        TICK.saturating_sub(self.acc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jittery_60hz_frames_run_exactly_one_tick_each() {
        let mut c = Clock::default();
        for us in [15_300, 18_000, 16_100, 17_900, 15_400] {
            assert_eq!(c.advance(Duration::from_micros(us)), 1);
        }
        assert_eq!(c.alpha(), 0.0);
    }

    #[test]
    fn faster_displays_share_ticks_between_frames() {
        let mut c = Clock::default();
        let frame = Duration::from_nanos(1_000_000_000 / 144);
        let ticks: u32 = (0..1440).map(|_| c.advance(frame)).sum();
        assert!((599..=600).contains(&ticks), "{ticks}");
    }

    #[test]
    fn a_stall_is_clamped() {
        let mut c = Clock::default();
        assert_eq!(c.advance(Duration::from_secs(5)), MAX_BACKLOG);
    }
}
