//! German note names and the words a beginner meets (`planung/qa/RUNDE-2.md`, Q2-09;
//! `planung/qa/RUNDE-1.md`, Q1-22).

use super::*;
use kontra_session::{DetunedString, Intonation, IntonationPart, Summary};
use serde_json::{json, Value};

/// A core that speaks German.
fn german(name: &str) -> (Core, PathBuf) {
    let dir = temp_dir(name);
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    (core, dir)
}

fn parse(text: &str) -> Value {
    text.parse().unwrap()
}

/// The tuner said "H0", tabs and fretboard "B" for the same string.
#[test]
fn string_names_are_german() {
    let (mut core, dir) = german("plain-strings");
    core.reconfigure(|s| s.strings = 5);
    core.open(&demo()).unwrap();

    let names = parse(&core.string_names_json());
    assert_eq!(names, json!(["H", "E", "A", "D", "G"]));
    let _ = std::fs::remove_dir_all(dir);
}

/// The summary named the low string "B" too.
#[test]
fn summary_names_strings_in_german() {
    let (mut core, dir) = german("plain-summary");
    core.reconfigure(|s| s.strings = 5);
    core.open(&demo()).unwrap();
    let a = core.arrangement().unwrap().clone();
    let mut s = Summary::from_results(&[], &a);
    let part = |string: u8| IntonationPart {
        string,
        first_fret: 5,
        last_fret: 9,
        intonation: Intonation {
            mean_cent: -12.0,
            spread_cent: 10.0,
        },
    };
    s.off_pitch = 2;
    s.intonation = Some(part(0).intonation);
    s.intonation_parts = vec![part(0), part(1)];
    s.detuned = Some(DetunedString {
        string: 0,
        mean_cent: 15.0,
    });

    let v = parse(&core.summary_json(&s, &[], &[]));
    let first = v["intonationParts"][0].as_str().unwrap();
    assert!(first.starts_with("H-Saite"), "{first}");
    let detuned = v["detunedText"].as_str().unwrap();
    assert!(detuned.starts_with("Die H-Saite"), "{detuned}");
    let _ = std::fs::remove_dir_all(dir);
}

/// "Bm7♭5" meant H, "B♭maj7" stood under "II-V-I in B".
#[test]
fn chord_symbols_are_german() {
    let (mut core, dir) = german("plain-chords");
    let mut a = arrangement(&[(0, 4 * Q, 34), (4 * Q, 4 * Q, 34)]);
    for (tick, name) in [(0, "Bm7b5"), (2 * Q, "Bbmaj7/Bb"), (4 * Q, "B♭7/B")] {
        a.markers.push(kontra_model::Marker {
            tick,
            name: name.into(),
            kind: kontra_model::MarkerKind::Chord,
        });
    }
    core.loaded = Some(Loaded {
        path: dir.join("x.musicxml"),
        full: a.clone(),
        arrangement: a,
        tracks: Vec::new(),
        track: 0,
    });

    let bars = parse(&core.bars_json());
    assert_eq!(bars[0]["chord"], "Hm7b5");
    assert_eq!(bars[1]["chord"], "B7/H");
    let staff = parse(&core.staff_json());
    assert_eq!(staff["chords"][0]["text"], "Bmaj7/B");
    // The piece keeps its own spelling: only what is shown changes.
    assert_eq!(core.arrangement().unwrap().markers[0].name, "Bm7b5");
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-22: 152 pieces without a level; the levels stood under "exercises" only.
#[test]
fn library_shows_the_level_of_bundled_exercises() {
    let (core, dir) = german("plain-levels");

    let view = parse(&core.library_json("all", "title:asc", "none", ""));
    let rows = view["rows"].as_array().unwrap();
    let bundled: Vec<&Value> = rows.iter().filter(|r| r["origin"] == "exercise").collect();
    assert!(!bundled.is_empty());
    for row in &bundled {
        let level = row["level"].as_str().unwrap_or_default();
        assert!(level.starts_with("Stufe "), "{row}");
    }
    assert!(bundled.iter().any(|r| r["level"] == "Stufe 1: Einstieg"));
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-21: the words stood where a beginner first meets them, with nothing on what they mean.
#[test]
fn beginner_words_are_explained() {
    let (core, dir) = german("plain-words");
    let explains = [
        ("mode.workshop.hint", "Takte (kurze Abschnitte"),
        ("mode.workshop.hint", "Schleife, also immer wieder"),
        ("songmap.hint", "Takt (kurzer Abschnitt"),
        ("songmap.hint", "Schleife: Sie laufen immer wieder"),
        ("view.lane.hint", "Saiten als Bahnen"),
        ("mixer.button.hint", "wie laut"),
        ("exercises.bundled.hint", "„Viertel“ heißt"),
        ("exercises.bundled.hint", "„I-IV-V“"),
        ("setup.level.hint", "(dB)"),
        ("calibration.hint", "zum Einzählen (Vorzähler)"),
        ("nav.monitor.hint", "Begrenzer (fängt"),
        ("nav.monitor.hint.jack", "Begrenzer (fängt"),
    ];
    for (key, words) in explains {
        let text = core.tr(key, &[]);
        assert!(text.contains(words), "{key}: {text}");
    }
    // A built-in jack has no interface and no direct monitor to switch off.
    let jack = core.tr("nav.monitor.hint.jack", &[]);
    assert!(!jack.contains("Direktmonitor"), "{jack}");
    let _ = std::fs::remove_dir_all(dir);
}
