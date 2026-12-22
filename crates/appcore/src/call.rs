//! Call and response in the app (LH-LRN-19): a switch on the practice page turns a piece with
//! chords into calls and answers (`kontra_session::call_and_response`). The tab stays hidden,
//! the player answers by ear; a call shows its tab after `REVEAL_AFTER` failed tries at it.
//!
//! ```text
//! pass   call 1   call 2
//! 1      90 %     60 % ✗    both hidden ("listen and answer")
//! 2      95 %     70 % ✗    call 2 shows, call 1 stays hidden
//! ```

use crate::{Core, UiEvent};
use kontra_model::Arrangement;
use kontra_session::{answer_rates, call_and_response, Density};
use std::path::PathBuf;

/// Failed tries at a call before its tab shows.
const REVEAL_AFTER: u32 = 2;
/// A try with fewer hits among the answer's notes failed.
const TRY_SITS: f64 = 0.8;

/// Whether call and response is on, and the failed tries per call of the piece they were
/// counted for.
#[derive(Debug, Default)]
pub(crate) struct CallState {
    on: bool,
    failed: Vec<u32>,
    path: Option<PathBuf>,
}

/// The notes to play: calls and answers when on and possible, else the density's share.
pub(crate) fn shape(full: &Arrangement, density: Density, call: bool) -> Arrangement {
    call.then(|| call_and_response(full))
        .flatten()
        .unwrap_or_else(|| density.thin(full))
}

impl Core {
    /// Call and response on or off (LH-LRN-19); true if the notes changed (the run stops).
    pub fn set_call(&mut self, on: bool) -> bool {
        self.call = CallState {
            on,
            failed: Vec::new(),
            path: self.loaded_path().map(PathBuf::from),
        };
        self.rethin()
    }

    /// Whether call and response is switched on (the piece may have no chords for it).
    pub(crate) fn call_wanted(&self) -> bool {
        self.call.on
    }

    /// Whether the loaded piece plays as call and response.
    pub fn call_on(&self) -> bool {
        self.call.on && self.arrangement().is_some_and(|a| !a.calls.is_empty())
    }

    /// Where the tab is hidden, each call with its answer: `[[from, to], …]` in seconds of the
    /// arrangement, the end exclusive.
    pub fn call_hidden_json(&self) -> String {
        let Some(a) = self.arrangement() else {
            return "[]".to_string();
        };
        let ends = |call: usize| a.calls.get(call + 1).map_or(a.end_ticks(), |c| c.0);
        let spans: Vec<[f64; 2]> = self
            .hidden_calls()
            .into_iter()
            .map(|call| [a.calls[call].0, ends(call)].map(|tick| a.tempo.seconds_at(tick)))
            .collect();
        serde_json::json!(spans).to_string()
    }

    /// The calls with fewer than `REVEAL_AFTER` failed tries, while call and response is on.
    fn hidden_calls(&self) -> Vec<usize> {
        let calls = self.arrangement().map_or(0, |a| a.calls.len());
        if !self.call.on {
            return Vec::new();
        }
        (0..calls)
            .filter(|call| self.call_failures(*call) < REVEAL_AFTER)
            .collect()
    }

    /// A finished pass or run among `events` is a try at every call answered in it (LH-LRN-19).
    pub(crate) fn note_tries(&mut self, events: &[UiEvent]) {
        let pass = events.iter().find_map(|e| match e {
            UiEvent::PassComplete { pass, .. } => Some(*pass),
            _ => None,
        });
        let finished = events.iter().any(|e| matches!(e, UiEvent::Finished { .. }));
        if !self.call_on() || (pass.is_none() && !finished) {
            return;
        }
        let Some(live) = self.live.as_ref() else {
            return;
        };
        let session = live.practice().session();
        // A run that ended names no pass: its last one, not the first when a loop was released.
        let last = || session.results().iter().map(|r| r.pass).max();
        let Some(pass) = pass.or_else(last) else {
            return;
        };
        let rates = answer_rates(session, pass);
        self.count_tries(&rates);
    }

    /// Counts a try per call by the hit rate of its answer: below `TRY_SITS` it failed; `None`
    /// was not played.
    pub(crate) fn count_tries(&mut self, rates: &[Option<f64>]) {
        let failed = rates
            .iter()
            .enumerate()
            .map(|(call, rate)| {
                let failed = rate.is_some_and(|r| r < TRY_SITS);
                self.call_failures(call) + u32::from(failed)
            })
            .collect::<Vec<_>>();
        if failed.is_empty() {
            return;
        }
        self.call.path = self.loaded_path().map(PathBuf::from);
        self.call.failed = failed;
    }

    /// Failed tries at `call` of the loaded piece; another piece starts at none.
    fn call_failures(&self, call: usize) -> u32 {
        if self.call.path.as_deref() != self.loaded_path() {
            return 0;
        }
        self.call.failed.get(call).copied().unwrap_or(0)
    }
}
