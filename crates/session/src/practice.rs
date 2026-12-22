//! Live practice: connects the engine (input events, output) with a `Session` and keeps the
//! metronome, count-in, reference tones and backing track in step with the transport.
//!
//! ```text
//! engine events ──► Practice::handle ──► Session::on_note
//! Practice::tick (every ~10 ms) ──► Session::update ──► schedule clicks/tones ahead ──► Output
//!                                                   └─► restart backing on play/seek/speed/loop
//! ```

use crate::band::{Band, ReactingBand};
use crate::expected::ExpectedNote;
use crate::plugin_host::PluginError;
use crate::session::{Mode, Session, SessionEvent};
use crate::settings::ScoreSettings;
use crate::transport::LoopRange;
use crate::BackingTrack;
use crate::Gains;
use kontra_engine::{Accent, BackingAudio, Clock, Event, Output, Resolution, Sound};
use kontra_model::{Arrangement, ExpectedStrike, ExpectedTone, Feel, TICKS_PER_QUARTER};
use reacting::Reaction;
use std::collections::{HashMap, HashSet};

mod reacting;

/// How far ahead sounds are scheduled.
const LOOKAHEAD_S: f64 = 0.25;
/// Delay between a user action and the first sound, so scheduling is never late.
const START_LEAD_S: f64 = 0.08;
const MS_PER_S: f64 = 1000.0;
/// A shuffle's off-beat: the third triplet, two thirds into the beat.
const SHUFFLE_OFFBEAT: f64 = 2.0 / 3.0;

/// What the practice tells the input about the strikes the tab expects (R2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Told {
    Strike(ExpectedStrike),
    /// The plan changed: the strikes told so far no longer hold.
    Forget,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PracticeOptions {
    pub metronome: bool,
    pub count_in_bars: u32,
    /// Play each expected note as a synthetic bass tone (LH-WIE-03).
    pub reference_tones: bool,
    /// Where arrangement time 0 lies in the backing file, in seconds.
    pub backing_offset_s: f64,
    /// Backing track pitch in semitones (LH-WIE-02); the notes are transposed by `content`.
    pub transpose_semitones: i32,
    /// Generated drums answer the bass in free play (LH-WIE-05).
    pub band: Band,
}

impl Default for PracticeOptions {
    fn default() -> Self {
        PracticeOptions {
            metronome: true,
            count_in_bars: 1,
            reference_tones: false,
            backing_offset_s: 0.0,
            transpose_semitones: 0,
            band: Band::AsWritten,
        }
    }
}

/// What the UI hears from a running practice.
#[derive(Debug, Clone, PartialEq)]
pub enum PracticeEvent {
    Session(SessionEvent),
    Level {
        peak_db: f32,
        rms_db: f32,
        clipped: bool,
    },
    Tuner {
        note: String,
        cents: f64,
    },
    /// A device failed: which side, the system's message.
    Error(kontra_model::Direction, String),
    /// The device stopped delivering (LH-EIN-15); judging pauses.
    InputStalled,
    /// The device delivers again.
    InputResumed,
    InputEnded,
    /// Ear training: a note played as an answer, fractional MIDI.
    Heard {
        midi: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Beat {
    position_s: f64,
    accent: Accent,
}

pub struct Practice<O: Output> {
    clock: Clock,
    output: O,
    session: Session,
    options: PracticeOptions,
    beats: Vec<Beat>,
    scheduled: HashSet<(u32, u64)>,
    backing: Option<BackingTrack>,
    /// Stretched backing per speed (key: speed in permille); also keeps every Arc alive.
    stretched: HashMap<u32, BackingAudio>,
    last_pass: u32,
    was_held: bool,
    /// Engine time the last count-in ends; its clicks are kept when plans change.
    count_in_end_s: f64,
    /// For the input, until `Live` takes it (`take_told`).
    told: Vec<Told>,
    /// Hears the bass for the drums (LH-WIE-05).
    band: ReactingBand,
}

impl<O: Output> std::fmt::Debug for Practice<O> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Practice")
            .field("mode", &self.session.mode())
            .field("options", &self.options)
            .finish()
    }
}

impl<O: Output> Practice<O> {
    pub fn new(
        arrangement: Arrangement,
        mode: Mode,
        settings: ScoreSettings,
        options: PracticeOptions,
        output: O,
        clock: Clock,
    ) -> Self {
        let beats = beats_of(&arrangement);
        Practice {
            clock,
            output,
            session: Session::new(arrangement, mode, settings),
            options,
            beats,
            scheduled: HashSet::new(),
            backing: None,
            stretched: HashMap::new(),
            last_pass: 0,
            was_held: false,
            count_in_end_s: 0.0,
            told: Vec::new(),
            band: ReactingBand::default(),
        }
    }

    /// What to tell the input since the last call: strikes due soon on its clock, and when the
    /// plan changed.
    pub(crate) fn take_told(&mut self) -> Vec<Told> {
        std::mem::take(&mut self.told)
    }

