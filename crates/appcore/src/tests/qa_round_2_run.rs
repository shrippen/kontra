//! Findings Q2-04, Q2-06, Q2-08 and Q2-14 of QA round 2 (`planung/qa/RUNDE-2.md`).

use super::*;
use crate::store::LatencyFrom;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// A core in German with the demo open.
fn at_the_demo(name: &str) -> (Core, PathBuf) {
    let dir = temp_dir(name);
    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("de".into()));
    core.open(&demo()).unwrap();
    (core, dir)
}

/// Q2-04: paused after a few notes, set to 105 %, back to the start: the progress named 105 %
/// and called it the whole piece.
#[test]
fn a_broken_off_run_is_no_whole_piece() {
    let dir = temp_dir("broken-off");
    let take = dir.join("take.wav");
    kontra_session::write_mono_wav(&take, &vec![0.0; 48_000 * 30], 48_000).unwrap();
    let options = QaOptions {
        input_file: Some(take),
        laptop_jack: false,
    };
    let mut core = Core::new(&dir, options);
    core.open(&demo()).unwrap();
    core.play();
    let end = Instant::now() + Duration::from_secs(25);
    while core.position_s() < 2.5 && Instant::now() < end {
        core.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
    core.pause();
    core.set_speed(1.05);
    core.rewind();

    let progress: Value = core.progress_json_at(crate::unix_now()).parse().unwrap();
    let piece = &progress["pieces"][0];
    assert_eq!(piece["runs"], 1, "{piece}");
    assert!(piece["practiceMin"].as_f64().unwrap() > 0.0, "{piece}");
    assert_eq!(piece["sections"], json!([]), "{piece}");
    assert_eq!(progress["runs"].as_array().unwrap().len(), 1);
    let stored = core.progress_store().all();
    assert_eq!(stored[0].runs[0].speed, 1.0);
    let _ = std::fs::remove_dir_all(dir);
}

/// Q2-06: chosen bars were out of view until playing; so was the start after "to the start".
#[test]
fn chosen_bars_are_shown_at_once() {
    let (mut core, dir) = at_the_demo("shown");
    core.set_loop(2, 3);
    let start = core.loop_seconds().0;
    assert!(start > 0.0);
    assert_eq!(core.position_s(), start);

    core.rewind();
    assert_eq!(core.position_s(), start);
    let _ = std::fs::remove_dir_all(dir);
}

/// Q2-06: after a whole play-through the workshop took the last bar alone ("bars 8 to 8").
#[test]
fn the_workshop_starts_over_after_the_end() {
    let (mut core, dir) = at_the_demo("after-the-end");
    core.set_mode(PracticeMode::Workshop);
    core.start_workshop_loop(core.duration_s());
    assert_eq!(core.looping, Some((0, 1)));
    let _ = std::fs::remove_dir_all(dir);
}

/// Q2-08: the next piece and back: the bars practised were gone.
#[test]
fn each_piece_keeps_its_bars() {
    let (mut core, dir) = at_the_demo("keeps-bars");
    let other = demo().with_file_name("groove-techniken.musicxml");
    core.set_mode(PracticeMode::Workshop);
    core.set_loop(2, 3);

    core.open(&other).unwrap();
    core.start_workshop_loop(0.0);
    assert_eq!(core.looping, Some((0, 1)), "nothing kept for this one");

    core.open(&demo()).unwrap();
    core.start_workshop_loop(0.0);
    assert_eq!(core.looping, Some((2, 3)));
    assert_eq!(core.position_s(), core.loop_seconds().0);
    let _ = std::fs::remove_dir_all(dir);
}

/// Q2-14: "nothing stands out" stood over "practise the hardest part".
#[test]
fn solid_names_the_bars_to_practise() {
    let (core, dir) = at_the_demo("solid-spot");
    let mut s = kontra_session::Summary::from_results(&[], core.arrangement().unwrap());
    s.judged = 32;
    s.hits = 30;
    s.missed = 2;
    s.hit_rate = 30.0 / 32.0;
    let text = |s: &kontra_session::Summary| {
        let v: Value = core.summary_json(s, &[], &[]).parse().unwrap();
        v["observation"]["text"].clone()
    };
    s.hardest_window = Some((2, 3));
    assert_eq!(
        text(&s),
        "Solide. Am ehesten brauchen noch die Takte 3–4 Übung."
    );
    s.hardest_window = Some((2, 2));
    assert_eq!(text(&s), "Solide. Am ehesten braucht noch Takt 3 Übung.");
    s.hardest_window = None;
    assert_eq!(text(&s), "Solide: nichts sticht heraus.");
    let _ = std::fs::remove_dir_all(dir);
}

/// Q2-14: "the measured latency" without a measurement.
#[test]
fn an_unmeasured_latency_is_not_called_measured() {
    let (mut core, dir) = at_the_demo("unmeasured");
    let mut s = kontra_session::Summary::from_results(&[], core.arrangement().unwrap());
    s.judged = 10;
    s.hits = 10;
    s.mean_offset_ms = Some(25.0);
    s.after_beat_hits = 10;
    s.late_hits = 8;
    let hint = |core: &Core, s: &kontra_session::Summary| {
        let v: Value = core.summary_json(s, &[], &[]).parse().unwrap();
        v["recalibrateText"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    assert_eq!(
        hint(&core, &s),
        "Liegen die Treffer so beständig hinter dem Schlag (im Mittel 25 ms), kann das auch an \
         der Latenz liegen: Sie wurde nicht gemessen."
    );

    // 7 ms: no lean yet, so the hint stands alone.
    s.mean_offset_ms = Some(7.0);
    s.late_hits = 0;
    assert_eq!(
        hint(&core, &s),
        "Die Treffer liegen beständig hinter dem Schlag (im Mittel 7 ms). Spielst du nicht \
         absichtlich so, kann das an der Latenz liegen: Sie wurde nicht gemessen."
    );

    core.update_settings(|s| s.latency_from = LatencyFrom::Click);
    assert!(hint(&core, &s).contains("gemessene Latenz"));
    let _ = std::fs::remove_dir_all(dir);
}

/// The demo, to be played to a silent take.
fn silent_player(name: &str) -> (Core, PathBuf) {
    let dir = temp_dir(name);
    let take = dir.join("take.wav");
    kontra_session::write_mono_wav(&take, &vec![0.0; 48_000 * 60], 48_000).unwrap();
    let options = QaOptions {
        input_file: Some(take),
        laptop_jack: false,
    };
    let mut core = Core::new(&dir, options);
    core.open(&demo()).unwrap();
    (core, dir)
}

fn tick_for(core: &mut Core, time: Duration) {
    let end = Instant::now() + time;
    while Instant::now() < end {
        core.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Plays until the loop of bar 1 has begun again and its pass is judged.
fn play_one_pass(core: &mut Core) {
    core.set_loop(0, 0);
    core.play();
    let end = Instant::now() + Duration::from_secs(20);
    let mut furthest = 0.0_f64;
    while core.position_s() > furthest - 1.0 && Instant::now() < end {
        furthest = furthest.max(core.position_s());
        core.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
    tick_for(core, Duration::from_millis(600));
}

/// The run saved last; a change of loop saves the passes before it on their own.
fn recorded(core: &Core) -> kontra_session::Run {
    core.progress_store().all()[0].runs.last().unwrap().clone()
}

#[test]
fn a_whole_pass_of_the_loop_counts() {
    let (mut core, dir) = silent_player("pass-counts");
    play_one_pass(&mut core);
    core.rewind();
    assert!(!recorded(&core).aborted);
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #450: a pass of a loop since switched off made the broken-off run a whole piece.
#[test]
fn a_loop_switched_off_leaves_no_whole_piece() {
    let (mut core, dir) = silent_player("loop-off");
    play_one_pass(&mut core);
    core.clear_loop();
    tick_for(&mut core, Duration::from_millis(1500));
    core.rewind();
    let run = recorded(&core);
    assert_eq!((run.section, run.aborted), (None, true));
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #450: a pass of one bar counted for the longer loop set after it.
#[test]
fn a_longer_loop_needs_its_own_pass() {
    let (mut core, dir) = silent_player("loop-longer");
    play_one_pass(&mut core);
    core.set_loop(0, 3);
    tick_for(&mut core, Duration::from_millis(1500));
    core.rewind();
    assert!(recorded(&core).aborted);
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #450: bars the workshop brought back could not be switched off for good.
#[test]
fn restored_bars_switched_off_stay_off() {
    let (mut core, dir) = at_the_demo("restored-off");
    core.set_mode(PracticeMode::Workshop);
    core.set_loop(2, 3);
    core.open(&demo()).unwrap();
    core.start_workshop_loop(0.0);
    assert_eq!(core.looping, Some((2, 3)));
    core.clear_loop();
    core.start_workshop_loop(0.0);
    assert_eq!(core.looping, Some((0, 1)));
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #450: the view stayed at the loop switched off, playing started at the beginning.
#[test]
fn view_and_start_agree_without_a_loop() {
    let (mut core, dir) = at_the_demo("loop-gone");
    core.set_loop(2, 3);
    core.clear_loop();
    assert_eq!(core.position_s(), 0.0);
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #450: the tuner or another key threw the view to bar 1, the bars stayed chosen.
#[test]
fn chosen_bars_stay_in_view() {
    let (mut core, dir) = at_the_demo("stay-in-view");
    core.set_loop(2, 3);
    let start = core.loop_seconds().0;
    core.stop_live();
    assert_eq!(core.position_s(), start, "after stop_live");
    core.set_transpose(2).unwrap();
    assert_eq!(core.position_s(), start, "transposed");
    core.set_backing(Some(dir.join("band.wav")), 0.0).unwrap();
    assert_eq!(core.position_s(), start, "with a recording");
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #450: a run broken off was the best result and let an exercise sit.
#[test]
fn a_broken_off_run_is_no_best_and_does_not_sit() {
    let (mut core, dir) = at_the_demo("no-best");
    let levels: Value = core.bundled_json().parse().unwrap();
    let first = PathBuf::from(levels[0]["items"][0]["path"].as_str().unwrap());
    core.open(&first).unwrap();
    let a = core.arrangement().unwrap().clone();
    let run = kontra_session::Run {
        finished_unix: 1,
        speed: 1.0,
        hit_rate: 1.0,
        spread_ms: Some(1.0),
        mode: "song".into(),
        section: Some((0.0, 4.0)),
        aborted: true,
        ..Default::default()
    };
    core.progress_store().record(&a, run).unwrap();

    let levels: Value = core.bundled_json().parse().unwrap();
    assert_eq!(levels[0]["items"][0]["mastered"], false);
    let progress: Value = core.progress_json_at(2).parse().unwrap();
    assert_eq!(progress["pieces"][0]["best"], Value::Null);
    assert_eq!(progress["pieces"][0]["sections"], json!([]));
    let _ = std::fs::remove_dir_all(dir);
}
