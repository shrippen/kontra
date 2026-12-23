//! Chord symbols (`<harmony>`) in MusicXML (QA 27.10., M5; LH-BIB-03).

// Test helpers outside #[test] functions may panic too.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use kontra_content::{import_bytes, FileKind};
use kontra_model::{Chord, MarkerKind, TICKS_PER_QUARTER};

const C_MAJOR: &str = "<harmony><root><root-step>C</root-step></root><kind>major</kind></harmony>";
/// B♭m7 on beat 3 (divisions 1: two quarters in).
const B_FLAT_MINOR_7: &str = "<forward><duration>2</duration></forward><harmony><root><root-step>B</root-step><root-alter>-1</root-alter></root><kind text=\"-7\">minor-seventh</kind></harmony><backup><duration>2</duration></backup>";
const F_SHARP_OVER_A_SHARP: &str = "<harmony><root><root-step>F</root-step><root-alter>1</root-alter></root><kind>major</kind><bass><bass-step>A</bass-step><bass-alter>1</bass-alter></bass></harmony>";
const NO_CHORD: &str = "<harmony><root><root-step>C</root-step></root><kind>none</kind></harmony>";

#[test]
fn chord_symbols_become_chord_markers() {
    let first = format!("{C_MAJOR}{B_FLAT_MINOR_7}");
    let text = common::musicxml_bars(&[&first, F_SHARP_OVER_A_SHARP, NO_CHORD]);
    let a = import_bytes(text.as_bytes(), FileKind::MusicXml)
        .unwrap()
        .arrangement(0)
        .unwrap();
    let chords: Vec<(u64, &str)> = a
        .markers
        .iter()
        .filter(|m| m.kind == MarkerKind::Chord)
        .map(|m| (m.tick, m.name.as_str()))
        .collect();
    let bar = 4 * TICKS_PER_QUARTER;
    assert_eq!(
        chords,
        [(0, "C"), (2 * TICKS_PER_QUARTER, "Bbm7"), (bar, "F#/A#")]
    );
}

/// Chord markers (tick, name) of bars holding `extras`.
fn chords(extras: &[&str]) -> Vec<(u64, String)> {
    let text = common::musicxml_bars(extras);
    let a = import_bytes(text.as_bytes(), FileKind::MusicXml)
        .unwrap()
        .arrangement(0)
        .unwrap();
    a.markers
        .iter()
        .filter(|m| m.kind == MarkerKind::Chord)
        .map(|m| (m.tick, m.name.clone()))
        .collect()
}

/// `<harmony>` on C with `kind` and degrees (value, alter, type).
fn on_c(kind: &str, degrees: &[(u8, i8, &str)]) -> String {
    let degrees: String = degrees
        .iter()
        .map(|(value, alter, action)| {
            format!("<degree><degree-value>{value}</degree-value><degree-alter>{alter}</degree-alter><degree-type>{action}</degree-type></degree>")
        })
        .collect();
    format!("<harmony><root><root-step>C</root-step></root><kind>{kind}</kind>{degrees}</harmony>")
}

#[test]
fn degrees_change_the_symbol() {
    type Degrees = &'static [(u8, i8, &'static str)];
    let table: [(&str, Degrees, &str); 16] = [
        ("dominant", &[(9, 1, "alter")], "C7#9"),
        ("dominant", &[(9, 1, "add")], "C7#9"),
        ("major", &[(9, 0, "add")], "Cadd9"),
        ("dominant", &[(4, 0, "add"), (3, 0, "subtract")], "C7sus4"),
        ("suspended-fourth", &[(7, 0, "add")], "C7sus4"),
        ("major", &[(4, 0, "add"), (3, 0, "subtract")], "Csus4"),
        ("dominant", &[(11, 1, "add"), (9, -1, "add")], "C7b9#11"),
        ("minor-seventh", &[(5, -1, "alter")], "Cm7b5"),
        ("dominant", &[(5, 0, "subtract")], "C7no5"),
        ("major", &[(3, 0, "subtract")], "C(no3)"),
        ("major", &[(5, -1, "alter")], "C(b5)"),
        ("major", &[(11, 1, "add")], "C(add#11)"),
        ("suspended-second", &[(7, 0, "add")], "C7sus2"),
        ("major", &[(9, 0, "add"), (5, 0, "subtract")], "Cadd9(no5)"),
        (
            "other",
            &[(3, 0, "add"), (5, 0, "add"), (7, 0, "add")],
            "C7",
        ),
        ("minor", &[(7, 0, "add")], "Cm7"),
    ];
    for (kind, degrees, symbol) in table {
        let found = chords(&[&on_c(kind, degrees)]);
        assert_eq!(found, [(0, symbol.to_string())], "{kind} {degrees:?}");
        assert!(Chord::parse(symbol).is_some(), "{symbol}");
    }
}

#[test]
fn degrees_stay_before_the_bass() {
    let harmony = on_c("dominant", &[(9, 1, "add")]).replace(
        "</harmony>",
        "<bass><bass-step>E</bass-step></bass></harmony>",
    );
    assert_eq!(chords(&[&harmony]), [(0, "C7#9/E".to_string())]);
}

/// A sus chord has the fourth or second and no third, whatever stands before "sus".
#[test]
fn sus_chords_read_as_their_tones() {
    const D2: u8 = 38;
    const E_FLAT_2: u8 = 39;
    const E2: u8 = 40;
    const F2: u8 = 41;
    let fourths = ["C7sus4", "C9sus4", "C13sus4", "Cm7sus4", "Cmaj7sus4"];
    for symbol in fourths {
        let chord = Chord::parse(symbol).unwrap();
        let third = chord.has(E2) || chord.has(E_FLAT_2);
        assert!(chord.has(F2) && !third, "{symbol}");
    }
    let chord = Chord::parse("C7sus2").unwrap();
    assert!(chord.has(D2) && !chord.has(E2));
    // The seventh stays.
    assert!(chord.has(E2 + 6));
}

/// `<offset>` is in divisions and may be negative; a chord may move into the bar before (review
/// #388), but not before the piece.
#[test]
fn negative_offset_moves_the_chord_earlier() {
    // Divisions 480, after a half note's worth of rest: beat 3.
    let at_beat_3 = |offset: &str| {
        let harmony = C_MAJOR.replace(
            "</harmony>",
            &format!("<offset>{offset}</offset></harmony>"),
        );
        format!("<attributes><divisions>480</divisions></attributes><forward><duration>960</duration></forward>{harmony}<backup><duration>960</duration></backup>")
    };
    let bar = 4 * TICKS_PER_QUARTER;
    let table = [
        ("-240", bar + 3 * TICKS_PER_QUARTER / 2),
        ("-240.0", bar + 3 * TICKS_PER_QUARTER / 2),
        ("240", bar + 5 * TICKS_PER_QUARTER / 2),
        ("-960", bar),
        ("-1440", bar - TICKS_PER_QUARTER),
        ("-9600", 0),
    ];
    for (offset, tick) in table {
        let found = chords(&["", &at_beat_3(offset)]);
        assert_eq!(found, [(tick, "C".to_string())], "offset {offset}");
    }
    let found = chords(&[&at_beat_3("-9600")]);
    assert_eq!(
        found,
        [(0, "C".to_string())],
        "nothing before the first bar"
    );
}