    /// Forgets everything planned: sounds and expected strikes are scheduled anew.
    fn unplan(&mut self) {
        self.band.replan();
        self.scheduled.clear();
        self.told.clear();
        self.told.push(Told::Forget);
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn output(&self) -> &O {
        &self.output
    }

    /// Changes the plugins of the output's effect chain made themselves since the last call.
    pub fn take_param_changes(&mut self) -> Vec<(u32, u32, f64)> {
        self.output.take_param_changes()
    }

    /// The output chain's plugins' texts for values since the last call.
    pub fn take_param_texts(&mut self) -> Vec<(u32, u32, f64, String)> {
        self.output.take_param_texts()
    }

    /// Opens the own editor of the output chain's plugin `plugin`.
    pub fn open_editor(&mut self, plugin: u32, title: &str) -> Result<(), PluginError> {
        Ok(self.output.open_editor(plugin, title)?)
    }

    /// Ends the practice; its output goes on (to the next mode).
    pub fn into_output(self) -> O {
        self.output
    }

    /// Plays on `output` from now (a reopened device): its sounds and backing planned anew,
    /// pitch shift as before; volumes are the caller's.
    pub fn replace_output(&mut self, output: O) {
        self.output = output;
        self.output
            .set_transpose(self.options.transpose_semitones as f32);
        self.reschedule();
    }

    /// Sets the backing track (Wait mode never plays it: the clock stops at every note),
    /// sounding transposed as the options say.
    pub fn set_backing(&mut self, track: Option<BackingTrack>) {
        self.backing = track;
        // The mixer shifts the pitch while it plays (round 8: no rendering ahead).
        self.output
            .set_transpose(self.options.transpose_semitones as f32);
        self.stretched.clear();
    }

    /// Sets the mixer's volumes (LH-WIE-03, LH-MOD-05); takes effect at once, also while playing.
    pub fn set_gains(&mut self, gains: Gains) {
        self.output.set_gains(gains.into());
    }

    pub fn options(&self) -> &PracticeOptions {
        &self.options
    }

    pub fn set_options(&mut self, options: PracticeOptions) {
        // In a track that moved, the softer calls (LH-LRN-19) lie elsewhere.
        let calls = !self.session.arrangement().calls.is_empty();
        if calls && options.backing_offset_s != self.options.backing_offset_s {
            self.stretched.clear();
        }
        self.options = options;
        self.reschedule();
    }

    /// Transposes while playing (LH-WIE-02): `arrangement` is the piece moved by `semitones`
    /// (notes laid out again by `content`). The run goes on; the backing shifts in the mixer
    /// and the reference tones follow from now. False when the notes differ in more than
    /// pitch: then nothing changed.
    pub fn retarget(&mut self, arrangement: Arrangement, semitones: i32) -> bool {
        if !self.session.retarget(arrangement) {
            return false;
        }
        self.options.transpose_semitones = semitones;
        self.output.set_transpose(semitones as f32);
        self.reschedule();
        true
    }

    /// Starts after the count-in.
    pub fn play(&mut self) {
        let start = self.clock.now_s() + START_LEAD_S;
        self.play_from(start);
    }

    /// Like `play`, but the count-in starts exactly at engine time `count_in_s`; lines up with a
    /// recording that started at a known time (its first sample = first count-in click).
    pub fn play_from(&mut self, count_in_s: f64) {
        let now = count_in_s;
        let speed = self.session.transport().speed();
        let beat_s = self.beat_length_s() / speed;
        let count_in = self.beats_per_bar() * self.options.count_in_bars as usize;
        let start = now + count_in as f64 * beat_s;
        self.output.clear_from(self.clock.now_s());
        self.unplan();
        for i in 0..count_in {
            let accent = if i % self.beats_per_bar().max(1) == 0 {
                Accent::Downbeat
            } else {
                Accent::Beat
            };
            let at = now + i as f64 * beat_s;
            self.output.schedule(at, Sound::Click(accent));
            if self.session.arrangement().feel == Feel::Shuffle {
                self.output
                    .schedule(at + beat_s * SHUFFLE_OFFBEAT, Sound::Click(Accent::Offbeat));
            }
        }
        self.count_in_end_s = start;
        self.session.play(start);
        self.restart_backing(start);
    }

    /// Arrangement position now (seconds at original tempo).
    pub fn position_s(&self) -> f64 {
        self.session.transport().position_at(self.clock.now_s()).0
    }

    pub fn is_playing(&self) -> bool {
        self.session.transport().is_running()
    }

    /// Jumps to `position_s` and re-plans sounds and backing.
    pub fn seek(&mut self, position_s: f64) {
        let now = self.clock.now_s() + START_LEAD_S;
        self.session.seek(now, position_s);
        self.reschedule();
    }

    pub fn pause(&mut self) {
        let now = self.clock.now_s();
        self.session.pause(now);
        self.output.clear_from(now);
        self.output.stop_backing(now);
        self.unplan();
    }

    pub fn set_speed(&mut self, speed: f64) {
        let now = self.clock.now_s() + START_LEAD_S;
        self.session.set_speed(now, speed);
        self.reschedule();
    }

    pub fn set_loop(&mut self, range: Option<LoopRange>) {
        let now = self.clock.now_s() + START_LEAD_S;
        self.session.set_loop(now, range);
        self.reschedule();
    }

    /// Feeds one engine event.
    pub fn handle(&mut self, event: Event) -> Option<PracticeEvent> {
        match event {
            Event::Note(note) => {
                self.session.on_note(&note);
                let latency_s = self.session.settings().latency_ms / MS_PER_S;
                self.band.heard(note.onset_s - latency_s);
                None
            }
            Event::Technique(revision) => {
                self.session.on_revision(&revision);
                None
            }
            Event::Pitch(revision) => {
                self.session.on_pitch_revision(&revision);
                None
            }
            Event::String(verdict) => {
                self.session.on_string(&verdict);
                None
            }
            Event::Retracted(retraction) => {
                self.session.on_retraction(&retraction);
                None
            }
            Event::DoubleStop(verdict) => {
                self.session.on_double_stop(&verdict);
                None
            }
            Event::End(end) => {
                self.session.on_end(&end);
                None
            }
            Event::Level {
                peak_db,
                rms_db,
                clipped,
            } => Some(PracticeEvent::Level {
                peak_db,
                rms_db,
                clipped,
            }),
            Event::Tuner(r) => Some(PracticeEvent::Tuner {
                note: r.pitch.to_string(),
                cents: r.cents,
            }),
            Event::Error(side, message) => Some(PracticeEvent::Error(side, message)),
            Event::Heard { at_s } => {
                self.session.on_heard(at_s);
                None
            }
            Event::Stalled { at_s } => {
                self.session.on_stalled(at_s);
                Some(PracticeEvent::InputStalled)
            }
            Event::Resumed { at_s } => {
                self.session.on_resumed(at_s);
                Some(PracticeEvent::InputResumed)
            }
            Event::Ended => {
                self.session.on_input_ended();
                Some(PracticeEvent::InputEnded)
            }
            // Asked for by the calibration only.
            Event::NoiseFloor { .. } => None,
            // The audio engine across modes waits for it before a run starts (Runde 20).
            Event::Rebased { .. } => None,
        }
    }

    /// Advances the session and schedules what is due; call every 10–20 ms.
    pub fn tick(&mut self) -> Vec<PracticeEvent> {
        let now = self.clock.now_s();
        let events = self.session.update(now);
        let transport = self.session.transport();
        let pass = transport.pass();
        let held = transport.is_held();
        // A probe stops itself after one pass: silence what was planned beyond it.
        let probe_done = matches!(self.session.mode(), Mode::Probe)
            && events.iter().any(|e| matches!(e, SessionEvent::Finished));
        if probe_done {
            self.output.clear_from(now);
            self.output.stop_backing(now);
            self.unplan();
            return events.into_iter().map(PracticeEvent::Session).collect();
        }
        let speed_changed = events
            .iter()
            .any(|e| matches!(e, SessionEvent::SpeedChanged(_)));
        if speed_changed || (self.was_held && !held) {
            self.reschedule();
        }
        if pass != self.last_pass {
            self.last_pass = pass;
            self.prune(pass);
        }
        self.was_held = held;
        self.schedule_ahead(now);
        events.into_iter().map(PracticeEvent::Session).collect()
    }

    /// Clears everything scheduled from now and plans again (speed, loop, seek changed). A
    /// count-in still running stays: the speed set before `play` is reported on the first tick
    /// after it and cleared all but the first click (owner 24.10.).
    fn reschedule(&mut self) {
        let now = self.clock.now_s();
        self.output
            .clear_from((now + START_LEAD_S).max(self.count_in_end_s));
        self.unplan();
        if self.session.transport().is_running() {
            self.restart_backing(now + START_LEAD_S);
        }
    }

    fn prune(&mut self, pass: u32) {
        self.scheduled.retain(|(p, _)| *p + 1 >= pass);
    }

    /// Schedules clicks and reference tones in the next `LOOKAHEAD_S`, across a loop wrap.
    fn schedule_ahead(&mut self, now: f64) {
        let transport = self.session.transport();
        let (anchor_real, anchor_pos, rate, pass) = transport.anchor();
        if !transport.is_running() || rate == 0.0 {
            return;
        }
        let from_real = now.max(anchor_real);
        let position = anchor_pos + (from_real - anchor_real) * rate;
        let horizon = anchor_pos + (now + LOOKAHEAD_S - anchor_real) * rate;
        if horizon <= position {
            return;
        }
        // Real time at which this pass would be at position 0.
        let origin = anchor_real - anchor_pos / rate;
        let looping = transport.loop_range();
        let (start, end) = looping.map_or((0.0, transport.end_s()), |l| (l.start_s, l.end_s));
        // A probe has one pass: nothing beyond the loop's end (it ends after the last grace).
        let probe = matches!(self.session.mode(), Mode::Probe);
        if probe && pass > 0 {
            return;
        }
        let mut windows = vec![(pass, position, horizon.min(end), origin)];
        if horizon > end && looping.is_some() && !probe {
            let wrap_real = origin + end / rate;
            windows.push((
                pass + 1,
                start,
                start + (horizon - end),
                wrap_real - start / rate,
            ));
        }
        let hold = self.hold_limit();
        for (window_pass, from, to, window_origin) in windows {
            let to = hold.map_or(to, |h| to.min(h + 1e-9));
            self.schedule_window(window_pass, from, to, window_origin, rate);
        }
    }

    /// In Wait mode nothing is scheduled beyond the note the clock will stop at.
    fn hold_limit(&self) -> Option<f64> {
        if !matches!(self.session.mode(), Mode::Wait) {
            return None;
        }
        self.session.next_expected().map(|e| e.position_s)
    }

    fn schedule_window(&mut self, pass: u32, from: f64, to: f64, origin: f64, speed: f64) {
        if self.options.metronome {
            for (i, beat) in self
                .beats
                .iter()
                .enumerate()
                .filter(|(_, b)| b.position_s >= from && b.position_s < to)
            {
                if self.scheduled.insert((pass, i as u64)) {
                    self.output
                        .schedule(origin + beat.position_s / speed, Sound::Click(beat.accent));
                }
            }
        }
        self.schedule_drums(pass, from, to, origin, speed);
        self.expect_window(pass, from, to, origin, speed);
        // Kontra plays the calls (LH-LRN-19) with or without reference tones.
        let reference = self.options.reference_tones;
        let arrangement = self.session.arrangement();
        if !reference && arrangement.calls.is_empty() {
            return;
        }
        let tones: Vec<(u64, f64, Sound)> = arrangement
            .notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.needs_attack())
            .filter(|(_, n)| reference || arrangement.in_call(n.start_ticks))
            .filter_map(|(i, n)| {
                let at = arrangement.tempo.seconds_at(n.start_ticks);
                if at < from || at >= to {
                    return None;
                }
                let duration = (arrangement.tempo.seconds_at(n.end_ticks()) - at) / speed;
                let hz = n.pitch.hz(arrangement.instrument.a4_hz) as f32;
                Some((
                    1 << 40 | i as u64,
                    at,
                    Sound::Tone {
                        hz,
                        duration_s: duration as f32,
                        velocity: 0.8,
                    },
                ))
            })
            .collect();
        for (key, at, sound) in tones {
            if self.scheduled.insert((pass, key)) {
                self.output.schedule(origin + at / speed, sound);
            }
        }
    }

