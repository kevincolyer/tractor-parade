# Tractor Parade: game plan

A side-scrolling night-time game themed on the Turton Young Farmers Christmas Tractor
Parade. It follows `GAME_PLAN.md` except where this file says otherwise.

**Goal:** start at the back of the parade in a tiny tractor and get to the front before the
parade reaches the farm entrance where it finishes.

---

## 1. Game design

### Core loop

Drive, jump and climb forward along a moving parade. Duck under high axles while small,
climb bonnets and trailers, leap from roof to roof. Steal lights and horns, catch coins,
grow, and overtake.

### Controls

| Action | Keyboard | Gamepad |
|---|---|---|
| Drive back / forward | Left / Right (or A / D) | Stick or D-pad |
| Jump | Space (or Right Ctrl, Enter) | South / East / trigger |
| Air horn (when held) | Down (or S) | Stick down |
| Pause / mute / fullscreen | P / M / F11, Alt+Enter | Start (pause) |

### Size and upgrades

- Stolen lights, horns and decorations appear on your tractor.
- Coins buy size steps automatically.
- **Trade-off:** bigger tractors jump higher and shove more, but no longer fit underneath.
- Draft sizes: tiny (fits under most), small, medium, big.

### Setbacks

No lives. A hit drops a part, or else a size, and slides you back down the parade; money is never lost. Only the
clock beats you: the parade reaching the farm entrance ends the run.

### Hazards

| Hazard | Effect (draft) |
|---|---|
| Potholes, speed bumps | Jolt and slow you |
| Street lamps | Knock you off the roofs |
| Escaped sheep, loose dog | Block or shove you |
| Thrown snowballs | Stun briefly |
| Marshals | A wall that carries you back, unless you jump clear above them |
| Exhaust smoke | Pushes and hides |
| Inflatable Santas and reindeer | Bounce you, sometimes backwards |

### Power-ups

| Power-up | Effect |
|---|---|
| Air horn blast | Startles drivers and clears hazards ahead |
| Santa boost | Brief speed and invincibility |
| Full lights | Coins you have passed stream in to you |
| Rudolph's antlers (rare) | Worn by one sheep a parade; jump over it from the road. You fit under any vehicle, pushing it up. Lost like any part |

### Score

**Pounds raised for charity:** coins, plus bonuses for places gained, lights worn and time
to spare. Top 10 with typed names.

### Levels

Each level is a later year's parade, about 3–4 minutes, longer and faster with new weather
and hazards. Draft: three years to start (80, 90, then 100 vehicles).

### Proposed twists (edit or strike out)

- **Collection buckets:** drive past a bucket with a full load of coins to bank them. A hit
  spills only unbanked coins.
- **Carol chain:** steal horns in sequence to complete a carol for a big donation.
- **Cheer meter:** the better lit you are, the more the crowd throws.
- **The big one:** the lead vehicle, a combine covered in lights, is the final climb.

---

## 2. Look and sound

### Screen: 384×216 (16:9)

| Band | Rows | Contents |
|---|---|---|
| Scanner | 0–26 (1/8) | Defender-style view of the whole parade: start, farm entrance, parade's progress, your tractor; money and power-ups |
| Parade | 27–170 (2/3) | The scrolling parade |
| Crowd | 171–215 | Cheering spectators, buckets, thrown coins |

Behind the parade, a slower parallax layer of local Lancashire scenery: terraces, stone
houses lit for Christmas, moorland, and landmarks.

**Landmarks that must appear** (each recognisable, with no captions):

- Darwen Tower
- The Dog Inn, Belthorn
- The Ranken Arms, Hoddlesden
- Pickup Bank Chapel, Hoddlesden

Also Turton Tower. No Entwistle viaduct, Peel Tower or reservoirs. The user may add more later.
Draw the required four from reference photos supplied by the user where possible. Every
year's route includes all four.

Night sky, stars, and glows from the fairy lights.

Everything moves: wheels, lights, beacons, exhaust, waving crowd, inflatables, drivers.
No real manufacturer logos or real people.

### Sound

- An original driving bassline in play.
- Snatches of carols blaring from the tractors you pass, louder when close. Traditional
  tunes in our own SID arrangements (for example Jingle Bells, Deck the Halls, Good King
  Wenceslas, Ding Dong Merrily).
- Horns, cheers, coins, jumps, bumps, power-ups.
- Draft voice split: bass, carol, effects. Effects and horns take priority.

---

## 3. Architecture

Shared modules are in `src/`, copied from Boogaloo-la-Puce (`GAME_PLAN.md` §2, §3).

| Module | Job |
|---|---|
| `shapes.rs` | tractors, trailers, decorations, crowd, scenery |
| `vehicles.rs` | vehicle types and their solid shapes (underside, steps, roof) |
| `levels.rs` | each year's parade order and route, as text files |
| `world.rs` | player, parade, collisions, hazards, pickups, clock; pure and deterministic |
| `solver.rs` | checks each year can be finished in time |
| `camera.rs` | smooth horizontal follow and parallax |
| `scanner.rs` | the top-band mini view |
| `game.rs`, `render.rs` | modes and drawing |

