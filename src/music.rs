//! A small pattern player for the tunes, writing SID registers. Each tune is
//! written out below: one string per voice, one word per step. A note such as
//! `E2` or `F#4` starts it, `-` holds it and `.` lets it die away.

use crate::sound::{Writes, note_on, off};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    /// The funky, uneasy tune of the title and menus.
    Title,
    /// A few slow low notes under the play.
    Cave,
}

/// How one voice sounds: waveform, attack and decay, sustain and release,
/// pulse width.
#[derive(Clone, Copy)]
struct Instrument {
    wave: u8,
    ad: u8,
    sr: u8,
    pulse: u16,
}

const LEAD: Instrument = Instrument { wave: 0x10, ad: 0x2A, sr: 0x89, pulse: 0 };
const DRUM: Instrument = Instrument { wave: 0x80, ad: 0x05, sr: 0x00, pulse: 0 };
const BASS: Instrument = Instrument { wave: 0x40, ad: 0x09, sr: 0x66, pulse: 0x600 };
const DEEP: Instrument = Instrument { wave: 0x10, ad: 0xBB, sr: 0x4B, pulse: 0 };

struct Tune {
    /// Ticks in one step.
    step: u32,
    /// Voice number, instrument and pattern.
    parts: &'static [(usize, Instrument, &'static str)],
}

// E minor with a flattened second, over a syncopated bass: four bars of 16.
const TITLE: Tune = Tune {
    step: 8,
    parts: &[
        (
            0,
            LEAD,
            "E4 - - - . . B4 - A#4 - - - . . . . \
             G4 - - - F4 - E4 - - - - . . . . . \
             E4 - - - . . B4 - D5 - - - C5 - B4 - \
             F4 - - - - - E4 - - - - - . . . .",
        ),
        (
            1,
            DRUM,
            "C2 . A6 . C6 . A6 C2 . C2 A6 . C6 . A6 A6 \
             C2 . A6 . C6 . A6 C2 . C2 A6 . C6 . C6 A6 \
             C2 . A6 . C6 . A6 C2 . C2 A6 . C6 . A6 A6 \
             C2 . A6 C2 C6 . A6 . C2 . C2 . C6 C6 C6 C6",
        ),
        (
            2,
            BASS,
            "E2 . . E3 . . D3 . E2 . G2 . . A2 B2 . \
             E2 . . E3 . . D3 . F2 . . F3 . E3 D3 . \
             E2 . . E3 . . D3 . E2 . G2 . . A2 B2 . \
             F2 . . F3 . . C3 . E2 . . E2 . D2 D#2 .",
        ),
    ],
};

const CAVE: Tune = Tune {
    step: 24,
    parts: &[(
        2,
        DEEP,
        "E2 - - - - - . . . . B2 - - - - . . . . . \
         F2 - - - - - . . . . E2 - - - - . . . . . \
         G2 - - - - - . . . . A#1 - - - - . . . . .",
    )],
};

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
    playing: Option<Track>,
    ticks: u32,
}

impl Music {
    /// Advance a tick of `track`. Voices marked `taken` are in use by effects.
    pub fn tick(&mut self, track: Option<Track>, taken: [bool; 3], out: &mut Writes) {
        if track != self.playing {
            // Let the old tune's notes go.
            for voice in (0..3).filter(|&v| !taken[v]) {
                off(out, voice);
            }
            self.playing = track;
            self.ticks = 0;
        }
        let tune = match track {
            Some(Track::Title) => &TITLE,
            Some(Track::Cave) => &CAVE,
            None => return,
        };
        let (step, into) = (self.ticks / tune.step, self.ticks % tune.step);
        self.ticks += 1;
        for &(voice, ins, pattern) in tune.parts {
            if taken[voice] {
                continue;
            }
            let count = pattern.split_whitespace().count() as u32;
            let word = |s: u32| pattern.split_whitespace().nth((s % count) as usize).unwrap_or(".");
            let now = word(step);
            if into == 0 {
                if let Some(freq) = frequency(now) {
                    note_on(out, voice, freq, ins.wave, (ins.ad, ins.sr), ins.pulse);
                } else if now == "." {
                    out.push((voice as u8 * 7 + 4, ins.wave));
                }
            } else if into == tune.step - 1 && frequency(word(step + 1)).is_some() {
                // Close the gate so that the next note starts afresh.
                out.push((voice as u8 * 7 + 4, ins.wave));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_in_the_tunes_makes_sense_and_parts_line_up() {
        for tune in [&TITLE, &CAVE] {
            let lengths: Vec<usize> = tune
                .parts
                .iter()
                .map(|&(_, _, p)| {
                    for w in p.split_whitespace() {
                        assert!(w == "-" || w == "." || frequency(w).is_some(), "{w}");
                    }
                    p.split_whitespace().count()
                })
                .collect();
            assert!(lengths.iter().all(|&l| l == lengths[0]), "{lengths:?}");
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
