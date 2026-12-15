// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sound: effects and music written as register writes to an emulated MOS 6581
//! SID (reSID), which runs in the audio callback (in a browser, in `web/audio.js`).
//!
//! Voice 0 plays the bassline, voice 1 the carols and voice 2 the effects. The
//! few big sounds borrow the carol's voice too.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, Mutex};

#[cfg(not(target_arch = "wasm32"))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use resid::{ChipModel, SamplingMethod, Sid};

use crate::music::{Music, Track};
use crate::rng::Rng;
use crate::world::Event;

const SID_CLOCK: u32 = 985_248;

/// Register writes, as (register, value).
pub type Writes = Vec<(u8, u8)>;

/// The frequency register for a pitch.
pub fn register(hz: f32) -> u16 {
    (hz * 16_777_216.0 / SID_CLOCK as f32).round().clamp(0.0, 65_535.0) as u16
}

/// Start a note: set the voice up and open its gate.
pub fn note_on(out: &mut Writes, voice: usize, freq: u16, wave: u8, (ad, sr): (u8, u8), pulse: u16) {
    let v = voice as u8 * 7;
    let [lo, hi] = freq.to_le_bytes();
    let [plo, phi] = pulse.to_le_bytes();
    out.extend_from_slice(&[
        (v, lo),
        (v + 1, hi),
        (v + 2, plo),
        (v + 3, phi),
        (v + 5, ad),
        (v + 6, sr),
        (v + 4, wave | 1),
    ]);
}

