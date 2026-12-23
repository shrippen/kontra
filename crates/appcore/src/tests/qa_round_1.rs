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

/// A run with `hits` of eight notes hit, at 62.5 %.
fn run_of(hits: f64) -> kontra_session::Run {
    kontra_session::Run {
        spread_ms: None,
        muted_in_time: None,
        bars: Vec::new(),
        finished_unix: 1_791_504_000,
        practice_s: 60.0,
        speed: 0.625,
        hit_rate: hits / 8.0,
        mode: "song".into(),
        section: None,
        hardest_bars: Vec::new(),
        hesitant_bars: Vec::new(),
    }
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

/// Q1-05, review of #410: the report said 12 % beside 13 % on the progress page.
#[test]
fn the_report_rounds_as_the_page() {
    let (core, dir) = at_the_demo("report-percent");
    core.progress_store()
        .record(core.arrangement().unwrap(), run_of(1.0))
        .unwrap();
    let id = parse(&core.progress_json())["pieces"][0]["songId"].clone();
    let file = dir.join("report.html");
    core.export_report(id.as_str().unwrap(), &file).unwrap();

    let html = std::fs::read_to_string(&file).unwrap();
    assert!(html.contains("<b>13 %</b>"), "facts");
    assert!(html.contains("<td>63 %</td><td>13 %</td>"), "table");
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-03, review of #410: a lesson learned before answers counted has no open question.
#[test]
fn a_learned_lesson_stays_learned() {
    let dir = temp_dir("learned-before");
    let mut core = Core::new(&dir, QaOptions::default());
    learn_lesson(&mut core, "septime");
    let file = dir.join("learning.json");
    let mut state = parse(&std::fs::read_to_string(&file).unwrap());
    state["questions"] = json!({});
    std::fs::write(&file, state.to_string()).unwrap();

    let core = Core::new(&dir, QaOptions::default());
    let lesson = parse(&core.lesson_json("septime"));
    assert_eq!(lesson["done"], true);
    assert_eq!(lesson["open"], json!([]));
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-03, review of #410: level and tuning are not in the settings, the assistant is.
#[test]
fn left_out_steps_name_the_assistant() {
    let dir = temp_dir("left-out");
    let mut core = Core::new(&dir, QaOptions::default());
    for language in ["de", "en"] {
        core.update_settings(|s| s.language = Some(language.into()));
        let hint = core.tr("setup.done.hint.skipped", &[]).to_lowercase();
        let assistant = core.tr("settings.setup", &[]).to_lowercase();
        assert!(hint.contains(&assistant), "{hint}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-05, review of #410: 63 % and 50 %, but "12 points less" between them.
#[test]
fn the_probe_counts_the_points_it_shows() {
    let (mut core, dir) = at_the_demo("probe-points");
    core.set_loop(1, 2);
    let run = kontra_session::Run {
        mode: crate::WORKSHOP_MODE.into(),
        section: Some(core.loop_seconds()),
        ..run_of(5.0)
    };
    core.progress_store()
        .record(core.arrangement().unwrap(), run)
        .unwrap();
    core.probe = Some(Probe { speed: 1.0 });
    let mut half = four_of_32(&core);
    half.hit_rate = 0.5;

    let probe = parse(&core.summary_json(&half, &[], &[]))["probe"].clone();
    assert_eq!(
        (&probe["with"], &probe["without"]),
        (&json!("63 %"), &json!("50 %"))
    );
    assert!(
        probe["text"].as_str().unwrap().starts_with("13 "),
        "{probe}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-06, review of #410: a slapped dead note shows the slap sign, but the hand still damps it.
#[test]
fn a_slapped_dead_note_is_damped() {
    let (mut core, dir) = at_the_demo("damped");
    let notes = &mut core.loaded.as_mut().unwrap().arrangement.notes;
    notes[0].techniques = vec![Technique::Muted, Technique::Slap];
    let notes = parse(&core.notes_json());
    assert_eq!(notes[0]["technique"], "slap");
    assert_eq!(notes[0]["damped"], true);
    assert_eq!(notes[1]["damped"], false);

    // The exercises damp a ghost note as well (review of #410).
    let notes = &mut core.loaded.as_mut().unwrap().arrangement.notes;
    notes[0].techniques = vec![Technique::Ghost];
    assert_eq!(parse(&core.notes_json())[0]["damped"], true);
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-09: after the first lesson the progress page said "no practice runs yet" and nothing else.
#[test]
fn progress_names_the_lessons_learned() {
    let dir = temp_dir("lessons-learned");
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    assert_eq!(parse(&core.progress_json())["lessons"], json!([]));

    learn_lesson(&mut core, "bass-teile");
    let lessons = &parse(&core.progress_json())["lessons"];
    assert_eq!(lessons[0]["number"], 1);
    assert_eq!(lessons[0]["title"], "Loslegen");
    assert_eq!(
        (&lessons[0]["done"], &lessons[0]["total"]),
        (&json!(1), &json!(5))
    );
    assert_eq!(lessons[0]["lessons"], json!(["Der Bass und seine Teile"]));
    assert_eq!(lessons.as_array().map(Vec::len), Some(1));
    let _ = std::fs::remove_dir_all(dir);
}

/// Q1-09, review of #411: with a second course added and chosen, the lessons of the first were
/// gone from the progress page.
#[test]
fn progress_names_every_course() {
    use kontra_session::lesson::{new_course, pack, Author};
    let dir = temp_dir("lessons-courses");
    let author = Author {
        provider: "Studio Weber".into(),
        license: "CC-BY-4.0".into(),
    };
    new_course(&dir.join("src"), "weber", &author).unwrap();
    let file = dir.join("weber.kontrakurs");
    std::fs::write(&file, pack(&dir.join("src")).unwrap()).unwrap();

    let mut core = Core::new(&dir.join("data"), QaOptions::default());
    learn_lesson(&mut core, "bass-teile");
    assert_eq!(parse(&core.progress_json())["lessons"][0]["course"], "");
    assert_eq!(core.course_add(&file), "");
    let first = parse(&core.progress_json())["lessons"].clone();
    assert_eq!(first.as_array().map(Vec::len), Some(1));
    assert_eq!(first[0]["course"], core.course_title("bass"));

    learn_lesson(&mut core, "weber.start");
    let both = parse(&core.progress_json())["lessons"].clone();
    assert_eq!(both.as_array().map(Vec::len), Some(2));
    assert_eq!(both[1]["course"], core.course_title("weber.kurs"));
    let _ = std::fs::remove_dir_all(dir);
}
