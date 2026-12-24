//! The learning state in a backup (LH-FOR-03, issue #427): computer A exports, B imports.

use super::{temp_dir, Core, DataImport, QaOptions};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const DAY: u64 = 86_400;

fn computer(name: &str, units: Value, questions: Value) -> (Core, PathBuf) {
    let dir = temp_dir(name);
    let core = Core::new(&dir, QaOptions::default());
    let state = json!({ "units": units, "questions": questions });
    fs::write(dir.join("learning.json"), state.to_string()).unwrap();
    (core, dir)
}

fn learning(dir: &Path) -> Value {
    let text = fs::read_to_string(dir.join("learning.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// A right answer given on day `day`, then in box `level`.
fn right(level: u64, day: u64, days_ahead: u64) -> Value {
    json!({ "box": level, "due_unix": (day + days_ahead) * DAY, "right_unix": day * DAY })
}

/// A wrong answer given on day `day`.
fn wrong(day: u64) -> Value {
    json!({ "box": 0, "due_unix": (day + 1) * DAY, "right_unix": null })
}

fn backup(a: &Core, dir: &Path) -> PathBuf {
    let file = dir.join("backup.json");
    a.export_data(&file).unwrap();
    file
}

#[test]
fn replace_brings_the_learning_state() {
    let units = json!({ "septime": { "pages": [0, 1], "done_unix": 7 } });
    let questions = json!({ "septime/minor-steps": right(2, 10, 7) });
    let (a, a_dir) = computer("backup-replace-a", units, questions);
    let own = json!({ "intervall": { "pages": [0], "done_unix": null } });
    let (mut b, b_dir) = computer("backup-replace-b", own, json!({}));

    b.import_data(&backup(&a, &a_dir), DataImport::Replace)
        .unwrap();
    assert_eq!(learning(&b_dir), learning(&a_dir));
}

#[test]
fn merge_joins_the_learning_state() {
    let units = json!({
        "septime": { "pages": [1], "done_unix": 900 },
        "intervall": { "pages": [0], "done_unix": null } });
    let questions = json!({
        "a/forgot-on-a": wrong(20),
        "a/older-on-a": right(4, 10, 60),
        "a/only-on-a": right(1, 10, 3) });
    let (a, a_dir) = computer("backup-merge-a", units, questions);
    let units = json!({
        "septime": { "pages": [0], "done_unix": null },
        "intervall": { "pages": [1], "done_unix": 500 } });
    let questions = json!({
        "a/forgot-on-a": right(3, 18, 21),
        "a/older-on-a": wrong(30),
        "a/only-on-b": wrong(5) });
    let (mut b, b_dir) = computer("backup-merge-b", units, questions);

    b.import_data(&backup(&a, &a_dir), DataImport::Merge)
        .unwrap();

    let got = learning(&b_dir);
    let septime = json!({ "pages": [0, 1], "done_unix": 900 });
    assert_eq!(got["units"]["septime"], septime);
    let intervall = json!({ "pages": [0, 1], "done_unix": 500 });
    assert_eq!(got["units"]["intervall"], intervall);
    // The later answer counts, whichever box the other one reached.
    assert_eq!(got["questions"]["a/forgot-on-a"], wrong(20));
    assert_eq!(got["questions"]["a/older-on-a"], wrong(30));
    assert_eq!(got["questions"]["a/only-on-a"], right(1, 10, 3));
    assert_eq!(got["questions"]["a/only-on-b"], wrong(5));
}

/// Backups from before the learning state: nothing to replace it with.
#[test]
fn a_backup_without_learning_keeps_it() {
    let (a, a_dir) = computer("backup-old-a", json!({}), json!({}));
    let file = backup(&a, &a_dir);
    let mut old: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    old.as_object_mut().unwrap().remove("learning");
    fs::write(&file, old.to_string()).unwrap();

    let units = json!({ "septime": { "pages": [0], "done_unix": 7 } });
    let questions = json!({ "septime/minor-steps": right(2, 10, 7) });
    let (mut b, b_dir) = computer("backup-old-b", units, questions);
    let before = learning(&b_dir);

    for how in [DataImport::Replace, DataImport::Merge] {
        b.import_data(&file, how).unwrap();
        assert_eq!(learning(&b_dir), before, "{how:?}");
    }
}

/// An answer by position in the backup (its lesson waited on A) moves to the question's id
/// like at a start; the later answer counts there too.
#[test]
fn a_backups_answers_by_position_move_to_their_id() {
    for how in [DataImport::Replace, DataImport::Merge] {
        let (core, dir) = computer("backup-probe", json!({}), json!({}));
        let lesson: Value = serde_json::from_str(&core.lesson_json("septime")).unwrap();
        let mut pages = lesson["pages"].as_array().unwrap().iter().enumerate();
        let (page, block) = pages
            .find_map(|(p, page)| {
                let blocks = page["blocks"].as_array()?;
                Some((p, blocks.iter().position(|b| b["kind"] == "question")?))
            })
            .unwrap();
        drop(dir);

        let place = format!("septime/{page}/{block}");
        let questions = json!({ place: wrong(20) });
        let (a, a_dir) = computer("backup-place-a", json!({}), questions);
        let questions = json!({ "septime/minor-steps": right(3, 10, 21) });
        let (mut b, b_dir) = computer("backup-place-b", json!({}), questions);

        b.import_data(&backup(&a, &a_dir), how).unwrap();
        let got = learning(&b_dir);
        assert_eq!(
            got["questions"],
            json!({ "septime/minor-steps": wrong(20) }),
            "{how:?}"
        );
    }
}

/// A damaged file of its own stays as it is rather than being overwritten with less.
#[test]
fn merge_leaves_a_damaged_learning_file() {
    let (a, a_dir) = computer("backup-damaged-a", json!({}), json!({}));
    let (mut b, b_dir) = computer("backup-damaged-b", json!({}), json!({}));
    fs::write(b_dir.join("learning.json"), "{ broken").unwrap();

    b.import_data(&backup(&a, &a_dir), DataImport::Merge)
        .unwrap();
    let kept = fs::read_to_string(b_dir.join("learning.json")).unwrap();
    assert_eq!(kept, "{ broken");
}

/// Backups from before the quiz statistics: nothing to replace them with.
#[test]
fn a_backup_without_quiz_keeps_it() {
    let (a, a_dir) = computer("backup-noquiz-a", json!({}), json!({}));
    let file = backup(&a, &a_dir);
    let mut old: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    old.as_object_mut().unwrap().remove("quiz");
    fs::write(&file, old.to_string()).unwrap();

    let (mut b, b_dir) = computer("backup-noquiz-b", json!({}), json!({}));
    let place = json!({ "open": 28, "fret": 3, "right": 2, "wrong": 1, "last_s": 9 });
    let quiz = json!({ "range": { "low": 5, "high": 9 }, "places": [place], "intervals": [] });
    let own = b_dir.join("quiz.json");
    fs::write(&own, quiz.to_string()).unwrap();

    for how in [DataImport::Replace, DataImport::Merge] {
        b.import_data(&file, how).unwrap();
        let got: Value = serde_json::from_str(&fs::read_to_string(&own).unwrap()).unwrap();
        assert_eq!(got, quiz, "{how:?}");
    }
}

/// The pages ask the core when they are built: what they get after an import is the new state,
/// without a restart.
#[test]
fn the_pages_see_an_imported_state() {
    let (a, a_dir) = computer("backup-pages-a", json!({}), json!({}));
    let start: Value = serde_json::from_str(&a.learn_json()).unwrap();
    let first = start["next"]["id"].as_str().unwrap().to_string();
    let key = format!("{first}@e-bass");
    let done = json!({ "pages": [0], "done_unix": 7 });
    let units = json!({ first.clone(): done.clone(), key: done });
    let questions = json!({ "septime/minor-steps": wrong(20) });
    let state = json!({ "units": units, "questions": questions });
    fs::write(a_dir.join("learning.json"), state.to_string()).unwrap();

    let (mut b, _) = computer("backup-pages-b", json!({}), json!({}));
    let seen = |core: &Core| {
        let learn: Value = serde_json::from_str(&core.learn_json()).unwrap();
        let home: Value = serde_json::from_str(&core.home_json(0)).unwrap();
        let review: Value = serde_json::from_str(&core.review_json()).unwrap();
        (
            learn["next"]["id"].clone(),
            learn["chapters"][0]["done"].clone(),
            home["lesson"]["id"].clone(),
            home["review"].clone(),
            review["questions"].as_array().map(Vec::len),
        )
    };
    let before = seen(&b);

    b.import_data(&backup(&a, &a_dir), DataImport::Replace)
        .unwrap();

    let after = seen(&b);
    assert_eq!(after, seen(&a));
    assert_ne!(after.0, before.0, "next lesson");
    assert_ne!(after.1, before.1, "lessons done");
    assert_ne!(after.2, before.2, "lesson on the start page");
    assert_eq!((after.3, after.4), (json!(1), Some(1)), "questions due");
}

fn path_of(dir: &Path) -> [(&'static str, String); 1] {
    [("path", dir.join("learning.json").display().to_string())]
}

#[test]
fn merge_names_an_unreadable_learning_file() {
    let (a, a_dir) = computer("backup-unread-a", json!({}), json!({}));
    let (mut b, b_dir) = computer("backup-unread-b", json!({}), json!({}));
    fs::write(b_dir.join("learning.json"), "{ broken").unwrap();

    let report = b
        .import_data(&backup(&a, &a_dir), DataImport::Merge)
        .unwrap();
    let told = b.tr("data.learning.unread.import", &path_of(&b_dir));
    assert!(report.contains(&told), "{report}");
    assert!(!report.contains(&b.tr("data.learning.in", &[])), "{report}");
    assert!(!report.contains("progress file"), "{report}");
}

#[test]
fn export_names_an_unreadable_learning_file() {
    let (a, a_dir) = computer("backup-unsaved", json!({}), json!({}));
    fs::write(a_dir.join("learning.json"), "{ broken").unwrap();

    let report = a.export_data(&a_dir.join("backup.json")).unwrap();
    let told = a.tr("data.learning.unread.export", &path_of(&a_dir));
    assert!(report.contains(&told), "{report}");
    assert!(!report.contains(&a.tr("data.learning.in", &[])), "{report}");
}

#[test]
fn reports_say_whether_learning_came_along() {
    let (a, a_dir) = computer("backup-told-a", json!({}), json!({}));
    let (mut b, _) = computer("backup-told-b", json!({}), json!({}));
    let file = a_dir.join("backup.json");
    let saved = a.export_data(&file).unwrap();
    assert!(saved.ends_with(&a.tr("data.learning.in", &[])), "{saved}");
    for how in [DataImport::Replace, DataImport::Merge] {
        let report = b.import_data(&file, how).unwrap();
        assert!(report.contains(&b.tr("data.learning.in", &[])), "{report}");
    }

    let mut old: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    old.as_object_mut().unwrap().remove("learning");
    fs::write(&file, old.to_string()).unwrap();
    for how in [DataImport::Replace, DataImport::Merge] {
        let report = b.import_data(&file, how).unwrap();
        let none = b.tr("data.learning.none", &[]);
        assert!(report.contains(&none), "{how:?}: {report}");
    }
}

/// The last page was seen on one computer, the question answered on the other: merged, the
/// lesson is learned, on the day of the answer; also one of another instrument.
#[test]
fn merge_finishes_a_lesson_learned_on_both() {
    let seen = json!({ "pages": [3], "done_unix": null });
    let units = json!({ "septime": seen.clone(), "bass-teile@double-bass": seen.clone(),
        "oktave": seen });
    let (a, a_dir) = computer("backup-finish-a", units, json!({}));
    let questions = json!({
        "septime/minor-steps": right(1, 10, 3),
        "bass-teile@double-bass/string-names": right(1, 12, 3) });
    let (mut b, b_dir) = computer("backup-finish-b", json!({}), questions);

    b.import_data(&backup(&a, &a_dir), DataImport::Merge)
        .unwrap();

    let units = learning(&b_dir)["units"].clone();
    assert_eq!(units["septime"]["done_unix"], json!(10 * DAY));
    let other = &units["bass-teile@double-bass"];
    assert_eq!(other["done_unix"], json!(12 * DAY));
    assert_eq!(units["oktave"]["done_unix"], Value::Null, "question open");
}
