//! What a summary may say about the timing (LH-BEW-09).

use crate::summary::{Summary, OBSERVE_MIN_HITS};

impl Summary {
    /// The mean offset, unless too few hits bear it (5 hits tell no tendency).
    pub fn told_mean_ms(&self) -> Option<f64> {
        self.mean_offset_ms.filter(|_| !self.few_hits())
    }

    /// The spread, unless too few hits bear it (5 hits tell no steadiness).
    pub fn told_spread_ms(&self) -> Option<f64> {
        self.spread_ms.filter(|_| !self.few_hits())
    }

    /// Some hits, but not enough; without any there is no figure to withhold.
    fn few_hits(&self) -> bool {
        (1..OBSERVE_MIN_HITS).contains(&self.hits)
    }
}