/// Close a voice's gate and stop it quickly.
pub fn off(out: &mut Writes, voice: usize) {
    let v = voice as u8 * 7;
    out.extend_from_slice(&[(v + 6, 0), (v + 4, 0)]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Jump,
    Land,
    Boing,
    Coin,
    /// A part stolen and put on.
    Part,
    Power,
    Grow,
    /// A pothole or speed bump.
    Jolt,
    /// Shoved or knocked back.
    Hit,
    Snow,
    /// A marshal's whistle.
    Whistle,
    Horn,
    Cheer,
    TimeUp,
    Start,
}

impl From<Event> for Sfx {
    fn from(e: Event) -> Self {
        match e {
            Event::Jump => Sfx::Jump,
            Event::Land => Sfx::Land,
            Event::Boing => Sfx::Boing,
            Event::Coin => Sfx::Coin,
            Event::Part => Sfx::Part,
            Event::Power => Sfx::Power,
            Event::Grow => Sfx::Grow,
            Event::Jolt => Sfx::Jolt,
            Event::Hit => Sfx::Hit,
            Event::Snow => Sfx::Snow,
            Event::Whistle => Sfx::Whistle,
            Event::Horn => Sfx::Horn,
        }
    }
}

/// One tick of an effect.
struct Frame {
    hz: f32,
    wave: u8,
}

const TRIANGLE: u8 = 0x10;
const SAW: u8 = 0x20;
const PULSE: u8 = 0x40;
const NOISE: u8 = 0x80;

/// The voices effects use: their own, and the carol's for the big ones.
const OWN: usize = 2;
const BORROWED: usize = 1;

impl Sfx {
    /// A busy voice gives way only to a sound at least as important.
    fn weight(self) -> u8 {
        match self {
            Sfx::Cheer | Sfx::TimeUp => 6,
            Sfx::Horn => 5,
            Sfx::Hit | Sfx::Snow | Sfx::Power => 4,
            Sfx::Part | Sfx::Grow | Sfx::Whistle | Sfx::Start => 3,
            Sfx::Jolt | Sfx::Boing => 2,
            Sfx::Coin | Sfx::Jump => 1,
            Sfx::Land => 0,
        }
    }

    /// Whether it sounds a second note on the carol's voice.
    fn doubled(self) -> bool {
        matches!(self, Sfx::Horn | Sfx::Cheer | Sfx::TimeUp)
    }

    /// Attack and decay, sustain and release.
    fn envelope(self) -> (u8, u8) {
        match self {
            Sfx::Horn => (0x08, 0xF9),
            Sfx::Cheer => (0x6A, 0xCB),
            Sfx::TimeUp => (0x0A, 0xCB),
            Sfx::Coin => (0x09, 0x87),
            Sfx::Land => (0x05, 0x63),
            _ => (0x09, 0xB6),
        }
    }

    /// What the effect does `t` ticks in, on its own voice or the borrowed one;
    /// `None` once it is over.
    fn frame(self, t: u32, second: bool, rng: &mut Rng) -> Option<Frame> {
        let f = t as f32;
        let step = |notes: &[f32], each: u32| notes[((t / each) as usize).min(notes.len() - 1)];
        let (length, hz, wave) = match self {
            Sfx::Jump => (10, 220.0 + f * 60.0, PULSE),
            Sfx::Land => (5, 160.0 - f * 22.0, TRIANGLE),
            Sfx::Boing => (20, 180.0 + f * 18.0 + (f * 1.5).sin() * 60.0, TRIANGLE),
            Sfx::Coin => (10, if t < 3 { 987.8 } else { 1318.5 }, PULSE),
            Sfx::Part => (24, step(&[523.3, 659.3, 784.0, 1046.5], 5), PULSE),
            Sfx::Power => (45, step(&[392.0, 523.3, 659.3, 784.0, 1046.5, 1318.5, 1568.0], 5), SAW),
            Sfx::Grow => (30, 200.0 + f * 22.0 + if t % 6 < 3 { 0.0 } else { 120.0 }, PULSE),
            Sfx::Jolt => (9, 150.0 - f * 12.0, NOISE),
            Sfx::Hit => (30, 600.0 - f * 17.0, SAW),
            Sfx::Snow => (18, 2200.0 - f * 80.0 + rng.f32() * 200.0, NOISE),
            // A pea whistle's trill.
            Sfx::Whistle => (22, if t % 4 < 2 { 2350.0 } else { 2600.0 }, TRIANGLE),
            // Two blasts of a two-note air horn.
            Sfx::Horn => {
                let hz = if second { 311.1 } else { 370.0 };
                (44, hz, if (18..22).contains(&t) { 0 } else { SAW })
            }
            // A roar of the crowd, with a fanfare over it.
            Sfx::Cheer => {
                if second {
                    (110, 1800.0 + rng.f32() * 900.0, NOISE)
                } else {
                    (110, step(&[392.0, 523.3, 659.3, 784.0, 659.3, 784.0], 12), PULSE)
                }
            }
            Sfx::TimeUp => {
                let high = step(&[392.0, 370.0, 349.2, 329.6], 18);
                (90, if second { high / 2.0 } else { high }, SAW)
            }
            Sfx::Start => (16, if t < 8 { 523.3 } else { 784.0 }, PULSE),
        };
        (t < length).then_some(Frame { hz, wave })
    }
}

/// Decides each tick which SID registers to write.
pub struct Player {
    /// The effect, and how far into it.
    playing: Option<(Sfx, u32)>,
    music: Music,
    rng: Rng,
    /// The writes that set the chip up have been sent.
    begun: bool,
    pub muted: bool,
}

/// What the game wants to hear this tick.
#[derive(Clone, Copy, Default)]
pub struct Cue<'a> {
    pub track: Option<Track>,
    /// The carol blaring from a nearby tractor, and how loud, to 15.
    pub carol: Option<(usize, u8)>,
    pub effects: &'a [Sfx],
    pub paused: bool,
}

impl Player {
    pub fn new() -> Self {
        Self { playing: None, music: Music::default(), rng: Rng::new(6581), begun: false, muted: false }
    }

