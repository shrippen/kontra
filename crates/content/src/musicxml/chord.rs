//! `<harmony>` → chord symbol and its place in the bar.
//!
//! ```text
//! C + dominant + add 9 (+1) + bass E  →  "C7#9/E"
//! ```

use crate::score::BarHead;
use crate::xml::Element;
use kontra_model::TICKS_PER_QUARTER;

/// Suffix of a triad that is plain major.
const MAJOR: &str = "";
const MINOR: &str = "m";
/// The one degree a plain major chord takes without parentheses ("Cadd9").
const ADD_NINTH: &str = "add9";
const THIRD: u8 = 3;
const FOURTH: u8 = 4;
const FIFTH: u8 = 5;
const SEVENTH: u8 = 7;

/// MusicXML chord kinds and their symbol suffixes; any other kind reads as major.
const KINDS: [(&str, &str); 24] = [
    ("minor", MINOR),
    ("augmented", "aug"),
    ("diminished", "dim"),
    ("dominant", "7"),
    ("major-seventh", "maj7"),
    ("minor-seventh", "m7"),
    ("diminished-seventh", "dim7"),
    ("augmented-seventh", "aug7"),
    ("half-diminished", "m7b5"),
    ("major-minor", "m(maj7)"),
    ("major-sixth", "6"),
    ("minor-sixth", "m6"),
    ("dominant-ninth", "9"),
    ("major-ninth", "maj9"),
    ("minor-ninth", "m9"),
    ("dominant-11th", "11"),
    ("major-11th", "maj11"),
    ("minor-11th", "m11"),
    ("dominant-13th", "13"),
    ("major-13th", "maj13"),
    ("minor-13th", "m13"),
    ("suspended-second", "sus2"),
    ("suspended-fourth", "sus4"),
    ("power", "5"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Add,
    Alter,
    Subtract,
}

/// One `<degree>`: what happens to which step above the root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Degree {
    value: u8,
    /// Semitones against the major or perfect step (the seventh: minor).
    alter: i32,
    action: Action,
}

/// A chord symbol and its tick from the start of its bar; negative: in the bar before.
type Placed = (i64, String);

/// The chord of a `<harmony>` written at `position`, moved by its `<offset>` (in divisions, may
/// be negative).
pub(super) fn read(harmony: &Element, position: u64, divisions: u64) -> Option<Placed> {
    let offset: f64 = harmony.number("offset").unwrap_or(0.0);
    let ticks = offset * TICKS_PER_QUARTER as f64 / divisions.max(1) as f64;
    let start = i64::try_from(position).unwrap_or(i64::MAX);
    Some((start.saturating_add(ticks.round() as i64), symbol(harmony)?))
}

/// Puts the chords of bar `index` in their bars; before the first bar there is only its start.
/// Chord symbols often sit on the melody's part: the first part that has some wins.
pub(super) fn place(bars: &mut [BarHead], index: usize, chords: Vec<Placed>) {
    if bars.get(index).is_none_or(|bar| !bar.chords.is_empty()) {
        return;
    }
    for (tick, name) in chords {
        let (bar, tick) = bar_of(bars, index, tick);
        let chord = (tick, name);
        // Another part may have put it into an earlier bar already.
        if !bars[bar].chords.contains(&chord) {
            bars[bar].chords.push(chord);
            bars[bar].chords.sort_by_key(|(tick, _)| *tick);
        }
    }
}

/// The bar and the tick in it that lie `tick` from the start of bar `index`.
fn bar_of(bars: &[BarHead], index: usize, tick: i64) -> (usize, u64) {
    let (mut bar, mut tick) = (index, tick);
    while tick < 0 && bar > 0 {
        bar -= 1;
        tick = tick.saturating_add_unsigned(bars[bar].signature.bar_ticks());
    }
    (bar, u64::try_from(tick).unwrap_or(0))
}

/// Chord symbol of a `<harmony>` as the generator writes them: "C", "Bbm7", "F#/A#";
/// `None` for "N.C." (kind `none`) or without a root.
fn symbol(harmony: &Element) -> Option<String> {
    let root = harmony.child("root")?;
    let mut name = spelled(root.value("root-step")?, root.number("root-alter"))?;

    let kind = harmony.child("kind");
    let suffix = match kind.map_or("major", Element::text) {
        "none" => return None,
        // A kind MusicXML has no name for: as the file writes it, else its degrees.
        "other" if kind.is_some_and(|k| k.attr("text").is_some()) => {
            kind.and_then(|k| k.attr("text")).unwrap_or("").to_string()
        }
        value => with_degrees(kind_suffix(value), degrees(harmony)),
    };
    name.push_str(&suffix);

    if let Some(bass) = harmony.child("bass") {
        let step = bass.value("bass-step").unwrap_or("");
        if let Some(bass) = spelled(step, bass.number("bass-alter")) {
            name = format!("{name}/{bass}");
        }
    }
    Some(name)
}

/// A step with its alteration: ("B", -1) → "Bb".
fn spelled(step: &str, alter: Option<f64>) -> Option<String> {
    let step = step.trim();
    if !matches!(step, "A" | "B" | "C" | "D" | "E" | "F" | "G") {
        return None;
    }
    let sign = sign(alter.map_or(0, |a| a.round() as i32));
    Some(format!("{step}{sign}"))
}

fn sign(alter: i32) -> &'static str {
    match alter {
        1 => "#",
        2 => "##",
        -1 => "b",
        -2 => "bb",
        _ => "",
    }
}

/// Symbol suffix of a MusicXML chord kind, e.g. "minor-seventh" → "m7".
fn kind_suffix(kind: &str) -> &'static str {
    let kind = kind.trim();
    KINDS
        .iter()
        .find(|(name, _)| *name == kind)
        .map_or(MAJOR, |(_, suffix)| suffix)
}

