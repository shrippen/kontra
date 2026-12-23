//! A new speed, place or loop during the count-in waits for the piece: before, the piece began
//! under the counted beats (review #394).

use kontra_engine::{BackingAudio, Clock, Event, Output, Sound};
use kontra_model::{
    Arrangement, DetectedNote, InputSource, Instrument, Note, Pitch, TempoMap, TICKS_PER_QUARTER,
};
use kontra_session::{LoopRange, Mode, Practice, PracticeOptions, ScoreSettings};
use std::time::Duration;

const TICK: Duration = Duration::from_millis(5);

/// Takes every sound and plays none.
struct Silent;

impl Output for Silent {
    fn sample_rate(&self) -> u32 {
        1000
    }
    fn schedule(&mut self, _at_s: f64, _sound: Sound) -> bool {
        true
    }
    fn clear_from(&mut self, _from_s: f64) {}
    fn play_backing(&mut self, _audio: BackingAudio, _at_s: f64, _from_frame: usize) {}
    fn stop_backing(&mut self, _at_s: f64) {}
    fn set_gains(&mut self, _gains: kontra_engine::Gains) {}
}

/// Four bars of quarters at 120 BPM: one bar of count-in takes 2 s.
fn quarters() -> Arrangement {
    let mut piece = Arrangement::new("Quarters", Instrument::default_bass());
    piece.tempo = TempoMap::constant(120.0);
    for i in 0..16 {
        let tick = i * TICKS_PER_QUARTER;
        piece
            .notes
            .push(Note::new(tick, TICKS_PER_QUARTER, Pitch(28)));
    }
    piece.normalize();
    piece
}

fn run(practice: &mut Practice<Silent>, clock: &Clock, seconds: f64) {
    let end = clock.now_s() + seconds;
    while clock.now_s() < end {
        practice.tick();
        std::thread::sleep(TICK);
    }
}

/// Makes `change` in the second beat of the count-in; the piece begins at `start_s` after it.
fn check(change: fn(&mut Practice<Silent>), start_s: f64) {
    let clock = Clock::new();
    let mut practice = Practice::new(
        quarters(),
        Mode::Play,
        ScoreSettings::default(),
        PracticeOptions::default(),
        Silent,
        clock.clone(),
    );
    practice.play();
    assert_eq!(
        practice.count_in_beat(),
        Some(1),
        "counts from the start on"
    );

    run(&mut practice, &clock, 0.6);
    change(&mut practice);

    run(&mut practice, &clock, 0.6);
    assert_eq!(practice.count_in_beat(), Some(3));
    let position = practice.position_s();
    assert!(position <= start_s, "began at {position}");

    run(&mut practice, &clock, 1.2);
    assert_eq!(practice.count_in_beat(), None);
    let position = practice.position_s();
    assert!(position > start_s, "stands at {position}");
}

#[test]
fn a_new_speed_waits() {
    check(|p| p.set_speed(0.5), 0.0);
}

#[test]
fn a_new_place_waits() {
    check(|p| p.seek(1.0), 1.0);
}

#[test]
fn a_new_loop_waits() {
    let range = |p: &mut Practice<Silent>| {
        p.set_loop(Some(LoopRange {
            start_s: 1.0,
            end_s: 2.0,
        }))
    };
    check(range, 1.0);
}

/// Paused while still counting, the chosen loop is where the piece goes on; before, the pause
/// took the old place (review #394, round 3).
#[test]
fn a_pause_keeps_the_new_loop() {
    let clock = Clock::new();
    let mut practice = Practice::new(
        quarters(),
        Mode::Play,
        ScoreSettings::default(),
        PracticeOptions::default(),
        Silent,
        clock.clone(),
    );
    practice.play();
    run(&mut practice, &clock, 0.6);
    practice.set_loop(Some(LoopRange {
        start_s: 4.0,
        end_s: 6.0,
    }));
    run(&mut practice, &clock, 0.3);
    practice.pause();

    assert_eq!(practice.position_s(), 4.0);
}

/// A quarter plucked `at_s` after the start of the count-in.
fn plucked(practice: &mut Practice<Silent>, count_in_s: f64, at_s: f64) {
    practice.handle(Event::Note(DetectedNote {
        onset_s: count_in_s + at_s,
        midi: 28.0,
        confidence: 0.9,
        level_db: -12.0,
        source: InputSource::Line,
        technique: None,
        over_background: false,
    }));
}

/// Plucking along with the counted beats answers no note; before, each such pluck stood at the
/// piece's start and hit its first note (QA round 1, 23.12.).
#[test]
fn plucks_while_counting_hit_nothing() {
    for mode in [Mode::Play, Mode::Wait] {
        let clock = Clock::new();
        let mut practice = Practice::new(
            quarters(),
            mode,
            ScoreSettings::default(),
            PracticeOptions::default(),
            Silent,
            clock.clone(),
        );
        let count_in_s = clock.now_s() + 0.1;
        practice.play_from(count_in_s);
        for beat in 0..4 {
            plucked(&mut practice, count_in_s, f64::from(beat) * 0.5);
        }
        assert_eq!(practice.session().results(), [], "{mode:?}");

        // A little early for the first note is still that note.
        plucked(&mut practice, count_in_s, 1.96);
        assert_eq!(practice.session().results().len(), 1, "{mode:?}");
    }
}
