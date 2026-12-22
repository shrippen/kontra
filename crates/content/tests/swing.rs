//! Swing marks of imported scores (LH-WIE-04): written as straight eighths, played long-short.

// Test helpers outside #[test] functions may panic too.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::{beat, gp5, note, GpBar, GpSong, GpTrack};
use kontra_content::{import_bytes, FileKind};
use kontra_model::{Arrangement, Feel};

/// Guitar Pro durations: quarter, eighth, sixteenth.
const QUARTER: i8 = 0;
const EIGHTH: i8 = 1;
const SIXTEENTH: i8 = 2;

fn import(data: &[u8], kind: FileKind) -> Arrangement {
    import_bytes(data, kind).unwrap().arrangement(0).unwrap()
}

/// Note starts and ends in ticks (quarter = 960).
fn spans(a: &Arrangement) -> Vec<(u64, u64)> {
    a.notes
        .iter()
        .map(|n| (n.start_ticks, n.start_ticks + n.duration_ticks))
        .collect()
}

/// A bass song of 4/4 bars; per bar its triplet feel and note durations.
fn gp(bars: &[(u8, &[i8])]) -> Arrangement {
    let song = GpSong {
        title: "Swing".to_string(),
        tempo: 120,
        key: 0,
        directions: [-1; 19],
        heads: bars
            .iter()
            .map(|(triplet_feel, _)| GpBar {
                triplet_feel: *triplet_feel,
                ..GpBar::default()
            })
            .collect(),
        tracks: vec![GpTrack {
            name: "Bass".to_string(),
            tuning: vec![43, 38, 33, 28],
            program: 33,
            bars: bars
                .iter()
                .map(|(_, beats)| beats.iter().map(|d| beat(*d, vec![note(4, 3)])).collect())
                .collect(),
        }],
    };
    import(&gp5(&song), FileKind::GuitarPro)
}

/// One bass bar of 4/4: two eighths, a quarter, a half; `extra` goes in front of the notes.
fn musicxml(extra: &str) -> Arrangement {
    let notes: String = [1, 1, 2, 4]
        .iter()
        .map(|d| {
            format!("<note><pitch><step>E</step><octave>1</octave></pitch><duration>{d}</duration></note>")
        })
        .collect();
    let text = format!(
        r#"<?xml version="1.0"?><score-partwise><part-list><score-part id="P1"><part-name>Bass</part-name></score-part></part-list><part id="P1"><measure number="1"><attributes><divisions>2</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>{extra}{notes}</measure></part></score-partwise>"#
    );
    import(text.as_bytes(), FileKind::MusicXml)
}

/// The same bar from MuseScore; `style` goes into the score, `text` in front of the notes.
fn musescore(style: &str, text: &str) -> Arrangement {
    let notes: String = ["eighth", "eighth", "quarter", "half"]
        .iter()
        .map(|d| {
            format!("<Chord><durationType>{d}</durationType><Note><pitch>28</pitch></Note></Chord>")
        })
        .collect();
    let text = format!(
        r#"<museScore version="4.70"><Score>{style}<Part id="1"><Staff/><trackName>Bass</trackName></Part><Staff id="1"><Measure><voice>{text}{notes}</voice></Measure></Staff></Score></museScore>"#
    );
    import(text.as_bytes(), FileKind::MuseScore)
}

const STRAIGHT_BAR: [(u64, u64); 4] = [(0, 480), (480, 960), (960, 1920), (1920, 3840)];
const TRIPLET_BAR: [(u64, u64); 4] = [(0, 640), (640, 960), (960, 1920), (1920, 3840)];

#[test]
fn guitar_pro_triplet_feel_moves_the_offbeat_eighths() {
    let a = gp(&[(1, &[EIGHTH, EIGHTH, QUARTER, -1])]);
    assert_eq!(spans(&a), TRIPLET_BAR);
    assert_eq!(a.feel, Feel::Shuffle);

    let straight = gp(&[(0, &[EIGHTH, EIGHTH, QUARTER, -1])]);
    assert_eq!(spans(&straight), STRAIGHT_BAR);
    assert_eq!(straight.feel, Feel::Straight);
}

