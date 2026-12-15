// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The game in a browser: the functions the page (`web/game.js`) and its sound
//! thread (`web/audio.js`) call, and the ones they provide.
//!
//! Each of the two runs its own copy of this program. The page's has the game;
//! the sound thread's has only the SID.

use std::cell::RefCell;
use std::time::Duration;

use crate::clock::Clock;
use crate::game::Game;
use crate::input::{Input, Stick};
use crate::keys::KeyCode;
use crate::records::Records;
use crate::render::Renderer;
use crate::sound::{Chip, Player};
use crate::video::Frame;

/// Provided by the page. Pointers are to text or bytes, with their length.
mod page {
    #[link(wasm_import_module = "page")]
    unsafe extern "C" {
        /// Milliseconds since the start of 1970.
        pub safe fn now() -> f64;
        /// Keep the high scores.
        pub safe fn save(text: *const u8, len: usize);
        /// One tick's SID writes: register, value, register, value...
        pub safe fn sound(bytes: *const u8, len: usize);
        /// Something has gone wrong.
        pub safe fn report(text: *const u8, len: usize);
    }
}

pub fn now_ms() -> f64 {
    page::now()
}

pub fn save(text: &str) {
    page::save(text.as_ptr(), text.len());
}

struct App {
    frame: Frame,
    renderer: Renderer,
    game: Game,
    input: Input,
    player: Player,
    clock: Clock,
    /// The picture at the canvas's size, as the canvas wants it: RGBA bytes.
    picture: Vec<u32>,
}

impl App {
    fn tick(&mut self) {
        self.game.tick(&self.input);
        // There is nothing to quit to.
        self.game.quit = false;
        self.player.muted = self.game.muted;
        let writes: Vec<u8> =
            self.player.tick(self.game.cue()).into_iter().flat_map(|(r, v)| [r, v]).collect();
        page::sound(writes.as_ptr(), writes.len());
        self.input.end_tick();
    }
}

const TEXT: usize = 1024;
/// Samples the sound thread can ask for at once.
const BLOCK: usize = 1024;

struct Sid {
    chip: Chip,
    samples: [i16; BLOCK],
    out: [f32; BLOCK],
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// Where the page puts text for the calls that take some.
    static GIVEN: RefCell<[u8; TEXT]> = const { RefCell::new([0; TEXT]) };
    static SID: RefCell<Option<Sid>> = const { RefCell::new(None) };
}

fn with_app(f: impl FnOnce(&mut App)) {
    APP.with_borrow_mut(|app| app.as_mut().map(f));
}

/// The first `len` bytes of what the page put in `GIVEN`.
fn given(len: usize) -> String {
    GIVEN.with_borrow(|b| String::from_utf8_lossy(&b[..len.min(TEXT)]).into_owned())
}

#[unsafe(no_mangle)]
extern "C" fn text_buffer() -> *mut u8 {
    GIVEN.with_borrow_mut(|b| b.as_mut_ptr())
}

#[unsafe(no_mangle)]
extern "C" fn text_room() -> usize {
    TEXT
}

/// Begin at the title, with the saved scores in the text buffer.
#[unsafe(no_mangle)]
extern "C" fn start(len: usize) {
    std::panic::set_hook(Box::new(|info| {
        let text = info.to_string();
        page::report(text.as_ptr(), text.len());
    }));
    let app = App {
        frame: Frame::new(),
        renderer: Renderer::new(),
        game: Game::title(Records::parse(&given(len))),
        input: Input::keyboard_only(),
        player: Player::new(),
        clock: Clock::default(),
        picture: Vec::new(),
    };
    APP.set(Some(app));
}

/// The key named in the text buffer went down or up. False if it is not one
/// the game uses.
#[unsafe(no_mangle)]
extern "C" fn key(len: usize, down: bool) -> bool {
    let Some(code) = KeyCode::from_name(&given(len)) else { return false };
    with_app(|app| app.input.key(code, down));
    true
}

#[unsafe(no_mangle)]
extern "C" fn release_keys() {
    with_app(|app| app.input.clear_keys());
}

/// Bits of `held`: up, down, left, right, fire. Bits of `pressed`: Start,
/// Select, the main button, the west one.
#[unsafe(no_mangle)]
extern "C" fn pad(held: u32, pressed: u32) {
    let h = |bit: u32| held >> bit & 1 != 0;
    let stick = Stick { up: h(0), down: h(1), left: h(2), right: h(3), fire: h(4) };
    with_app(|app| app.input.set_pad(stick, std::array::from_fn(|bit| pressed >> bit & 1 != 0)));
}

/// Run for `ms` and draw at `w`×`h`. Returns the picture, in RGBA bytes.
#[unsafe(no_mangle)]
extern "C" fn frame(ms: f64, w: usize, h: usize) -> *const u32 {
    let mut at = std::ptr::null();
    with_app(|app| {
        for _ in 0..app.clock.advance(Duration::from_secs_f64(ms.clamp(0.0, 1000.0) / 1000.0)) {
            app.tick();
        }
        app.renderer.draw(&app.game, &mut app.frame, app.clock.alpha());
        app.picture.resize(w * h, 0);
        if w > 0 && h > 0 {
            app.frame.scale_into(&mut app.picture, w, h);
        }
        for p in &mut app.picture {
            *p = (*p << 8 | 0xFF).swap_bytes();
        }
        at = app.picture.as_ptr();
    });
    at
}

/// For the sound thread: make the SID.
#[unsafe(no_mangle)]
extern "C" fn sid_open(rate: u32) {
    SID.set(Some(Sid { chip: Chip::new(rate), samples: [0; BLOCK], out: [0.0; BLOCK] }));
}

#[unsafe(no_mangle)]
extern "C" fn sid_write(register: u8, value: u8) {
    SID.with_borrow_mut(|sid| {
        if let Some(sid) = sid {
            sid.chip.write([(register, value)]);
        }
    });
}

/// The next `n` samples, from -1 to 1.
#[unsafe(no_mangle)]
extern "C" fn sid_sample(n: usize) -> *const f32 {
    SID.with_borrow_mut(|sid| {
        let Some(sid) = sid else { return std::ptr::null() };
        let n = n.min(BLOCK);
        sid.chip.sample(&mut sid.samples[..n]);
        for (out, &s) in sid.out.iter_mut().zip(&sid.samples[..n]) {
            *out = f32::from(s) / 32768.0 * 0.8;
        }
        sid.out.as_ptr()
    })
}
