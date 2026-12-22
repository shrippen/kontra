//! Free beats a lesson asks for (LH-BEW-13): the example rests there whatever its rhythm.

// Test helpers outside #[test] functions may fail loudly too.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use kontra_content::exercise::{
    generate, Breath, ExerciseKind, ExerciseSpec, Length, Progression, Rhythm,
};
use kontra_content::{import_bytes, FileKind};
use kontra_model::{Arrangement, Judging, TICKS_PER_QUARTER};

const BAR: u64 = 4 * TICKS_PER_QUARTER;

/// An open groove I-IV-V in A whose example leaves `rests` free.
fn groove(rhythm: Rhythm, rests: &str) -> (String, Arrangement) {
    let exercise = generate(&ExerciseSpec {
        kind: ExerciseKind::Groove(Progression::OneFourFive, rhythm),
        key: 9,
        bpm: 80.0,
        slow: false,
        repeats: 2,
        ramp_bpm: 0.0,
        judging: Judging::Open,
        seed: 0,
        length: Length::Normal,
        breath: Breath::parse(rests),
    });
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

#[test]
fn another_example_is_another_exercise() {
    let (title, _) = groove(Rhythm::Quarters, "4:2");
    assert_eq!(
        title,
        "Groove Viertel I-IV-V in A (80 BPM), alle 4 Takte 2 Schläge Pause, frei"
    );
}
