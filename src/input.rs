// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard and gamepad input, folded into one virtual joystick plus command keys.

#![allow(dead_code)] // some commands are first used by later stages

use std::collections::HashSet;

#[cfg(not(target_arch = "wasm32"))]
use gilrs::{Axis, Button, EventType, Gilrs};
use crate::keys::KeyCode;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Stick {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub fire: bool,
}

impl Stick {
    fn merge(&mut self, o: Stick) {
        self.up |= o.up;
        self.down |= o.down;
        self.left |= o.left;
        self.right |= o.right;
        self.fire |= o.fire;
    }
}

pub struct Input {
    held: HashSet<KeyCode>,
    pressed: HashSet<KeyCode>,
    /// This tick's presses in order, for typing.
    typed: Vec<KeyCode>,
    #[cfg(not(target_arch = "wasm32"))]
    gilrs: Option<Gilrs>,
    /// All connected gamepads merged.
    pad: Stick,
    pad_start: bool,
    pad_back: bool,
    pad_fire: bool,
    pad_guide: bool,
}

#[derive(Clone, Copy)]
enum Control {
    Up,
    Down,
    Left,
    Right,
    Fire,
}

const KEYS: [(KeyCode, Control); 11] = [
    (KeyCode::ArrowUp, Control::Up),
    (KeyCode::ArrowDown, Control::Down),
    (KeyCode::ArrowLeft, Control::Left),
    (KeyCode::ArrowRight, Control::Right),
    (KeyCode::KeyW, Control::Up),
    (KeyCode::KeyS, Control::Down),
    (KeyCode::KeyA, Control::Left),
    (KeyCode::KeyD, Control::Right),
    (KeyCode::Space, Control::Fire),
    (KeyCode::ControlRight, Control::Fire),
    (KeyCode::Enter, Control::Fire),
];

impl Input {
    /// Keyboard and any connected gamepads.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new() -> Self {
        let gilrs = Gilrs::new()
            .map_err(|e| eprintln!("gamepads disabled: {e}"))
            .ok();
        Self {
            gilrs,
            ..Self::keyboard_only()
        }
    }

    /// For headless runs and tests.
    pub fn keyboard_only() -> Self {
        Self {
            held: HashSet::new(),
            pressed: HashSet::new(),
            typed: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            gilrs: None,
            pad: Stick::default(),
            pad_start: false,
            pad_back: false,
            pad_fire: false,
            pad_guide: false,
        }
    }

    pub fn key(&mut self, code: KeyCode, down: bool) {
        if down {
            if self.held.insert(code) {
                self.pressed.insert(code);
                self.typed.push(code);
            }
        } else {
            self.held.remove(&code);
        }
    }

    pub fn clear_keys(&mut self) {
        self.held.clear();
    }

    /// True once per physical key press (cleared at the end of each logic tick).
    pub fn pressed(&self, code: KeyCode) -> bool {
        self.pressed.contains(&code)
    }

    /// P or a gamepad's Start button was pressed this tick.
    pub fn pause_pressed(&self) -> bool {
        self.pad_start || self.pressed(KeyCode::KeyP)
    }

    /// M was pressed this tick.
    pub fn mute_pressed(&self) -> bool {
        self.pressed(KeyCode::KeyM)
    }

    /// Escape or a gamepad's Select button was pressed this tick.
    pub fn back_pressed(&self) -> bool {
        self.pad_back || self.pressed(KeyCode::Escape)
    }

    /// T or a gamepad's west button was pressed this tick.
    pub fn guide_pressed(&self) -> bool {
        self.pad_guide || self.pressed(KeyCode::KeyT)
    }

    /// Enter or a gamepad's main button was pressed this tick.
    pub fn confirm_pressed(&self) -> bool {
        self.pad_fire || self.pressed(KeyCode::Enter)
    }

    /// The keys pressed this tick, in order.
    pub fn typed(&self) -> &[KeyCode] {
        &self.typed
    }

    /// The arrow keys and gamepads only, leaving letters free for typing.
    pub fn arcade(&self) -> Stick {
        let mut s = self.pad;
        s.up |= self.held.contains(&KeyCode::ArrowUp);
        s.down |= self.held.contains(&KeyCode::ArrowDown);
        s.left |= self.held.contains(&KeyCode::ArrowLeft);
        s.right |= self.held.contains(&KeyCode::ArrowRight);
        s
    }

    pub fn end_tick(&mut self) {
        self.pressed.clear();
        self.typed.clear();
        self.pad_start = false;
        self.pad_back = false;
        self.pad_fire = false;
        self.pad_guide = false;
    }

    /// What the page found the gamepads doing: what is held, and the Start,
    /// Select, main and west buttons if just pressed.
    #[cfg(target_arch = "wasm32")]
    pub fn set_pad(&mut self, held: Stick, [start, back, fire, guide]: [bool; 4]) {
        self.pad = held;
        self.pad_start |= start;
        self.pad_back |= back;
        self.pad_fire |= fire;
        self.pad_guide |= guide;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll_gamepads(&mut self) {
        let Some(g) = &mut self.gilrs else { return };
        while let Some(e) = g.next_event() {
            if let EventType::ButtonPressed(button, _) = e.event {
                match button {
                    Button::Start => self.pad_start = true,
                    Button::Select => self.pad_back = true,
                    Button::South => self.pad_fire = true,
                    Button::West => self.pad_guide = true,
                    _ => {}
                }
            }
        }
        self.pad = Stick::default();
        for (_, pad) in g.gamepads() {
            let x = pad.value(Axis::LeftStickX);
            let y = pad.value(Axis::LeftStickY);
            self.pad.merge(Stick {
                up: y > 0.5 || pad.is_pressed(Button::DPadUp),
                down: y < -0.5 || pad.is_pressed(Button::DPadDown),
                left: x < -0.5 || pad.is_pressed(Button::DPadLeft),
                right: x > 0.5 || pad.is_pressed(Button::DPadRight),
                fire: pad.is_pressed(Button::South)
                    || pad.is_pressed(Button::East)
                    || pad.is_pressed(Button::RightTrigger)
                    || pad.is_pressed(Button::RightTrigger2),
            });
        }
    }

    /// The virtual joystick: keyboard and gamepads combined.
    pub fn stick(&self) -> Stick {
        let mut s = self.pad;
        for (key, control) in KEYS {
            if self.held.contains(&key) {
                match control {
                    Control::Up => s.up = true,
                    Control::Down => s.down = true,
                    Control::Left => s.left = true,
                    Control::Right => s.right = true,
                    Control::Fire => s.fire = true,
                }
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_is_seen_for_one_tick_while_the_key_stays_held() {
        let mut i = Input::keyboard_only();
        i.key(KeyCode::KeyP, true);
        assert!(i.pause_pressed());
        i.end_tick();
        i.key(KeyCode::KeyP, true); // auto-repeat
        assert!(!i.pause_pressed());
    }

    #[test]
    fn arrows_and_wasd_drive_the_same_stick() {
        let mut i = Input::keyboard_only();
        i.key(KeyCode::KeyA, true);
        i.key(KeyCode::ArrowUp, true);
        i.key(KeyCode::Space, true);
        let s = i.stick();
        assert!(s.left && s.up && s.fire && !s.right && !s.down);
        i.clear_keys();
        assert_eq!(i.stick(), Stick::default());
    }
}
