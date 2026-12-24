//! Review #450: whole passes survive a change of loop or mode; which files are the player's.

use super::*;
use std::time::{Duration, Instant};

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

/// Plays until the loop has begun again and its pass is judged.
fn play_one_pass(core: &mut Core) {
    core.play();
    let end = Instant::now() + Duration::from_secs(30);
    let mut furthest = 0.0_f64;
    while core.position_s() > furthest - 1.0 && Instant::now() < end {
        furthest = furthest.max(core.position_s());
        core.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
    let settled = Instant::now() + Duration::from_millis(600);
    while Instant::now() < settled {
        core.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn recorded(core: &Core) -> Vec<kontra_session::Run> {
    core.progress_store().all().remove(0).runs
}

fn judged(run: &kontra_session::Run) -> u32 {
    run.bars.iter().map(|b| b.judged).sum()
}

#[test]
fn a_mode_change_keeps_the_passes_of_the_workshop_loop() {
    let (mut core, dir) = silent_player("mode-keeps");
    core.set_mode(PracticeMode::Workshop);
    core.start_workshop_loop(0.0);
    let range = core.loop_seconds();
    play_one_pass(&mut core);
    core.set_mode(PracticeMode::Song);

    let runs = recorded(&core);
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].section, Some(range));
    assert_eq!(
        (runs[0].aborted, runs[0].mode.as_str()),
        (false, "workshop")
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn another_loop_keeps_the_passes_of_the_last() {
    let (mut core, dir) = silent_player("loop-keeps");
    core.set_loop(0, 0);
    let first = core.loop_seconds();
    play_one_pass(&mut core);
    core.set_loop(2, 3);
    assert!(core.is_playing(), "playing goes on");
    let kept = recorded(&core);
    assert_eq!(kept.len(), 1, "saved before the change: {kept:?}");
    assert_eq!((kept[0].section, kept[0].aborted), (Some(first), false));

    core.rewind();
    let runs = recorded(&core);
    // Nothing is counted twice: what follows holds only notes of the new loop.
    let total: u32 = runs.iter().map(judged).sum();
    assert_eq!(
        total,
        judged(&kept[0]) + runs.iter().skip(1).map(judged).sum::<u32>()
    );
    assert!(
        runs.iter()
            .skip(1)
            .all(|r| r.aborted && judged(r) < judged(&kept[0])),
        "{runs:?}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn only_the_players_files_are_own() {
    let dir = temp_dir("own-files");
    let core = Core::new(&dir, QaOptions::default());
    assert!(!core.is_own_file(&dir.join("packages/Pop/pop.mid")));
    assert!(!core.is_own_file(&dir.join("pieces/walk.musicxml")));
    assert!(!core.is_own_file(&dir.join("exercises/scale.musicxml")));
    assert!(!core.is_own_file(&Core::demo_path()));
    assert!(core.is_own_file(Path::new("/home/p/Musik/pieces/c.gp")));
    let _ = std::fs::remove_dir_all(dir);
}
