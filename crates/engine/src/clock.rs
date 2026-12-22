//! The engine clock shared by input and output.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// A follower of a stepped clock looks this often whether its input was stopped.
const STOP_POLL: Duration = Duration::from_millis(5);

/// Seconds since creation; cheap to clone and read on any thread.
#[derive(Debug, Clone)]
pub struct Clock {
    time: Time,
}

#[derive(Debug, Clone)]
enum Time {
    Wall(Instant),
    /// Moves only by `advance` (tests): a busy machine changes nothing.
    Stepped(Arc<Stepped>),
}

/// ```text
/// advance(dt) ─ all followers wait ─► now += dt ─► due followers work ─ all wait again ─► back
/// ```
#[derive(Debug, Default)]
struct Stepped {
    /// Seconds as bits: read without a lock, also in the audio callback.
    now: AtomicU64,
    /// Per follower the time it waits for; `None` while it works.
    waits: Mutex<Vec<(u64, Option<f64>)>>,
    changed: Condvar,
}

impl Stepped {
    fn now_s(&self) -> f64 {
        f64::from_bits(self.now.load(Ordering::Acquire))
    }

    fn waits(&self) -> MutexGuard<'_, Vec<(u64, Option<f64>)>> {
        self.waits.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns once every follower waits for a time still to come.
    fn settle(&self) {
        let mut waits = self.waits();
        while waits
            .iter()
            .any(|(_, until)| until.is_none_or(|t| t <= self.now_s()))
        {
            waits = self
                .changed
                .wait(waits)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

impl Default for Clock {
    fn default() -> Self {
        Clock::new()
    }
}

impl Clock {
    pub fn new() -> Clock {
        Clock {
            time: Time::Wall(Instant::now()),
        }
    }

    /// A clock at 0 that moves only by `advance`.
    pub fn stepped() -> Clock {
        Clock {
            time: Time::Stepped(Arc::default()),
        }
    }

    pub fn now_s(&self) -> f64 {
        match &self.time {
            Time::Wall(origin) => origin.elapsed().as_secs_f64(),
            Time::Stepped(stepped) => stepped.now_s(),
        }
    }

    /// Moves a stepped clock on; returns when its followers (`follow`: a recording, not a MIDI
    /// file) have done what was due by then. The wall clock
    /// moves by itself: nothing happens.
    pub fn advance(&self, by_s: f64) {
        let Time::Stepped(stepped) = &self.time else {
            return;
        };
        stepped.settle();
        let now_s = stepped.now_s() + by_s;
        stepped.now.store(now_s.to_bits(), Ordering::Release);
        stepped.changed.notify_all();
        stepped.settle();
    }

    /// A thread that works by this clock; a stepped clock waits for it.
    pub(crate) fn follow(&self) -> Follower {
        let mut id = 0;
        if let Time::Stepped(stepped) = &self.time {
            let mut waits = stepped.waits();
            id = waits.iter().map(|(id, _)| id + 1).max().unwrap_or(0);
            waits.push((id, None));
        }
        Follower {
            clock: self.clone(),
            id,
        }
    }
}

/// One thread's place on the clock; dropping it frees the clock from waiting.
#[derive(Debug)]
pub(crate) struct Follower {
    clock: Clock,
    id: u64,
}

impl Follower {
    /// Sleeps until `due_s`; on a stepped clock until it got there or `stop` is set.
    pub(crate) fn wait_until(&self, due_s: f64, stop: &AtomicBool) {
        let Time::Stepped(stepped) = &self.clock.time else {
            let wait_s = due_s - self.clock.now_s();
            if wait_s > 0.0 {
                std::thread::sleep(Duration::from_secs_f64(wait_s));
            }
            return;
        };
        let mut waits = stepped.waits();
        self.set(&mut waits, Some(due_s));
        stepped.changed.notify_all();
        while stepped.now_s() < due_s && !stop.load(Ordering::Relaxed) {
            waits = stepped
                .changed
                .wait_timeout(waits, STOP_POLL)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        self.set(&mut waits, None);
    }

    fn set(&self, waits: &mut [(u64, Option<f64>)], until: Option<f64>) {
        if let Some(wait) = waits.iter_mut().find(|(id, _)| *id == self.id) {
            wait.1 = until;
        }
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        if let Time::Stepped(stepped) = &self.clock.time {
            stepped.waits().retain(|(id, _)| *id != self.id);
            stepped.changed.notify_all();
        }
    }
}

/// A stream's start settles over this much of its own time, then holds (R3).
pub(crate) const SETTLE_S: f64 = 0.5;

/// The start of a stream on the engine clock, from one more guess `elapsed_s` into the stream.
/// A late callback only makes a guess later, so the earliest wins; after `SETTLE_S` it holds.
/// Holding matters: input and output stamp with the same nominal rate, so a device clock that
/// runs fast moves both guesses alike; following it on one side only would shift the notes
/// against the beat (review #249: 20 ppm over 20 min ≈ 24 ms).
///
/// ```text
/// guesses  ·˙ ·  ˙·  ·      │ ·  ·  ·  (lower, ignored)
/// start    ─────────────────┴──────────
///          0 s           0.5 s
/// ```
pub(crate) fn settle(start_s: f64, guess_s: f64, elapsed_s: f64) -> f64 {
    if start_s.is_nan() {
        return guess_s;
    }
    if elapsed_s < SETTLE_S && guess_s < start_s {
        return guess_s;
    }
    start_s
}

/// The start of a stream on the engine clock, settled from its callbacks' guesses (`settle`).
/// A stream that stays open across modes settles again when a mode attaches (Runde 20): its
/// device clock drifts against the engine clock (20 ppm: 72 ms an hour), and a held start
/// would carry that into every later mode.
///
/// ```text
/// start   ─────────┐ held          ┌──── held
///                  └─ rebase ─ settle (SETTLE_S) ─┘
/// ```
#[derive(Debug, Clone, Copy)]
pub(crate) struct Anchor {
    start_s: f64,
    /// Stream time of the last rebase: the settling counts from there.
    base_s: f64,
}

impl Anchor {
    pub(crate) const fn new() -> Anchor {
        Anchor {
            start_s: f64::NAN,
            base_s: 0.0,
        }
    }

    /// The start after one more guess, made `elapsed_s` into the stream.
    pub(crate) fn guess(&mut self, guess_s: f64, elapsed_s: f64) -> f64 {
        self.start_s = settle(self.start_s, guess_s, elapsed_s - self.base_s);
        self.start_s
    }

    /// Settles again from the next guess on, `elapsed_s` into the stream.
    pub(crate) fn rebase(&mut self, elapsed_s: f64) {
        self.start_s = f64::NAN;
        self.base_s = elapsed_s;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All a follower had to do by the new time is done when `advance` returns, however slow
    /// its thread is; a stopped or dropped one holds nothing up.
    #[test]
    fn a_step_waits_for_its_followers() {
        let clock = Clock::stepped();
        let follower = clock.follow();
        let stop = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicU64::new(0));
        let (stopped, count) = (Arc::clone(&stop), Arc::clone(&done));
        let worker = std::thread::spawn(move || {
            for step in 0..100 {
                follower.wait_until(f64::from(step), &stopped);
                std::thread::sleep(Duration::from_millis(1));
                count.fetch_add(1, Ordering::Relaxed);
            }
        });

        clock.advance(2.5);
        assert_eq!(done.load(Ordering::Relaxed), 3, "due at 0, 1 and 2 s");
        clock.advance(1.0);
        assert_eq!(done.load(Ordering::Relaxed), 4, "due at 3 s");

        stop.store(true, Ordering::Relaxed);
        worker.join().unwrap();
        clock.advance(1.0);
        assert_eq!(clock.now_s(), 4.5);
    }

    /// After hours the device clock has drifted: a rebase takes the new start, settles it like
    /// the first, and holds it again.
    #[test]
    fn a_rebase_settles_the_start_again() {
        let mut anchor = Anchor::new();
        assert_eq!(anchor.guess(1.0, 0.0), 1.0);
        assert_eq!(anchor.guess(1.2, 0.1), 1.0, "a late guess");
        assert_eq!(anchor.guess(1.05, 3600.0), 1.0, "held");

        anchor.rebase(3600.0);
        assert_eq!(anchor.guess(1.07, 3600.0), 1.07, "the new start");
        assert_eq!(anchor.guess(1.06, 3600.2), 1.06, "settles: earliest wins");
        assert_eq!(anchor.guess(1.0, 3601.0), 1.06, "held again");
    }

    #[test]
    fn the_start_takes_the_earliest_guess_then_holds() {
        let mut start = f64::NAN;
        for (guess, elapsed) in [(10.004, 0.0), (10.001, 0.1), (10.003, 0.2), (10.0005, 0.6)] {
            start = settle(start, guess, elapsed);
        }
        assert_eq!(start, 10.001);
    }
}