    /// Tells the input the strikes due in `[from, to)` of `pass` (R2). Not in Wait mode: the
    /// clock holds there until the player strikes, whenever that is.
    fn expect_window(&mut self, pass: u32, from: f64, to: f64, origin: f64, speed: f64) {
        const EXPECT_KEYS: u64 = 3 << 40;
        if matches!(self.session.mode(), Mode::Wait) {
            return;
        }
        let window_s = self.session.settings().strictness.window_ms() / MS_PER_S;
        let due: Vec<(u64, ExpectedStrike)> = self
            .session
            .expected()
            .iter()
            .enumerate()
            .filter(|(_, e)| e.position_s >= from && e.position_s < to)
            .filter_map(|(slot, e)| {
                let onset_s = self.session.input_s(origin + e.position_s / speed);
                Some((
                    EXPECT_KEYS | slot as u64,
                    self.strike(e, onset_s, window_s)?,
                ))
            })
            .collect();
        for (key, strike) in due {
            if self.scheduled.insert((pass, key)) {
                self.told.push(Told::Strike(strike));
            }
        }
    }

    /// The strike of `note` with the strings the tab puts its tones on; none where the pitch
    /// is not judged (dead notes, harmonics, time only).
    fn strike(&self, note: &ExpectedNote, onset_s: f64, window_s: f64) -> Option<ExpectedStrike> {
        if note.ghost || note.harmonic || note.any_pitch {
            return None;
        }
        let notes = &self.session.arrangement().notes;
        let tone = |index: usize, midi: u8| ExpectedTone {
            midi,
            string: notes.get(index).and_then(|n| n.string),
        };
        let strike = ExpectedStrike::new(onset_s, window_s).with(tone(note.index, note.midi));
        Some(note.chord.iter().fold(strike, |strike, (index, midi)| {
            strike.with(tone(index, midi))
        }))
    }