`video.rs` must change from 320×200 to 384×216, with scaling tests for 1920×1080 (5×).

---

## 4. Stages (one commit each)

| # | Stage | Done when |
|---|---|---|
| 0 | Skeleton and plan | git, `Cargo.toml`, this file |
| 1 | Shell | 384×216 window, three bands, smooth test scroller, `--shot` |
| 2 | Art and parade | Tractors drawn, parade scrolling, parallax scenery, crowd |
| 3 | Driving and climbing | Move, jump, go under, ride on top |
| 4 | Hazards and setbacks | All hazards, sliding back |
| 5 | Collecting and upgrades | Coins, stolen parts, size steps, power-ups, score |
| 6 | Game flow | Scanner timing, finish, three years, high scores |
| 7 | Attract mode | Title, demo, cast of vehicles |
| 8 | Sound | Bassline, carols, horns, effects; audio tests |
| 9 | Polish | Lights, glows, particles, weather |
| 10 | Tuning and docs | Tuning pass, `README.md` |

---

## 5. Decisions (from the quiz)

| Topic | Decision |
|---|---|
| Screen | 384×216 widescreen (replaces the house 320×200) |
| Passing | Drive, jump and climb |
| Growing | Trade-off: bigger no longer fits under |
| Setbacks | Lose parts and places; no lives |
| Upgrades | Steal and wear; coins buy size |
| Levels | Several years |
| Players | 1 |
| Music | Carol snatches plus an original bassline |
| Hazards | Road, crowd and animals, exhaust smoke, spinning rakes, inflatables |
| Power-ups | Air horn, Santa boost, full lights |
| Score | Money for charity |
| Extra ideas | "Surprise me" (see proposed twists) |

---

## 6. Status

- Quiz: done. Plan approved ("go").
- Stage 0: skeleton committed.
- Stage 1: shell built. 384×216 window, three bands, 60 Hz tick, drivable test scroller,
  pause, `--shot`. Placeholder art. Checked by tests, a headless shot and a short Xvfb run.
  Smoothness on the real display and gamepad not yet confirmed.
- Reference photos are in `reference/` (not in git): Darwen Tower, the Dog Inn, the Ranken
  Arms, Pickup Bank Chapel and two of Hoddlesden houses.
- `sound.rs`, `music.rs`, `particles.rs`, `glow.rs` and `records.rs` are not wired in yet.
- Play-test of stage 1: scrolling "great", but the distant houses juddered when drifting and
  the still stars broke the illusion. Fixed: `video.rs` composes three layers and slides the
  middle one by screen pixels (a pixel a tick at 5×); stars twinkle. Awaiting a re-check.
- Re-check after the scenery fix: "perfect".
- Stage 2: five vehicle types built from solid parts (`vehicles.rs`, `tractors.rs`), a
  repeating parade of 100, scenery with all four required landmarks plus Hoddlesden-style
  terraces, Turton Tower and Entwistle viaduct, drawn from the reference photos
  (`scenery.rs`), and an animated crowd (`crowd.rs`). Everything moves. Checked by tests and
  headless shots; not yet seen by the user. The route order is invented and repeats. The
  combine is still to come.
- Play-test of stage 2: "most things are really good". Changed: wheels turn at one steady
  speed; the near crowd shows its backs; a crowd facing us stands across the road on the
  scenery layer; viaduct and landmark captions removed.
- Further play-test: centre line moved under the vehicles; near crowd rows given their own
  screen-pixel layers to stop judder; roadside wall and chimney smoke no longer flicker.
- Road centre line speed set between the two crowds (four fifths of the view's scroll, in
  screen pixels); it replaces the faster wheel-speed movement.
- Stage 3: tiny tractor (18×13) that drives, jumps (about 36 px, less for a tap), goes
  under every vehicle and rides on top (`world.rs`). Camera holds it a third of the way
  across; the scanner marker now shows real progress. Wheels do not block: underneath, you
  pass behind them. Drive speed 1 px a tick. Checked by tests and headless shots; not yet
  play-tested. Open point: tiny, you can drive under the whole parade untroubled, so stage 4
  hazards need to reach underneath.
- Play-test of stage 3: "all is good". Changed: bouncier jumps (about 45 px, with a small
  rebound on hard landings); chimney smoke blows left like exhaust; every trailer is hitched
  to a tractor in front (**no trailers on their own**). The parade is now 100 outfits.
- Further play-test: more green tractors (two paint jobs in five, with yellow wheels); cab
  roofs can now be jumped up through, so the overhang no longer blocks a climb from behind.
- Verdict at the end of 2026-12-04: "this is looking fab". Paused here for the night.