    /// Called once per 60 Hz tick.
    pub fn tick(&mut self, cue: Cue) -> Writes {
        let mut out = Writes::new();
        // Master volume.
        out.push((0x18, if self.muted { 0 } else { 15 }));
        if !self.begun {
            self.begun = true;
            (0..3).for_each(|v| off(&mut out, v));
        }
        if cue.paused {
            for voice in 0..3 {
                off(&mut out, voice);
            }
            self.playing = None;
            self.music.tick(None, None, [true; 3], &mut out);
            return out;
        }
        for &sfx in cue.effects {
            if self.playing.is_none_or(|(old, _)| sfx.weight() >= old.weight()) {
                // Hand back the borrowed voice if this one does not want it.
                if self.playing.is_some_and(|(old, _)| old.doubled()) && !sfx.doubled() {
                    off(&mut out, BORROWED);
                }
                self.playing = Some((sfx, 0));
            }
        }
        let mut taken = [false; 3];
        if let Some((sfx, t)) = self.playing {
            let voices: &[(usize, bool)] =
                if sfx.doubled() { &[(OWN, false), (BORROWED, true)] } else { &[(OWN, false)] };
            let mut over = false;
            for &(voice, second) in voices {
                let v = voice as u8 * 7;
                taken[voice] = true;
                match sfx.frame(t, second, &mut self.rng) {
                    Some(f) if t == 0 => {
                        // Gate off now and on next tick, to restart the envelope.
                        note_on(&mut out, voice, register(f.hz), f.wave, sfx.envelope(), 0x800);
                        out.push((v + 4, f.wave));
                    }
                    Some(f) => {
                        let [lo, hi] = register(f.hz).to_le_bytes();
                        let gate = u8::from(f.wave != 0);
                        out.extend_from_slice(&[(v, lo), (v + 1, hi), (v + 4, f.wave | gate)]);
                    }
                    None => {
                        off(&mut out, voice);
                        over = true;
                    }
                }
            }
            self.playing = (!over).then_some((sfx, t + 1));
        }
        self.music.tick(cue.track, cue.carol, taken, &mut out);
        out
    }
}

/// A SID chip and the clock arithmetic to take samples from it.
pub struct Chip {
    sid: Sid,
    carry: f64,
    cycles_per_sample: f64,
}

impl Chip {
    pub fn new(rate: u32) -> Self {
        let mut sid = Sid::new(ChipModel::Mos6581);
        sid.set_sampling_parameters(SamplingMethod::Fast, SID_CLOCK, rate);
        Self { sid, carry: 0.0, cycles_per_sample: SID_CLOCK as f64 / rate as f64 }
    }

    pub fn write(&mut self, writes: impl IntoIterator<Item = (u8, u8)>) {
        for (r, v) in writes {
            self.sid.write(r, v);
        }
    }

    /// Fill `buf` with the next samples.
    pub fn sample(&mut self, buf: &mut [i16]) {
        let want = buf.len();
        self.carry += want as f64 * self.cycles_per_sample;
        let mut delta = self.carry as u32;
        self.carry -= f64::from(delta);
        let mut got = 0;
        while delta > 0 && got < want {
            let (n, rest) = self.sid.sample(delta, &mut buf[got..], 1);
            got += n;
            delta = rest;
        }
        buf[got..].fill(0);
    }
}

/// Owns the audio stream; the SID itself lives in the audio callback.
#[cfg(not(target_arch = "wasm32"))]
pub struct Audio {
    _stream: Option<cpal::Stream>,
    writes: Arc<Mutex<Writes>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Audio {
    pub fn new() -> Self {
        let writes: Arc<Mutex<Writes>> = Arc::default();
        let stream = Self::open(writes.clone())
            .map_err(|e| eprintln!("audio disabled: {e}"))
            .ok();
        Self { _stream: stream, writes }
    }

    fn open(writes: Arc<Mutex<Writes>>) -> Result<cpal::Stream, String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("no output device")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        if supported.sample_format() != cpal::SampleFormat::F32 {
            return Err(format!("unsupported sample format {:?}", supported.sample_format()));
        }
        let config: cpal::StreamConfig = supported.into();
        let channels = config.channels as usize;
        let mut chip = Chip::new(config.sample_rate);
        let mut buf = vec![0i16; 4096];

        let stream = device
            .build_output_stream(
                config,
                move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    // Never block: anything missed is picked up next time.
                    if let Ok(mut w) = writes.try_lock() {
                        chip.write(w.drain(..));
                    }
                    for block in out.chunks_mut(buf.len() * channels) {
                        let frames = block.len() / channels;
                        chip.sample(&mut buf[..frames]);
                        for (frame, &s) in block.chunks_mut(channels).zip(&buf) {
                            frame.fill(f32::from(s) / 32768.0 * 0.8);
                        }
                    }
                },
                |e| eprintln!("audio error: {e}"),
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(stream)
    }

