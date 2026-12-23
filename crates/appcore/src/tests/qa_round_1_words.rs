//! Words a beginner needs explained (`planung/qa/RUNDE-1.md`, Q1-15).

use super::*;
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

/// The setup said "tune up" without saying what to turn; lesson 1 called the pegs "Mechaniken",
/// the tuner "Wirbel".
#[test]
fn pegs_are_named_one_way() {
    let (core, dir) = german("words-pegs");

    assert_eq!(
        core.tr("tuner.up", &[]),
        "etwas höher drehen (Wirbel spannen)"
    );
    assert_eq!(
        core.tr("tuner.down", &[]),
        "etwas tiefer drehen (Wirbel lockern)"
    );
    let lesson = core.lesson_json("bass-teile");
    assert!(lesson.contains("Mechaniken (Wirbel)"), "{lesson}");
    let _ = std::fs::remove_dir_all(dir);
}

/// "ct" stood on the tuner without a word on what it is.
#[test]
fn the_tuner_explains_cents() {
    let (core, dir) = german("words-cent");

    let term = parse(&core.term_json("tuner.cents"));
    assert_eq!(term["title"], "Cent");
    assert!(term["text"].as_str().unwrap().contains("ct"), "{term}");
    let _ = std::fs::remove_dir_all(dir);
}

/// "Quiz" alone did not say which.
#[test]
fn daily_practice_names_the_quiz() {
    let (core, dir) = german("words-daily");

    let line = core.daily_preview(&json!({}))["summary"].to_string();
    assert!(line.starts_with("\"Griffbrett-Quiz"), "{line}");
    let _ = std::fs::remove_dir_all(dir);
}

/// The goal "… wenn die Streuung klein ist" had no way to the word's meaning.
#[test]
fn the_goal_leads_to_its_term() {
    let (mut core, dir) = german("words-goal");
    let levels = parse(&core.bundled_json());
    let timing = levels
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|level| level["items"].as_array().unwrap())
        .find(|item| item["goalTopic"] == "goal.timing")
        .unwrap();
    core.open(Path::new(timing["path"].as_str().unwrap()))
        .unwrap();

    let term = parse(&core.term_json(&core.loaded_goal_topic()));
    assert_eq!(term["id"], "streuung");
    core.open(&Core::demo_path()).unwrap();
    assert_eq!(core.loaded_goal_topic(), "");
    let _ = std::fs::remove_dir_all(dir);
}
