//! What the file writes and the views keep: note names, triplets, fingering (QA Q2).

use super::*;
use crate::notation::staff;
use serde_json::Value;

const HEAD: &str = r#"<?xml version="1.0"?><score-partwise><part-list><score-part id="P1"><part-name>Bass</part-name></score-part></part-list><part id="P1">"#;

/// `notes_json` and `staff_json` of a one-part score in 4/4 with twelve divisions a quarter.
fn open_score(name: &str, content: &str) -> (Value, Value) {
    let text = format!(
        r#"{HEAD}<measure number="1"><attributes><divisions>12</divisions></attributes>{content}</measure></part></score-partwise>"#
    );
    let dir = temp_dir(name);
    let file = dir.join("written.musicxml");
    std::fs::write(&file, text).unwrap();
    let mut core = Core::new(&dir, QaOptions::default());
    core.open(&file).unwrap();
    let notes = serde_json::from_str(&core.notes_json()).unwrap();
    let staff = serde_json::from_str(&core.staff_json()).unwrap();
    let _ = std::fs::remove_dir_all(dir);
    (notes, staff)
}

fn note(pitch: &str, duration: u8, extra: &str) -> String {
    format!("<note><pitch>{pitch}</pitch><duration>{duration}</duration>{extra}</note>")
}

fn values<'a>(list: &'a Value, key: &str) -> Vec<&'a Value> {
    list.as_array().unwrap().iter().map(|n| &n[key]).collect()
}

fn beats(list: &Value) -> Vec<f64> {
    let thousandth = |v: &Value| (v.as_f64().unwrap() * 1000.0).round() / 1000.0;
    values(list, "beats").into_iter().map(thousandth).collect()
}

/// Q2-02: a written F sharp stood on the staff as G flat.
#[test]
fn notes_keep_their_written_names() {
    let content = note("<step>F</step><alter>1</alter><octave>2</octave>", 12, "")
        + &note("<step>G</step><alter>-1</alter><octave>2</octave>", 12, "")
        + &note("<step>C</step><octave>2</octave>", 24, "");
    let (notes, staff) = open_score("spelled", &content);
    for list in [&notes, &staff["notes"]] {
        assert_eq!(values(list, "letter"), [3, 4, 0], "{list}");
        assert_eq!(values(list, "alter"), [1, -1, 0], "{list}");
    }
}

/// Q2-03: eighth, quarter and sixteenth triplets looked like sixteenths.
#[test]
fn triplets_keep_their_length() {
    let c = "<step>C</step><octave>2</octave>";
    // Beat 1: eighth triplet, its middle a rest. Beats 2: sixteenth triplets and an eighth
    // triplet. Beats 3 and 4: quarter triplets.
    let content = note(c, 4, "")
        + "<note><rest/><duration>4</duration></note>"
        + &note(c, 4, "")
        + &note(c, 2, "").repeat(3)
        + &note(c, 2, "").repeat(3)
        + &note(c, 8, "").repeat(3);
    let (notes, staff) = open_score("triplets", &content);
    let third = 0.333;
    let sixth = 0.167;
    let mut expected = vec![third, third];
    expected.extend([sixth; 6]);
    expected.extend([0.667; 3]);
    assert_eq!(beats(&notes), expected);
    assert_eq!(beats(&staff["notes"]), expected);
    assert_eq!(beats(&staff["rests"]), [third]);
}

