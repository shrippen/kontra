//! An arrangement: one bass part on a linear timeline (repeats already unrolled by the importer).

use crate::instrument::Instrument;
use crate::pitch::Pitch;
use crate::spelling::Spelling;
use crate::tempo::TempoMap;
use serde::{Deserialize, Serialize};

/// Resolution of the timeline: ticks per quarter note.
pub const TICKS_PER_QUARTER: u64 = 960;

/// Playing techniques that change what the score shows and, from phase 4, what is detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Technique {
    Slide,
    HammerOn,
    PullOff,
    Slap,
    Pop,
    Ghost,
    Harmonic,
    /// A dead note (x): muted by the fretting hand, no pitch.
    Muted,
    /// Muted by the picking hand's palm, the pitch still sounds.
    PalmMute,
    Vibrato,
    Bend,
    Staccato,
    Accent,
}

/// One note to play.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub start_ticks: u64,
    pub duration_ticks: u64,
    pub pitch: Pitch,
    /// String index, 0 = lowest string; `None` until the tab generator assigns one.
    pub string: Option<u8>,
    pub fret: Option<u8>,
    /// Continues the previous note (tie): no new attack expected.
    pub tied: bool,
    pub techniques: Vec<Technique>,
    /// The name the file writes; `None`: not said, the views choose one.
    #[serde(default)]
    pub spelling: Option<Spelling>,
    /// The fingering the file writes ('1'..'4', 'T'), never a computed one.
    #[serde(default)]
    pub finger: Option<char>,
}

impl Note {
    pub fn new(start_ticks: u64, duration_ticks: u64, pitch: Pitch) -> Note {
        Note {
            start_ticks,
            duration_ticks,
            pitch,
            string: None,
            fret: None,
            tied: false,
            techniques: Vec::new(),
            spelling: None,
            finger: None,
        }
    }

    pub fn end_ticks(&self) -> u64 {
        self.start_ticks + self.duration_ticks
    }

    /// True if the player has to strike this note (not tied, not a hammer-on/pull-off target).
    pub fn needs_attack(&self) -> bool {
        !self.tied
            && !self
                .techniques
                .iter()
                .any(|t| matches!(t, Technique::HammerOn | Technique::PullOff))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeSignature {
    pub numerator: u8,
    pub denominator: u8,
}

impl TimeSignature {
    pub const COMMON: TimeSignature = TimeSignature {
        numerator: 4,
        denominator: 4,
    };

    pub fn bar_ticks(self) -> u64 {
        let denominator = u64::from(self.denominator.max(1));
        u64::from(self.numerator) * TICKS_PER_QUARTER * 4 / denominator
    }
}

/// One bar on the linear timeline. `source_index` points to the bar in the original score
/// (before repeats were unrolled), so the UI can show "bar 12 (2nd time)".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    pub start_ticks: u64,
    pub signature: TimeSignature,
    pub source_index: u32,
    /// Key signature in effect (concert pitch): 1..7 sharps, -1..-7 flats, 0 = C major.
    #[serde(default)]
    pub key_fifths: i8,
    /// Repeat signs as written, for display (LH-ANZ-02): `|:` at the start, `:|` at the end.
    #[serde(default)]
    pub repeat_open: bool,
    #[serde(default)]
    pub repeat_close: bool,
    /// Alternate endings (volta) as written: bit 0 = "1.", bit 1 = "2.", …; 0 = none.
    #[serde(default)]
    pub endings: u32,
}

impl Bar {
    pub fn end_ticks(&self) -> u64 {
        self.start_ticks + self.signature.bar_ticks()
    }
}

/// Named position, e.g. "Chorus", a rehearsal mark or a chord symbol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marker {
    pub tick: u64,
    pub name: String,
    #[serde(default)]
    pub kind: MarkerKind,
}

/// What a marker names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MarkerKind {
    /// Section or rehearsal mark ("Chorus", "A"); MIDI markers, which may also be chord names.
    #[default]
    Section,
    /// Chord symbol the file marks as one ("C", "Bbm7"), e.g. MusicXML `<harmony>`.
    Chord,
}

/// Drum sounds the player synthesises for an accompaniment (LH-LRN-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrumKind {
    Kick,
    Snare,
    HiHat,
}

/// One drum stroke of the accompaniment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrumHit {
    pub tick: u64,
    pub kind: DrumKind,
}

/// What a note is judged by (DIDAKTIK I4): pitch and time, or only the attack's time, e.g. a
/// groove on the open string where the hand learns the pulse first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Judging {
    #[default]
    PitchAndTime,
    TimeOnly,
    /// An open exercise (LH-BEW-13): the player makes up the line over the chords; each attack
    /// counts by how it fits the bar's chord and key, the written line is an example.
    Open,
}

/// How the eighths are played (LH-WIE-04): straight, or swung onto the third triplet of the
/// beat. The metronome follows it: a shuffle clicks on the first and third triplet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feel {
    #[default]
    Straight,
    Shuffle,
}