/// The `<degree>` children, lowest step first.
fn degrees(harmony: &Element) -> Vec<Degree> {
    let mut degrees: Vec<Degree> = harmony.all("degree").filter_map(degree).collect();
    degrees.sort_by_key(|d| d.value);
    degrees
}

fn degree(element: &Element) -> Option<Degree> {
    let action = match element.value("degree-type")? {
        "add" => Action::Add,
        "alter" => Action::Alter,
        "subtract" => Action::Subtract,
        _ => return None,
    };
    let alter: f64 = element.number("degree-alter").unwrap_or(0.0);
    Some(Degree {
        value: element.number("degree-value")?,
        alter: alter.round() as i32,
        action,
    })
}

/// `base` changed by its degrees: "7" + add #9 → "7#9", "7" + add 4 − 3 → "7sus4".
fn with_degrees(base: &str, mut degrees: Vec<Degree>) -> String {
    let mut base = base.to_string();
    let natural = |value, action| Degree {
        value,
        alter: 0,
        action,
    };

    // A fourth instead of the third is a sus chord.
    let fourth = natural(FOURTH, Action::Add);
    let no_third = |d: &Degree| d.value == THIRD && d.action == Action::Subtract;
    if degrees.contains(&fourth) && degrees.iter().any(no_third) {
        degrees.retain(|d| *d != fourth && !no_third(d));
        base.push_str("sus4");
    }

    // MuseScore writes "7sus4" as a suspended kind with an added seventh.
    let seventh = natural(SEVENTH, Action::Add);
    let plain = [MAJOR, MINOR].contains(&base.as_str());
    if degrees.contains(&seventh) && (plain || base.starts_with("sus")) {
        degrees.retain(|d| *d != seventh);
        base.insert(if plain { base.len() } else { 0 }, '7');
    }
    // A kind without a name may list the steps of its triad, too.
    let in_major = [natural(THIRD, Action::Add), natural(FIFTH, Action::Add)];
    degrees.retain(|d| !in_major.contains(d));

    let extended = ["7", "9", "11", "13"].iter().any(|n| base.contains(n));
    let changes: String = degrees.iter().filter_map(|d| token(*d, extended)).collect();

    // "Cb5" would read as C♭ and "Cadd11" as no chord: a plain major takes parentheses.
    if base != MAJOR || changes.is_empty() {
        return base + &changes;
    }
    let (ninth, changes) = match changes.replacen(ADD_NINTH, "", 1) {
        rest if rest.len() < changes.len() => (ADD_NINTH, rest),
        rest => ("", rest),
    };
    if changes.is_empty() {
        return ninth.to_string();
    }
    format!("{ninth}({changes})")
}

/// How one degree is written; `extended` chords (with a seventh) take "#9" for "add#9".
fn token(degree: Degree, extended: bool) -> Option<String> {
    let Degree {
        value,
        alter,
        action,
    } = degree;
    let sign = sign(alter);
    match action {
        Action::Subtract => Some(format!("no{value}")),
        Action::Alter if sign.is_empty() => None,
        Action::Alter => Some(format!("{sign}{value}")),
        Action::Add if extended && !sign.is_empty() => Some(format!("{sign}{value}")),
        Action::Add => Some(format!("add{sign}{value}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review #226: every suffix the import writes reads back as its chord ("Cmaj13" is no
    /// C minor, "C13" no unknown name). Thirds and sevenths above C as MIDI pitch classes.
    #[test]
    fn imported_chord_suffixes_parse() {
        const MINOR_THIRD: u8 = 3;
        const MAJOR_THIRD: u8 = 4;
        const MINOR_SEVENTH: u8 = 10;
        const MAJOR_SEVENTH: u8 = 11;
        let kinds = [
            ("major-seventh", MAJOR_THIRD, Some(MAJOR_SEVENTH)),
            ("minor-seventh", MINOR_THIRD, Some(MINOR_SEVENTH)),
            ("augmented-seventh", MAJOR_THIRD, Some(MINOR_SEVENTH)),
            ("major-minor", MINOR_THIRD, Some(MAJOR_SEVENTH)),
            ("dominant-11th", MAJOR_THIRD, Some(MINOR_SEVENTH)),
            ("major-11th", MAJOR_THIRD, Some(MAJOR_SEVENTH)),
            ("minor-11th", MINOR_THIRD, Some(MINOR_SEVENTH)),
            ("dominant-13th", MAJOR_THIRD, Some(MINOR_SEVENTH)),
            ("major-13th", MAJOR_THIRD, Some(MAJOR_SEVENTH)),
            ("minor-13th", MINOR_THIRD, Some(MINOR_SEVENTH)),
            ("major-ninth", MAJOR_THIRD, Some(MAJOR_SEVENTH)),
            ("minor-ninth", MINOR_THIRD, Some(MINOR_SEVENTH)),
        ];
        for (kind, third, seventh) in kinds {
            let symbol = format!("C{}", kind_suffix(kind));
            let chord = kontra_model::Chord::parse(&symbol);
            let Some(chord) = chord else {
                panic!("{symbol} did not parse");
            };
            let other_third = MINOR_THIRD + MAJOR_THIRD - third;
            assert!(
                chord.has(third) && !chord.has(other_third),
                "{symbol}: third"
            );
            if let Some(seventh) = seventh {
                let other = MINOR_SEVENTH + MAJOR_SEVENTH - seventh;
                assert!(chord.has(seventh) && !chord.has(other), "{symbol}: seventh");
            }
        }
    }
}
