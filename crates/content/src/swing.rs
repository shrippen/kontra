//! Swing marks of imported scores (LH-WIE-04). A swung score is written in straight eighths and
//! played long-short; its notes move to where they sound, so the player is judged against that.
//!
//! ```text
//! written  |0    480  |960        triplet feel (first = 640)
//! played   |0      640|960
//! ```

use crate::score::{BarHead, RawNote, Score};
use crate::xml::Element;
use kontra_model::{Feel, TICKS_PER_QUARTER};
use std::collections::{BTreeMap, HashSet};

/// Two eighths and two sixteenths in ticks: the pairs that swing.
const EIGHTH_PAIR: u64 = TICKS_PER_QUARTER;
const SIXTEENTH_PAIR: u64 = TICKS_PER_QUARTER / 2;

/// The shuffle click sits on the third triplet (67 %): it fits swing from 60 to 72 %.
const SHUFFLE_PERCENT: std::ops::RangeInclusive<u64> = 60..=72;

/// How the two notes of a pair share its time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Swing {
    /// Length of the pair in ticks.
    pair: u64,
    /// Length of its first note in ticks.
    first: u64,
}

impl Swing {
    /// `None` when the shares make no swing: straight, or one of them empty.
    fn new(pair: u64, first: u64, second: u64) -> Option<Swing> {
        let whole = first.checked_add(second)?;
        if first == second || first == 0 || second == 0 {
            return None;
        }
        let first = pair.checked_mul(first)?.checked_add(whole / 2)? / whole;
        Some(Swing { pair, first })
    }

    /// Triplet feel byte of Guitar Pro 3-5: 1 = eighths, 2 = sixteenths.
    pub(crate) fn guitar_pro(value: u8) -> Option<Swing> {
        match value {
            1 => Swing::new(EIGHTH_PAIR, 2, 1),
            2 => Swing::new(SIXTEENTH_PAIR, 2, 1),
            _ => None,
        }
    }

    /// `<TripletFeel>Triplet8th</TripletFeel>` of a GPIF master bar.
    pub(crate) fn gpif(name: &str) -> Option<Swing> {
        match name {
            "Triplet8th" => Swing::new(EIGHTH_PAIR, 2, 1),
            "Triplet16th" => Swing::new(SIXTEENTH_PAIR, 2, 1),
            "Dotted8th" => Swing::new(EIGHTH_PAIR, 3, 1),
            "Dotted16th" => Swing::new(SIXTEENTH_PAIR, 3, 1),
            "Scottish8th" => Swing::new(EIGHTH_PAIR, 1, 3),
            "Scottish16th" => Swing::new(SIXTEENTH_PAIR, 1, 3),
            _ => None,
        }
    }

    /// `<swing><first>2</first><second>1</second><swing-type>eighth</swing-type></swing>`;
    /// `<swing><straight/></swing>` ends it.
    fn musicxml(swing: &Element) -> Option<Swing> {
        let pair = match swing.value("swing-type") {
            Some("16th") => SIXTEENTH_PAIR,
            _ => EIGHTH_PAIR,
        };
        Swing::new(pair, swing.number("first")?, swing.number("second")?)
    }

    /// MuseScore's unit ("eighth", "16th", anything else is straight) and the first note's
    /// share in percent.
    fn musescore(unit: &str, percent: &str) -> Option<Swing> {
        let pair = match unit {
            "eighth" => EIGHTH_PAIR,
            "16th" => SIXTEENTH_PAIR,
            _ => return None,
        };
        let first: u64 = percent.parse().ok()?;
        Swing::new(pair, first, 100u64.checked_sub(first)?)
    }

    /// Whether the metronome's shuffle click fits.
    fn shuffles(self) -> bool {
        self.pair == EIGHTH_PAIR && SHUFFLE_PERCENT.contains(&(self.first * 100 / self.pair))
    }

    /// Ticks missing from the first pair of a pickup of `length`: it ends on a beat, e.g. three
    /// eighths start in the middle of a pair.
    fn pickup_lead(self, length: u64) -> u64 {
        (self.pair - length % self.pair) % self.pair
    }