    /// Drum accompaniment of the arrangement (LH-LRN-01); its volume is the mixer's drum bus.
    fn schedule_drums(&mut self, pass: u32, from: f64, to: f64, origin: f64, speed: f64) {
        const DRUM_KEYS: u64 = 2 << 40;
        let arrangement = self.session.arrangement();
        let first = arrangement
            .drums
            .partition_point(|d| arrangement.tempo.seconds_at(d.tick) < from);
        let due: Vec<(usize, f64)> = arrangement.drums[first..]
            .iter()
            .enumerate()
            .map(|(i, d)| (first + i, arrangement.tempo.seconds_at(d.tick)))
            .take_while(|(_, at)| *at < to)
            .collect();
        let now = self.clock.now_s();
        for (i, at) in due {
            let key = DRUM_KEYS | i as u64;
            if self.scheduled.contains(&(pass, key)) {
                continue;
            }
            let hit = self.session.arrangement().drums[i];
            match self.react(pass, hit, origin, speed, now) {
                Reaction::Wait => continue,
                Reaction::Drop => {}
                Reaction::Play => {
                    let velocity = crate::call::drum_velocity(self.session.arrangement(), hit.tick);
                    let sound = Sound::Drum {
                        kind: hit.kind,
                        velocity,
                    };
                    self.output.schedule(origin + at / speed, sound);
                }
            }
            self.scheduled.insert((pass, key));
        }
    }

