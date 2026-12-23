//! Notation: bars, staff, rests, hand positions, note names.

use super::*;
use crate::notation::{hand_positions, is_chord_name, staff, written_beats};
use crate::summary::hardest_notes;

#[test]
fn written_beats_round_to_sixteenths() {
    let q = kontra_model::TICKS_PER_QUARTER;
    assert_eq!(written_beats(q / 2 - 40), 0.5);
    assert_eq!(written_beats(q), 1.0);
    assert_eq!(written_beats(10), 0.25);
}

#[test]
fn hardest_notes_put_misses_before_timing() {
    let note = |severity: u8, offset: f64| json!({ "severity": severity, "offsetMs": offset });
    let notes = [
        note(0, 5.0),
        note(1, -40.0),
        note(3, 0.0),
        note(1, 60.0),
        note(2, 10.0),
    ];
    let hard = hardest_notes(&notes);
    let order: Vec<f64> = hard
        .iter()
        .map(|n| n["offsetMs"].as_f64().unwrap())
        .collect();
    assert_eq!(order, [0.0, 10.0, 60.0, -40.0]);
}

fn positions_of(frets: &[u8]) -> Vec<u8> {
    let notes: Vec<_> = frets
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let mut n = kontra_model::Note::new(i as u64 * Q, Q, kontra_model::Pitch(40));
            n.fret = Some(*f);
            n
        })
        .collect();
    hand_positions(&notes)
}

#[test]
fn hand_stays_while_notes_fit_and_shifts_ahead() {
    assert_eq!(positions_of(&[3, 5, 0, 6]), [3, 3, 3, 3]);
    // 7 does not fit 3–6; 6–9 holds it and the notes after it.
    assert_eq!(positions_of(&[3, 5, 7, 9, 7]), [3, 3, 6, 6, 6]);
    // Open strings first: the hand waits for the first fretted note.
    assert_eq!(positions_of(&[0, 0, 2, 4]), [2, 2, 2, 2]);
    // Nothing to fret, no position (QA Q1-06).
    assert_eq!(positions_of(&[0, 0]), [0, 0]);
}

#[test]
fn bars_carry_repeat_signs_and_endings() {
    let mut a = arrangement(&[(0, 4 * Q, 34), (4 * Q, 4 * Q, 34)]);
    a.bars[0].repeat_open = true;
    a.bars[1].repeat_close = true;
    a.bars[1].endings = 0b11;
    let dir = temp_dir("repeats");
    let mut core = Core::new(&dir, QaOptions::default());
    core.loaded = Some(Loaded {
        path: dir.join("x.mid"),
        full: a.clone(),
        arrangement: a,
        tracks: Vec::new(),
        track: 0,
    });
    let bars: serde_json::Value = serde_json::from_str(&core.bars_json()).unwrap();
    assert_eq!(bars[0]["repeatStart"], true);
    assert_eq!(bars[0]["repeatEnd"], false);
    assert_eq!(bars[1]["repeatEnd"], true);
    assert_eq!(bars[1]["endings"], json!([1, 2]));
}

/// QA 27.10. (M5): a chord symbol the file marks as one shows, also a plain triad ("C"),
/// which as a MIDI marker could be a rehearsal mark.
#[test]
fn bars_carry_chord_symbols() {
    let mut a = arrangement(&[(0, 4 * Q, 34), (4 * Q, 4 * Q, 34)]);
    a.markers.push(kontra_model::Marker {
        tick: 0,
        name: "C".into(),
        kind: kontra_model::MarkerKind::Chord,
    });
    a.markers.push(kontra_model::Marker {
        tick: 4 * Q,
        name: "A".into(),
        kind: kontra_model::MarkerKind::Section,
    });
    a.markers.push(kontra_model::Marker {
        tick: 2 * Q,
        name: "Bbm7".into(),
        kind: kontra_model::MarkerKind::Chord,
    });
    let dir = temp_dir("chords");
    let mut core = Core::new(&dir, QaOptions::default());
    core.loaded = Some(Loaded {
        path: dir.join("x.musicxml"),
        full: a.clone(),
        arrangement: a,
        tracks: Vec::new(),
        track: 0,
    });
    let bars: serde_json::Value = serde_json::from_str(&core.bars_json()).unwrap();
    assert_eq!(bars[0]["chord"], "C");
    assert_eq!(bars[1]["chord"], serde_json::Value::Null);
    // Within a bar: for the staff's own chord list.
    let staff = staff(core.arrangement().unwrap());
    assert_eq!(staff["chords"][0]["text"], "Bbm7");
    assert_eq!(staff["chords"].as_array().map(Vec::len), Some(1));
    let _ = std::fs::remove_dir_all(dir);
}

