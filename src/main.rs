//! Tractor Parade: a night-time dash to the front of the Christmas tractor parade.

mod clock;
mod crowd;
mod demo;
mod font;
mod game;
mod hazard_art;
mod hazards;
mod input;
mod item_art;
mod items;
mod levels;
mod music;
mod records;
mod palette;
mod render;
mod rng;
mod scenery;
mod screens;
mod shot;
mod sound;
mod tractors;
mod vehicles;
mod video;
mod world;

use std::num::NonZeroU32;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use clock::Clock;
use game::Game;
use input::Input;
use render::Renderer;
use sound::{Audio, Player};
use video::{Frame, HEIGHT, WIDTH};

struct App {
    window: Option<Rc<Window>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    frame: Frame,
    renderer: Renderer,
    game: Game,
    input: Input,
    audio: Audio,
    player: Player,
    modifiers: ModifiersState,
    last: Instant,
    clock: Clock,
    /// Size the surface was last resized to.
    surface_size: (u32, u32),
    /// Pace frames off the compositor's frame callbacks (Wayland) rather than a timer.
    vsync: bool,
}

impl App {
    fn new(game: Game) -> Self {
        Self {
            window: None,
            surface: None,
            frame: Frame::new(),
            renderer: Renderer::new(),
            game,
            input: Input::new(),
            audio: Audio::new(),
            player: Player::new(),
            modifiers: ModifiersState::empty(),
            last: Instant::now(),
            clock: Clock::default(),
            surface_size: (0, 0),
            vsync: false,
        }
    }

    fn toggle_fullscreen(&self) {
        if let Some(w) = &self.window {
            if w.fullscreen().is_some() {
                w.set_fullscreen(None);
            } else {
                w.set_fullscreen(Some(Fullscreen::Borderless(None)));
            }
        }
    }

    fn tick(&mut self) {
        self.input.poll_gamepads();
        self.game.tick(&self.input);
        self.player.muted = self.game.muted;
        self.audio.send(self.player.tick(self.game.cue()));
        self.input.end_tick();
    }

    fn render(&mut self) {
        let alpha = self.clock.alpha();
        self.renderer.draw(&self.game, &mut self.frame, alpha);
    }

    fn present(&mut self) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
            return;
        };
        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        if self.surface_size != (size.width, size.height) {
            if surface.resize(w, h).is_err() {
                return;
            }
            self.surface_size = (size.width, size.height);
        }
        let Ok(mut buf) = surface.buffer_mut() else {
            return;
        };
        self.frame.scale_into(&mut buf, size.width as usize, size.height as usize);
        window.pre_present_notify();
        let _ = buf.present();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Tractor Parade")
            .with_inner_size(LogicalSize::new(WIDTH as f64 * 3.0, HEIGHT as f64 * 3.0))
            .with_min_inner_size(LogicalSize::new(WIDTH as f64, HEIGHT as f64));
        let window = Rc::new(el.create_window(attrs).expect("create window"));
        let context = softbuffer::Context::new(window.clone()).expect("softbuffer context");
        let surface = softbuffer::Surface::new(&context, window.clone()).expect("surface");
        self.window = Some(window);
        self.surface = Some(surface);
        self.last = Instant::now();
        {
            use winit::platform::wayland::ActiveEventLoopExtWayland;
            self.vsync = el.is_wayland();
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        repeat,
                        ..
                    },
                ..
            } => {
                let down = state == ElementState::Pressed;
                if down && !repeat {
                    let alt_enter = code == KeyCode::Enter && self.modifiers.alt_key();
                    if code == KeyCode::F11 || alt_enter {
                        self.toggle_fullscreen();
                        return;
                    }
                    // Escape leaves fullscreen before it does anything else.
                    if code == KeyCode::Escape
                        && let Some(w) = &self.window
                        && w.fullscreen().is_some()
                    {
                        w.set_fullscreen(None);
                        return;
                    }
                }
                self.input.key(code, down);
            }
            WindowEvent::Focused(false) => self.input.clear_keys(),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now - self.last;
                self.last = now;
                for _ in 0..self.clock.advance(dt) {
                    self.tick();
                }
                if self.game.quit {
                    el.exit();
                    return;
                }
                self.render();
                self.present();
                if self.vsync {
                    // winit holds this until the compositor's next frame callback.
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }

    fn new_events(&mut self, _el: &ActiveEventLoop, cause: StartCause) {
        if let (false, StartCause::ResumeTimeReached { .. }, Some(w)) =
            (self.vsync, cause, &self.window)
        {
            w.request_redraw();
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.vsync {
            el.set_control_flow(ControlFlow::Wait);
            return;
        }
        let wait = self.clock.until_next();
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + wait));
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--shot") => shot::run(&args[1..]),
        Some(other) => Err(format!("unknown argument `{other}`")),
        None => EventLoop::new()
            .and_then(|el| el.run_app(&mut App::new(Game::title(records::Records::load()))))
            .map_err(|e| e.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
