//! Rest windows a lesson sets itself.

use super::*;
use kontra_session::{lesson::ExerciseRef, Mode, ScoreSettings, Session};

/// LH-BEW-13: a lesson asks for air with `rests=2:2`; the groove itself never rests, yet every
/// phrase but the last (nothing follows it) has its rest window.
#[test]
fn a_lesson_sets_rest_windows_of_its_own() {
    let dir = temp_dir("breath");
    let mut core = Core::new(&dir, QaOptions::default());
    let block = |breath| ExerciseRef::Generated {
        kind: "groove".into(),
        variant: "145".into(),
        rhythm: "quarters".into(),
        key: 9,
        bpm: 120,
        judging: "open".into(),
        breath,
    };
    let mut rests = |breath| {
        let spec = core.generated_spec(&block(breath)).unwrap();
        let path = core.generate_exercise(&spec).unwrap();
        core.open(&path).unwrap();
        let piece = core.arrangement().unwrap().clone();
        let end = piece.duration_s();
        let mut session = Session::new(piece, Mode::Song, ScoreSettings::default());
        session.play(0.0);
        session.update(end + 1.0);
        let open = session.summary().improvisation.unwrap();
        (open.rests, open.rests_kept)
    };
    assert_eq!(rests(None), (0, 0));
    assert_eq!(rests(exercise::Breath::parse("2:2", "")), (3, 3));
    let _ = std::fs::remove_dir_all(&dir);
}