    /// Starts the backing so that its audio lines up with the transport from `at_s` on, and
    /// queues the restart at the next loop start.
    fn restart_backing(&mut self, at_s: f64) {
        if matches!(self.session.mode(), Mode::Wait) {
            return;
        }
        let speed = self.session.transport().speed();
        let Some(audio) = self.stretched_backing(speed) else {
            return;
        };
        let sample_rate = f64::from(self.output.sample_rate());
        let (position, _) = self.session.transport().position_at(at_s);
        let frame_of = |p: f64| {
            (((p + self.options.backing_offset_s) / speed) * sample_rate).max(0.0) as usize
        };
        self.output.stop_backing(at_s);
        self.output
            .play_backing(audio.clone(), at_s, frame_of(position));
        if let Some(LoopRange { start_s, end_s }) = self.session.transport().loop_range() {
            let wrap = at_s + (end_s - position) / speed;
            if matches!(self.session.mode(), Mode::Probe) {
                self.output.stop_backing(wrap);
                return;
            }
            self.output.play_backing(audio, wrap, frame_of(start_s));
        }
    }

    fn stretched_backing(&mut self, speed: f64) -> Option<BackingAudio> {
        let key = (speed * 1000.0).round() as u32;
        if let Some(audio) = self.stretched.get(&key) {
            return Some(audio.clone());
        }
        let track = self.backing.as_ref()?;
        let calls = crate::call::spans(self.session.arrangement());
        let in_audio = |s: f64| (s + self.options.backing_offset_s) / speed;
        let calls: Vec<_> = calls.map(|(a, b)| (in_audio(a), in_audio(b))).collect();
        let audio = track.interleaved(speed, self.stretch_resolution(), &calls);
        self.stretched.insert(key, audio.clone());
        Some(audio)
    }

    /// Fine stretch window only when the lowest string is below E1 (five and six strings):
    /// the longer window resolves partials of low B at the cost of more latency.
    fn stretch_resolution(&self) -> Resolution {
        const E1: u8 = 28;
        match self.session.arrangement().instrument.tuning.lowest() {
            Some(low) if low.0 < E1 => Resolution::Fine,
            _ => Resolution::Standard,
        }
    }

    fn beats_per_bar(&self) -> usize {
        self.session
            .arrangement()
            .bars
            .first()
            .map_or(4, |b| usize::from(b.signature.numerator.max(1)))
    }

    fn beat_length_s(&self) -> f64 {
        let a = self.session.arrangement();
        let bar = a.bars.first();
        let ticks = bar.map_or(TICKS_PER_QUARTER, |b| {
            b.signature.bar_ticks() / u64::from(b.signature.numerator.max(1))
        });
        a.tempo.seconds_at(ticks)
    }
}

/// Metronome beats from the bars: one click per numerator unit, accent on the downbeat; a
/// shuffle adds a soft click on the third triplet of each beat (LH-WIE-04).
fn beats_of(arrangement: &Arrangement) -> Vec<Beat> {
    let shuffle = arrangement.feel == Feel::Shuffle;
    let mut beats = Vec::new();
    for bar in &arrangement.bars {
        let count = u64::from(bar.signature.numerator.max(1));
        let step = bar.signature.bar_ticks() / count;
        for i in 0..count {
            let tick = bar.start_ticks + i * step;
            let accent = if i == 0 {
                Accent::Downbeat
            } else {
                Accent::Beat
            };
            beats.push(Beat {
                position_s: arrangement.tempo.seconds_at(tick),
                accent,
            });
            if !shuffle {
                continue;
            }

            let offbeat = tick + (step as f64 * SHUFFLE_OFFBEAT).round() as u64;
            beats.push(Beat {
                position_s: arrangement.tempo.seconds_at(offbeat),
                accent: Accent::Offbeat,
            });
        }
    }
    beats
}

#[cfg(test)]
mod tests {
    use super::*;
    use kontra_model::{Instrument, Note, Pitch, TempoMap};