/// A bass part ready to be played and scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arrangement {
    pub title: String,
    pub artist: String,
    pub instrument: Instrument,
    pub tempo: TempoMap,
    pub bars: Vec<Bar>,
    pub markers: Vec<Marker>,
    /// Sorted by `start_ticks`.
    pub notes: Vec<Note>,
    /// Drum accompaniment, sorted by `tick`; not scored.
    #[serde(default)]
    pub drums: Vec<DrumHit>,
    #[serde(default)]
    pub judging: Judging,
    #[serde(default)]
    pub feel: Feel,
    /// Tick spans (from, to) where Kontra plays the bass and the player listens (call and
    /// response, LH-LRN-19): their notes are played, not expected.
    #[serde(default)]
    pub calls: Vec<(u64, u64)>,
    /// Off-beats that swing: (tick they sound at, tick they are written at), sorted.
    #[serde(default)]
    pub swung: Vec<(u64, u64)>,
}

impl Arrangement {
    pub fn new(title: &str, instrument: Instrument) -> Arrangement {
        Arrangement {
            title: title.to_string(),
            artist: String::new(),
            instrument,
            tempo: TempoMap::default(),
            bars: Vec::new(),
            markers: Vec::new(),
            notes: Vec::new(),
            drums: Vec::new(),
            judging: Judging::default(),
            feel: Feel::default(),
            calls: Vec::new(),
            swung: Vec::new(),
        }
    }

    /// Where the score writes what sounds at `tick`: a swung off-beat stands on its eighth.
    pub fn written_tick(&self, tick: u64) -> u64 {
        self.swung
            .binary_search_by_key(&tick, |(sounds, _)| *sounds)
            .map_or(tick, |i| self.swung[i].1)
    }

    /// True if `tick` lies in a call (LH-LRN-19): Kontra plays, nothing is judged.
    pub fn in_call(&self, tick: u64) -> bool {
        self.calls
            .iter()
            .any(|(from, to)| tick >= *from && tick < *to)
    }

    /// Sorts notes and fills missing bars in 4/4 up to the last note.
    pub fn normalize(&mut self) {
        self.notes.sort_by_key(|n| (n.start_ticks, n.pitch));
        let end = self.end_ticks();
        let mut next = self.bars.last().map_or(0, Bar::end_ticks);
        let signature = self
            .bars
            .last()
            .map_or(TimeSignature::COMMON, |b| b.signature);
        let key_fifths = self.bars.last().map_or(0, |b| b.key_fifths);
        let mut index = self.bars.last().map_or(0, |b| b.source_index + 1);
        while next < end {
            self.bars.push(Bar {
                start_ticks: next,
                signature,
                source_index: index,
                key_fifths,
                repeat_open: false,
                repeat_close: false,
                endings: 0,
            });
            next += signature.bar_ticks();
            index += 1;
        }
    }

    pub fn end_ticks(&self) -> u64 {
        let notes = self.notes.iter().map(Note::end_ticks).max().unwrap_or(0);
        let bars = self.bars.last().map_or(0, Bar::end_ticks);
        notes.max(bars)
    }

    pub fn duration_s(&self) -> f64 {
        self.tempo.seconds_at(self.end_ticks())
    }

    /// Index of the bar containing `tick`.
    pub fn bar_at(&self, tick: u64) -> Option<usize> {
        let index = self.bars.partition_point(|b| b.start_ticks <= tick);
        index.checked_sub(1)
    }

    /// Notes starting in `[from, to)`.
    pub fn notes_between(&self, from: u64, to: u64) -> &[Note] {
        let start = self.notes.partition_point(|n| n.start_ticks < from);
        let end = self.notes.partition_point(|n| n.start_ticks < to);
        &self.notes[start..end.max(start)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Arrangement {
        let mut a = Arrangement::new("Test", Instrument::default_bass());
        let e1 = Pitch::parse("E1").unwrap();
        for i in 0..8 {
            a.notes
                .push(Note::new(i * TICKS_PER_QUARTER, TICKS_PER_QUARTER, e1));
        }
        a.normalize();
        a
    }

    #[test]
    fn normalize_adds_bars() {
        let a = sample();
        assert_eq!(a.bars.len(), 2);
        assert_eq!(a.bar_at(TICKS_PER_QUARTER * 5), Some(1));
        assert!((a.duration_s() - 4.0).abs() < 1e-9);
    }

    #[test]
    fn notes_between_is_half_open() {
        let a = sample();
        assert_eq!(a.notes_between(0, TICKS_PER_QUARTER * 2).len(), 2);
        assert_eq!(a.notes_between(TICKS_PER_QUARTER * 7, u64::MAX).len(), 1);
    }

    #[test]
    fn time_signature_ticks() {
        assert_eq!(
            TimeSignature {
                numerator: 6,
                denominator: 8
            }
            .bar_ticks(),
            3 * TICKS_PER_QUARTER
        );
    }

    #[test]
    fn json_roundtrip() {
        let a = sample();
        let text = serde_json::to_string(&a).unwrap();
        let back: Arrangement = serde_json::from_str(&text).unwrap();
        assert_eq!(a, back);
    }
}
