//! Loops in the app (LH-MOD): the section being practised, saved loops and the target speed.

use crate::{
    clamp_speed, Core, LoopEdge, PracticeLoop, PracticeMode, RecentEntry, SECTION_TOLERANCE_S,
};
use kontra_session::{LoopRange, SessionEvent};
use serde_json::json;

/// Who chose the loop. The workshop's own ends with the workshop; before, a play-through
/// after it kept repeating two bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopFrom {
    Player,
    Workshop,
}

impl Core {
    /// Returns true if the notes changed: leaving the workshop ends the building blocks and
    /// loops the bars chosen before them (`stop_chain`), and drops a loop of its own.
    pub fn set_mode(&mut self, mode: PracticeMode) -> bool {
        let leaves = mode != PracticeMode::Workshop;
        if mode != self.settings.mode {
            self.keep_passes();
        }
        let mut changed = leaves && self.stop_chain();
        if leaves && self.loop_from == LoopFrom::Workshop {
            changed |= self.drop_loop();
        }
        let own = self.loaded_path().is_some_and(|p| !self.is_bundled(p));
        self.reconfigure(|s| {
            s.mode = mode;
            if own {
                s.piece_mode = Some(mode);
            }
        });
        changed
    }

    /// The workshop always works on bars (QA 14.10.): without chosen ones it takes those last
    /// chosen for the piece, else two from `position_s` on, from the start again after the end.
    /// Returns true if the notes changed, as `set_loop`.
    pub fn start_workshop_loop(&mut self, position_s: f64) -> bool {
        if self.settings.mode != PracticeMode::Workshop || self.looping.is_some() {
            return false;
        }
        let Some(a) = self.arrangement() else {
            return false;
        };
        let ended = position_s >= a.duration_s() - SECTION_TOLERANCE_S;
        let position_s = if ended { 0.0 } else { position_s.max(0.0) };
        let Some(bar) = a.bar_at(a.tempo.tick_at(position_s)) else {
            return false;
        };
        let last = a.bars.len() - 1;
        let kept = self.last_loop().filter(|&(_, to)| to <= last);
        let (from, to) = kept.unwrap_or((bar, (bar + 1).min(last)));
        let changed = self.take_loop(from, to);
        self.loop_from = LoopFrom::Workshop;
        if ended || kept.is_some() {
            self.show_loop_start();
        }
        changed
    }

    /// A verdict on a pass the loop has left behind. A probe shows its one pass afterwards.
    pub(crate) fn is_past_pass(&self, event: &SessionEvent) -> bool {
        let pass = match event {
            SessionEvent::Result(r) => r.pass,
            SessionEvent::Technique(t) => t.pass,
            _ => return false,
        };
        let live = self.live.as_ref().filter(|_| self.probe.is_none());
        live.is_some_and(|l| pass < l.practice().session().transport().pass())
    }

    /// The beat the count-in counts now, from 1; none once the piece runs.
    pub fn count_in_beat(&self) -> Option<usize> {
        self.live.as_ref()?.practice().count_in_beat()
    }

    /// Returns true if the notes changed: the section has another note density (LH-MOD-06).
    pub fn set_loop(&mut self, from: usize, to: usize) -> bool {
        let changed = self.take_loop(from, to);
        self.keep_last_loop();
        self.show_loop_start();
        changed
    }

    fn take_loop(&mut self, from: usize, to: usize) -> bool {
        // Bars chosen by hand end the building blocks.
        self.chain = None;
        self.loop_from = LoopFrom::Player;
        self.loop_to(from, to)
    }

    pub(crate) fn loop_to(&mut self, from: usize, to: usize) -> bool {
        if self.looping != Some((from.min(to), from.max(to))) {
            self.keep_passes();
        }
        self.looping = Some((from.min(to), from.max(to)));
        let range = self.loop_range();
        if let Some(live) = self.live.as_mut() {
            live.practice_mut().set_loop(range);
        }
        let changed = self.rethin();
        // Without a run the view stands where playing will start.
        if self.live.is_none() {
            self.finished_at_s = self.loop_range().map(|r| r.start_s);
        }
        changed
    }

    /// Sets one end of the loop to the bar at `position_s` (keys `[` and `]`, LH-MOD-07); the
    /// other end stays where it is unless it would cross, e.g. loop 3–6, `]` in bar 2 → 2–2.
    /// Returns true if the notes changed, as `set_loop`.
    pub fn set_loop_edge(&mut self, edge: LoopEdge, position_s: f64) -> bool {
        let Some(a) = self.arrangement() else {
            return false;
        };
        let Some(bar) = a.bar_at(a.tempo.tick_at(position_s.max(0.0))) else {
            return false;
        };
        let (from, to) = match (edge, self.looping) {
            (LoopEdge::Start, Some((_, to))) if to >= bar => (bar, to),
            (LoopEdge::End, Some((from, _))) if from <= bar => (from, bar),
            _ => (bar, bar),
        };
        // The position stays: the other end is set from it next.
        let changed = self.take_loop(from, to);
        self.keep_last_loop();
        changed
    }

    /// Before the loop or the mode changes: a run with a whole pass of the loop is saved with
    /// the old ones, else it would count as broken off. What follows is counted afresh.
    fn keep_passes(&mut self) {
        let looped = self.live.as_ref().is_some_and(|l| {
            let session = l.practice().session();
            session.transport().has_looped()
        });
        if !looped || self.probe.is_some() || self.run_started.is_none() {
            return;
        }
        self.record_run();
        self.run_started = Some(std::time::Instant::now());
        if let Some(live) = self.live.as_mut() {
            live.practice_mut().forget_counted();
        }
    }

