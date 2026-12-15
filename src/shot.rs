// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! `--shot TICKS FILE.ppm [KEY@TICK[-TICK] ...]`: run headless with scripted
//! input and save the frame, for testing.

use crate::keys::KeyCode;

use crate::game::Game;
use crate::input::Input;
use crate::records::Records;
use crate::render::Renderer;
use crate::video::{Frame, HEIGHT, WIDTH};

/// A key held from one tick to another, inclusive.
#[derive(Debug, PartialEq)]
struct Hold {
    key: KeyCode,
    from: u64,
    to: u64,
}

fn parse_hold(arg: &str) -> Result<Hold, String> {
    let bad = || format!("bad input `{arg}`: expected KEY@TICK or KEY@TICK-TICK");
    let (name, span) = arg.split_once('@').ok_or_else(bad)?;
    let key = match name {
        "up" => KeyCode::ArrowUp,
        "down" => KeyCode::ArrowDown,
        "left" => KeyCode::ArrowLeft,
        "right" => KeyCode::ArrowRight,
        "fire" => KeyCode::Space,
        "p" => KeyCode::KeyP,
        "esc" => KeyCode::Escape,
        "enter" => KeyCode::Enter,
        _ => return Err(bad()),
    };
    let (from, to) = span.split_once('-').unwrap_or((span, span));
    let from = from.parse().map_err(|_| bad())?;
    let to = to.parse().map_err(|_| bad())?;
    if to < from {
        return Err(bad());
    }
    Ok(Hold { key, from, to })
}

fn simulate(ticks: u64, script: &[Hold], title: bool) -> Frame {
    let mut game = if title { Game::title(Records::in_memory()) } else { Game::new() };
    let mut input = Input::keyboard_only();
    for t in 0..ticks {
        for h in script {
            if h.from == t {
                input.key(h.key, true);
            }
            if t.checked_sub(1) == Some(h.to) {
                input.key(h.key, false);
            }
        }
        game.tick(&input);
        input.end_tick();
    }
    let mut frame = Frame::new();
    // Alpha 1 shows the state after the last tick.
    Renderer::new().draw(&game, &mut frame, 1.0);
    frame
}

/// `args` are the words after `--shot`.
pub fn run(args: &[String]) -> Result<(), String> {
    let [ticks, path, inputs @ ..] = args else {
        return Err("usage: --shot TICKS FILE.ppm [KEY@TICK[-TICK] ...]".into());
    };
    let ticks = ticks.parse().map_err(|_| format!("bad tick count `{ticks}`"))?;
    // The word `title` starts at the title screen rather than in play.
    let title = inputs.first().is_some_and(|a| a == "title");
    let script = inputs[usize::from(title)..].iter().map(|a| parse_hold(a)).collect::<Result<Vec<_>, _>>()?;
    let frame = simulate(ticks, &script, title);
    let mut out = format!("P6 {WIDTH} {HEIGHT} 255\n").into_bytes();
    let mut pix = vec![0; WIDTH * HEIGHT];
    frame.scale_into(&mut pix, WIDTH, HEIGHT);
    for p in pix {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    std::fs::write(path, out).map_err(|e| format!("{path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_ticks_and_ranges() {
        assert_eq!(parse_hold("fire@3"), Ok(Hold { key: KeyCode::Space, from: 3, to: 3 }));
        assert_eq!(parse_hold("left@2-9"), Ok(Hold { key: KeyCode::ArrowLeft, from: 2, to: 9 }));
        for bad in ["fire", "jump@1", "up@x", "up@5-2"] {
            assert!(parse_hold(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn scripted_input_changes_the_picture_reproducibly() {
        let right = [Hold { key: KeyCode::ArrowRight, from: 0, to: 40 }];
        assert!(simulate(60, &right, false).pix == simulate(60, &right, false).pix);
        assert!(simulate(60, &right, false).pix != simulate(60, &[], false).pix);
    }
}
