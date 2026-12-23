//! The bundled lessons (`lessons/`, LH-LRN-07 to -14): readable, consistent, video-free.

// Test helpers outside #[test] functions may panic too.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use kontra_content::exercise;
use kontra_content::lesson::{
    Block, ExerciseRef, Lang, LessonError, Lessons, Practice, Tones, Touch,
};

fn has_video(blocks: &[Block]) -> bool {
    blocks.iter().any(|b| match b {
        Block::Video { .. } => true,
        Block::Variant { blocks, .. } => has_video(blocks),
        _ => false,
    })
}

#[test]
fn bundled_lessons_fit_together() {
    let lessons = Lessons::bundled().unwrap();
    assert_eq!(lessons.check(), Vec::<String>::new());
    assert!(lessons.courses.iter().any(|c| c.id == "bass"));
}

/// Bundled courses never carry videos; only loaded ones may (owner, 25.10.2026).
#[test]
fn bundled_lessons_have_no_video() {
    let lessons = Lessons::bundled().unwrap();
    let docs = lessons
        .units
        .iter()
        .flat_map(|u| u.texts.values())
        .chain(lessons.terms.iter().flat_map(|t| t.texts.values()));
    for doc in docs {
        for page in &doc.pages {
            assert!(!has_video(&page.blocks), "video in {}", doc.title);
        }
    }
}

fn practices<'a>(blocks: &'a [Block], out: &mut Vec<&'a Practice>) {
    for block in blocks {
        match block {
            Block::Practice(p) => out.push(p),
            Block::Variant { blocks, .. } => practices(blocks, out),
            _ => {}
        }
    }
}

/// Every bundled exercise a lesson or finale names exists in the plan.
#[test]
fn practice_names_existing_exercises() {
    let lessons = Lessons::bundled().unwrap();
    let plan = exercise::bundled_specs().len();
    let mut all = Vec::new();
    for unit in &lessons.units {
        for doc in unit.texts.values() {
            doc.pages
                .iter()
                .for_each(|p| practices(&p.blocks, &mut all));
        }
    }
    let finales = lessons.courses.iter().flat_map(|c| &c.chapters);
    all.extend(finales.filter_map(|c| c.finale.as_ref()));

    assert!(!all.is_empty());
    for practice in all {
        if let ExerciseRef::Bundled(n) = practice.exercise {
            assert!(
                (1..=plan).contains(&usize::from(n)),
                "exercise {n} not in the plan"
            );
        }
    }
}

const UNIT_DE: &str = "# T\nid: t\nfor: bass\n\n## P\nText.\n";

/// Review #119: errors between files name the line, not line 1.
#[test]
fn differing_headers_name_their_line() {
    // The header starts on line 3 here (a blank line above it would end it).
    let en = "\n# T\nid: t\nfor: any\n\n## P\nText.\n";
    let files = [("units/t/de.md", UNIT_DE), ("units/t/en.md", en)];
    let e = Lessons::parse(&files).unwrap_err();
    assert_eq!((e.file.as_str(), e.line), ("units/t/en.md", 3));

    let de = "## A\nid: a\nText.\n\n## B\nid: b\nlesson: t\nText.\n";
    let en = "## A\nid: a\nText.\n\n## B\nid: b\nText.\n";
    let files = [("glossary/de.md", de), ("glossary/en.md", en)];
    assert_eq!(Lessons::parse(&files).unwrap_err().line, 5);
}

/// Review #119: a term twice in one file kept only the second text, silently.
#[test]
fn a_term_twice_is_an_error() {
    let de = "## A\nid: a\nEins.\n\n## A\nid: a\nZwei.\n";
    let e = Lessons::parse(&[("glossary/de.md", de)]).unwrap_err();
    assert_eq!(e.line, 5, "{e}");
}

/// The glossary terms with a sound and, on the same tones, a picture (Kontra-13); shuffle has no
/// labels: tones on the instrument cannot show a rhythm.
const SOUNDING_TERMS: [&str; 10] = [
    "bund",
    "dreiklang",
    "ghost-note",
    "halbton",
    "hammer-on",
    "leersaite",
    "oktave",
    "quinte",
    "shuffle",
    "terz",
];
const UNPICTURED: &str = "shuffle";

/// The listened tones of a text, also inside variants.
fn listened(blocks: &[Block]) -> Vec<&Tones> {
    let mut found = Vec::new();
    for block in blocks {
        match block {
            Block::Listen(tones) => found.push(tones),
            Block::Variant { blocks, .. } => found.extend(listened(blocks)),
            _ => {}
        }
    }
    found
}

#[test]
fn glossary_terms_have_picture_and_sound() {
    let lessons = Lessons::bundled().unwrap();
    for lang in Lang::ALL {
        let mut sounding = Vec::new();
        for term in &lessons.terms {
            let tones = listened(&term.texts[&lang].pages[0].blocks);
            if tones.is_empty() {
                continue;
            }
            let pictured = tones.iter().all(|t| !t.labels.is_empty());
            assert_eq!(pictured, term.id != UNPICTURED, "{}", term.id);
            sounding.push(term.id.as_str());
        }
        assert_eq!(sounding, SOUNDING_TERMS);
    }
}

fn listen(attrs: &str) -> Result<Tones, LessonError> {
    let text = format!("# T\nid: t\nfor: any\n\n## P\n::: listen {attrs}\n");
    let lessons = Lessons::parse(&[("units/t/de.md", text.as_str())])?;
    let block = &lessons.units[0].texts[&Lang::De].pages[0].blocks[0];
    let Block::Listen(tones) = block else {
        panic!("{block:?}");
    };
    Ok(tones.clone())
}

#[test]
fn listen_takes_rhythm_and_accents() {
    let tones = listen("root=A steps=\"0 2 0\" rhythm=\"2 1 3\" accents=\"n h g\"").unwrap();
    assert_eq!(tones.rhythm, [2, 1, 3]);
    assert_eq!(tones.touches, [Touch::Normal, Touch::Hammer, Touch::Ghost]);

    let plain = listen("root=A steps=\"0 2\"").unwrap();
    assert!(plain.rhythm.is_empty() && plain.touches.is_empty());
}

#[test]
fn a_bad_rhythm_or_accent_names_its_line() {
    let cases = [
        ("rhythm=\"2 0\"", "length 0: 1 to 8"),
        ("rhythm=\"2 9\"", "length 9: 1 to 8"),
        ("rhythm=\"2 x\"", "length x: 1 to 8"),
        ("rhythm=\"2\"", "rhythm= needs one length per step"),
        ("accents=\"n x\"", "accent x: n, g or h"),
        ("accents=\"n\"", "accents= needs one accent per step"),
    ];
    for (attr, reason) in cases {
        let e = listen(&format!("root=A steps=\"0 2\" {attr}")).unwrap_err();
        assert_eq!((e.line, e.reason.as_str()), (6, reason));
    }
}

/// Rhythm and accents are values: the languages must agree.
#[test]
fn rhythms_that_differ_between_languages_are_a_problem() {
    let term = |rhythm: &str| {
        format!("## A\nid: a\nText.\n::: listen root=A steps=\"0 0\" rhythm=\"{rhythm}\"\n")
    };
    let (de, en) = (term("2 1"), term("1 1"));
    let files = [
        ("glossary/de.md", de.as_str()),
        ("glossary/en.md", en.as_str()),
    ];
    let problems = Lessons::parse(&files).unwrap().check();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("term a: de and en differ"));
}