/// Rehearsal marks (LH-BIB-12, J10, Kante 1.50): the parts that begin in a bar, also
/// several, e.g. a MIDI file with "Chorus" and "B" in one bar; a chord name is none.
#[test]
fn bars_carry_sections() {
    let mut a = arrangement(&[(0, 4 * Q, 34), (4 * Q, 4 * Q, 34), (8 * Q, 4 * Q, 34)]);
    for (tick, name) in [
        (0, "Intro"),
        (4 * Q, "Chorus"),
        (5 * Q, "B"),
        (8 * Q, "Am7"),
    ] {
        a.markers.push(kontra_model::Marker {
            tick,
            name: name.into(),
            kind: kontra_model::MarkerKind::Section,
        });
    }
    let dir = temp_dir("sections");
    let mut core = Core::new(&dir, QaOptions::default());
    core.loaded = Some(Loaded {
        path: dir.join("x.mid"),
        full: a.clone(),
        arrangement: a,
        tracks: Vec::new(),
        track: 0,
    });
    let bars: serde_json::Value = serde_json::from_str(&core.bars_json()).unwrap();
    assert_eq!(bars[0]["section"], serde_json::json!(["Intro"]));
    assert_eq!(bars[1]["section"], serde_json::json!(["Chorus", "B"]));
    assert_eq!(bars[2]["section"], serde_json::Value::Null);

    // Review #174: a generated piece names its parts in the UI's language.
    let pop = Core::exercise_spec("song", "pop", "", 7, 90.0, "", PieceVariety::default()).unwrap();
    let piece = core.generate_exercise(&pop).unwrap();
    core.open(&piece).unwrap();
    let parts = |core: &Core| {
        let bars: Vec<serde_json::Value> = serde_json::from_str(&core.bars_json()).unwrap();
        bars.iter()
            .filter_map(|b| b["section"].as_array().cloned())
            .flatten()
            .filter_map(|n| n.as_str().map(str::to_string))
            .collect::<Vec<_>>()
    };
    core.update_settings(|s| s.language = Some("en".into()));
    assert_eq!(parts(&core)[..3], ["Intro", "Verse", "Chorus"]);
    core.update_settings(|s| s.language = Some("de".into()));
    assert_eq!(parts(&core)[..3], ["Intro", "Strophe", "Refrain"]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn staff_shows_the_key_of_the_first_bar() {
    let mut a = arrangement(&[(0, 4 * Q, 34), (4 * Q, 4 * Q, 34)]);
    a.bars[0].key_fifths = -2;
    a.bars[1].key_fifths = 1;
    assert_eq!(staff(&a)["keyFifths"], -2);
}

/// Rests as (start in quarters, length in quarters); 120 BPM: a quarter is 0.5 s.
fn rests_of(a: &Arrangement) -> Vec<(f64, f64)> {
    let value = staff(a);
    let rests = value["rests"].as_array().unwrap();
    rests
        .iter()
        .map(|r| {
            let time = r["time"].as_f64().unwrap();
            (time * 2.0, r["beats"].as_f64().unwrap())
        })
        .collect()
}

#[test]
fn staff_rests_fill_gaps_on_their_beat() {
    // | q q q - | q - - - | (empty) | q |
    let a = arrangement(&[
        (0, Q, 28),
        (Q, Q, 30),
        (2 * Q, Q, 31),
        (4 * Q, Q, 33),
        (12 * Q, Q, 35),
    ]);
    assert_eq!(
        rests_of(&a),
        [
            (3.0, 1.0),
            (5.0, 1.0),
            (6.0, 2.0),
            (8.0, 4.0),
            (13.0, 1.0),
            (14.0, 2.0)
        ]
    );
}

#[test]
fn staff_rests_ignore_short_played_notes_and_triplets() {
    // Staccato eighths (played 400 of 480 ticks), quarter triplets, a rest on beat 4.
    let t = Q * 2 / 3;
    let a = arrangement(&[
        (0, 400, 28),
        (Q / 2, 400, 30),
        (Q, t, 31),
        (Q + t, t, 33),
        (Q + 2 * t, t, 35),
    ]);
    assert_eq!(rests_of(&a), [(3.0, 1.0)]);
}

#[test]
fn staff_ties_start_at_the_note_before_the_continuation() {
    // G1 on beat 4 tied over the bar line; Kontra marks the second G1, Kante the first.
    let mut a = arrangement(&[(0, 3 * Q, 28), (3 * Q, Q, 31), (4 * Q, Q, 31)]);
    a.notes[2].tied = true;
    let value = staff(&a);
    let ties: Vec<bool> = value["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["tied"].as_bool().unwrap())
        .collect();
    assert_eq!(ties, [false, true, false]);
}

#[test]
fn staff_writes_bass_an_octave_up() {
    // B0 (MIDI 23) is written as B1 (35).
    let a = arrangement(&[(0, 4 * Q, 23)]);
    assert_eq!(staff(&a)["notes"][0]["midi"], 35);
}

#[test]
fn note_names_follow_the_language() {
    let dir = temp_dir("names");
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    assert_eq!(core.note_label("B1"), "H1");
    assert_eq!(core.note_label("A#1"), "A♯1");
    assert_eq!(core.note_label("E2"), "E2");
    core.update_settings(|s| s.language = Some("en".into()));
    assert_eq!(core.note_label("B1"), "B1");
    let _ = std::fs::remove_dir_all(dir);
}

/// Wait mode (J-B2): the string by its name, not a number counted from the low string, and
/// after a wrong note what was played.
#[test]
fn wait_text_names_string_and_played_note() {
    let dir = temp_dir("wait");
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    core.open(&demo()).unwrap();
    let a = core.arrangement().unwrap().clone();
    let (index, n) = a
        .notes
        .iter()
        .enumerate()
        .find(|(_, n)| n.string.is_some())
        .unwrap();
    let open = a.instrument.tuning.strings[usize::from(n.string.unwrap())]
        .name()
        .to_string();
    let text = core.wait_text(index, None).unwrap();
    assert!(text.contains(&format!("{open}-Saite")), "{text}");
    let played = f64::from(n.pitch.0) + 1.0;
    let text = core.wait_text(index, Some(played)).unwrap();
    let played_name = core.note_label(&kontra_model::Pitch(n.pitch.0 + 1).to_string());
    assert!(text.contains(&played_name), "{text}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Kante 1.27: chord markers become chord symbols, section names do not.
#[test]
fn chord_names_are_told_from_sections() {
    for chord in [
        "Cm", "Am7", "F#m7b5", "Bbmaj7", "G7/B", "Dsus4", "Edim", "C(add9)", "E7",
    ] {
        assert!(is_chord_name(chord), "{chord}");
    }
    for section in ["Chorus", "Bridge", "A", "Bb", "Intro", "Verse 1", "Coda"] {
        assert!(!is_chord_name(section), "{section}");
    }
}

/// German writes B for B♭ and H for B: "Bb" must become "B", not "Hb".
#[test]
fn german_note_names() {
    let dir = temp_dir("names");
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    let names: Vec<String> = ["B1", "Bb", "B#", "A#2", "Bbm"]
        .iter()
        .map(|n| core.note_label(n))
        .collect();
    assert_eq!(names, ["H1", "B", "H♯", "A♯2", "Bm"]);
    core.update_settings(|s| s.language = Some("en".into()));
    assert_eq!(core.note_label("Bb"), "B♭");
    assert_eq!(core.note_label("Ebm"), "E♭m");
    let _ = std::fs::remove_dir_all(dir);
}

/// QA M7: off-pitch notes are told in cents but were ordered by their timing, so the list read
/// unsorted. Missed and wrong notes keep the piece's order.
#[test]
fn hardest_notes_rank_by_the_deviation_that_counts() {
    let note = |index: usize, severity: u8, offset: Option<f64>, cents: f64| json!({ "index": index, "severity": severity, "offsetMs": offset, "cents": cents });
    let notes = [
        note(0, 2, Some(30.0), 55.0),
        note(1, 2, Some(2.0), -90.0),
        note(2, 3, None, 0.0),
        note(3, 3, Some(80.0), 0.0),
        note(4, 1, Some(-70.0), 0.0),
        note(5, 1, Some(70.0), 0.0),
    ];
    let order: Vec<u64> = hardest_notes(&notes)
        .iter()
        .map(|n| n["index"].as_u64().unwrap())
        .collect();
    assert_eq!(order, [2, 3, 1, 0, 4]);
}

/// QA M12: a generated exercise's title came as written in the file ("in Bb"), which the
/// uppercase heading showed as "IN BB".
#[test]
fn generated_titles_spell_the_key_for_the_window() {
    let dir = temp_dir("printed-title");
    let mut core = Core::new(&dir, QaOptions::default());
    for (language, key, shown) in [("en", 10, "B♭"), ("de", 10, "B"), ("de", 11, "H")] {
        core.update_settings(|s| s.language = Some(language.into()));
        let spec = Core::exercise_spec("scale", "major", "", key, 60.0, "", Default::default());
        let path = core.generate_exercise(&spec.unwrap()).unwrap();
        core.open(&path).unwrap();

        let title = format!("Dur-Tonleiter in {shown} (60 BPM)");
        assert_eq!(core.loaded_title(), title);
        let recent: serde_json::Value = serde_json::from_str(&core.recent_json()).unwrap();
        assert_eq!(recent[0]["title"], title.as_str());
        // The file keeps the name it had, or its entry and results would be lost.
        let name = path.file_name().unwrap().to_string_lossy();
        assert!(!name.contains('♭'), "{name}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #403: nobody types "♭", so the search takes the key as a keyboard writes it.
#[test]
fn search_finds_a_key_typed_with_ascii_signs() {
    let dir = temp_dir("search-key");
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("en".into()));
    for (key, typed) in [(10, "Bb"), (6, "F#")] {
        let spec = Core::exercise_spec("scale", "major", "", key, 60.0, "", Default::default());
        let path = core.generate_exercise(&spec.unwrap()).unwrap();
        core.open(&path).unwrap();
        for query in [typed.to_string(), typed.replace('b', "♭").replace('#', "♯")] {
            let found: serde_json::Value =
                serde_json::from_str(&core.library_json("all", "title:asc", "none", &query))
                    .unwrap();
            let made = |row: &serde_json::Value| {
                row["title"].as_str().unwrap().starts_with("Dur-Tonleiter")
            };
            let rows = found["rows"].as_array().unwrap();
            assert!(rows.iter().any(made), "{query}: {found}");
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// A generated exercise shared as a package lies elsewhere; the player's own titles stay.
#[test]
fn shared_exercise_spells_its_key_too() {
    let dir = temp_dir("printed-shared");
    let core = Core::new(&dir, QaOptions::default());
    let shared = dir.join("packages").join("Scale").join("scale.mid");
    let shown = |path: &Path, title: &str| core.printed_title(path, title);

    let generated = "Dur-Tonleiter in Bbm (60 BPM)";
    assert!(!shown(&shared, generated).contains("Bb"));
    assert_eq!(shown(&shared, "Walk in Bb (Live)"), "Walk in Bb (Live)");
    assert_eq!(shown(Path::new("/music/a.mid"), generated), generated);
    let _ = std::fs::remove_dir_all(dir);
}

/// QA M14: a chord's root counts in any octave, so its answer names none ("E1 Moll").
#[test]
fn chord_answer_names_no_octave() {
    let dir = temp_dir("chord-octave");
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    let instrument = crate::instrument_from(&core.settings);
    let reveal = |core: &mut Core, kind| {
        let quiz = crate::ear::EarQuiz::new(kind, &instrument, Default::default(), 1, 0);
        let root = quiz.question.answer[0];
        core.ear = Some(quiz);
        let state: serde_json::Value =
            serde_json::from_str(&core.ear_answer(f64::from(root.0))).unwrap();
        (state["reveal"].as_str().unwrap().to_string(), root)
    };

    let (chord, root) = reveal(&mut core, crate::ear::EarKind::ChordRoot);
    let name = core.note_label(&root.name().to_string());
    assert!(chord.contains(&name), "{chord}");
    assert!(!chord.chars().any(|c| c.is_ascii_digit()), "{chord}");

    // An echo counts the octave, so it names it.
    let (echo, _) = reveal(&mut core, crate::ear::EarKind::Echo);
    assert!(echo.chars().any(|c| c.is_ascii_digit()), "{echo}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #382: a swung pair of an imported score was drawn as a dotted eighth and a
/// sixteenth, and the eighth rest in one as a sixteenth rest.
#[test]
fn swung_eighths_are_drawn_as_eighths() {
    let long = Q * 2 / 3;
    let mut a = arrangement(&[(0, long, 34), (long, Q - long, 34), (Q, long, 34)]);
    a.swung = vec![(long, Q / 2), (Q + long, Q + Q / 2)];
    let staff = staff(&a);
    let beats = |list: &str| -> Vec<f64> {
        let items = staff[list].as_array().unwrap();
        items.iter().map(|i| i["beats"].as_f64().unwrap()).collect()
    };
    assert_eq!(beats("notes"), [0.5, 0.5, 0.5]);
    assert_eq!(beats("rests")[0], 0.5);
}

/// A MusicXML bass part of 4/4 at 120 BPM from its measures' contents (6 divisions a quarter).
fn chart(name: &str, measures: &[String]) -> (Core, serde_json::Value) {
    let measures: String = measures
        .iter()
        .enumerate()
        .map(|(i, content)| format!(r#"<measure number="{i}">{content}</measure>"#))
        .collect();
    let text = format!(
        r#"<?xml version="1.0"?><score-partwise><part-list><score-part id="P1"><part-name>Bass</part-name></score-part></part-list><part id="P1">{measures}</part></score-partwise>"#
    );
    let dir = temp_dir(name);
    let file = dir.join("chart.musicxml");
    std::fs::write(&file, text).unwrap();
    let mut core = Core::new(&dir, QaOptions::default());
    core.open(&file).unwrap();
    let staff = serde_json::from_str(&core.staff_json()).unwrap();
    (core, staff)
}

fn xml_note(divisions: u32) -> String {
    format!("<note><pitch><step>E</step><octave>2</octave></pitch><duration>{divisions}</duration></note>")
}

fn xml_chord(step: &str) -> String {
    format!("<harmony><root><root-step>{step}</root-step></root><kind>minor</kind></harmony>")
}

const XML_HEAD: &str = "<attributes><divisions>6</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>";
const XML_SWING: &str = "<direction><sound><swing><first>2</first><second>1</second><swing-type>eighth</swing-type></swing></sound></direction>";

/// Chord symbols of the staff and note starts, in quarters (120 BPM).
fn quarters(staff: &serde_json::Value, list: &str) -> Vec<f64> {
    let items = staff[list].as_array().unwrap();
    let of = |i: &serde_json::Value| (i["time"].as_f64().unwrap() * 2.0 * 960.0).round() / 960.0;
    items.iter().map(of).collect()
}

/// #409: in a swung score a chord symbol on the "and" stood left of its note, at the written
/// eighth while the note had moved to the third triplet.
#[test]
fn chord_symbols_stand_over_their_swung_notes() {
    // C on 1, D on the "and", E on the second note of a triplet, F on 3.
    let bar = [
        xml_chord("C"),
        xml_note(3),
        xml_chord("D"),
        xml_note(3),
        xml_note(2),
        xml_chord("E"),
        xml_note(2),
        xml_note(2),
        xml_chord("F"),
        xml_note(12),
    ]
    .concat();

    let (_, swung) = chart("swung", &[format!("{XML_HEAD}{XML_SWING}{bar}")]);
    let notes = quarters(&swung, "notes");
    assert_eq!(notes[1], 0.6666666666666666, "the \"and\" swings");
    assert_eq!(quarters(&swung, "chords"), [notes[1], notes[3], notes[5]]);

    let (_, straight) = chart("straight", &[format!("{XML_HEAD}{bar}")]);
    assert_eq!(quarters(&straight, "chords")[0], 0.5);
    assert_eq!(
        quarters(&straight, "chords")[1..],
        quarters(&swung, "chords")[1..]
    );
}

/// As above for a pickup of one eighth: its chord is on the bar line in the file.
#[test]
fn a_swung_pickups_chord_follows_its_note() {
    let pickup = format!(
        "<attributes><divisions>6</divisions><time><beats>1</beats><beat-type>8</beat-type></time></attributes>{XML_SWING}{}{}",
        xml_chord("D"),
        xml_note(3)
    );
    let full = format!(
        "<attributes><time><beats>4</beats><beat-type>4</beat-type></time></attributes>{}{}",
        xml_chord("G"),
        xml_note(24)
    );

    let (core, staff) = chart("pickup", &[pickup, full]);

    let notes = quarters(&staff, "notes");
    assert!(notes[0] > 0.0, "the pickup swings: {notes:?}");
    // Once, over the note: not on the bar line as well.
    assert_eq!(quarters(&staff, "chords"), [notes[0]]);
    let bars: serde_json::Value = serde_json::from_str(&core.bars_json()).unwrap();
    assert_eq!(bars[0]["chord"], serde_json::Value::Null);
    assert_eq!(bars[1]["chord"], "Gm");
}
