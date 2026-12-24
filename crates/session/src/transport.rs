//! The session clock: maps real time to arrangement position, with speed, pause, loops and
//! holds (Wait mode). Keeps a short history so late events (detected notes arrive 50–150 ms
//! after their onset) are placed where the position was when they happened.

use std::collections::VecDeque;

const HISTORY: usize = 64;
const MIN_SPEED: f64 = 0.1;
const MAX_SPEED: f64 = 2.0;
/// How long before a start a played note still belongs to it.
pub(crate) const EARLY_START_S: f64 = 0.25;

/// Section to repeat, in arrangement seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoopRange {
    pub start_s: f64,
    pub end_s: f64,
}

/// From `real_s` on, position runs from `position_s` at `rate` (0 = stopped) in loop pass `pass`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Segment {
    real_s: f64,
    position_s: f64,
    rate: f64,
    pass: u32,
}

#[derive(Debug, Clone)]
pub struct Transport {
    speed: f64,
    /// The speed it last ran at.
    ran_speed: Option<f64>,
    /// The current pass did not begin at the loop's start; the loop as it is was played whole.
    pass_cut: bool,
    looped: bool,
    running: bool,
    looping: Option<LoopRange>,
    end_s: f64,
    segments: VecDeque<Segment>,
}

impl Transport {
    /// Stopped transport at position 0 for an arrangement of `end_s` seconds.
    pub fn new(end_s: f64) -> Transport {
        let mut segments = VecDeque::with_capacity(HISTORY);
        segments.push_back(Segment {
            real_s: f64::NEG_INFINITY,
            position_s: 0.0,
            rate: 0.0,
            pass: 0,
        });
        Transport {
            speed: 1.0,
            ran_speed: None,
            pass_cut: false,
            looped: false,
            running: false,
            looping: None,
            end_s,
            segments,
        }
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// The speed it last ran at; none before the first start. A speed set in a pause was not
    /// played.
    pub(crate) fn ran_speed(&self) -> Option<f64> {
        self.ran_speed
    }

    /// True once a whole pass of the loop as it is now has been played; a pass begun in its
    /// middle is none, and another loop starts over.
    pub fn has_looped(&self) -> bool {
        self.looped
    }

    /// Notes the pass as cut if `position_s` lies past the loop's start.
    fn mark_cut(&mut self, position_s: f64) {
        self.pass_cut = self.looping.is_some_and(|l| position_s > l.start_s);
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn loop_range(&self) -> Option<LoopRange> {
        self.looping
    }

    pub fn end_s(&self) -> f64 {
        self.end_s
    }

    /// Current segment's pass number (loop iteration).
    pub fn pass(&self) -> u32 {
        self.last().pass
    }

    pub fn play(&mut self, real_s: f64) {
        self.running = true;
        self.ran_speed = Some(self.speed);
        let (position, pass) = self.position_at(real_s);
        self.push(Segment {
            real_s,
            position_s: position,
            rate: self.speed,
            pass,
        });
    }

    pub fn pause(&mut self, real_s: f64) {
        self.running = false;
        // Before a planned start (the count-in still runs) the piece stands where it would begin.
        let last = *self.last();
        let (position, pass) = if last.real_s > real_s {
            (last.position_s, last.pass)
        } else {
            self.position_at(real_s)
        };
        self.push(Segment {
            real_s,
            position_s: position,
            rate: 0.0,
            pass,
        });
    }

    /// Jumps to `position_s` (keeps running state).
    pub fn seek(&mut self, real_s: f64, position_s: f64) {
        let rate = if self.running { self.speed } else { 0.0 };
        let pass = self.pass();
        self.mark_cut(position_s);
        self.push(Segment {
            real_s,
            position_s: position_s.clamp(0.0, self.end_s),
            rate,
            pass,
        });
    }

    /// Changes speed (0.1–2.0) from `real_s` on.
    pub fn set_speed(&mut self, real_s: f64, speed: f64) {
        self.speed = speed.clamp(MIN_SPEED, MAX_SPEED);
        if self.running {
            self.play(real_s);
        }
    }

    /// Sets or clears the loop; a position outside the new loop jumps to its start.
    pub fn set_loop(&mut self, real_s: f64, range: Option<LoopRange>) {
        let range = range.filter(|r| r.end_s > r.start_s);
        let changed = range != self.looping;
        self.looping = range;
        self.looped &= !changed;
        let Some(range) = self.looping else {
            return;
        };
        let (position, _) = self.position_at(real_s);
        if position < range.start_s || position >= range.end_s {
            self.seek(real_s, range.start_s);
        } else if changed {
            self.mark_cut(position);
        }
    }

    /// Position and pass at real time `real_s` (also in the past, within the history).
    pub fn position_at(&self, real_s: f64) -> (f64, u32) {
        // Shortly before a start the position runs backwards from it, so a note played a little
        // early before the first beat is scored as early, not clamped to the start.
        let next = self
            .segments
            .iter()
            .find(|s| s.real_s > real_s && s.rate > 0.0);
        if let Some(next) = next {
            let previous = self.segments.iter().rev().find(|s| s.real_s <= real_s);
            let stopped = previous.is_none_or(|p| p.rate == 0.0);
            if stopped && next.real_s - real_s < EARLY_START_S {
                return (
                    next.position_s - (next.real_s - real_s) * next.rate,
                    next.pass,
                );
            }
        }
        let segment = self
            .segments
            .iter()
            .rev()
            .find(|s| s.real_s <= real_s)
            .unwrap_or(self.first());
        let elapsed = (real_s - segment.real_s).max(0.0);
        let position = if segment.rate == 0.0 {
            segment.position_s
        } else {
            segment.position_s + elapsed * segment.rate
        };
        // Past the last advance (the thread stalled, notes arrived first) a running loop has
        // wrapped already; map the time into the pass it falls in (QA P2, F3).
        let last = std::ptr::eq(segment, self.last());
        if let Some(l) = self.looping.filter(|_| last && segment.rate > 0.0) {
            if segment.position_s < l.end_s && position >= l.end_s {
                let length = l.end_s - l.start_s;
                let wraps = ((position - l.end_s) / length).floor() + 1.0;
                let wrapped = position - wraps * length;
                return (wrapped, segment.pass + wraps as u32);
            }
        }
        (position.min(self.end_s), segment.pass)
    }

    /// Moves the clock to `real_s`: wraps loops, stops at the end, and holds at `hold_s` if given
    /// (Wait mode). Returns the number of loop passes completed.
    pub fn advance(&mut self, real_s: f64, hold_s: Option<f64>) -> u32 {
        let mut wrapped = 0;
        loop {
            let last = *self.last();
            if last.rate == 0.0 {
                return wrapped;
            }
            let limit = self.looping.map_or(self.end_s, |l| l.end_s);
            let hold = hold_s.filter(|h| *h >= last.position_s && *h < limit);
            let stop_at = hold.unwrap_or(limit);
            let reach = last.real_s + (stop_at - last.position_s) / last.rate;
            if reach > real_s {
                return wrapped;
            }
            if hold.is_some() {
                self.push(Segment {
                    real_s: reach,
                    position_s: stop_at,
                    rate: 0.0,
                    pass: last.pass,
                });
                return wrapped;
            }
            match self.looping {
                Some(range) => {
                    wrapped += 1;
                    self.looped |= !self.pass_cut;
                    self.pass_cut = false;
                    self.push(Segment {
                        real_s: reach,
                        position_s: range.start_s,
                        rate: last.rate,
                        pass: last.pass + 1,
                    });
                }
                None => {
                    self.running = false;
                    self.push(Segment {
                        real_s: reach,
                        position_s: self.end_s,
                        rate: 0.0,
                        pass: last.pass,
                    });
                    return wrapped;
                }
            }
        }
    }

    /// Releases a hold (Wait mode) at `real_s` without changing the running state.
    pub fn release(&mut self, real_s: f64) {
        if self.running {
            self.play(real_s);
        }
    }

    /// The latest segment: from real time `.0` the position runs from `.1` at rate `.2` (0 =
    /// stopped) in pass `.3`. Unlike `position_at`, this also describes a start in the future.
    pub fn anchor(&self) -> (f64, f64, f64, u32) {
        let last = self.last();
        (last.real_s, last.position_s, last.rate, last.pass)
    }

    /// True when the clock is held although the transport is running.
    pub fn is_held(&self) -> bool {
        self.running && self.last().rate == 0.0
    }

    /// Adds `segment`; what was planned from its time on (a start after the count-in) no longer
    /// holds.
    fn push(&mut self, segment: Segment) {
        while self.last().real_s >= segment.real_s && self.segments.len() > 1 {
            self.segments.pop_back();
        }
        if self.segments.len() == HISTORY {
            self.segments.pop_front();
        }
        self.segments.push_back(segment);
    }

    fn last(&self) -> &Segment {
        // The deque is never empty: `new` pushes one segment and `push` keeps at least one.
        self.segments.back().unwrap_or(&FALLBACK)
    }

    fn first(&self) -> &Segment {
        self.segments.front().unwrap_or(&FALLBACK)
    }
}

const FALLBACK: Segment = Segment {
    real_s: f64::NEG_INFINITY,
    position_s: 0.0,
    rate: 0.0,
    pass: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_speed() {
        let mut t = Transport::new(10.0);
        t.set_speed(0.0, 0.5);
        t.play(1.0);
        assert_eq!(t.position_at(3.0).0, 1.0);
    }

    #[test]
    fn loop_wraps_and_remembers_past() {
        let mut t = Transport::new(10.0);
        t.set_loop(
            0.0,
            Some(LoopRange {
                start_s: 2.0,
                end_s: 4.0,
            }),
        );
        t.play(0.0);
        assert_eq!(t.advance(5.0, None), 2);
        let (pos, pass) = t.position_at(5.0);
        assert!((pos - 3.0).abs() < 1e-9);
        assert_eq!(pass, 2);
        // A late event from real time 1.5 belongs to pass 0 at position 3.5.
        assert_eq!(t.position_at(1.5), (3.5, 0));
    }

    /// Review #394: a loop, place or speed set before a planned start replaces that start. A note
    /// played a little early was placed before the old one.
    #[test]
    fn a_change_replaces_the_planned_start() {
        let early = |change: fn(&mut Transport)| {
            let mut t = Transport::new(10.0);
            t.play(2.0);
            change(&mut t);
            t.position_at(1.9).0
        };
        let range = |t: &mut Transport| {
            let start_s = 4.0;
            let end_s = 6.0;
            t.set_loop(2.0, Some(LoopRange { start_s, end_s }));
        };

        assert!((early(|_| ()) + 0.1).abs() < 1e-9);
        assert!((early(range) - 3.9).abs() < 1e-9);
        assert!((early(|t| t.seek(2.0, 5.0)) - 4.9).abs() < 1e-9);
        assert!((early(|t| t.set_speed(2.0, 0.5)) + 0.05).abs() < 1e-9);
        assert_eq!(early(|t| t.pause(1.0)), 0.0);
    }

    #[test]
    fn holds_and_releases() {
        let mut t = Transport::new(10.0);
        t.play(0.0);
        t.advance(5.0, Some(2.0));
        assert!(t.is_held());
        assert_eq!(t.position_at(5.0).0, 2.0);
        t.release(6.0);
        assert_eq!(t.position_at(7.0).0, 3.0);
    }

    #[test]
    fn slightly_before_start_is_negative() {
        let mut t = Transport::new(10.0);
        t.play(2.0);
        assert!((t.position_at(1.9).0 + 0.1).abs() < 1e-9);
        assert_eq!(t.position_at(1.0).0, 0.0);
    }

    #[test]
    fn stops_at_end() {
        let mut t = Transport::new(3.0);
        t.play(0.0);
        t.advance(10.0, None);
        assert!(!t.is_running());
        assert_eq!(t.position_at(10.0).0, 3.0);
    }
}