#[test]
fn only_plain_eighth_pairs_swing() {
    // The second beat has sixteenths: it stays as written.
    let beats = [
        EIGHTH, EIGHTH, EIGHTH, SIXTEENTH, SIXTEENTH, QUARTER, QUARTER,
    ];
    let starts: Vec<u64> = spans(&gp(&[(1, &beats)])).iter().map(|s| s.0).collect();
    assert_eq!(starts, [0, 640, 960, 1440, 1680, 1920, 2880]);
}

#[test]
fn sixteenth_feel_swings_sixteenths_under_a_straight_click() {
    let beats = [SIXTEENTH, SIXTEENTH, EIGHTH, QUARTER, -1];
    let a = gp(&[(2, &beats)]);
    let starts: Vec<u64> = spans(&a).iter().map(|s| s.0).collect();
    assert_eq!(starts, [0, 320, 480, 960, 1920]);
    assert_eq!(a.feel, Feel::Straight);
}

#[test]
fn a_piece_that_swings_in_part_keeps_the_straight_click() {
    let bar: &[i8] = &[EIGHTH, EIGHTH, QUARTER, -1];
    let a = gp(&[(1, bar), (0, bar)]);
    let starts: Vec<u64> = spans(&a).iter().map(|s| s.0).collect();
    assert_eq!(starts, [0, 640, 960, 1920, 3840, 4320, 4800, 5760]);
    assert_eq!(a.feel, Feel::Straight);
}

#[test]
fn gpif_names_the_feel_per_bar() {
    let swung = common::gpif_bars(&["<TripletFeel>Triplet8th</TripletFeel>", ""]);
    // Whole notes only: nothing to move, the second bar is straight.
    let a = import(
        &common::zip(
            &[("Content/score.gpif", swung.as_bytes())],
            common::Method::Stored,
        ),
        FileKind::GuitarPro7,
    );
    assert_eq!(a.feel, Feel::Straight);

    let all = common::gpif_bars(&["<TripletFeel>Triplet8th</TripletFeel>"]);
    let a = import(
        &common::zip(
            &[("Content/score.gpif", all.as_bytes())],
            common::Method::Stored,
        ),
        FileKind::GuitarPro7,
    );
    assert_eq!(a.feel, Feel::Shuffle);
}

#[test]
fn musicxml_swing_ratio() {
    let swing = |first: u32, second: u32, kind: &str| {
        format!("<direction><sound><swing><first>{first}</first><second>{second}</second>{kind}</swing></sound></direction>")
    };
    let a = musicxml(&swing(2, 1, "<swing-type>eighth</swing-type>"));
    assert_eq!(spans(&a), TRIPLET_BAR);
    assert_eq!(a.feel, Feel::Shuffle);

    // 3:1 is a dotted eighth and a sixteenth; the triplet click would not fit.
    let dotted = musicxml(&swing(3, 1, ""));
    assert_eq!(spans(&dotted)[1], (720, 960));
    assert_eq!(dotted.feel, Feel::Straight);

    let straight = musicxml("<sound><swing><straight/></swing></sound>");
    assert_eq!(spans(&straight), STRAIGHT_BAR);
}

#[test]
fn musescore_swing_from_text_or_style() {
    let text = r#"<StaffText><swing unit="eighth" ratio="67"/><text>Swing</text></StaffText>"#;
    let a = musescore("", text);
    assert_eq!(spans(&a)[1], (643, 960));
    assert_eq!(a.feel, Feel::Shuffle);

    let style = "<Style><swingUnit>eighth</swingUnit><swingRatio>60</swingRatio></Style>";
    let a = musescore(style, "");
    assert_eq!(spans(&a)[1], (576, 960));

    // A "straight" text switches the style off.
    let straight = r#"<StaffText><swing unit="" ratio="60"/><text>Straight</text></StaffText>"#;
    assert_eq!(spans(&musescore(style, straight)), STRAIGHT_BAR);
    assert_eq!(spans(&musescore("", "")), STRAIGHT_BAR);
}

/// A MuseScore piece in swing: a pickup of `len` with `count` eighths, then a bar of eighths.
fn with_pickup(len: &str, count: usize) -> Arrangement {
    let eighths = |count: usize| {
        "<Chord><durationType>eighth</durationType><Note><pitch>28</pitch></Note></Chord>"
            .repeat(count)
    };
    let text = format!(
        r#"<museScore version="4.70"><Score><Style><swingUnit>eighth</swingUnit><swingRatio>67</swingRatio></Style><Part id="1"><Staff/><trackName>Bass</trackName></Part><Staff id="1"><Measure len="{len}"><voice><TimeSig><sigN>4</sigN><sigD>4</sigD></TimeSig>{}</voice></Measure><Measure><voice>{}</voice></Measure></Staff></Score></museScore>"#,
        eighths(count),
        eighths(8),
    );
    import(text.as_bytes(), FileKind::MuseScore)
}