/// A four-string tab staff, open strings by step and alter, lowest first.
fn tuning(strings: [(&str, i8); 4]) -> String {
    let lines: String = (1..)
        .zip(strings)
        .map(|(line, (step, alter))| {
            let octave = if line < 3 { 1 } else { 2 };
            format!(r#"<staff-tuning line="{line}"><tuning-step>{step}</tuning-step><tuning-alter>{alter}</tuning-alter><tuning-octave>{octave}</tuning-octave></staff-tuning>"#)
        })
        .collect();
    format!("<attributes><staff-details>{lines}</staff-details></attributes>")
}

fn standard() -> String {
    tuning([("E", 0), ("A", 0), ("D", 0), ("G", 0)])
}

/// A crotchet on the A string (MusicXML string 3) with a written finger.
fn fingered(pitch: &str, fret: u8, finger: &str) -> String {
    let technical = format!("<string>3</string><fret>{fret}</fret><fingering>{finger}</fingering>");
    note(
        pitch,
        12,
        &format!("<notations><technical>{technical}</technical></notations>"),
    )
}

const C2: &str = "<step>C</step><octave>2</octave>";

/// Q2-11: written fingering was dropped.
#[test]
fn written_fingering_reaches_the_views() {
    let content = standard() + &fingered(C2, 3, "4") + &fingered(C2, 3, "T") + &note(C2, 24, "");
    let (notes, staff) = open_score("fingering", &content);
    for list in [&notes, &staff["notes"]] {
        assert_eq!(
            values(list, "finger"),
            [&Value::from("4"), &Value::from("T"), &Value::Null],
            "{list}"
        );
    }
}

/// A finger belongs to the file's string and fret: none on an open string, none where Kontra
/// chose the place itself (no tab in the file).
#[test]
fn fingers_stay_with_the_files_tab() {
    let with = |finger: &str| {
        format!("<notations><technical><fingering>{finger}</fingering></technical></notations>")
    };
    let untabbed = note("<step>A</step><octave>1</octave>", 12, &with("1"))
        + &note("<step>D</step><octave>2</octave>", 36, &with("4"));
    let open = standard() + &fingered("<step>A</step><octave>1</octave>", 0, "1");

    for (name, content) in [("untabbed", untabbed), ("open", open)] {
        let (notes, _) = open_score(name, &content);
        for note in notes.as_array().unwrap() {
            assert_eq!(note["finger"], Value::Null, "{name}: {notes}");
        }
    }
}

/// The footer said "index finger at fret 3" and "finger 4" for G1 on the 3rd fret.
#[test]
fn the_hand_follows_the_written_finger() {
    let e_string = |pitch: &str, fret: u8, finger: &str| {
        fingered(pitch, fret, finger).replace("<string>3</string>", "<string>4</string>")
    };
    // 4 on fret 3 puts the index finger on no fret; 3 on fret 5 puts it on the 3rd.
    let content = standard()
        + &e_string("<step>G</step><octave>1</octave>", 3, "4")
        + &e_string("<step>A</step><octave>1</octave>", 5, "3")
        + &note("<step>G</step><octave>1</octave>", 24, "");
    let (notes, _) = open_score("hand", &content);
    assert_eq!(values(&notes, "position"), [0, 3, 3], "{notes}");
}

/// Q2-03: a note played freely with the length of a triplet made unreadable rests.
#[test]
fn a_stray_length_is_no_triplet() {
    let a = arrangement(&[(1003, 320, 33), (2 * Q, Q, 33)]);
    let drawn = staff(&a);
    assert_eq!(beats(&drawn["notes"]), [0.25, 1.0]);
    assert_eq!(beats(&drawn["rests"]), [1.0, 0.5, 1.0]);
}

/// A shuffle's beat of an eighth and three sixteenth triplets adds up.
#[test]
fn a_shuffle_keeps_sixteenth_triplets() {
    let sixth = Q / 6;
    let mut a = arrangement(&[
        (0, Q / 2, 33),
        (3 * sixth, sixth, 33),
        (4 * sixth, sixth, 33),
        (5 * sixth, sixth, 33),
    ]);
    a.feel = kontra_model::Feel::Shuffle;
    assert_eq!(beats(&staff(&a)["notes"]), [0.5, 0.167, 0.167, 0.167]);
}

/// The staff of every bundled exercise: (file name, arrangement, staff).
fn exercises() -> Vec<(String, Arrangement, Value)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/exercises");
    let mut out = Vec::new();
    for folder in std::fs::read_dir(root).unwrap().flatten() {
        let Ok(files) = std::fs::read_dir(folder.path()) else {
            continue;
        };
        for file in files.flatten() {
            let imported = kontra_session::import_file(&file.path()).unwrap();
            let a = imported.arrangement(0).unwrap();
            let drawn = staff(&a);
            out.push((file.file_name().to_string_lossy().into_owned(), a, drawn));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Beats of the notes (a chord once) and rests in each bar, where they do not fill it.
fn uneven_bars(a: &Arrangement, drawn: &Value) -> Vec<(usize, f64)> {
    let mut sums = vec![0.0; a.bars.len()];
    let mut last = None;
    for (note, shown) in a.notes.iter().zip(drawn["notes"].as_array().unwrap()) {
        if last != Some(note.start_ticks) {
            let bar = a.bar_at(a.written_tick(note.start_ticks)).unwrap();
            sums[bar] += shown["beats"].as_f64().unwrap();
        }
        last = Some(note.start_ticks);
    }
    for rest in drawn["rests"].as_array().unwrap() {
        let time = rest["time"].as_f64().unwrap() + 1e-6;
        let bar = a
            .bars
            .partition_point(|b| a.tempo.seconds_at(b.start_ticks) <= time);
        sums[bar - 1] += rest["beats"].as_f64().unwrap();
    }
    sums.into_iter()
        .zip(&a.bars)
        .enumerate()
        .filter(|(_, (sum, bar))| (sum - bar.signature.bar_ticks() as f64 / Q as f64).abs() > 1e-3)
        .map(|(i, (sum, _))| (i + 1, sum))
        .collect()
}

/// Q2-03: the exercises release every note a sixteenth of its length early; triplets still
/// read as triplets, straight exercises stay on the sixteenth grid and every bar adds up.
#[test]
fn bundled_exercises_add_up() {
    let all = exercises();
    assert!(all.len() > 100);
    let mut uneven = Vec::new();
    for (name, a, drawn) in &all {
        let bars = uneven_bars(a, drawn);
        if !bars.is_empty() {
            uneven.push((name, bars[0], bars.len()));
        }
        let lengths = [beats(&drawn["notes"]), beats(&drawn["rests"])].concat();
        let triplets = lengths.iter().any(|b| (b * 4.0).fract().abs() > 0.01);
        let may = name.contains("Triolen") || name.contains("Shuffle") || name.contains("Stück");
        assert!(may || !triplets, "{name}");
        if name.starts_with("74 ") || name.starts_with("97 ") {
            // Twelve bars of triplets and a closing note.
            let notes = beats(&drawn["notes"]);
            let played = &notes[..notes.len() - 1];
            assert!(played.iter().all(|b| *b == 0.333), "{name}: {notes:?}");
        }
    }
    assert!(uneven.is_empty(), "{uneven:#?}");
}

/// The staff draws hammer-on and pull-off slurs only between notes of one string.
#[test]
fn staff_notes_name_their_string() {
    let content = note("<step>C</step><octave>2</octave>", 48, "");
    let (notes, staff) = open_score("strings", &content);
    assert_eq!(values(&staff["notes"], "string"), values(&notes, "string"));
}

/// Notes of `length` ticks every `step` ticks from tick 0, `count` of them.
fn even(step: u64, count: u64, length: u64) -> Vec<(u64, u64, u8)> {
    (0..count).map(|i| (i * step, length, 33)).collect()
}

/// Q2-03: played short on the beat, straight notes turned into triplets by their ends alone.
#[test]
fn short_straight_notes_stay_straight() {
    // Lengths as in a MIDI file with 96 ticks a quarter (10 of ours each).
    let cases = [
        (even(Q, 4, 800), 0.75, 0.25),
        (even(2 * Q, 2, 1600), 1.75, 0.25),
        (even(Q / 2, 8, 320), 0.25, 0.25),
        (even(Q, 4, 640), 0.75, 0.25),
    ];
    for (notes, note, rest) in cases {
        let drawn = staff(&arrangement(&notes));
        assert_eq!(beats(&drawn["notes"]), vec![note; notes.len()]);
        assert_eq!(beats(&drawn["rests"]), vec![rest; notes.len()]);
    }
}

/// Every length of straight quarters and eighths, alone and before a triplet beat: each bar
/// holds four beats and no straight note reads as a triplet.
#[test]
fn every_length_adds_up() {
    let triplet = [
        (3 * Q, 300, 33),
        (3 * Q + Q / 3, 300, 33),
        (3 * Q + 2 * Q / 3, 300, 33),
    ];
    let mut failed = Vec::new();
    for length in (1..=96).map(|l| l * 10) {
        for (step, per_beat) in [(Q, 1), (Q / 2, 2)] {
            if length > step {
                continue;
            }
            for straight_beats in [4, 3] {
                let mut notes = even(step, straight_beats * per_beat, length);
                if straight_beats == 3 {
                    notes.extend(triplet);
                }
                let a = arrangement(&notes);
                let drawn = staff(&a);
                let straight = beats(&drawn["notes"]);
                let straight = &straight[..(straight_beats * per_beat) as usize];
                let thirds = straight.iter().any(|b| (b * 4.0).fract().abs() > 0.01);
                let uneven = uneven_bars(&a, &drawn);
                if thirds || !uneven.is_empty() {
                    failed.push((step, length, straight_beats, thirds, uneven));
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{}: {:?}",
        failed.len(),
        &failed[..failed.len().min(8)]
    );
}

/// What `tst_writtennotes.qml` draws: the views' test data, straight from the file through the
/// core. In F major, a written F sharp (guessed: G flat), an eighth triplet and two crotchets.
#[test]
fn the_views_get_what_the_file_writes() {
    let content = "<attributes><key><fifths>-1</fifths></key></attributes>".to_string()
        + &standard()
        + &note("<step>F</step><alter>1</alter><octave>2</octave>", 12, "")
        + &note(C2, 4, "").repeat(3)
        + &note(C2, 12, "").repeat(2);
    let (notes, staff) = open_score("views", &content);
    let drawn = serde_json::json!({ "notes": notes, "staff": staff });
    let fixture = include_str!("../../../app/qml/tests/data/written.json");
    let fixture: Value = serde_json::from_str(fixture).unwrap();
    assert_eq!(drawn, fixture, "{drawn}");
}
