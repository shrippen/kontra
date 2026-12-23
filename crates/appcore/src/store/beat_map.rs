//! The beat map of a backing track, stored per piece in the library.

use serde::{Deserialize, Serialize};

/// Where the bars of a piece fall in its backing track (LH-BIB-06): the detected beats, which
/// of them is the first downbeat, and the user's corrections.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BeatMap {
    /// Beat times in the audio, seconds.
    pub beats: Vec<f64>,
    pub bpm: f64,
    /// Index into `beats` of bar 1's downbeat.
    pub first: usize,
    /// Shift of every bar, ms (fine alignment).
    pub shift_ms: f64,
    /// Per-bar corrections, ms: bar index → shift of that bar's start.
    pub nudges: std::collections::BTreeMap<usize, f64>,
    /// Share (0–1) of kick and bass onsets on the beats rather than between them.
    pub on_beat_share: f64,
    /// The player moved every bar half a beat later: the detection sat on the offbeat.
    pub half_beat: bool,
}

impl BeatMap {
    /// Audio time of each bar start, for bars of `beats_per_bar` beats; as far as beats reach.
    pub fn bar_times(&self, beats_per_bar: &[u32]) -> Vec<f64> {
        let mut out = Vec::new();
        let mut beat = self.first;
        for (bar, n) in beats_per_bar.iter().enumerate() {
            let Some(t) = self.beats.get(beat) else {
                break;
            };
            let t = if self.half_beat {
                t + 0.5 * self.interval_s(beat)
            } else {
                *t
            };
            let nudge = self.nudges.get(&bar).copied().unwrap_or(0.0);
            out.push(t + (self.shift_ms + nudge) / 1000.0);
            beat += (*n).max(1) as usize;
        }
        out
    }

    /// Seconds from beat `index` to the next one (the last: from the one before).
    fn interval_s(&self, index: usize) -> f64 {
        let next = self.beats.get(index + 1).zip(self.beats.get(index));
        let before = index
            .checked_sub(1)
            .and_then(|i| self.beats.get(index).zip(self.beats.get(i)));
        next.or(before).map_or(0.0, |(a, b)| a - b)
    }
}