    #[derive(Debug, Default)]
    struct Recorder {
        sounds: Vec<(f64, Sound)>,
        backings: Vec<(f64, usize)>,
        cleared: Vec<f64>,
        stopped: Vec<f64>,
        gains: Option<kontra_engine::Gains>,
    }

    impl Output for Recorder {
        fn sample_rate(&self) -> u32 {
            1000
        }
        fn schedule(&mut self, at_s: f64, sound: Sound) -> bool {
            self.sounds.push((at_s, sound));
            true
        }
        fn clear_from(&mut self, from_s: f64) {
            self.cleared.push(from_s);
            self.sounds.retain(|(t, _)| *t < from_s);
        }
        fn play_backing(&mut self, _audio: BackingAudio, at_s: f64, from_frame: usize) {
            self.backings.push((at_s, from_frame));
        }
        fn stop_backing(&mut self, at_s: f64) {
            self.stopped.push(at_s);
        }
        fn set_gains(&mut self, gains: kontra_engine::Gains) {
            self.gains = Some(gains);
        }
    }

    fn arrangement() -> Arrangement {
        let mut a = Arrangement::new("Clicks", Instrument::default_bass());
        a.tempo = TempoMap::constant(120.0);
        for i in 0..16 {
            a.notes.push(Note::new(
                i * TICKS_PER_QUARTER,
                TICKS_PER_QUARTER,
                Pitch(28),
            ));
        }
        a.normalize();
        a
    }

