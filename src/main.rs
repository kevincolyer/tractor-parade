// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tractor Parade: a night-time dash to the front of the Christmas tractor parade.

mod clock;
mod crowd;
mod demo;
#[cfg(not(target_arch = "wasm32"))]
mod desktop;
mod font;
mod game;
mod hazard_art;
mod hazards;
mod input;
mod item_art;
mod items;
mod keys;
mod levels;
mod music;
mod records;
mod palette;
mod render;
mod rng;
mod scenery;
mod screens;
#[cfg(not(target_arch = "wasm32"))]
mod shot;
mod sound;
mod tractors;
mod vehicles;
mod video;
#[cfg(target_arch = "wasm32")]
mod web;
mod world;

#[cfg(not(target_arch = "wasm32"))]
use std::process::ExitCode;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--shot") => shot::run(&args[1..]),
        Some(other) => Err(format!("unknown argument `{other}`")),
        None => desktop::run(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// In a browser the page calls the functions in `web.rs` instead.
#[cfg(target_arch = "wasm32")]
fn main() {}