/// Review #382: a pickup ends on a beat, it does not start on one. Three eighths moved the one
/// on the beat (0, 643, 960), a single one overlapped the next bar.
#[test]
fn a_pickup_swings_off_the_beat() {
    let three = with_pickup("3/8", 3);
    assert_eq!(
        spans(&three)[..4],
        [(163, 480), (480, 1123), (1123, 1440), (1440, 2083)]
    );
    // The count-in would count the shuffle in eighths.
    assert_eq!(three.feel, Feel::Straight);

    let one = with_pickup("1/8", 1);
    assert_eq!(spans(&one)[..2], [(163, 480), (480, 1123)]);
}

/// The same pickup in MusicXML stayed a full bar with its notes at the front.
#[test]
fn a_musicxml_pickup_may_be_eighths() {
    let eighths = |count: usize| {
        "<note><pitch><step>E</step><octave>1</octave></pitch><duration>1</duration></note>"
            .repeat(count)
    };
    let text = format!(
        r#"<?xml version="1.0"?><score-partwise><part-list><score-part id="P1"><part-name>Bass</part-name></score-part></part-list><part id="P1"><measure number="0" implicit="yes"><attributes><divisions>2</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes><sound><swing><first>2</first><second>1</second></swing></sound>{}</measure><measure number="1">{}</measure></part></score-partwise>"#,
        eighths(3),
        eighths(8),
    );
    let a = import(text.as_bytes(), FileKind::MusicXml);
    assert_eq!(
        spans(&a)[..4],
        [(160, 480), (480, 1120), (1120, 1440), (1440, 2080)]
    );
}

/// Review #382: a lone eighth in a short-long feel would sound before the piece; the import
/// panicked with "attempt to subtract with overflow". It starts with the piece instead.
#[test]
fn a_short_long_pickup_stays_in_the_piece() {
    let text = r#"<?xml version="1.0"?><score-partwise><part-list><score-part id="P1"><part-name>Bass</part-name></score-part></part-list><part id="P1"><measure number="0" implicit="yes"><attributes><divisions>2</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes><sound><swing><first>1</first><second>3</second></swing></sound><note><pitch><step>E</step><octave>1</octave></pitch><duration>1</duration></note></measure><measure number="1"><note><pitch><step>E</step><octave>1</octave></pitch><duration>8</duration></note></measure></part></score-partwise>"#;
    let a = import(text.as_bytes(), FileKind::MusicXml);
    assert_eq!(spans(&a), [(0, 480), (480, 4320)]);
}

/// Review #382: the mark may stand in any part, as in MuseScore files.
#[test]
fn musicxml_takes_the_swing_of_another_part() {
    let bar = |extra: &str| {
        format!(
            r#"<measure number="1"><attributes><divisions>2</divisions></attributes>{extra}{}</measure>"#,
            "<note><pitch><step>E</step><octave>1</octave></pitch><duration>1</duration></note>"
                .repeat(8)
        )
    };
    let swing = "<sound><swing><first>2</first><second>1</second></swing></sound>";
    let text = format!(
        r#"<?xml version="1.0"?><score-partwise><part-list><score-part id="P1"><part-name>Bass</part-name></score-part><score-part id="P2"><part-name>Sax</part-name></score-part></part-list><part id="P1">{}</part><part id="P2">{}</part></score-partwise>"#,
        bar(""),
        bar(swing),
    );
    let a = import(text.as_bytes(), FileKind::MusicXml);
    assert_eq!(spans(&a)[1], (640, 960));
    assert_eq!(a.feel, Feel::Shuffle);
}

/// The score shows eighths as written, whatever they sound like.
#[test]
fn swung_notes_keep_their_written_place() {
    let bar: &[i8] = &[EIGHTH, EIGHTH, QUARTER, -1];
    let a = gp(&[(1, bar), (1, bar)]);
    let written: Vec<u64> = a
        .notes
        .iter()
        .map(|n| a.written_tick(n.start_ticks))
        .collect();
    assert_eq!(written, [0, 480, 960, 1920, 3840, 4320, 4800, 5760]);
}
