//! `--shot TICKS FILE.ppm [KEY@TICK[-TICK] ...]`: run headless with scripted
//! input and save the frame, for testing. `--map FILE.ppm` saves the whole
//! painted cave.

use winit::keyboard::KeyCode;

use crate::game::Game;
use crate::input::Input;
use crate::elements;
use crate::palette;
use crate::records::Records;
use crate::render::Renderer;
use crate::tiles::{self, Art};
use crate::video::{Frame, HEIGHT, WIDTH};
use crate::world::CELL;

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
        "t" => KeyCode::KeyT,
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

fn simulate(mut game: Game, ticks: u64, script: &[Hold]) -> Frame {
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

/// A game with records kept in memory and a fixed seed.
fn game() -> Result<Game, String> {
    Game::from_environment(1, Records::in_memory())
}

/// `args` are the words after `--shot`.
pub fn run(args: &[String]) -> Result<(), String> {
    let [ticks, path, inputs @ ..] = args else {
        return Err("usage: --shot TICKS FILE.ppm [KEY@TICK[-TICK] ...]".into());
    };
    let ticks = ticks.parse().map_err(|_| format!("bad tick count `{ticks}`"))?;
    let script = inputs.iter().map(|a| parse_hold(a)).collect::<Result<Vec<_>, _>>()?;
    let frame = simulate(game()?, ticks, &script);
    save(path, WIDTH, HEIGHT, &frame.pix)
}

/// `args` are the words after `--map`.
pub fn map(args: &[String]) -> Result<(), String> {
    let [path] = args else {
        return Err("usage: --map FILE.ppm".into());
    };
    let game = game()?;
    let play = &game.play;
    let theme = palette::theme(play.world.cave.theme);
    let art = Art::paint(&play.world.cave, theme);
    let mut pix: Vec<u32> = (0..art.w * art.h)
        .map(|i| art.get(i % art.w, i / art.w).unwrap_or(theme.sky.top))
        .collect();
    let mut put = |x: i32, y: i32, c: u32| {
        if (0..art.w).contains(&x) && (0..art.h).contains(&y) {
            pix[(y * art.w + x) as usize] = c;
        }
    };
    for prop in &play.scenery.props {
        tiles::draw_prop(prop, (prop.x, prop.y), 0.0, theme, &mut put);
    }
    for &(x, y, w) in &play.world.cave.crumbles {
        for x in x..x + w {
            elements::crumble((x * CELL, y * CELL), x, None, 0.0, &mut put);
        }
    }
    for l in &play.world.cave.ledges {
        elements::ledge(l.px(0), l.w, 0.0, &mut put);
    }
    for &(x, y) in &play.world.cave.spores {
        elements::spore((x * CELL, y * CELL), x + y, 0.0, &mut put);
    }
    // The flea, drawn through a frame-sized window onto the start.
    let (fx, fy) = play.world.flea_px();
    let mut frame = Frame::new();
    for y in -1..17 {
        for x in -1..17 {
            frame.put(x + 1, y + 1, pix[((fy + y) * art.w + fx + x) as usize]);
        }
    }
    tiles::draw_flea(&mut frame, 1, 1, play.world.pose(), 0);
    for y in -1..17 {
        for x in -1..17 {
            pix[((fy + y) * art.w + fx + x) as usize] = frame.pix[(y + 1) as usize * WIDTH + (x + 1) as usize];
        }
    }
    save(path, art.w as usize, art.h as usize, &pix)
}

fn save(path: &str, w: usize, h: usize, pix: &[u32]) -> Result<(), String> {
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    for &p in pix {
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
        let right = [
            // To the menu, start Practice, skip the flight, look to the right.
            Hold { key: KeyCode::Enter, from: 0, to: 1 },
            Hold { key: KeyCode::Enter, from: 3, to: 4 },
            Hold { key: KeyCode::Enter, from: 6, to: 7 },
            Hold { key: KeyCode::Space, from: 9, to: 25 },
            Hold { key: KeyCode::ArrowRight, from: 9, to: 25 },
        ];
        assert_eq!(simulate(Game::new(1, Records::in_memory()), 30, &right).pix, simulate(Game::new(1, Records::in_memory()), 30, &right).pix);
        assert_ne!(simulate(Game::new(1, Records::in_memory()), 30, &right).pix, simulate(Game::new(1, Records::in_memory()), 30, &[]).pix);
    }
}
