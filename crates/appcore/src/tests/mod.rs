//! Tests of `Core`, one file per area.

use super::*;
use kontra_model::Judging;
use kontra_session::{NoteResult, OutsideNote};

mod backup;
mod breath;
mod coaching;
mod device_watch;
mod exercises;
mod folder_import;
mod fx_plugins;
mod glossary;
mod hardest;
mod library;
mod library_view;
mod library_walk;
mod llm;
mod muting;
mod notation;
mod note_list;
mod piece_choice;
mod playback;
mod qa_plain_words;
mod qa_round_1;
mod qa_round_1_words;
mod qa_round_2_library;
mod qa_round_2_passes;
mod qa_round_2_run;
mod rename;
mod save;
mod settings;
mod twins;
mod update;
mod written;

fn demo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/demo/etude-1.mid")
}

/// A fresh data folder whose settings play to the engine's timer, never to the speakers of
/// whoever runs the tests (QA 14.10.: test runs clicked on the default output).
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kontra-core-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    // The engine's NULL_DEVICE: a timer instead of a sound card.
    let silent = serde_json::json!({ "output_device": "kontra:null" });
    let _ = std::fs::write(dir.join("settings.json"), silent.to_string());
    dir
}

const Q: u64 = kontra_model::TICKS_PER_QUARTER;

/// One bar of 4/4 or more, notes as (start, duration, MIDI) in ticks.
fn arrangement(notes: &[(u64, u64, u8)]) -> Arrangement {
    let mut a = Arrangement::new("Staff", kontra_model::Instrument::default_bass());
    for &(start, duration, midi) in notes {
        a.notes.push(kontra_model::Note::new(
            start,
            duration,
            kontra_model::Pitch(midi),
        ));
    }
    a.normalize();
    a
}

/// Reads every page of lesson `id` and answers its questions, so it is learned.
pub(crate) fn learn_lesson(core: &mut Core, id: &str) {
    let lesson: serde_json::Value = core.lesson_json(id).parse().unwrap();
    for page in 0..lesson["pages"].as_array().unwrap().len() {
        core.lesson_seen(id, page);
    }
    for question in lesson["open"].as_array().unwrap() {
        let at = |key: &str| question[key].as_u64().unwrap() as usize;
        core.lesson_answer(id, at("page"), at("block"), 0);
    }
}
