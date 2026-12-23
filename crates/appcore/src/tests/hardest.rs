//! "Practise the hardest part" (ROADMAP F2): what the summary offers and what it loops.

use super::*;

/// A run over the demo piece with every note of the bars `missed` missed.
fn missing(core: &Core, missed: &[usize]) -> kontra_session::Summary {
    let a = core.arrangement().unwrap();
    let results: Vec<NoteResult> = missed
        .iter()
        .enumerate()
        .map(|(note, bar)| NoteResult {
            pass: 0,
            note: Some(note),
            bar: Some(*bar),
            outcome: kontra_session::Outcome::Missed,
            offset_ms: None,
            cents: None,
            position_s: 0.0,
        })
        .collect();
    kontra_session::Summary::from_results(&results, a)
}

fn window_json(core: &Core, s: &kontra_session::Summary) -> serde_json::Value {
    let json = core.summary_json(s, &[], &[]);
    serde_json::from_str::<serde_json::Value>(&json).unwrap()["hardestWindow"].clone()
}

/// The text names the printed bar numbers, also in the second pass of a repeat.
#[test]
fn hardest_window_names_printed_bars() {
    let dir = temp_dir("hardest-text");
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    core.open(&demo()).unwrap();
    // Bars 4 to 7 of the timeline repeat bars 0 to 3 of the score.
    let bars = &mut core.loaded.as_mut().unwrap().arrangement.bars;
    for (i, bar) in bars.iter_mut().enumerate().skip(4).take(4) {
        bar.source_index = i as u32 - 4;
    }

    assert_eq!(
        window_json(&core, &missing(&core, &[5, 6])),
        serde_json::json!({ "from": 5, "to": 6, "text": "Schwierigste Stelle üben (Takte 2–3)" })
    );
    assert_eq!(
        window_json(&core, &missing(&core, &[5]))["text"],
        "Schwierigste Stelle üben (Takt 2)"
    );
    core.update_settings(|s| s.language = Some("en".into()));
    assert_eq!(
        window_json(&core, &missing(&core, &[5, 6]))["text"],
        "Practise the hardest part (bars 2–3)"
    );
    assert!(window_json(&core, &missing(&core, &[])).is_null());
    let _ = std::fs::remove_dir_all(dir);
}

/// The loop set from the offered window spans exactly its bars.
#[test]
fn hardest_window_loops_its_bars() {
    let dir = temp_dir("hardest-loop");
    let mut core = Core::new(&dir, QaOptions::default());
    core.open(&demo()).unwrap();
    let window = window_json(&core, &missing(&core, &[1, 2]));
    let bar = |key: &str| window[key].as_u64().unwrap() as usize;

    core.loop_hardest(bar("from"), bar("to"));

    let a = core.arrangement().unwrap();
    let range = core.loop_range().unwrap();
    assert_eq!(range.start_s, a.tempo.seconds_at(a.bars[1].start_ticks));
    assert_eq!(range.end_s, a.tempo.seconds_at(a.bars[2].end_ticks()));

    // One beat before it, from the second pass on.
    let beat = a.tempo.seconds_at(kontra_model::TICKS_PER_QUARTER);
    assert!((range.lead_s - beat).abs() < 1e-9, "{range:?}");
    // Before the first bar there is none, and bars chosen by hand have none.
    core.loop_hardest(0, 1);
    assert_eq!(core.loop_range().unwrap().lead_s, 0.0);
    core.loop_hardest(1, 2);
    core.set_loop(1, 2);
    assert_eq!(core.loop_range().unwrap().lead_s, 0.0);
    let _ = std::fs::remove_dir_all(dir);
}
