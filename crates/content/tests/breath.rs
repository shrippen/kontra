//! Free beats a lesson asks for (LH-BEW-13): the example rests there whatever its rhythm.

// Test helpers outside #[test] functions may fail loudly too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use kontra_content::exercise::{
    generate, Breath, ExerciseKind, ExerciseSpec, Fingers, Length, Progression, Rhythm,
};
use kontra_content::{import_bytes, FileKind};
use kontra_model::{Arrangement, Judging, TICKS_PER_QUARTER};

const BAR: u64 = 4 * TICKS_PER_QUARTER;

fn spec(kind: ExerciseKind, breath: Option<Breath>) -> ExerciseSpec {
    ExerciseSpec {
        kind,
        key: 9,
        bpm: 80.0,
        slow: false,
        repeats: 2,
        ramp_bpm: 0.0,
        judging: Judging::Open,
        seed: 0,
        length: Length::Normal,
        breath,
    }
}

/// An open groove I-IV-V in A whose example leaves `rests` free.
fn groove(rhythm: Rhythm, rests: &str) -> (String, Arrangement) {
    let kind = ExerciseKind::Groove(Progression::OneFourFive, rhythm);
    let exercise = generate(&spec(kind, Breath::parse(rests, rhythm.key())));
    let imported = import_bytes(&exercise.midi, FileKind::Midi).expect("imports");
    let track = imported.suggested().expect("bass track");
    (exercise.title, imported.arrangement(track).unwrap())
}

#[test]
fn the_last_beats_of_every_phrase_are_free() {
    for rhythm in [Rhythm::Quarters, Rhythm::Eighths, Rhythm::Shuffle] {
        let (_, plain) = groove(rhythm, "");
        let (_, airy) = groove(rhythm, "2:2");
        assert_eq!(airy.bars.len(), plain.bars.len());
        for phrase in 0..4 {
            let end = (phrase + 1) * 2 * BAR;
            let free = end - 2 * TICKS_PER_QUARTER..end;
            let sounds = |a: &Arrangement| {
                a.notes
                    .iter()
                    .filter(|n| n.start_ticks < free.end && n.end_ticks() > free.start)
                    .count()
            };
            assert!(sounds(&plain) > 0, "{rhythm:?} plays there as written");
            assert_eq!(sounds(&airy), 0, "{rhythm:?}, phrase {phrase}");
        }
    }
}

/// Review #384: three free beats emptied every bar in 3/4 and 6/8.
#[test]
fn a_bar_keeps_its_first_beat() {
    for rhythm in Rhythm::ALL {
        for beats in 1..=5 {
            if Breath::parse(&format!("1:{beats}"), rhythm.key()).is_none() {
                continue;
            }
            let (_, a) = groove(rhythm, &format!("1:{beats}"));
            for bar in &a.bars {
                let within = bar.start_ticks..bar.start_ticks + 2 * TICKS_PER_QUARTER;
                let plays = a.notes.iter().any(|n| within.contains(&n.start_ticks));
                assert!(plays, "{rhythm:?} 1:{beats}: bar at {}", bar.start_ticks);
            }
        }
    }
    assert!(Breath::parse("1:3", Rhythm::Waltz.key()).is_none());
    assert!(Breath::parse("1:3", Rhythm::SixEight.key()).is_none());
}

#[test]
fn another_example_is_another_exercise() {
    let (title, _) = groove(Rhythm::Quarters, "4:2");
    assert_eq!(
        title,
        "Groove Viertel I-IV-V in A (80 BPM), Pausen 4:2, frei"
    );
}

/// Review #384: a finger exercise with rests kept the title of the one without.
#[test]
fn finger_exercises_name_their_rests() {
    let title = |rests: &str| {
        let kind = ExerciseKind::Chromatic(Fingers::ALL[0]);
        generate(&spec(kind, Breath::parse(rests, ""))).title
    };
    assert_ne!(title("2:2"), title(""));
}
