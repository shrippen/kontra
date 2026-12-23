//! Notes around the place where a loop begins again: which pass they belong to, and the lead
//! before the loop, where the player gets in unjudged (LH-BEW-03).

use super::{Session, MS_PER_S};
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

    /// True for a note in the loop's lead: it is no mistake and counts nowhere. Near the loop's
    /// first note it is that one played early, or a better detection of it (`take_over`).
    pub(super) fn in_lead(&self, position: f64) -> bool {
        let Some(looped) = self.transport.loop_range().filter(|l| l.lead_s > 0.0) else {
            return false;
        };
        position < looped.start_s && !self.near_note(position, looped.start_s, looped.end_s)
    }

    /// True for a note just before the wrap that belongs to the lead, `wrapped` there: the tab
    /// has a note there too, or none is near where it was heard. (Near a judged note it may be
    /// a better detection of that one, `take_over`.)
    fn starts_lead(&self, position: f64, wrapped: f64) -> bool {
        let Some(looped) = self.transport.loop_range().filter(|l| l.lead_s > 0.0) else {
            return false;
        };
        self.near_note(wrapped, looped.from_s() - ROUNDING_S, looped.start_s)
            || !self.near_note(position, looped.start_s, looped.end_s)
    }

    /// Whether a note of the tab from `from_s` to `to_s` lies in the window around `at_s`, scored
    /// or not.
    fn near_note(&self, at_s: f64, from_s: f64, to_s: f64) -> bool {
        let window = self.window_s();
        self.matcher.expected().iter().any(|e| {
            e.position_s >= from_s && e.position_s < to_s && (e.position_s - at_s).abs() <= window
        })
    }

    fn window_s(&self) -> f64 {
        self.settings.strictness.window_ms() / MS_PER_S * self.transport.speed()
    }
}