    fn run(p: &mut Practice<Recorder>, clock: &Clock, seconds: f64) {
        let end = clock.now_s() + seconds;
        while clock.now_s() < end {
            p.tick();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn count_in_then_clicks_on_the_beat() {
        let clock = Clock::new();
        let mut p = Practice::new(
            arrangement(),
            Mode::Play,
            ScoreSettings::default(),
            PracticeOptions::default(),
            Recorder::default(),
            clock.clone(),
        );
        p.play();
        // Count-in ends after 2 s; run into the song.
        run(&mut p, &clock, 2.6);
        let times: Vec<f64> = p.output().sounds.iter().map(|(t, _)| *t).collect();
        // 4 count-in clicks 0.5 s apart, then the song's clicks continue the grid.
        assert!(times.len() >= 6, "{times:?}");
        for pair in times.windows(2) {
            assert!(((pair[1] - pair[0]) - 0.5).abs() < 1e-6, "{times:?}");
        }
    }

    // LH-WIE-04: a shuffle clicks on the first and third triplet of each beat, the count-in
    // too; the beat keeps its accent, the third triplet is the soft off-beat.
    #[test]
    fn shuffle_clicks_on_the_third_triplet() {
        let clock = Clock::new();
        let mut a = arrangement();
        a.feel = kontra_model::Feel::Shuffle;
        let mut p = Practice::new(
            a,
            Mode::Play,
            ScoreSettings::default(),
            PracticeOptions::default(),
            Recorder::default(),
            clock.clone(),
        );
        p.play();
        run(&mut p, &clock, 2.6);
        let sounds = &p.output().sounds;
        let first = sounds.first().map_or(0.0, |s| s.0);
        // 120 BPM: beats 0.5 s apart, the third triplet 1/3 s after each beat.
        let at = |t: f64, accent| {
            sounds
                .iter()
                .any(|(s, k)| (s - first - t).abs() < 1e-6 && *k == Sound::Click(accent))
        };
        assert!(at(0.0, Accent::Downbeat), "{sounds:?}");
        assert!(at(1.0 / 3.0, Accent::Offbeat), "count-in: {sounds:?}");
        assert!(at(0.5, Accent::Beat), "{sounds:?}");
        assert!(at(2.0, Accent::Downbeat), "song: {sounds:?}");
        assert!(at(2.0 + 1.0 / 3.0, Accent::Offbeat), "song: {sounds:?}");
        assert!(!at(0.25, Accent::Offbeat), "not straight: {sounds:?}");
    }

    #[test]
    fn straight_clicks_only_the_beats() {
        let clock = Clock::new();
        let mut p = Practice::new(
            arrangement(),
            Mode::Play,
            ScoreSettings::default(),
            PracticeOptions::default(),
            Recorder::default(),
            clock.clone(),
        );
        p.play();
        run(&mut p, &clock, 2.6);
        let offbeats = p
            .output()
            .sounds
            .iter()
            .filter(|(_, k)| *k == Sound::Click(Accent::Offbeat))
            .count();
        assert_eq!(offbeats, 0);
    }

    /// The app sets the speed before it starts (owner 24.10.: only the first count-in click
    /// sounded); the speed change must not clear the count-in planned after it.
    #[test]
    fn speed_set_before_play_keeps_the_count_in() {
        let clock = Clock::new();
        let mut p = Practice::new(
            arrangement(),
            Mode::Play,
            ScoreSettings::default(),
            PracticeOptions::default(),
            Recorder::default(),
            clock.clone(),
        );
        p.set_speed(1.0);
        p.play();
        run(&mut p, &clock, 2.6);
        let times: Vec<f64> = p.output().sounds.iter().map(|(t, _)| *t).collect();
        assert!(times.len() >= 6, "{times:?}");
        for pair in times.windows(2) {
            assert!(((pair[1] - pair[0]) - 0.5).abs() < 1e-6, "{times:?}");
        }
    }

    #[test]
    fn loop_wraps_clicks_without_duplicates() {
        let clock = Clock::new();
        let options = PracticeOptions {
            count_in_bars: 0,
            ..PracticeOptions::default()
        };
        let mut p = Practice::new(
            arrangement(),
            Mode::Play,
            ScoreSettings::default(),
            options,
            Recorder::default(),
            clock.clone(),
        );
        p.set_speed(2.0);
        p.set_loop(Some(LoopRange {
            start_s: 0.0,
            end_s: 1.0,
        }));
        p.play();
        run(&mut p, &clock, 1.2);
        let times: Vec<f64> = p.output().sounds.iter().map(|(t, _)| *t).collect();
        // At double speed the loop (2 beats) lasts 0.5 s: clicks every 0.25 s, no doubles.
        for pair in times.windows(2) {
            assert!(((pair[1] - pair[0]) - 0.25).abs() < 1e-6, "{times:?}");
        }
        assert!(times.len() >= 4);
    }

    #[test]
    fn probe_falls_silent_after_its_pass() {
        let clock = Clock::new();
        let options = PracticeOptions {
            count_in_bars: 0,
            ..PracticeOptions::default()
        };
        let mut p = Practice::new(
            arrangement(),
            Mode::Probe,
            ScoreSettings::default(),
            options,
            Recorder::default(),
            clock.clone(),
        );
        p.set_speed(2.0);
        p.set_loop(Some(LoopRange {
            start_s: 0.0,
            end_s: 1.0,
        }));
        p.play();
        let end = clock.now_s() + 1.5;
        let mut finished_at = None;
        while clock.now_s() < end {
            let events = p.tick();
            let done = events
                .iter()
                .any(|e| matches!(e, PracticeEvent::Session(SessionEvent::Finished)));
            if done {
                finished_at = Some(clock.now_s());
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // One pass lasts 0.5 s from the first click; nothing from the loop's end on, though
        // the probe only ends after its last note's grace (PR #99 review).
        assert!(finished_at.is_some(), "probe finished");
        let times = p.output().sounds.iter().map(|(t, _)| *t);
        let first = times.clone().fold(f64::MAX, f64::min);
        let last = times.fold(0.0, f64::max);
        let wrap = first + 0.5;
        assert!(last < wrap - 1e-6, "{last} at or after the loop end {wrap}");
        assert!(!p.output().stopped.is_empty());
    }

    #[test]
    fn drums_play_on_their_ticks() {
        use kontra_model::{DrumHit, DrumKind};
        let clock = Clock::new();
        let mut a = arrangement();
        a.drums = (0..8)
            .map(|i| DrumHit {
                tick: i * TICKS_PER_QUARTER / 2,
                kind: DrumKind::HiHat,
            })
            .collect();
        let options = PracticeOptions {
            metronome: false,
            count_in_bars: 0,
            ..PracticeOptions::default()
        };
        let mut p = Practice::new(
            a,
            Mode::Play,
            ScoreSettings::default(),
            options,
            Recorder::default(),
            clock.clone(),
        );
        p.play();
        run(&mut p, &clock, 0.6);
        let times: Vec<f64> = p
            .output()
            .sounds
            .iter()
            .filter(|(_, s)| *s == Sound::drum(DrumKind::HiHat))
            .map(|(t, _)| *t)
            .collect();
        // Eighths at 120 BPM: 0.25 s apart, none twice.
        assert!(times.len() >= 3, "{times:?}");
        for pair in times.windows(2) {
            assert!(((pair[1] - pair[0]) - 0.25).abs() < 1e-6, "{times:?}");
        }
    }

    /// LH-WIE-05: two beats played, then free: the last beat's drums become a snare fill.
    #[test]
    fn a_reacting_band_fills_the_free_beat() {
        use kontra_model::{DetectedNote, DrumHit, DrumKind, InputSource};
        let clock = Clock::new();
        let mut a = arrangement();
        a.drums = (0..8)
            .map(|i| DrumHit {
                tick: i * TICKS_PER_QUARTER / 2,
                kind: DrumKind::HiHat,
            })
            .collect();
        let options = PracticeOptions {
            metronome: false,
            count_in_bars: 0,
            band: Band::Reacting,
            ..PracticeOptions::default()
        };
        let mut p = Practice::new(
            a,
            Mode::Play,
            ScoreSettings::default(),
            options,
            Recorder::default(),
            clock.clone(),
        );
        p.play();
        let start = clock.now_s() + START_LEAD_S;
        for beat in [0.0, 0.5] {
            p.handle(Event::Note(DetectedNote {
                onset_s: start + beat,
                midi: 28.0,
                confidence: 0.9,
                level_db: -12.0,
                source: InputSource::Line,
                technique: None,
                over_background: false,
            }));
        }
        run(&mut p, &clock, 2.1);
        let in_last_beat = |kind| {
            p.output()
                .sounds
                .iter()
                .filter(|(t, s)| *s == Sound::drum(kind) && *t >= start + 1.5 - 0.06)
                .filter(|(t, _)| *t < start + 2.0)
                .count()
        };
        assert_eq!(in_last_beat(DrumKind::Snare), 4, "{:?}", p.output().sounds);
        assert_eq!(in_last_beat(DrumKind::HiHat), 0);
    }

    /// LH-LRN-19: Kontra plays the call itself, without reference tones, over softer drums.
    #[test]
    fn a_call_is_played_over_softer_drums() {
        use kontra_model::{DrumHit, DrumKind};
        let clock = Clock::new();
        let mut a = arrangement();
        a.calls = vec![(0, 8 * TICKS_PER_QUARTER)];
        a.drums = vec![DrumHit {
            tick: 0,
            kind: DrumKind::Kick,
        }];
        let options = PracticeOptions {
            metronome: false,
            count_in_bars: 0,
            ..PracticeOptions::default()
        };
        let mut p = Practice::new(
            a,
            Mode::Song,
            ScoreSettings::default(),
            options,
            Recorder::default(),
            clock.clone(),
        );
        p.play();
        run(&mut p, &clock, 0.4);
        let sounds = &p.output().sounds;
        assert!(
            sounds.iter().any(|(_, s)| matches!(s, Sound::Tone { .. })),
            "{sounds:?}"
        );
        assert!(sounds.iter().any(|(_, s)| matches!(
            s,
            Sound::Drum { velocity, .. } if *velocity < 1.0
        )));
    }

    #[test]
    fn gains_reach_the_output() {
        let mut p = Practice::new(
            arrangement(),
            Mode::Play,
            ScoreSettings::default(),
            PracticeOptions::default(),
            Recorder::default(),
            Clock::new(),
        );
        let gains = Gains {
            monitor: 0.5,
            ..Gains::default()
        };
        p.set_gains(gains.clone());
        assert_eq!(p.output().gains, Some(gains.into()));
    }

    fn told_strikes(p: &mut Practice<Recorder>) -> Vec<ExpectedStrike> {
        p.take_told()
            .into_iter()
            .filter_map(|t| match t {
                Told::Strike(s) => Some(s),
                Told::Forget => None,
            })
            .collect()
    }

    /// R2: the strikes due go to the input on its clock (latency added), with the chord's
    /// tones and their strings; a seek forgets them.
    #[test]
    fn tells_the_input_what_is_due() {
        const LATENCY_MS: f64 = 30.0;
        const BEAT_S: f64 = 0.5;
        let clock = Clock::new();
        let mut a = arrangement();
        let mut double = Note::new(2 * TICKS_PER_QUARTER, TICKS_PER_QUARTER, Pitch(35));
        double.string = Some(1);
        a.notes.push(double);
        a.normalize();
        let settings = ScoreSettings {
            latency_ms: LATENCY_MS,
            ..ScoreSettings::default()
        };
        let options = PracticeOptions {
            count_in_bars: 0,
            ..PracticeOptions::default()
        };
        let mut p = Practice::new(
            a,
            Mode::Song,
            settings,
            options,
            Recorder::default(),
            clock.clone(),
        );
        let start = clock.now_s();
        p.play_from(start);
        assert_eq!(p.take_told().first(), Some(&Told::Forget));
        run(&mut p, &clock, 1.2);

        // Each on its beat plus the latency; the double stop on beat 2 with its string.
        let told = told_strikes(&mut p);
        assert!(told.len() >= 2, "{told:?}");
        let window_s = settings.strictness.window_ms() / MS_PER_S;
        for s in &told {
            let beats = (s.onset_s - start - LATENCY_MS / MS_PER_S) / BEAT_S;
            assert!((beats - beats.round()).abs() < 1e-6, "{s:?}");
            assert_eq!(s.window_s, window_s);
        }
        let chord = told
            .iter()
            .find(|s| s.tones().len() == 2)
            .expect("the double stop");
        let tones: Vec<(u8, Option<u8>)> =
            chord.tones().iter().map(|t| (t.midi, t.string)).collect();
        assert_eq!(tones, [(28, None), (35, Some(1))]);

        p.seek(4.0);
        assert_eq!(p.take_told(), [Told::Forget]);
    }

    /// In Wait mode the clock holds until the player strikes: no time to expect a strike at.
    #[test]
    fn wait_mode_expects_nothing() {
        let clock = Clock::new();
        let options = PracticeOptions {
            count_in_bars: 0,
            ..PracticeOptions::default()
        };
        let mut p = Practice::new(
            arrangement(),
            Mode::Wait,
            ScoreSettings::default(),
            options,
            Recorder::default(),
            clock.clone(),
        );
        p.play();
        run(&mut p, &clock, 0.4);
        assert!(told_strikes(&mut p).is_empty());
    }
}
