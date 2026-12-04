//! Sound: effects and music written as register writes to an emulated MOS 6581
//! SID (reSID), which runs in the audio callback.
//!
//! Voice 0 carries the flea's own sounds and voice 1 the cave's. Music uses
//! whichever voices effects leave free.

use std::sync::{Arc, Mutex};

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
    Bump,
    Land,
    Bounce,
    Shroom,
    Grab,
    Crumble,
    /// A drop hits the flea.
    Knock,
    /// A drop splashes nearby; louder when nearer, to 15.
    Splash(u8),
    Spore,
    Warn,
    /// A beat of the hunter's wings or limbs, louder when nearer, to 15.
    Beat(u8),
    Death,
    Escape,
    Move,
    Select,
}

impl From<Event> for Sfx {
    fn from(e: Event) -> Self {
        match e {
            Event::Jump => Sfx::Jump,
            Event::Bump => Sfx::Bump,
            Event::Land => Sfx::Land,
            Event::Bounce => Sfx::Bounce,
            Event::Shroom => Sfx::Shroom,
            Event::Grab => Sfx::Grab,
            Event::Crumble => Sfx::Crumble,
            Event::Knock => Sfx::Knock,
            Event::Splash(n) => Sfx::Splash(n),
            Event::Spore => Sfx::Spore,
            Event::Warn => Sfx::Warn,
            Event::Beat(n) => Sfx::Beat(n),
            Event::Death => Sfx::Death,
            Event::Escape => Sfx::Escape,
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

impl Sfx {
    fn voice(self) -> usize {
        match self {
            Sfx::Crumble | Sfx::Splash(_) | Sfx::Warn | Sfx::Beat(_) => 1,
            _ => 0,
        }
    }

    /// A busy voice gives way only to a sound at least as important.
    fn weight(self) -> u8 {
        match self {
            Sfx::Death | Sfx::Escape | Sfx::Grab => 5,
            Sfx::Warn => 4,
            Sfx::Knock | Sfx::Spore => 3,
            Sfx::Crumble | Sfx::Bounce | Sfx::Shroom => 2,
            Sfx::Beat(_) | Sfx::Splash(_) => 0,
            _ => 1,
        }
    }

    /// Attack and decay, sustain and release.
    fn envelope(self) -> (u8, u8) {
        match self {
            Sfx::Beat(loud) => (0x28, (loud.min(15) << 4) | 0x6),
            Sfx::Splash(loud) => (0x06, (loud.min(15) << 4) | 0x4),
            Sfx::Warn => (0x6A, 0xA9),
            Sfx::Death => (0x0A, 0xCB),
            Sfx::Grab => (0x0A, 0xDA),
            Sfx::Escape => (0x09, 0xA9),
            Sfx::Crumble => (0x0A, 0x86),
            Sfx::Move => (0x05, 0x43),
            _ => (0x09, 0xA6),
        }
    }

    /// What the effect does `t` ticks in; `None` once it is over.
    fn frame(self, t: u32, rng: &mut Rng) -> Option<Frame> {
        let f = t as f32;
        let (length, hz, wave) = match self {
            Sfx::Jump => (10, 220.0 + f * 70.0, PULSE),
            Sfx::Bump => (6, 130.0 - f * 12.0, NOISE),
            Sfx::Land => (5, 180.0 - f * 25.0, TRIANGLE),
            Sfx::Bounce => (18, 200.0 + f * f * 4.0, TRIANGLE),
            Sfx::Crumble => (36, 500.0 - f * 9.0 + rng.f32() * 300.0, NOISE),
            // A soft, wobbling boing.
            Sfx::Shroom => (14, 170.0 + f * 12.0 + (f * 1.4).sin() * 50.0, TRIANGLE),
            // A rasping shriek.
            Sfx::Grab => (34, 900.0 - f * 14.0 + (f * 2.1).sin() * 180.0, SAW),
            Sfx::Knock => (16, 900.0 - f * 45.0, SAW),
            Sfx::Splash(_) => (5, 2600.0 + f * 400.0, NOISE),
            Sfx::Spore => (24, [784.0, 988.0, 1319.0, 1568.0][(t / 6).min(3) as usize], TRIANGLE),
            // Two uneasy notes a semitone apart.
            Sfx::Warn => (60, if (t / 10).is_multiple_of(2) { 155.6 } else { 164.8 }, SAW),
            Sfx::Beat(_) => (8, 260.0 - f * 20.0, NOISE),
            Sfx::Death => (70, 440.0 * (1.0 - f / 80.0) + (f * 1.3).sin() * 30.0, SAW),
            Sfx::Escape => {
                let notes = [330.0, 415.0, 494.0, 659.0, 831.0, 988.0, 1319.0];
                (70, notes[(t / 8).min(6) as usize], PULSE)
            }
            Sfx::Move => (3, 660.0, TRIANGLE),
            Sfx::Select => (10, if t < 5 { 523.0 } else { 784.0 }, PULSE),
        };
        (t < length).then_some(Frame { hz, wave })
    }
}

/// Decides each tick which SID registers to write.
pub struct Player {
    /// The effect on voices 0 and 1, and how far into it.
    playing: [Option<(Sfx, u32)>; 2],
    /// Voice 0 is whining with the charge.
    charging: bool,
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
    pub effects: &'a [Sfx],
    /// The power of the jump being charged.
    pub charge: Option<i32>,
    pub paused: bool,
}

impl Player {
    pub fn new() -> Self {
        Self {
            playing: [None; 2],
            charging: false,
            music: Music::default(),
            rng: Rng::new(6581),
            begun: false,
            muted: false,
        }
    }

    /// Called once per 60 Hz tick.
    pub fn tick(&mut self, cue: Cue) -> Writes {
        let mut out = Writes::new();
        // Master volume.
        let volume = if self.muted { 0 } else { 15 };
        out.push((0x18, volume));
        if !self.begun {
            self.begun = true;
            (0..3).for_each(|v| off(&mut out, v));
        }
        if cue.paused {
            for voice in 0..3 {
                off(&mut out, voice);
            }
            self.playing = [None; 2];
            self.charging = false;
            self.music.tick(None, [true; 3], &mut out);
            return out;
        }
        for &sfx in cue.effects {
            let voice = sfx.voice();
            if self.playing[voice].is_none_or(|(old, _)| sfx.weight() >= old.weight()) {
                self.playing[voice] = Some((sfx, 0));
                if voice == 0 {
                    self.charging = false;
                }
            }
        }
        self.charge(cue.charge, &mut out);
        for voice in 0..2 {
            let Some((sfx, t)) = self.playing[voice] else {
                continue;
            };
            let v = voice as u8 * 7;
            match sfx.frame(t, &mut self.rng) {
                Some(f) => {
                    if t == 0 {
                        let (ad, sr) = sfx.envelope();
                        // Gate off now and on next tick, to restart the envelope.
                        note_on(&mut out, voice, register(f.hz), f.wave, (ad, sr), 0x800);
                        out.push((v + 4, f.wave));
                    } else {
                        let [lo, hi] = register(f.hz).to_le_bytes();
                        out.extend_from_slice(&[(v, lo), (v + 1, hi), (v + 4, f.wave | 1)]);
                    }
                    self.playing[voice] = Some((sfx, t + 1));
                }
                None => {
                    out.push((v + 4, 0));
                    self.playing[voice] = None;
                }
            }
        }
        let taken = [
            self.charging || self.playing[0].is_some(),
            self.playing[1].is_some(),
            false,
        ];
        self.music.tick(cue.track, taken, &mut out);
        out
    }

    /// A tone that climbs two octaves and more as the power builds.
    fn charge(&mut self, charge: Option<i32>, out: &mut Writes) {
        match charge {
            Some(power) if self.playing[0].is_none() => {
                let freq = register(110.0 * 2f32.powf(power as f32 / 12.0));
                if self.charging {
                    let [lo, hi] = freq.to_le_bytes();
                    out.extend_from_slice(&[(0, lo), (1, hi)]);
                } else {
                    note_on(out, 0, freq, PULSE, (0x00, 0x80), 0x300);
                    self.charging = true;
                }
            }
            _ if self.charging => {
                off(out, 0);
                self.charging = false;
            }
            _ => {}
        }
    }
}

/// A SID chip and the clock arithmetic to take samples from it.
struct Chip {
    sid: Sid,
    carry: f64,
    cycles_per_sample: f64,
}

impl Chip {
    fn new(rate: u32) -> Self {
        let mut sid = Sid::new(ChipModel::Mos6581);
        sid.set_sampling_parameters(SamplingMethod::Fast, SID_CLOCK, rate);
        Self { sid, carry: 0.0, cycles_per_sample: SID_CLOCK as f64 / rate as f64 }
    }

    fn write(&mut self, writes: impl IntoIterator<Item = (u8, u8)>) {
        for (r, v) in writes {
            self.sid.write(r, v);
        }
    }

    /// Fill `buf` with the next samples.
    fn sample(&mut self, buf: &mut [i16]) {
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
pub struct Audio {
    _stream: Option<cpal::Stream>,
    writes: Arc<Mutex<Writes>>,
}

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

    const ALL: [Sfx; 16] = [
        Sfx::Shroom,
        Sfx::Grab,
        Sfx::Jump, Sfx::Bump, Sfx::Land, Sfx::Bounce, Sfx::Crumble, Sfx::Knock,
        Sfx::Splash(12), Sfx::Spore, Sfx::Warn, Sfx::Beat(12), Sfx::Death, Sfx::Escape,
        Sfx::Move, Sfx::Select,
    ];

    /// Also writes `target/sfx.wav` for listening.
    #[test]
    fn every_effect_is_audible_every_time() {
        let mut player = Player::new();
        let mut all = Vec::new();
        // Twice over, to catch a sound that only works on a fresh voice.
        for sfx in ALL.iter().chain(&ALL) {
            let one = [*sfx];
            let s = render(&mut player, 90, |t| Cue {
                effects: if t == 0 { &one } else { &[] },
                ..Cue::default()
            });
            let sounding = &s[..s.len() / 6];
            assert!(loudness(sounding) > 100.0, "{sfx:?}: {}", loudness(sounding));
            all.extend(s);
        }
        save("sfx", &all);
    }

    /// Also writes `target/title.wav` and `target/cave.wav`.
    #[test]
    fn both_tunes_are_audible_and_the_cave_one_is_quieter() {
        let play = |track, name| {
            let mut player = Player::new();
            let s = render(&mut player, 60 * 30, |_| Cue { track: Some(track), ..Cue::default() });
            save(name, &s);
            loudness(&s)
        };
        let (title, cave) = (play(Track::Title, "title"), play(Track::Cave, "cave"));
        assert!(title > 300.0 && cave > 80.0, "{title} {cave}");
        assert!(cave < title, "{cave} against {title}");
    }

    #[test]
    fn the_charge_is_heard_and_climbs() {
        let mut player = Player::new();
        let s = render(&mut player, 78, |t| Cue { charge: Some(1 + t as i32 * 2 / 5), ..Cue::default() });
        // Count crossings of the average as a rough pitch.
        let pitch = |s: &[i16]| {
            let mean = s.iter().map(|&v| i64::from(v)).sum::<i64>() / s.len() as i64;
            s.windows(2).filter(|w| (i64::from(w[0]) < mean) != (i64::from(w[1]) < mean)).count()
        };
        let tenth = s.len() / 10;
        assert!(loudness(&s[..tenth]) > 100.0);
        assert!(pitch(&s[s.len() - tenth..]) > 2 * pitch(&s[tenth..2 * tenth]));
    }

    #[test]
    fn mute_and_pause_are_silent() {
        for (muted, paused) in [(true, false), (false, true)] {
            let mut player = Player::new();
            player.muted = muted;
            let s = render(&mut player, 240, |_| Cue {
                track: Some(Track::Title),
                effects: &[Sfx::Death],
                paused,
                ..Cue::default()
            });
            // Skip the settling of the first moments.
            let tail = &s[s.len() / 2..];
            assert!(loudness(tail) < 30.0, "muted {muted}: {}", loudness(tail));
        }
    }
}
