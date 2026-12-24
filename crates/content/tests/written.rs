//! Written note names and fingering of MuseScore and Guitar Pro files (QA Q2-02, Q2-11).

// Test helpers outside #[test] functions may panic too.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::Method;
use kontra_content::{import_bytes, FileKind};
use kontra_model::{Arrangement, Spelling};

fn first_note(a: &Arrangement) -> (Option<Spelling>, Option<char>) {
    (a.notes[0].spelling, a.notes[0].finger)
}

#[test]
fn musescore_names_and_fingering() {
    // F sharp (tpc 20) with the index finger; the string number beside it is no finger.
    let note = "<pitch>30</pitch><tpc>20</tpc>\
        <Fingering><style>string_number</style><text>3</text></Fingering>\
        <Fingering><text>1</text></Fingering>\
        <fret>2</fret><string>3</string>";
    let text = format!(
        r#"<?xml version="1.0"?><museScore version="4.0"><Score><Part><Staff id="1"/><Instrument><StringData><frets>24</frets><string>28</string><string>33</string><string>38</string><string>43</string></StringData></Instrument><trackName>Bass</trackName></Part><Staff id="1"><Measure><voice><Chord><durationType>whole</durationType><Note>{note}</Note></Chord></voice></Measure></Staff></Score></museScore>"#
    );
    let imported = import_bytes(text.as_bytes(), FileKind::MuseScore).unwrap();
    let a = imported.arrangement(0).unwrap();
    assert_eq!(first_note(&a), (Spelling::new(3, 1), Some('1')));
}

#[test]
fn guitar_pro_names_and_fingering() {
    let plain = r#"<Note id="0"><Properties>"#;
    let written = r#"<Note id="0"><LeftFingering>M</LeftFingering><Properties><Property name="ConcertPitch"><Pitch><Step>A</Step><Accidental></Accidental><Octave>1</Octave></Pitch></Property>"#;
    let score = common::gpif().replace(plain, written);
    let data = common::zip(&[("Content/score.gpif", score.as_bytes())], Method::Stored);
    let imported = import_bytes(&data, FileKind::GuitarPro7).unwrap();
    let a = imported.arrangement(1).unwrap();
    assert_eq!(first_note(&a), (Spelling::new(5, 0), Some('2')));
}
