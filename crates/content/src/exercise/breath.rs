//! Air between phrases as a lesson asks for it (LH-BEW-13): the example line of an exercise
//! leaves the last beats of every phrase free, whatever its rhythm. In an open exercise these
//! rests are the rest windows.
//!
//! ```text
//! rests=4:2   | ● ● ● ● | ● ● ● ● | ● ● ● ● | ● ● – – |   every 4 bars the last 2 beats
//! ```

use super::{Rhythm, Tone, BAR, QUARTER};
use std::fmt;

const SEPARATOR: char = ':';

/// Every `bars` bars the last `beats` beats stay free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breath {
    bars: u8,
    beats: u8,
}

impl fmt::Display for Breath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{SEPARATOR}{}", self.bars, self.beats)
    }
}

impl Breath {
    /// "4:2": every four bars two beats, in the meter of `rhythm` (a groove's key, else 4/4).
    /// The last bar keeps its first beat: "4:3" is `None` in 3/4 and 6/8.
    pub fn parse(text: &str, rhythm: &str) -> Option<Breath> {
        let (bars, beats) = text.split_once(SEPARATOR)?;
        let (bars, beats): (u8, u8) = (bars.parse().ok()?, beats.parse().ok()?);
        let bar = Rhythm::from_key(rhythm).map_or(BAR, |r| r.meter().bar());
        let keeps_first = (u32::from(beats) + 1) * QUARTER <= bar;
        (bars > 0 && beats > 0 && keeps_first).then_some(Breath { bars, beats })
    }

    /// The end of the file's title: another example is another exercise.
    pub(super) fn suffix(self) -> String {
        format!(", Pausen {self}")
    }

    /// Takes the tones out of the free beats and ends those that ring into them.
    pub(super) fn clear(self, tones: &mut Vec<Tone>, bar: u32) {
        let phrase = u32::from(self.bars) * bar;
        let free = u32::from(self.beats) * QUARTER;
        // Where the free beats of the phrase around `start` begin.
        let rest = |start: u32| (start / phrase + 1) * phrase - free;
        tones.retain(|t| t.start < rest(t.start));
        for tone in tones {
            tone.length = tone.length.min(rest(tone.start) - tone.start);
        }
    }
}