---
- Stage 4: hazards (`hazards.rs`, `hazard_art.rs`). Road level: potholes, speed bumps,
  sheep, a dog and marshals, which pass under the vehicles, so underneath is not safe.
  Overhead: bridges and branches (only catch you high on the tall tractors). Also lifting
  rakes in some gaps, smoke clouds, bouncy inflatables and snowballs. Setbacks slide you
  back, then you flash while safe. Checked by tests and headless shots; not yet play-tested.

- Stage 4 play-test: "scrolls well". Changed: bridges and rakes dropped; the branch is now a
  street lamp; thicker, paler smoke; ground hazards push further back; marshals cannot be
  jumped. Re-check: "great".
- Stage 5: coins (they buy size at 15, 40 and 75), stolen lights, horn (three blasts, Down)
  and tree, Santa boost and full lights, and pounds raised (£5 a coin, £10 a prize, £2 a
  vehicle passed). A shove or knock costs the latest part, or else five coins. Marshals can
  be cleared by the horn. All sizes can reach the front (tested). The proposed twists
  (buckets, carol chain, cheer meter) are not built. Not yet play-tested.
- Stage 5 play-test: growing pace "getting good", air horn "great". Changed: wider gaps; every
  coin reachable by the biggest tractor, none at a hitch; road coins travel with the dotted
  line; prizes bob and twinkle; the star pulls in only coins already passed, streaming from
  behind. Awaiting a re-check.
- Further play-test: "looking great". Changed: sizes cost 10, 25 and 45 coins, scaled by the
  parade's length; a shadow under your wheels (the glow had been blacking out the road line);
  no grace after a hit, so a hazard met again knocks you back again.
- Decided: **a hit never takes money** (it is collected for charity). It costs the latest
  part, or if there is none, one size, which more coins win back.
- Play-test: prizes now float above inflatables; Santa has eyes; each driver has an eye that
  looks ahead, and follows you only when you are close behind or going over the cab.

- Road coins now pass behind tyres (a mask in `video.rs`).
- Stage 6: title, year cards, countdown, scanner with the parade creeping to the farm, the lit
  combine at the front, the farm gate in the last moments, results with bonuses (£50 a part
  worn, £5 a second spare), name entry and a saved top ten. Three years ending with the current one
  (from the system clock): 40, 45 and 50 vehicles (halved "for now"); 3:00, 3:10 and 3:20 (a minute added after play-testing); road hazards closer each year (`levels.rs`, a table rather
  than text files). `Esc` goes to the title, then quits. Not yet play-tested.

- Stage 6 play-test: timing "good". Changed: a year is won 50 pixels ahead of the combine; the
  parade's wheels stop whenever the road does (cards and results).

- Added Rudolph's antlers (`World::antler_sheep`, `lift_vehicles`). Not yet play-tested.

- Fixed: losing the antlers, or growing, underneath a vehicle could trap you.

- Stage 7: attract mode goes round title (with scrolling message), top ten, cast and a demo
  (`demo.rs` tries moves on a copy of the world). Fire starts from any of them. Not yet
  play-tested.

- Stage 7 play-test: the message now runs along the foot of the screen at the front crowd's
  speed. Fixed: after bouncing off a vehicle or inflatable, marshals still blocked you as if
  you had jumped from the road.

- Decided: **height counts** with marshals. A jump that clears their heads gets you past
  (this replaces "cannot be jumped").
- Stage 7 re-check: "perfect".
- Stage 8: sound through reSID. Voices: bassline, carols, effects (horn, cheer and time-up
  borrow the carol voice). Every third tractor blares one of four carols, louder when near
  (`World::carol`). The title plays all four in turn; the demo too. `M` mutes. `cargo test`
  writes `target/*.wav` to listen to. Not yet heard by the user.

---

## 7. Where to pick up

Stages 0–7 are play-tested; stage 8 awaits the user's ears (tunes, balance, which effects).
**Next: stage 9, polish** (wait for the user's go-ahead).

- Sizes are in `SIZES` in `items.rs` (prices scale by `items::prices`); laying out of coins and prizes is `items::lay`.
- Tuning knobs: constants at the top of `world.rs`, and `ROAD`, `STRETCH` in `hazards.rs`.
- Tunes are in `music.rs`, effects in `sound.rs`.
- Still to come: polish (`particles.rs` and `glow.rs` are in `src/` but not wired in), then
  tuning and `README.md`.
- The route order of the scenery is invented. The user may add more scenery later.
- Not yet confirmed: gamepad.

### How the picture is built (`video.rs`)

Back (sky, stars), middle (houses and far crowd), front (road, vehicles, player), three near
layers (road hazards, then our crowd), and a road-line marker. The sliding ones move by whole screen pixels;
keep any new scrolling thing on such a layer, at a speed that gives even steps at 5×, and
take patterns and timing from world positions, never screen columns.

### Useful commands

- `cargo run --release`, `cargo test`
- `tractor-parade --shot TICKS out.ppm [right@A-B] [fire@A-B]`
- `./build-web.sh` rebuilds the browser game; `web/` is then the whole site, ready to upload