    /// Moves the middle of every plain pair, counted from `lead` ticks before the bar. A pair
    /// with any other subdivision (sixteenths, triplets) stays as written: only two even notes
    /// swing. Returns the moved ticks as (sounds, written).
    fn play(self, notes: &mut [RawNote], lead: u64) -> Vec<(u64, u64)> {
        let half = self.pair / 2;
        let divided: HashSet<u64> = notes
            .iter()
            .flat_map(|n| [n.offset, n.offset.saturating_add(n.duration)])
            .map(|tick| tick.saturating_add(lead))
            .filter(|tick| tick % half != 0)
            .map(|tick| tick / self.pair)
            .collect();
        let mut moved = BTreeMap::new();
        let mut place = |written: u64| {
            let tick = written.saturating_add(lead);
            let pair = tick / self.pair;
            if tick % self.pair != half || divided.contains(&pair) {
                return written;
            }
            // Short-long, a pickup of one eighth would sound before the piece: from its start.
            let sounds = (pair * self.pair + self.first).saturating_sub(lead);
            moved.insert(sounds, written);
            sounds
        };

        for note in notes {
            let end = place(note.offset.saturating_add(note.duration));
            note.offset = place(note.offset);
            note.duration = end.saturating_sub(note.offset);
        }
        moved.into_iter().collect()
    }
}

/// Moves the notes of every swung bar and sets the piece's feel. The metronome shuffles only
/// when every bar does: it has one feel for the whole piece.
pub(crate) fn apply(score: &mut Score) {
    if score.bars.iter().all(|b| b.swing.is_none()) {
        return;
    }

    let pickup = has_pickup(&score.bars);
    for part in &mut score.parts {
        for (index, (head, notes)) in score.bars.iter().zip(&mut part.bars).enumerate() {
            let Some(swing) = head.swing else {
                part.swung.push(Vec::new());
                continue;
            };
            let lead = if pickup && index == 0 {
                swing.pickup_lead(head.signature.bar_ticks())
            } else {
                0
            };
            part.swung.push(swing.play(notes, lead));
        }
    }

    // Also a pickup: the count-in takes its beat from the first bar, and in eighths (3/8) the
    // shuffle click would miss every swung note.
    let shuffles =
        |bar: &BarHead| bar.signature.denominator == 4 && bar.swing.is_some_and(Swing::shuffles);
    if score.bars.iter().all(shuffles) {
        score.feel = Feel::Shuffle;
    }
}

/// The first bar is shorter than the second.
fn has_pickup(bars: &[BarHead]) -> bool {
    let ticks = |index: usize| bars.get(index).map(|b| b.signature.bar_ticks());
    ticks(0) < ticks(1)
}

/// Swing marks of the first MusicXML part that has any; each holds until the next one.
pub(crate) fn musicxml(part: &Element, bars: &mut [BarHead]) {
    if bars.iter().any(|b| b.swing.is_some()) {
        return;
    }
    let mut current = None;
    for (bar, measure) in bars.iter_mut().zip(part.all("measure")) {
        if let Some(mark) = measure.find("swing") {
            current = Swing::musicxml(mark);
        }
        bar.swing = current;
    }
}

/// Swing of a MuseScore score: the style first, then the texts of the first staff that has any.
pub(crate) fn musescore(score: &Element, bars: &mut [BarHead]) {
    let style = score.child("Style").and_then(|s| {
        Swing::musescore(s.value("swingUnit")?, s.value("swingRatio").unwrap_or("60"))
    });
    let texts = score.all("Staff").find(|s| s.find("swing").is_some());

    let mut current = style;
    let mut measures = texts.into_iter().flat_map(|s| s.all("Measure"));
    for bar in bars {
        if let Some(mark) = measures.next().and_then(|m| m.find("swing")) {
            let attr = |name| mark.attr(name).unwrap_or_default();
            current = Swing::musescore(attr("unit"), attr("ratio"));
        }
        bar.swing = current;
    }
}
