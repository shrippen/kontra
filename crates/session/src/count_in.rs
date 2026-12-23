//! The count-in before a run: its clicks and which beat is due, so the page can count along.
//!
//! ```text
//! start_s          end_s
//!   |1   2   3   4   |        beats of the bar, as musicians count
//!   ^ first click    ^ the piece begins
//! ```

use crate::practice::SHUFFLE_OFFBEAT;
use crate::transport::EARLY_START_S;
use kontra_engine::{Accent, Output, Sound};
use kontra_model::{Arrangement, Feel, TICKS_PER_QUARTER};

/// The beats before the piece, on the engine's clock. The default is none.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CountIn {
    start_s: f64,
    /// Length of a beat at the run's speed.
    beat_s: f64,
    /// Beats counted in all, e.g. 8 for two bars of 4/4.
    beats: usize,
    beats_per_bar: usize,
}

impl CountIn {
    /// `bars` bars of the piece's first signature and tempo, from `start_s` on.
    pub fn new(piece: &Arrangement, start_s: f64, speed: f64, bars: u32) -> CountIn {
        let signature = piece.bars.first().map(|b| b.signature);
        let beats_per_bar = signature.map_or(4, |s| usize::from(s.numerator.max(1)));
        let ticks = signature.map_or(TICKS_PER_QUARTER, |s| {
            s.bar_ticks() / u64::from(s.numerator.max(1))
        });
        CountIn {
            start_s,
            beat_s: piece.tempo.seconds_at(ticks) / speed,
            beats: beats_per_bar * bars as usize,
            beats_per_bar,
        }
    }

    /// When the piece begins.
    pub fn end_s(&self) -> f64 {
        self.start_s + self.beats as f64 * self.beat_s
    }

    /// Whether a note at `played_s` was plucked along with the count: too early even for a hasty
    /// first note, so it answers nothing in the piece (QA Q1-01).
    pub fn covers(&self, played_s: f64) -> bool {
        self.beats > 0 && played_s < self.end_s() - EARLY_START_S
    }

    /// Plans every click of the count-in.
    pub fn schedule<O: Output>(&self, output: &mut O, feel: Feel) {
        for i in 0..self.beats {
            let accent = if i % self.beats_per_bar.max(1) == 0 {
                Accent::Downbeat
            } else {
                Accent::Beat
            };
            let at = self.start_s + i as f64 * self.beat_s;
            output.schedule(at, Sound::Click(accent));
            if feel == Feel::Shuffle {
                output.schedule(
                    at + self.beat_s * SHUFFLE_OFFBEAT,
                    Sound::Click(Accent::Offbeat),
                );
            }
        }
    }

    /// The beat of the bar being counted at `now_s`, from 1; none once the piece runs. The moment
    /// before the first click counts as 1: the player waits for it.
    pub fn beat_at(&self, now_s: f64) -> Option<usize> {
        if self.beats == 0 || now_s >= self.end_s() {
            return None;
        }
        let beat = ((now_s - self.start_s).max(0.0) / self.beat_s) as usize;
        Some(beat % self.beats_per_bar.max(1) + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two bars of 3/4 at 120 BPM from 10 s on: 1 2 3 1 2 3, then the piece.
    #[test]
    fn counts_each_bar_from_one() {
        let count = CountIn {
            start_s: 10.0,
            beat_s: 0.5,
            beats: 6,
            beats_per_bar: 3,
        };
        let at = |s: f64| count.beat_at(s);

        assert_eq!(at(9.9), Some(1));
        assert_eq!(at(10.0), Some(1));
        assert_eq!(at(11.2), Some(3));
        assert_eq!(at(11.6), Some(1));
        assert_eq!(at(12.9), Some(3));
        assert_eq!(at(13.0), None);
        assert_eq!(CountIn::default().beat_at(0.0), None);
    }
}
