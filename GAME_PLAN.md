# 8-bit style game playbook (Rust)

A reusable recipe for making a **new** game with an 8-bit look, feel and sound as a modern
Rust desktop program, using the house style established in **Crossroads** and refined in
**Boogaloo-la-Puce**, the first original game made this way.
Copy this file into a new project and tell Claude: *"Follow GAME_PLAN.md."*

> **For Claude:** this is a working procedure, not background reading. Run the phases in
> order. **Quiz the user (Phase 2) before writing any game code**, and **make a git commit
> at the end of every stage** using the messages given. Where this file and the user
> disagree, the user wins; record their choice in the project's `PLAN.md`.

---

## 0. Ground rules

- **These are original games.** Design the rules, graphics, levels, sound and names fresh.
- **Keep the 8-bit character.** C64-style shapes at 320×200 and real SID sound, with modern
  colour, smoothness and polish on top (§1).
- **Do not bundle copyrighted material**: no system ROMs (including the character ROM), and
  no art, music, names or levels copied from existing games. Use the newly drawn font.
- **Everything moves.** Every sprite and scenery element has idle movement, plus a reaction
  where it fits (a mushroom wobbles when passed, a creature's eyes follow the player).
  Animation is part of "done" for anything new, and stays cosmetic, outside the rules.
- **Tune at the end.** Don't hold a stage for feedback on feel or difficulty: finish, commit,
  report briefly, and keep tuning values in one easy-to-find place. Fix at once anything the
  user raises.
- **Commit one stage at a time.** Commit each stage once it builds and runs, even if it is
  incomplete. Don't squash tightly coupled stages together.
- **Fixed 60 Hz logic tick and smooth motion are required** (§4.4, §4.5). Logic counts
  ticks, rendering interpolates, and nothing on screen moves in jumps. Treat judder as a bug.
- Every commit must build (`cargo build --release`) and pass `cargo test`.
- Commit messages: imperative subject `Stage N: <what>`, a short bullet body, and the
  attribution trailer the session asks for.
- Work on the default branch only if the user says so; otherwise use a branch per project.

---

## 1. House style (already decided)

These are settled. Don't re-ask them; only change one if the user says so for a game.

| Topic | Decision |
|---|---|
| Visuals | Rich shaded tiles: 8×8 C64-style pixel shapes, true-colour gradients and shading, dark backdrop |
| Resolution | 320×200 internal buffer, nearest-neighbour scaled to the window |
| Motion | Smooth pixel movement and scrolling, particle explosions |
| Sound | Full SID emulation (reSID, 6581) driven by register writes |
| Controls | Keyboard (P1 arrows + Space / Right Ctrl, P2 WASD + Left Shift / Tab) plus gamepads (`gilrs`) |
| Pace | Fast and tight as a starting point; tune by play (Boogaloo's jumps were slowed for feel) |
| Scaling | Whole-pixel with black borders (5× on 1920×1080) |
| High-score entry | Type the name on the keyboard |
| Extras | Saved top-10 high-score table, fullscreen toggle (F11 / Alt+Enter) |
| Attract mode | C64-style: scrolling text, demo play, cast of characters with names and points, fire starts |
| Text | The newly drawn 8×8 font |
| Toolchain | Latest stable Rust (check `rustc --version`; offer `rustup update`) |

---

## 2. Phase 1: Set up the project

1. `git init`, add `.gitignore` containing `/target`.
2. `cargo init`, and add the dependencies in §4.1.
3. The shared modules in `src/` are copies from Boogaloo-la-Puce, unchanged. If starting
   another game, copy them from `../boogaloo-la-puce/src/`. Add to `Cargo.toml`:
   ```toml
   # Unoptimised drawing is slow enough to stutter fullscreen.
   [profile.dev]
   opt-level = 2

   # The SID emulation counts on integers wrapping.
   [profile.dev.package.resid-rs]
   overflow-checks = false
   ```
   They still carry Boogaloo's specifics, which Stage 1 must remove:
   - `main.rs`: window title and `mod` list;
   - `shot.rs`: nearly all drawing in `--map`, and the game setup;
   - `sound.rs`: the effects list and `world` events (keep the player, priorities and queue);
   - `music.rs`: the two tunes (keep the player; write new tunes in the same manner);
   - `palette.rs`, `glow.rs`, `records.rs`: cave themes, props and per-cave records, and the
     `boogaloo-la-puce` data directory.
4. **Commit:** `Add project skeleton and shared modules`

---

## 3. Phase 2: Design quiz (required, once per game)

Start from the user's idea for the game. If there is only a title, offer 2–3 short concepts
based on it and let the user pick or change one. Then quiz with **AskUserQuestion** (at most
4 questions per call, so several rounds). Put a "(Recommended)" option first, tailor the
options to the concept, and always include at least one open question for the user's ideas.

### Question bank

**Core**

| Topic | Options to offer |
|---|---|
| Genre and core loop | Concepts that suit the title (arcade, maze, shooter, platform, puzzle, driving …) |
| Goal and failure | How a level is cleared, and what costs a life |
| Playfield | Single screen · Scrolling (which direction) · Wrapping edges |
| Players | 1P · 2P simultaneous · Hot-seat · CPU partner |
| Progression | Levels with rising speed · Endless · Fixed set of stages |
| Scoring and lives | Lives, points, bonuses, extra-life thresholds |
| Music | **SID music, bassy and rhythmic but soft enough for effects to sit on top, a different walking bassline per level** · Title music only · Effects only |
| Modes | Single run · Practice and Marathon, with ghost replay |
| Mood and setting | Options that suit the title |
| Platforms | Linux only, or also Windows/macOS/web (wasm)? This changes the crate choices. |

**Open questions (always ask)**

- "What should this game feel like to play?"
- "Is there a signature moment, mechanic or sound you want in it?"
- "Anything you definitely don't want?"

Also propose 2–3 twists tailored to the concept.

### Record the answers

Write `PLAN.md` with these sections:
1. **Game design**: concept, core loop, controls, objects and enemies, scoring, levels.
2. **Look and sound**: colours, shapes, effects list, music.
3. **Architecture**: the module list (§3 modules, below).
4. **Stages**: §5, adjusted for this game.
5. **Decisions**: house style plus quiz answers.
6. **Status**: updated as stages land.

**Commit:** `Add game design and quiz decisions`

Run a short follow-up quiz whenever a later stage hits a design choice the plan doesn't
cover. Ask; don't guess.

### Modules

Files marked ♻ are shared (see §2 for what to adapt). Files marked ✎ are written per game.

```
src/
  clock.rs      ♻ fixed 60 Hz clock with dt-snap and interpolation alpha
  shot.rs       ♻/✎ headless --shot and --map
  glow.rs       ♻/✎ soft pulsing light
  main.rs       ♻ winit app, fixed 60 Hz tick, vsync pacing, fullscreen, headless --shot mode
  video.rs      ♻ 320×200 u32 framebuffer, put/blend/add, shaded glyphs, letterboxed scaler
  palette.rs    ♻ colour ramps indexed by C64 colour number, lerp/scale/add/hsv
  input.rs      ♻ keyboard + gamepad folded into virtual joysticks; held vs pressed
  rng.rs        ♻ xorshift64*
  records.rs    ♻ best times/scores and top 10 with names, in the user data dir (dirs crate)
  font.rs       ♻ newly drawn 8×8 font
  particles.rs  ♻ particle bursts
  sound.rs      ♻/✎ SID via reSID in the cpal callback; effects and music are per game
  shapes.rs     ✎ the game's glyphs and sprites, and any mirror/rotate generation
  levels.rs     ✎ maps and level tables
  world.rs      ✎ the simulation: grid/collision map, object slots, AI, scoring
  game.rs       ✎ modes/state machine: attract, intro, playing, game over, name entry
  render.rs     ✎ draws world + HUD into the Frame
  music.rs      ✎ optional SID music player
  cpu.rs        ✎ optional CPU-controlled player
```

**Separation that matters:** `world` is pure simulation (deterministic given a seed, no I/O),
`game` owns modes and emits sound events, `render` only reads state, `main` wires it all
together. This makes headless tests and screenshots trivial.

---

## 4. Key technical choices (and why)

### 4.1 Rust and crates

`Cargo.toml` (edition 2024, latest stable Rust):

```toml
[dependencies]
winit     = "0.30"   # window, events, fullscreen
softbuffer= "0.4"    # CPU framebuffer to window, no GPU/shader code
cpal      = "0.18"   # audio output
resid-rs  = "1.1"    # reSID port: cycle-accurate MOS 6581/8580 SID (imported as `resid`)
gilrs     = "0.11"   # gamepads
dirs      = "7"      # user data dir for high scores
```

Linux build dependencies: `libasound2-dev` (ALSA) and `libudev-dev` (gilrs).

Use **winit + softbuffer** (not `minifb`) for proper fullscreen, Wayland frame-callback
pacing and Alt+Enter handling.

### 4.2 Bitmapped graphics

- **One internal 320×200 framebuffer** (`Vec<u32>`, `0x00RRGGBB`). Draw everything into it
  at native pixel coordinates, then scale.
- **Scaling (`Frame::scale_into`)**: nearest-neighbour, aspect-preserving and letterboxed.
  Take `f = min(ow/320, oh/200)` and use `floor(f)` when `f - floor(f) <= 0.5`, else `f`.
  The Crossroads scaler chose 5.4× at 1920×1080, which made scrolling uneven. Test the
  chosen size for common window sizes. Fast enough at 4K without a GPU.
- **Glyphs are `[u8; 8]`, MSB = leftmost pixel**, as in C64 charsets. Draw new shapes as
  readable `..##..` art (as `font.rs` does) in `shapes.rs`.
- **Generate variants in code** (mirror, rotate) so each creature needs only a few drawn
  shapes. Add a unit test that four rotations equal the identity.
- **Colour:** each colour is a `Ramp { top, bottom }` gradient (`palette::RAMPS`, indexed by
  C64 colour number, with extra entries past 15 for player colours, so players never look
  like enemies). `glyph_shaded` adds the gradient, bevel highlights, darker lower edges and
  an optional drop shadow.
- **Backdrop:** precompute a static background buffer once and `copy_from_slice` it every frame.
- **Sprites** are plain objects drawn after the tiles. No 8-sprite limit and no flicker.

### 4.3 SID emulation

```
game thread (60 Hz)                         audio thread (cpal callback)
  SfxPlayer / MusicPlayer                     Sid (resid::Sid, ChipModel::Mos6581)
   - steps effects and music patterns          - drains (reg, val) writes (try_lock)
   - emits (reg, val) SID writes  ──Arc<Mutex<Vec<(u8,u8)>>>──▶  sid.write(r, v)
                                               - clocks SID_CLOCK/rate cycles per sample
                                                 with a fractional carry; fills f32 out
```

- **Write sound as a C64 driver would.** Effects and music are small tables of frequency,
  waveform and ADSR values stepped by `update()` on the tick. Register numbers are offsets
  from `$D400` (`voice * 7 + reg`, `$18` = volume/filter).
- **Voices:** three in total. Decide the split up front, for example one for the music
  bassline and two for effects. Effects have priorities so important ones aren't cut off.
- **Clock:** PAL `985_248` Hz. **Chip model:** `Mos6581`.
- `SamplingMethod::Fast` is fine for effects. Use `Interpolate` or `Resample` if music
  sounds harsh.
- The callback must never block: use `try_lock`, and output silence on a miss.
- **Mute** by filtering out writes to `$18` and writing volume 0. **Pause** writes gate-off
  (`$04` = 0) to each voice, including the music voice.
- **Effects** are functions of ticks since start, returning pitch and waveform, each with a
  voice, envelope and priority: a busy voice gives way only to a sound at least as important.
- **Music** is a small pattern player: one readable string per voice, one word per step
  (`E2`, `F#4`, `-` hold, `.` release). Music uses whichever voices effects leave free, and
  in-game music is quieter than the title tune. Test that parts are the same length.
- Sound can carry information: a charge tone that rises with power, a hunter's beat that
  grows louder as it nears.
- **Randomness** comes from `rng.rs`, not from SID voice 3.
- **Test it:** `every_effect_makes_sound` renders each effect through a local `Sid`, checks the
  RMS level is above a threshold, and writes `target/sfx.wav` so the user can listen. Do the
  same for each music track.
- If no audio device is available, log `audio disabled: …` and carry on without sound.

### 4.4 Timing: the fixed 60 Hz tick

Every game uses a **fixed 60 Hz logic tick**: `const TICK: u64 = 1_000_000_000 / 60;`
(nanoseconds). This is a ground rule. Don't tie game logic to the display refresh rate or to
frame time.

- **Why 60 Hz:** it matches the C64 jiffy IRQ and today's most common display rate. Logic
  stays deterministic, so tests, soak runs and `--shot N` screenshots reproduce exactly.
- **Logic counts ticks, never seconds.** Speeds, delays and animation timers are integer
  tick counters. There is no `dt` inside `world.rs`.
- **Accumulator loop** in `RedrawRequested`: add the elapsed time, run whole ticks while
  `acc >= TICK`, then render with `alpha = acc / TICK`.
  - **Snap `dt` to exactly one TICK when it is within ±1.5 ms of it.** On a 60 Hz display,
    jitter otherwise causes alternating 0- and 2-tick frames, which shows up as judder.
  - **Clamp the backlog to 10 ticks** so a stalled window (drag, suspend) doesn't trigger a
    spiral of catch-up ticks.
- **Frame pacing:** on Wayland, pace frames from compositor frame callbacks (`request_redraw`
  after `present`, `ControlFlow::Wait`, `pre_present_notify()` before present). On other
  platforms, use `ControlFlow::WaitUntil(now + TICK - acc)`. Resize the softbuffer surface
  only when the window size actually changes.
- Input `pressed` (edge) is cleared at the end of each *tick*, not each frame.

### 4.5 Smooth scrolling and motion (top priority)

What makes these games feel modern is that **nothing on screen moves in jumps**. Judder is
a bug, not a polish item, and is fixed before moving to the next stage.

- **Keep the simulation discrete, but render continuously.** Objects have tile or half-tile
  positions in `world.rs` and remember their previous position. The renderer draws at
  `prev + (cur - prev) * alpha`, so motion is smooth at 60, 120 or 144 Hz.
- **Interpolate from where the object was *drawn*.** If an object turns or reverses
  mid-step, interpolating from the old tile snaps it backwards. Store the rendered position and
  start the next interpolation from it.
- **Scrolling text and tickers:** store the scroll offset in sub-pixel units that advance per
  tick, and draw at `offset + speed * alpha`. Never scroll a character at a time.
- **Scrolling playfields:** the camera position is interpolated in the same way. Scroll by
  whole *output* pixels after scaling, or by source pixels at an integer scale, so the scroll
  doesn't shimmer. Draw one extra column or row of tiles past each edge.
- **Wrap-around:** objects that cross a wrapping edge are drawn at both x and x ± width.
- **Vsync and no tearing:** present once per display refresh (see §4.4 pacing). Never render
  faster than the display, and never skip `present`.
- **Check it:** after each stage that adds motion, run `cargo run --release` and watch
  scrolling text and a moving object for about 10 s. Take two `--shot` frames one tick apart
  and check the step size is even. Ask the user to confirm the motion looks smooth.

### 4.6 Input

- Map keyboard keys and up to two gamepads onto `Stick { up, down, left, right, fire }` per
  player, so the game code only sees joysticks, as on the C64.
- Defaults: P1 uses the arrow keys with Space, Right Ctrl or Enter to fire. P2 uses WASD with
  Left Shift, Tab or Left Ctrl to fire. Gamepads use the left stick or D-pad, with South,
  East or a right trigger to fire.
- Clear held keys when the window loses focus. Handle F11 and Alt+Enter (fullscreen) and Esc
  (leave fullscreen, or quit from the title screen).
- P or F5 pauses, F7 quits to the title, M mutes.
- While typing a high-score name, letter keys (including P, M and WASD) must only type.

### 4.7 Simulation modelling

- A tile grid for collisions (`Cell::Empty | Wall | Obj(slot) | …`) and fixed object slots.
- Describe each enemy or item type in one typed record (shape, colour, speed, points,
  behaviour flags), so tuning means editing a table.
- **Hand-made levels are plain text files** (`assets/levels/*.txt`) with a checked loader.
- **Prove levels can be completed** where that isn't obvious: a `solver.rs` shares the
  movement code with the game and searches for a route (`--solve FILE`), which also drives
  the demo in attract mode.
- Make the world deterministic from a seed (`World::new(seed)`) so tests can reproduce runs.
- The simulation emits events (`sounds`, explosions); the shell plays them.

### 4.8 Testing and inspection (lets Claude check its own work)

- **Rule tests** in `world.rs`: spawning, movement, collisions, scoring, level end.
- **Soak tests**: about 30,000 ticks of random input for each player mode; assert no panic
  and that the game can end.
- **Audio test**: §4.3.
- **Headless screenshots**: `game --shot TICKS out.ppm [fire@T] [right@T1-T2] …` runs the game with
  scripted input and writes a PPM. Convert it to PNG and **look at it with the Read tool** to
  check graphics changes without asking the user.
- `--map FILE.ppm` saves a whole scrolling level as one picture.
- Environment variables `<GAME>_LEVEL=n` and `<GAME>_CAVE=file`-style loading of a test level
  that contains every element.
- Tests and `--shot` keep records in memory and ignore gamepads, so they never touch the
  user's data and always reproduce.

---

## 5. Stages (one commit each)

| # | Stage | Done when | Commit subject |
|---|---|---|---|
| 0 | Skeleton | Project and shared modules in place | `Add project skeleton and shared modules` |
| 1 | Design and quiz | `PLAN.md` with decisions | `Add game design and quiz decisions` |
| 2 | Shell | Window, 320×200 buffer, scaling, fullscreen, input, fixed 60 Hz tick with dt-snap and vsync pacing; a test scroller glides with no judder; `--shot` works | `Stage 1: window, framebuffer, scaling, input, fixed 60 Hz tick` |
| 3 | Graphics and levels | Shapes, level data and tests; text, HUD and playfield drawn | `Stage 2: shapes, levels, playfield rendering` |
| 4 | World and objects | Object slots, spawning, movement, enemy AI | `Stage 3: object table, movement and AI` |
| 5 | Players | Input to movement, actions, collisions, scoring, lives | `Stage 4: players, collisions, scoring` |
| 6 | Game flow | Levels, intro, game over, pause, high scores | `Stage 5: levels, game flow, high scores` |
| 7 | Attract mode | Title, demo, cast and credits | `Stage 6: attract mode` |
| 8 | Sound | SID effects (and music if chosen); audio tests pass | `Stage 7: SID sound via reSID` |
| 9 | Visual polish | Explosions/particles, smoothing, colour pass | `Stage 8: explosions and visual polish` |
| 10 | Tuning and docs | Difficulty and speed tuned with the user; `README.md` (build, how to play, controls, development notes) | `Stage 9: tuning and README` |
| … | Follow-ups | One commit per fix or feature | |

At each stage: build, run `cargo test`, take a `--shot` screenshot where it applies, check
that motion is smooth (§4.5) for stages that add movement or scrolling, update
`PLAN.md` status, then commit. Show the user a screenshot (or tell them to `cargo run --release`)
at stages 3, 5, 7 and 9, but carry on without waiting for tuning feedback (§0).
Get the core loop playable and fun (stage 5) before spending time on polish.

---

## 6. Lessons from earlier games

- Take patterns and animation timing from world positions, never screen columns, or they
  flicker as the view scrolls.
- Slow parallax layers judder if drawn at game-pixel positions. Compose them as separate
  layers that slide by whole screen pixels (Tractor Parade's `video.rs`).
- A still star field behind a scrolling scene breaks the sense of movement: make stars twinkle.

- An inactive player 2 still had lives, so 1-player games never ended. Give unused players
  0 lives, and add a soak test that checks a game *can* reach game over.
- Turning mid-step snapped the smooth renderer back (§4.5).
- Tick jitter made scrolling text judder (§4.4 dt-snap, §4.5 sub-pixel ticker).
- The world kept running behind the level-complete banner. Freeze the simulation during banners.
- The last creatures of a level could be unkillable. Check end-of-level edge cases.
- In "CPU partner" modes, end the game when the *human* runs out of lives, and keep CPU
  scores out of the high-score table.
- A first level built at 80×60 cells played as cramped; 104×78 worked. Check size in play early.
- The core action proved tricky to judge: gentler speed, a little control in mid-air and an
  optional guide in a practice mode fixed it without removing the tension.
- Warn before a threat arrives (sound, text, an arrow to it when off screen).
- Practice (retry the level) and Marathon (one life, whole game) modes, and a ghost of the
  best run, worked well for a skill game. Offer them in the quiz where they fit.
- With M and P as command keys, ignore them while a name is being typed.
- Record in `PLAN.md` what has only been tested headless and what the user has seen or heard.

---

## 7. Kick-off checklist for a new game

1. Copy `GAME_PLAN.md` and the shared modules (§2) into the new folder.
2. Phase 1: set up the project, **commit**.
3. **Quiz the user (§3)**: concept, core questions, open questions and tailored twists.
4. Write `PLAN.md`, **commit**.
5. Stages 1–9 (§5), **commit after each one**, with screenshots, smooth-motion checks and check-ins.
6. Follow-up features and fixes, **one commit each**. Keep `PLAN.md` status and `README.md` current.
