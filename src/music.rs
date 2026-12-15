// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small pattern player for the music, writing SID registers. Each part is
//! written out below, one word per step: a note such as `E2` or `F#4` starts
//! it, `-` holds it and `.` lets it die away.
//!
//! The bassline is the game's own. The carols are traditional tunes in our own
//! arrangements, all in G.

use crate::sound::{Writes, note_on, off};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    /// Bass and a carol, for the title and attract mode.
    Title,
    /// The bassline under the play.
    Play,
}

/// Ticks in one step, a quaver.
const STEP: u32 = 8;

const BASS_VOICE: usize = 0;
const CAROL_VOICE: usize = 1;

/// A bouncing walk: four bars of eight.
const BASS: &str = "G2 . G3 . D2 . D3 . G2 . G3 D3 E3 . D3 . \
    C2 . C3 . D2 . D3 . G2 . G3 . A2 B2 D3 .";

pub const CAROLS: usize = 4;
/// Jingle Bells, Deck the Halls, Good King Wenceslas and Ding Dong Merrily.
const TUNES: [&str; CAROLS] = [
    "B4 - B4 - B4 - - - B4 - B4 - B4 - - - B4 - D5 - G4 - - A4 B4 - - - - - . . \
     C5 - C5 - C5 - - C5 C5 - B4 - B4 - B4 B4 B4 - A4 - A4 - B4 - A4 - - - D5 - - -",
    "D5 - - C5 B4 - A4 - G4 - A4 - B4 - G4 - A4 B4 C5 A4 B4 - - A4 G4 - F#4 - G4 - - - \
     A4 - - B4 C5 - A4 - B4 - - C5 D5 - A4 - B4 C#5 D5 - E5 F#5 G5 - F#5 - E5 - D5 - - -",
    "G4 - G4 - G4 - A4 - G4 - G4 - D4 - - - E4 - D4 - E4 - F#4 - G4 - - - G4 - - - \
     D5 - C5 - B4 - A4 - B4 - A4 - G4 - - - E4 - D4 - E4 - F#4 - G4 - - - C5 - - -",
    "G4 - G4 - A4 - G4 F#4 E4 - D4 - - - . . E4 - G4 - G4 - F#4 - G4 - - - G4 - - - \
     D5 B4 C5 D5 C5 B4 A4 - C5 A4 B4 C5 B4 A4 G4 - B4 G4 A4 B4 A4 G4 F#4 - D4 - - - G4 - - -",
];

/// A voice's waveform, attack and decay, sustain and release, and pulse width.
struct Instrument {
    wave: u8,
    ad: u8,
    sr: u8,
    pulse: u16,
}

const BASS_SOUND: Instrument = Instrument { wave: 0x40, ad: 0x06, sr: 0x26, pulse: 0x600 };
// A quick decay, so that a distant carol is quiet from the start of each note.
const CAROL_SOUND: Instrument = Instrument { wave: 0x10, ad: 0x13, sr: 0x07, pulse: 0 };

/// The frequency register for a note such as `F#4`, on a PAL SID.
fn frequency(note: &str) -> Option<u16> {
    let mut chars = note.chars();
    let mut semitone = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let mut next = chars.next()?;
    if next == '#' {
        semitone += 1;
        next = chars.next()?;
    }
    let octave = next.to_digit(10)? as i32;
    // Semitones from A4, which is 440 Hz.
    let from_a4 = semitone + 12 * (octave - 4) - 9;
    let hz = 440.0 * 2f32.powf(from_a4 as f32 / 12.0);
    Some(crate::sound::register(hz))
}

#[derive(Default)]
pub struct Music {
    ticks: u32,
    /// Which voices have a note that may still be sounding.
    sounding: [bool; 3],
}

impl Music {
    /// Advance a tick. `carol` is a tune and its loudness, to 15. Voices marked
    /// `taken` are in use by effects.
    pub fn tick(
        &mut self,
        track: Option<Track>,
        carol: Option<(usize, u8)>,
        taken: [bool; 3],
        out: &mut Writes,
    ) {
        // The title has a carol of its own, changing as each ends.
        let carol = carol.or_else(|| {
            let long = STEP * 64;
            (track == Some(Track::Title)).then_some(((self.ticks / long) as usize % CAROLS, 11))
        });
        let bass = track.map(|t| (BASS, &BASS_SOUND, if t == Track::Play { 2 } else { 4 }));
        let tune = carol.map(|(n, loud)| (TUNES[n % CAROLS], &CAROL_SOUND, loud.min(15)));
        let (step, into) = (self.ticks / STEP, self.ticks % STEP);
        self.ticks += 1;
        for (voice, part) in [(BASS_VOICE, bass), (CAROL_VOICE, tune)] {
            if taken[voice] {
                self.sounding[voice] = false;
                continue;
            }
            let Some((pattern, ins, loud)) = part else {
                // Let the last note go.
                if std::mem::take(&mut self.sounding[voice]) {
                    off(out, voice);
                }
                continue;
            };
            let count = pattern.split_whitespace().count() as u32;
            let word = |s: u32| pattern.split_whitespace().nth((s % count) as usize).unwrap_or(".");
            let now = word(step);
            let gate = voice as u8 * 7 + 4;
            if into == 0 {
                if let Some(freq) = frequency(now) {
                    let sr = (loud << 4) | (ins.sr & 0x0F);
                    note_on(out, voice, freq, ins.wave, (ins.ad, sr), ins.pulse);
                    self.sounding[voice] = true;
                } else if now == "." {
                    out.push((gate, ins.wave));
                }
            } else if into == STEP - 1 && frequency(word(step + 1)).is_some() {
                // Close the gate so that the next note starts afresh.
                out.push((gate, ins.wave));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_makes_sense_and_every_part_is_whole_bars() {
        for pattern in TUNES.iter().chain([&BASS]) {
            for w in pattern.split_whitespace() {
                assert!(w == "-" || w == "." || frequency(w).is_some(), "{w}");
            }
            let long = pattern.split_whitespace().count();
            assert_eq!(long % 8, 0, "{long}: {pattern}");
        }
    }

    #[test]
    fn notes_are_in_tune() {
        // A4 is 440 Hz: 440 × 2²⁴ / 985248.
        assert_eq!(frequency("A4"), Some(7493));
        assert_eq!(frequency("A5"), Some(14985));
        assert_eq!(frequency("H4"), None);
    }
}
