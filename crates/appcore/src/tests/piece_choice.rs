//! The "new piece" dialog's last choice.

use super::*;

fn remembered_piece(core: &Core) -> serde_json::Value {
    let all: serde_json::Value = serde_json::from_str(&core.choices_with_piece()).unwrap();
    all["piece"].clone()
}

fn song(style: &str, level: &str, key: u8, length: &str) -> exercise::ExerciseSpec {
    let variety = crate::PieceVariety { seed: 2, length };
    Core::exercise_spec("song", style, level, key, 80.0, "", variety).unwrap()
}

/// QA M13: the "new piece" dialog forgot the last choice.
#[test]
fn new_piece_choice_survives_a_restart() {
    let dir = temp_dir("piece-choice");
    let mut core = Core::new(&dir, QaOptions::default());
    core.generate_chosen_piece(&song("funk", "hard", 9, "long"))
        .unwrap();
    // A piece from elsewhere (a course, the exercise page) is not the dialog's choice.
    core.generate_exercise(&song("rock", "easy", 0, "short"))
        .unwrap();
    drop(core);

    let core = Core::new(&dir, QaOptions::default());
    assert_eq!(
        remembered_piece(&core),
        serde_json::json!({ "style": "funk", "level": "hard", "key": 9, "length": "long" })
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn piece_choice_of_old_or_broken_files_is_the_default() {
    let plain =
        serde_json::json!({ "style": "pop", "level": "medium", "key": 4, "length": "normal" });
    let broken = [
        serde_json::json!({}),
        serde_json::json!({ "piece": 3 }),
        serde_json::json!({ "piece": { "style": "jazz", "level": 7, "key": 40, "length": "" } }),
    ];
    for mut stored in broken {
        let dir = temp_dir("piece-broken");
        stored["output_device"] = "kontra:null".into();
        stored["strings"] = 5.into();
        std::fs::write(dir.join("settings.json"), stored.to_string()).unwrap();

        let core = Core::new(&dir, QaOptions::default());
        assert_eq!(remembered_piece(&core), plain, "{stored}");
        assert_eq!(core.settings().strings, 5, "{stored}");
        let _ = std::fs::remove_dir_all(dir);
    }
}
