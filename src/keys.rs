// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Key names: winit's own, or in a browser the same names for the keys the game uses.

#[cfg(not(target_arch = "wasm32"))]
pub use winit::keyboard::KeyCode;

#[cfg(target_arch = "wasm32")]
macro_rules! keys {
    ($($key:ident)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum KeyCode {
            $($key),*
        }

        impl KeyCode {
            /// The key a browser's `KeyboardEvent.code` names.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($key) => Some(Self::$key),)*
                    _ => None,
                }
            }
        }
    };
}

#[cfg(target_arch = "wasm32")]
keys! {
    ArrowUp ArrowDown ArrowLeft ArrowRight Space Enter Escape Backspace ControlRight
    KeyA KeyB KeyC KeyD KeyE KeyF KeyG KeyH KeyI KeyJ KeyK KeyL KeyM
    KeyN KeyO KeyP KeyQ KeyR KeyS KeyT KeyU KeyV KeyW KeyX KeyY KeyZ
    Digit0 Digit1 Digit2 Digit3 Digit4 Digit5 Digit6 Digit7 Digit8 Digit9
}
