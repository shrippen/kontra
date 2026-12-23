//! The beat before a loop, from its second round on.

use super::*;

/// LH-BEW-03: the beat before the loop clicks, and the backing starts with it.
#[test]
fn lead_beat_sounds() {
    let clock = Clock::new();
    let options = PracticeOptions {
        count_in_bars: 0,
        ..PracticeOptions::default()
    };
    let mut p = Practice::new(
        arrangement(),
        Mode::Play,
        ScoreSettings::default(),
        options,
        Recorder::default(),
        clock.clone(),
    );
    let song = std::env::temp_dir().join(format!("kontra-lead-{}.wav", std::process::id()));
    crate::write_mono_wav(&song, &[0.0; 8000], 1000).unwrap();
    p.set_backing(Some(BackingTrack::load(&song, 1000).unwrap()));
    p.set_loop(Some(LoopRange {
        lead_s: 0.5,
        ..LoopRange::new(2.0, 2.5)
    }));
    p.play();
    run(&mut p, &clock, 1.0);
    // The loop is a downbeat; the last beat of the bar before leads into it again.
    let clicks: Vec<&Sound> = p.output().sounds.iter().map(|(_, s)| s).collect();
    let (one, four) = (Sound::Click(Accent::Downbeat), Sound::Click(Accent::Beat));
    assert_eq!(clicks[..3], [&one, &four, &one]);
    let frames: Vec<usize> = p.output().backings.iter().map(|(_, f)| *f).collect();
    assert_eq!(frames[frames.len() - 2..], [2000, 1500], "{frames:?}");
}