    /// While a run is paused, the view stands at the loop's first bar (without a run `loop_to`
    /// sees to it).
    fn show_loop_start(&mut self) {
        let Some(start_s) = self.loop_range().map(|r| r.start_s) else {
            return;
        };
        let paused = self.live.as_mut().filter(|l| !l.practice().is_playing());
        if let Some(live) = paused {
            live.practice_mut().seek(start_s);
        }
    }

    fn keep_last_loop(&mut self) {
        let last = self.looping.map(|(from, to)| PracticeLoop { from, to });
        let Some(entry) = self.loaded_entry_mut() else {
            return;
        };
        if entry.last_loop == last {
            return;
        }
        entry.last_loop = last;
        self.save_library();
    }

    fn last_loop(&self) -> Option<(usize, usize)> {
        let entry = self.library.entry(self.loaded_path()?)?;
        entry.last_loop.map(|l| (l.from, l.to))
    }

    /// Back to the start: the loop's first bar if a loop is set, else the piece's (LH-MOD-07).
    /// Ends the run; returns the position the next `play` starts from.
    pub fn rewind(&mut self) -> f64 {
        self.stop_live();
        self.loop_range().map_or(0.0, |r| r.start_s)
    }

    /// The player switches the loop off: its bars are forgotten. Returns true if the notes
    /// changed, as `set_loop`.
    pub fn clear_loop(&mut self) -> bool {
        let changed = self.drop_loop();
        self.keep_last_loop();
        changed
    }

    /// Ends the loop and keeps the piece's last chosen bars (the workshop's own end).
    pub(crate) fn drop_loop(&mut self) -> bool {
        if self.looping.is_some() {
            self.keep_passes();
        }
        self.looping = None;
        self.loop_from = LoopFrom::Player;
        self.chain = None;
        if let Some(live) = self.live.as_mut() {
            live.practice_mut().set_loop(None);
        } else {
            self.finished_at_s = None;
        }
        self.rethin()
    }

    /// Keeps the current loop with the piece (LH-BIB-07: a package hands it on); a loop kept
    /// already is not kept twice. Returns true if one was added.
    pub fn save_loop(&mut self) -> bool {
        let Some((from, to)) = self.looping else {
            return false;
        };
        // Kept is chosen: it stays when the workshop ends.
        self.loop_from = LoopFrom::Player;
        let Some(entry) = self.loaded_entry_mut() else {
            return false;
        };
        let practice = PracticeLoop { from, to };
        if entry.loops.contains(&practice) {
            return false;
        }
        entry.loops.push(practice);
        self.save_library();
        true
    }

    /// Drops the kept loop at `index` (as `saved_loops` lists them).
    pub fn remove_loop(&mut self, index: usize) {
        let Some(entry) = self.loaded_entry_mut() else {
            return;
        };
        if index >= entry.loops.len() {
            return;
        }
        entry.loops.remove(index);
        self.save_library();
    }

    /// Loops kept with the loaded piece, as bar indices `(from, to)`.
    pub fn saved_loops(&self) -> Vec<(usize, usize)> {
        self.loaded_path()
            .and_then(|p| self.library.entry(p))
            .map_or_else(Vec::new, |e| {
                e.loops.iter().map(|l| (l.from, l.to)).collect()
            })
    }

    /// Kept loops for the UI: `[{"from", "to"}]`, bar indices from 0.
    pub fn saved_loops_json(&self) -> String {
        let loops: Vec<_> = self
            .saved_loops()
            .into_iter()
            .map(|(from, to)| json!({ "from": from, "to": to }))
            .collect();
        serde_json::Value::from(loops).to_string()
    }

    /// The workshop's target speed for the loaded piece (1.0 = as written).
    pub fn target_speed(&self) -> f64 {
        self.loaded_path()
            .and_then(|p| self.library.entry(p))
            .and_then(|e| e.target_speed)
            .unwrap_or(1.0)
    }

    /// Sets the target speed of the loaded piece, in the workshop's 5 % steps.
    pub fn set_target_speed(&mut self, speed: f64) {
        let Some(entry) = self.loaded_entry_mut() else {
            return;
        };
        entry.target_speed = Some(clamp_speed(speed));
        self.save_library();
    }

    fn loaded_entry_mut(&mut self) -> Option<&mut RecentEntry> {
        let path = self.loaded_path()?.to_path_buf();
        self.library.entry_mut(&path)
    }

    /// Indices of the bars from `start_s` to `end_s` (a saved section), if bars begin and end
    /// there.
    pub fn bars_at(&self, start_s: f64, end_s: f64) -> Option<(usize, usize)> {
        let a = self.arrangement()?;
        let at = |s: f64, t: u64| (a.tempo.seconds_at(t) - s).abs() < SECTION_TOLERANCE_S;
        let from = a.bars.iter().position(|b| at(start_s, b.start_ticks))?;
        let to = a.bars.iter().position(|b| at(end_s, b.end_ticks()))?;
        Some((from, to))
    }

    /// Loop range in seconds, or (-1, -1).
    pub fn loop_seconds(&self) -> (f64, f64) {
        self.loop_range()
            .map_or((-1.0, -1.0), |r| (r.start_s, r.end_s))
    }

    pub(crate) fn loop_range(&self) -> Option<LoopRange> {
        let (from, to) = self.looping?;
        let a = self.arrangement()?;
        let first = a.bars.get(from)?;
        let last = a.bars.get(to)?;
        Some(LoopRange {
            start_s: a.tempo.seconds_at(first.start_ticks),
            end_s: a.tempo.seconds_at(last.end_ticks()),
        })
    }
}
