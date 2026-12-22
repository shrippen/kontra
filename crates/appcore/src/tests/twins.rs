//! One file under two paths is one piece (QA 27.10., M24).

use super::*;
use crate::store::BeatMap;
use serde_json::Value;
use std::time::{Duration, Instant};

/// A copy of the demo piece at `dir/name`.
fn copy_of_demo(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::copy(demo(), &path).unwrap();
    path
}

/// Lets the background compare end and takes its result; a hang fails the test.
fn join_twins(core: &mut Core) {
    let until = Instant::now() + Duration::from_secs(20);
    core.library_rescan();
    while core.walk_busy() || core.meta_busy() || core.twins_busy() {
        assert!(Instant::now() < until, "no compare ended");
        core.library_changed();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn run(at: u64) -> Run {
    Run {
        spread_ms: None,
        muted_in_time: None,
        finished_unix: at,
        practice_s: 60.0,
        speed: 1.0,
        hit_rate: 0.9,
        mode: "song".into(),
        section: None,
        hardest_bars: Vec::new(),
        hesitant_bars: Vec::new(),
        bars: Vec::new(),
    }
}

fn paths(core: &Core, source: &str) -> Vec<String> {
    let page: Value = serde_json::from_str(&core.library_json(source, "", "", "")).unwrap();
    let rows = page["rows"].as_array().unwrap();
    rows.iter()
        .filter(|r| r["origin"] != "exercise")
        .map(|r| r["path"].as_str().unwrap().to_string())
        .collect()
}

/// Two folders with the same file, imported one after the other: one entry, and the second
/// setlist names it.
#[test]
fn a_folder_import_lists_a_copy_once() {
    let dir = temp_dir("twin-import");
    let first = copy_of_demo(&dir, "a/etude.mid");
    copy_of_demo(&dir, "b/kopie.mid");
    copy_of_demo(&dir, "b/zweite.mid");
    let mut core = Core::new(&dir, QaOptions::default());

    core.import_folder(&dir.join("a"), false);
    let (added, failed) = core.import_folder(&dir.join("b"), true);

    let known: Vec<&PathBuf> = core.library.recent.iter().map(|e| &e.path).collect();
    assert_eq!(known, [&first], "{failed:?}");
    assert_eq!(added, 1);
    assert_eq!(core.library.setlists[0].pieces, [first]);
    let _ = std::fs::remove_dir_all(dir);
}

/// Opening the copy opens the known piece: its runs, tags and loops are there.
#[test]
fn opening_a_copy_opens_the_known_piece() {
    let dir = temp_dir("twin-open");
    let first = copy_of_demo(&dir, "a/etude.mid");
    let copy = copy_of_demo(&dir, "b/kopie.mid");
    let mut core = Core::new(&dir, QaOptions::default());

    core.open(&first).unwrap();
    core.open(&copy).unwrap();

    assert_eq!(core.library.recent.len(), 1);
    assert_eq!(core.loaded_path(), Some(first.as_path()));
    assert!(copy.exists());
    let _ = std::fs::remove_dir_all(dir);
}

/// A library that holds a file twice: the entries join in the background, and nothing the
/// player did with either is lost. The files stay.
#[test]
fn double_entries_join_with_both_progresses() {
    let dir = temp_dir("twin-join");
    let first = copy_of_demo(&dir, "a/etude.mid");
    let copy = copy_of_demo(&dir, "b/kopie.mid");
    let mut core = Core::new(&dir, QaOptions::default());
    core.open(&first).unwrap();
    let known = core.library.recent[0].clone();
    let mut a = core.arrangement().unwrap().clone();
    core.progress_store().record(&a, run(1)).unwrap();
    // The copy was played under its file name, so its runs have another id.
    a.title = "kopie".into();
    core.progress_store().record(&a, run(2)).unwrap();
    let doubled = RecentEntry {
        path: copy.clone(),
        song_id: ProgressStore::song_id(&a),
        tags: vec!["Band".into()],
        backing: Some("/band.wav".into()),
        backing_offset_s: 1.5,
        target_speed: Some(0.8),
        last_unix: known.last_unix + 1,
        ..known.clone()
    };
    core.library.recent.push(doubled);
    core.library
        .beat_maps
        .insert(copy.clone(), BeatMap::default());
    core.library.setlists.push(Setlist {
        name: "Freitag".into(),
        pieces: vec![copy.clone(), first.clone()],
    });

    join_twins(&mut core);

    assert_eq!(core.library.recent.len(), 1);
    let joined = &core.library.recent[0];
    assert_eq!(joined.path, first, "the loaded one stays");
    assert_eq!(joined.song_id, known.song_id);
    assert_eq!(joined.tags, ["Band"]);
    assert_eq!(joined.backing.as_deref(), Some(Path::new("/band.wav")));
    assert_eq!(joined.backing_offset_s, 1.5);
    assert_eq!(joined.target_speed, Some(0.8));
    assert!(core.library.beat_maps.contains_key(&first));
    assert_eq!(core.library.setlists[0].pieces, [first.clone(), first]);
    let runs = core.progress_store().load_id(&known.song_id).unwrap().runs;
    let at: Vec<u64> = runs.iter().map(|r| r.finished_unix).collect();
    assert_eq!(at, [1, 2]);
    assert!(copy.exists());
    let _ = std::fs::remove_dir_all(dir);
}

/// Another track of the same file is another piece.
#[test]
fn two_tracks_of_one_file_stay_two_pieces() {
    let dir = temp_dir("twin-tracks");
    let first = copy_of_demo(&dir, "a/etude.mid");
    let copy = copy_of_demo(&dir, "b/kopie.mid");
    let mut core = Core::new(&dir, QaOptions::default());
    core.open(&first).unwrap();
    let other = RecentEntry {
        path: copy,
        track: 1,
        ..core.library.recent[0].clone()
    };
    core.library.recent.push(other);

    join_twins(&mut core);

    assert_eq!(core.library.recent.len(), 2);
    let _ = std::fs::remove_dir_all(dir);
}

/// Copies in a linked folder show once in the list, and each in its own folder.
#[test]
fn linked_copies_show_once_and_in_their_folder() {
    let dir = temp_dir("twin-linked");
    let first = copy_of_demo(&dir, "tabs/a/etude.mid");
    let copy = copy_of_demo(&dir, "tabs/b/etude.mid");
    let mut core = Core::new(&dir, QaOptions::default());
    core.link_folder(&dir.join("tabs")).unwrap();
    join_twins(&mut core);

    assert_eq!(paths(&core, "all"), [first.to_string_lossy()]);
    let folder = format!("folder:{}", dir.join("tabs/b").display());
    assert_eq!(paths(&core, &folder), [copy.to_string_lossy()]);
    let _ = std::fs::remove_dir_all(dir);
}
