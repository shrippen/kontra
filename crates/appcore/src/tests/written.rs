//! What the file writes and the views keep: note names, triplets, fingering (QA Q2).

use super::*;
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

/// Q2-11: written fingering was dropped.
#[test]
fn written_fingering_reaches_the_views() {
    let fingering = |f: &str| {
        format!("<notations><technical><fingering>{f}</fingering></technical></notations>")
    };
    let c = "<step>C</step><octave>2</octave>";
    let content = note(c, 12, &fingering("4")) + &note(c, 12, &fingering("T")) + &note(c, 24, "");
    let (notes, staff) = open_score("fingering", &content);
    for list in [&notes, &staff["notes"]] {
        assert_eq!(
            values(list, "finger"),
            [&Value::from("4"), &Value::from("T"), &Value::Null],
            "{list}"
        );
    }
}

/// The staff draws hammer-on and pull-off slurs only between notes of one string.
#[test]
fn staff_notes_name_their_string() {
    let content = note("<step>C</step><octave>2</octave>", 48, "");
    let (notes, staff) = open_score("strings", &content);
    assert_eq!(values(&staff["notes"], "string"), values(&notes, "string"));
}
