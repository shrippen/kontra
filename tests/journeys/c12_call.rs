//! J-C12 Ruf und Antwort (P1 Lea; LH-LRN-19): Kontra calls two bars, Lea answers the next two.
//! She plays the first answer and leaves the second out, twice: only the second call's tab
//! shows, and no call is judged.

use crate::common::{render, run_until, write_marked, Profile};
use kontra_appcore::{Core, PracticeMode, UiEvent};
use kontra_model::Arrangement;
use std::time::Duration;

const CHORD: &str = "chord Am";
/// Eight bars in quarters: two calls, each with its answer.
const LINE: [u8; 32] = [33; 32];
/// Two bars of 4/4 at 120 BPM.
const CALL_S: f64 = 4.0;
/// A run lasts 18 s with its count-in.
const RUN_LIMIT: Duration = Duration::from_secs(30);

/// What Lea plays: the first answer only.
fn first_answer(piece: &Arrangement) -> Arrangement {
    let mut played = piece.clone();
    let answer = piece.calls[0].1..piece.calls[1].0;
    played.notes.retain(|n| answer.contains(&n.start_ticks));
    played
}

/// Where the tab is hidden, in seconds.
fn hidden(core: &Core) -> Vec<[f64; 2]> {
    serde_json::from_str(&core.call_hidden_json()).unwrap()
}

fn run_through(core: &mut Core) -> serde_json::Value {
    core.play();
    finish(core)
}

fn finish(core: &mut Core) -> serde_json::Value {
    let events = run_until(core, RUN_LIMIT, |e| matches!(e, UiEvent::Finished { .. }));
    core.stop_live();
    let summary = events.iter().find_map(|e| match e {
        UiEvent::Finished { summary_json } => Some(summary_json),
        _ => None,
    });
    serde_json::from_str(summary.expect("finished")).unwrap()
}

#[test]
fn only_the_missed_call_shows_its_tab() {
    let profile = Profile::new("c12");
    let score = profile.dir.join("ruf.mid");
    write_marked(&score, "Ruf", &LINE, &[CHORD]);

    let mut core = profile.core(None);
    core.open(&score).unwrap();
    assert!(core.set_call(true));
    let take = profile.dir.join("lea.wav");
    render(
        &take,
        &first_answer(core.arrangement().unwrap()),
        Default::default(),
    );

    let mut core = profile.core(Some(&take));
    core.open(&score).unwrap();
    assert!(core.set_call(true));
    core.set_mode(PracticeMode::Song);
    let both = [[0.0, 2.0 * CALL_S], [2.0 * CALL_S, 4.0 * CALL_S]];
    assert_eq!(hidden(&core), both);

    // Half of the judged notes: the calls count neither as hits nor as misses.
    let summary = run_through(&mut core);
    assert_eq!(summary["hitRateText"], "50 % getroffen", "{summary}");
    assert_eq!(hidden(&core), both, "one failed try");

    run_through(&mut core);
    assert_eq!(hidden(&core), both[..1], "the second call's tab shows");
}

/// Review #383: with the loop released on the way, the run's end counted its first pass again.
/// Lea misses the first answer once, then plays it and goes on to the end.
#[test]
fn a_released_loop_counts_each_pass_once() {
    let profile = Profile::new("c12-loop");
    let score = profile.dir.join("ruf.mid");
    write_marked(&score, "Ruf", &LINE, &[CHORD]);

    let mut core = profile.core(None);
    core.open(&score).unwrap();
    assert!(core.set_call(true));
    let mut played = first_answer(core.arrangement().unwrap());
    let second_pass = core.arrangement().unwrap().calls[1].0;
    for note in &mut played.notes {
        note.start_ticks += second_pass;
    }
    let take = profile.dir.join("lea.wav");
    render(&take, &played, Default::default());

    let mut core = profile.core(Some(&take));
    core.open(&score).unwrap();
    assert!(core.set_call(true));
    core.set_mode(PracticeMode::Workshop);
    core.set_loop(0, 3);
    let both = hidden(&core);
    core.play();
    run_until(&mut core, RUN_LIMIT, |e| {
        matches!(e, UiEvent::PassComplete { .. })
    });
    core.clear_loop();
    finish(&mut core);
    assert_eq!(hidden(&core), both, "one failed try at each call");
}
