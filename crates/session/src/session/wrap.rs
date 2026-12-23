//! Notes around the place where a loop begins again: which pass they belong to, and the lead
//! before the loop, where the player gets in unjudged (LH-BEW-03).

use super::{Session, MS_PER_S};
use crate::expected::ExpectedNote;
use kontra_model::DetectedNote;

/// The lead's first note may lie this much before the computed beat.
const ROUNDING_S: f64 = 1e-6;

impl Session {
    /// The position and pass `note` belongs to, heard at `position` in `pass`.
    pub(super) fn across_wrap(&self, note: &DetectedNote, position: f64, pass: u32) -> (f64, u32) {
        let Some(looped) = self.transport.loop_range() else {
            return (position, pass);
        };
        let range = self.range();
        let window = self.window_s();
        let (from_s, end_s) = (looped.from_s(), looped.end_s);

        // Just before a loop wraps, a note with nothing to match in this pass is the next pass's
        // first note played early (QA P2: it was "extra" plus a "missed" first note), or the
        // lead's (review #404).
        let wrapped = from_s - (end_s - position);
        if end_s - position <= window
            && !self.matcher.has_candidate(pass, position, window, range)
            && (self.matcher.has_candidate(pass + 1, wrapped, window, range)
                || self.starts_lead(position, wrapped))
        {
            return (wrapped, pass + 1);
        }

        // The mirror case: just after the wrap, the last pass's final note played late. Both
        // lie in the window; the pitch tells them apart (PR #99 review).
        let unwrapped = end_s + (position - from_s);
        let pitch_at = |pass, position| {
            self.matcher
                .has_pitch(pass, position, window, range, note.midi)
        };
        if pass > 0
            && position - from_s <= window
            && !pitch_at(pass, position)
            && pitch_at(pass - 1, unwrapped)
        {
            return (unwrapped, pass - 1);
        }
        (position, pass)
    }

    /// True for a note in the loop's lead that is not the first note played early: it is no
    /// mistake and counts nowhere.
    pub(super) fn in_lead(&self, pass: u32, position: f64) -> bool {
        let leads = self.transport.loop_range().is_some_and(|l| l.lead_s > 0.0);
        let range = self.range();
        leads
            && position < range.0
            && !self
                .matcher
                .has_candidate(pass, position, self.window_s(), range)
    }

    /// True for a note just before the wrap that belongs to the lead, `wrapped` there: the tab
    /// has a note there too, or none is near where it was heard. (Near a judged note it may be
    /// a better detection of that one, `take_over`.)
    fn starts_lead(&self, position: f64, wrapped: f64) -> bool {
        let Some(looped) = self.transport.loop_range().filter(|l| l.lead_s > 0.0) else {
            return false;
        };
        let window = self.window_s();
        let near = |at: f64, from_s: f64, to_s: f64| {
            let of_part = |e: &&ExpectedNote| e.position_s >= from_s && e.position_s < to_s;
            let mut part = self.matcher.expected().iter().filter(of_part);
            part.any(|e| (e.position_s - at).abs() <= window)
        };
        near(wrapped, looped.from_s() - ROUNDING_S, looped.start_s)
            || !near(position, looped.start_s, looped.end_s)
    }

    fn window_s(&self) -> f64 {
        self.settings.strictness.window_ms() / MS_PER_S * self.transport.speed()
    }
}
