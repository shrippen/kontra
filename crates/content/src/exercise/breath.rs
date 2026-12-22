//! Air between phrases as a lesson asks for it (LH-BEW-13): the example line of an exercise
//! leaves the last beats of every phrase free, whatever its rhythm. In an open exercise these
//! rests are the rest windows.
//!
//! ```text
//! rests=4:2   | ● ● ● ● | ● ● ● ● | ● ● ● ● | ● ● – – |   every 4 bars the last 2 beats
//! ```

use super::{Tone, QUARTER};

const SEPARATOR: char = ':';
/// A phrase keeps at least the first beat of its last bar.
const MOST_BEATS: u8 = 3;

/// Every `bars` bars the last `beats` beats stay free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breath {
    bars: u8,
    beats: u8,
}

impl Breath {
    /// "4:2": every four bars two beats. No phrase or more than `MOST_BEATS`: `None`.
    pub fn parse(text: &str) -> Option<Breath> {
        let (bars, beats) = text.split_once(SEPARATOR)?;
        let (bars, beats) = (bars.parse().ok()?, beats.parse().ok()?);
        (bars > 0 && (1..=MOST_BEATS).contains(&beats)).then_some(Breath { bars, beats })
    }

    pub fn bars(self) -> u8 {
        self.bars
    }

    pub fn beats(self) -> u8 {
        self.beats
    }

    /// The end of the file's title: another example is another exercise.
    pub(super) fn suffix(self) -> String {
        format!(", alle {} Takte {} Schläge Pause", self.bars, self.beats)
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
