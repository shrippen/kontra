//! Findings of QA round 1 (`planung/qa/RUNDE-1.md`).

use super::*;
use serde_json::Value;

/// Four of 32 notes hit, as Lea played her first exercise.
fn four_of_32(core: &Core) -> kontra_session::Summary {
    let mut s = kontra_session::Summary::from_results(&[], core.arrangement().unwrap());
    s.judged = 32;
    s.hits = 4;
    s.missed = 28;
    s.hit_rate = 4.0 / 32.0;
    s
}

/// A core in German with the demo open, playing it through.
fn at_the_demo(name: &str) -> (Core, PathBuf) {
    let dir = temp_dir(name);
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| {
        s.language = Some("de".into());
        s.mode = PracticeMode::Song;
    });
    core.open(&demo()).unwrap();
    (core, dir)
}

fn parse(text: &str) -> Value {
    text.parse().unwrap()
}

/// Q1-05: 12.5 % was 12 % in the summary and 13 % on the start page (`Math.round`).
#[test]
fn half_a_percent_goes_up() {
    let (core, dir) = at_the_demo("half-percent");

    let summary = parse(&core.summary_json(&four_of_32(&core), &[], &[]));
    assert_eq!(summary["hitRateText"], "13 % getroffen");
    let Some(UiEvent::DensitySuggestion { text, .. }) = core.density_hint(4.0 / 32.0) else {
        panic!("fewer notes are offered");
    };
    assert!(text.starts_with("13 %"), "{text}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-04: the summary said "slower", the page after it "fewer notes"; at 70 % it said "slower"
/// as if the run had been at full speed.
#[test]
fn summary_and_page_give_one_advice() {
    let (mut core, dir) = at_the_demo("one-advice");
    let advice = |core: &Core| {
        let summary = parse(&core.summary_json(&four_of_32(core), &[], &[]));
        summary["observation"]["text"].as_str().unwrap().to_string()
    };
    assert!(advice(&core).contains("weniger Noten"));

    core.update_settings(|s| s.adaptive = false);
    assert!(advice(&core).contains("Langsamer üben"));
    core.set_target_speed(0.7);
    assert!(advice(&core).contains("Noch langsamer"));
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-03: leafing past a question ticked the lesson off; now its answer does.
#[test]
fn an_open_question_keeps_the_lesson() {
    let dir = temp_dir("open-question");
    let mut core = Core::new(&dir, QaOptions::default());
    let id = "septime";
    let lesson = parse(&core.lesson_json(id));
    let pages = lesson["pages"].as_array().unwrap();
    for page in 0..pages.len() {
        core.lesson_seen(id, page);
    }
    let lesson = parse(&core.lesson_json(id));
    assert_eq!(lesson["done"], false);

    let open = lesson["open"].as_array().unwrap();
    assert!(!open.is_empty());
    for question in open {
        let at = |key: &str| question[key].as_u64().unwrap() as usize;
        core.lesson_answer(id, at("page"), at("block"), 0);
    }
    let lesson = parse(&core.lesson_json(id));
    assert_eq!(lesson["done"], true);
    assert_eq!(lesson["open"], serde_json::json!([]));
    let _ = std::fs::remove_dir_all(dir);
}