    pub fn send(&self, w: Writes) {
        if let Ok(mut q) = self.writes.lock() {
            // If the device has stopped asking, do not pile up for ever.
            if q.len() > 4096 {
                q.clear();
            }
            q.extend(w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44_100;

    /// Play `ticks` ticks of cues through a SID and return the samples.
    fn render<'a>(player: &mut Player, ticks: u32, cue: impl Fn(u32) -> Cue<'a>) -> Vec<i16> {
        let mut chip = Chip::new(RATE);
        let mut all = Vec::new();
        let mut buf = vec![0i16; (RATE / 60) as usize];
        for t in 0..ticks {
            chip.write(player.tick(cue(t)));
            chip.sample(&mut buf);
            all.extend_from_slice(&buf);
        }
        all
    }

    /// Loudness about the average, ignoring the chip's constant offset.
    fn loudness(s: &[i16]) -> f64 {
        let mean = s.iter().map(|&v| f64::from(v)).sum::<f64>() / s.len() as f64;
        (s.iter().map(|&v| (f64::from(v) - mean).powi(2)).sum::<f64>() / s.len() as f64).sqrt()
    }

    fn save(name: &str, samples: &[i16]) {
        let len = (samples.len() * 2) as u32;
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + len).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        for v in [16u32, 0x0001_0001, RATE, RATE * 2, 0x0010_0002] {
            wav.extend(v.to_le_bytes());
        }
        wav.extend(b"data");
        wav.extend(len.to_le_bytes());
        samples.iter().for_each(|s| wav.extend(s.to_le_bytes()));
        let path = format!("{}/target/{name}.wav", env!("CARGO_MANIFEST_DIR"));
        let _ = std::fs::write(path, wav);
    }

    const ALL: [Sfx; 15] = [
        Sfx::Jump, Sfx::Land, Sfx::Boing, Sfx::Coin, Sfx::Part, Sfx::Power, Sfx::Grow, Sfx::Jolt,
        Sfx::Hit, Sfx::Snow, Sfx::Whistle, Sfx::Horn, Sfx::Cheer, Sfx::TimeUp, Sfx::Start,
    ];

    /// Also writes `target/sfx.wav` for listening.
    #[test]
    fn every_effect_is_audible_every_time() {
        let mut player = Player::new();
        let mut all = Vec::new();
        // Twice over, to catch a sound that only works on a fresh voice.
        for sfx in ALL.iter().chain(&ALL) {
            let one = [*sfx];
            let s = render(&mut player, 120, |t| Cue {
                effects: if t == 0 { &one } else { &[] },
                ..Cue::default()
            });
            let sounding = &s[..s.len() / 10];
            assert!(loudness(sounding) > 100.0, "{sfx:?}: {}", loudness(sounding));
            all.extend(s);
        }
        save("sfx", &all);
    }

    /// Also writes `target/bass.wav` and `target/carol0.wav` onwards.
    #[test]
    fn the_bass_and_every_carol_are_audible_and_a_near_carol_is_louder() {
        let play = |track, carol, name: &str| {
            let mut player = Player::new();
            let s = render(&mut player, 60 * 20, |_| Cue { track, carol, ..Cue::default() });
            save(name, &s);
            loudness(&s)
        };
        assert!(play(Some(Track::Play), None, "bass") > 100.0);
        assert!(play(Some(Track::Title), None, "title") > 300.0);
        for n in 0..crate::music::CAROLS {
            let near = play(None, Some((n, 14)), &format!("carol{n}"));
            let far = play(None, Some((n, 3)), "far");
            assert!(near > 150.0 && far < near * 0.6, "carol {n}: {near} {far}");
        }
    }

    #[test]
    fn mute_and_pause_are_silent() {
        for (muted, paused) in [(true, false), (false, true)] {
            let mut player = Player::new();
            player.muted = muted;
            let s = render(&mut player, 240, |_| Cue {
                track: Some(Track::Title),
                effects: &[Sfx::Horn],
                paused,
                ..Cue::default()
            });
            // Skip the settling of the first moments.
            let tail = &s[s.len() / 2..];
            assert!(loudness(tail) < 30.0, "muted {muted}: {}", loudness(tail));
        }
    }
}
