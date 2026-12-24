//! A piece's own name in the library (LH-BIB-17): kept over every way the file comes back, and
//! never touching what progress hangs on.

use super::*;
use serde_json::Value;
use std::time::{Duration, Instant};

const NAME: &str = "Zugabe";

/// A core with one piece: a copy of the demo, opened and renamed.
fn renamed(test: &str) -> (PathBuf, Core, PathBuf) {
    let dir = temp_dir(test);
    let piece = dir.join("etude.mid");
    std::fs::copy(demo(), &piece).unwrap();
    let mut core = Core::new(&dir, QaOptions::default());
    core.open(&piece).unwrap();
    core.rename_piece(&piece, &format!("  {NAME} "));
    (dir, core, piece)
}

fn rows(core: &Core, query: &str) -> Vec<Value> {
    let page: Value =
        serde_json::from_str(&core.library_json("all", "title", "none", query)).unwrap();
    page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["origin"] != "exercise")
        .cloned()
        .collect()
}

fn title(core: &Core) -> String {
    rows(core, "")[0]["title"].as_str().unwrap().to_string()
}

#[test]
fn the_name_is_shown_everywhere() {
    let (dir, mut core, piece) = renamed("rename-shown");
    assert_eq!(title(&core), NAME);
    assert_eq!(core.loaded_title(), NAME);
    assert_eq!(rows(&core, "zugabe").len(), 1, "the search finds it");

    core.setlist_create("Friday");
    core.setlist_add("Friday", &piece);
    assert!(core.setlists_json().contains(NAME));
    let song_id = core.library.entry(&piece).unwrap().song_id.clone();
    assert_eq!(core.song_title(&song_id, "stored"), NAME);
    let _ = std::fs::remove_dir_all(dir);
}

/// The menu offers renaming where a name can be kept: a piece with an entry.
#[test]
fn only_a_known_piece_can_be_renamed() {
    let (dir, mut core, piece) = renamed("rename-offer");
    assert_eq!(rows(&core, "")[0]["renamable"], true);
    core.library.recent.retain(|e| e.path != piece);
    core.link_folder(&dir).unwrap();

    let until = Instant::now() + Duration::from_secs(20);
    while rows(&core, "").is_empty() {
        core.library_changed();
        assert!(Instant::now() < until, "the folder was never read");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(rows(&core, "")[0]["renamable"], false);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_name_survives_coming_back() {
    let (dir, mut core, piece) = renamed("rename-back");
    core.open(&piece).unwrap();
    assert_eq!(title(&core), NAME, "opened again");
    let (added, failed) = core.add_files(std::slice::from_ref(&piece));
    assert_eq!((added.len(), failed.len()), (1, 0));
    assert_eq!(title(&core), NAME, "imported again");
    let core = Core::new(&dir, QaOptions::default());
    assert_eq!(title(&core), NAME, "started again");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_name_follows_a_moved_file() {
    let (dir, mut core, piece) = renamed("rename-moved");
    let after = dir.join("tabs/etude.mid");
    std::fs::create_dir_all(after.parent().unwrap()).unwrap();
    std::fs::rename(&piece, &after).unwrap();
    core.link_folder(&dir.join("tabs")).unwrap();

    let until = Instant::now() + Duration::from_secs(20);
    while core.library.entry(&after).is_none() {
        core.library_changed();
        assert!(Instant::now() < until, "the entry never followed");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(title(&core), NAME);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn renaming_leaves_progress_alone() {
    let (dir, mut core, piece) = renamed("rename-progress");
    let before = core.library.entry(&piece).unwrap().clone();
    let run = kontra_session::Run {
        aborted: false,
        spread_ms: None,
        muted_in_time: None,
        bars: Vec::new(),
        finished_unix: 5_000,
        practice_s: 60.0,
        speed: 1.0,
        hit_rate: 0.9,
        mode: "song".into(),
        section: None,
        hardest_bars: Vec::new(),
        hesitant_bars: Vec::new(),
    };
    let a = core.arrangement().unwrap().clone();
    core.progress_store().record(&a, run).unwrap();

    core.rename_piece(&piece, "Other");
    core.open(&piece).unwrap();
    let entry = core.library.entry(&piece).unwrap();
    assert_eq!(entry.song_id, before.song_id);
    assert_eq!(entry.title, before.title);
    assert_eq!(rows(&core, "")[0]["bestPercent"], 90.0);
    assert!(piece.exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn no_name_of_its_own_means_the_files_title() {
    let (dir, mut core, piece) = renamed("rename-empty");
    let own = core.library.entry(&piece).unwrap().title.clone();
    core.rename_piece(&piece, "   ");
    assert_eq!(title(&core), own);
    core.rename_piece(&piece, NAME);
    core.rename_piece(&piece, &own);
    assert_eq!(title(&core), own);
    let saved = std::fs::read_to_string(dir.join("library.json")).unwrap();
    assert!(!saved.contains("\"name\""), "{saved}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_bundled_exercise_keeps_its_title() {
    let dir = temp_dir("rename-bundled");
    let mut core = Core::new(&dir, QaOptions::default());
    let levels: Value = serde_json::from_str(&core.bundled_json()).unwrap();
    let path = PathBuf::from(levels[0]["items"][0]["path"].as_str().unwrap());
    core.open(&path).unwrap();
    let own = core.loaded_title();
    core.rename_piece(&path, NAME);
    assert_eq!(core.loaded_title(), own);
    assert_eq!(core.library.entry(&path).unwrap().name, None);
    let _ = std::fs::remove_dir_all(dir);
}

/// The title of a loaded piece whose entry moved on (its file went into a linked folder).
#[test]
fn a_loaded_piece_without_an_entry_keeps_its_title() {
    let (dir, mut core, piece) = renamed("rename-loaded");
    core.library.recent.retain(|e| e.path != piece);
    let own = core.arrangement().unwrap().title.clone();
    assert_eq!(core.loaded_title(), own);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_package_opened_again_says_the_name() {
    let (dir, mut core, piece) = renamed("rename-package");
    let package = dir.join("etude.kontra");
    core.export_package(&piece, &package, PackageAudio::Link)
        .unwrap();
    core.open(&package).unwrap();
    let copy = core.loaded_path().unwrap().to_path_buf();
    core.rename_piece(&copy, NAME);

    core.take_notice();
    core.open(&package).unwrap();
    let said = core.take_notice().unwrap();
    assert!(said.contains(NAME), "{said}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #405: the dialog offers the title as shown, its key in the player's notation;
/// confirmed unchanged it is no name of the player's.
#[test]
fn the_shown_title_is_no_name() {
    let dir = temp_dir("rename-unchanged");
    // Where generated pieces arrive: only their key is written anew.
    let piece = dir.join("packages").join("Pop").join("pop.mid");
    std::fs::create_dir_all(piece.parent().unwrap()).unwrap();
    std::fs::copy(demo(), &piece).unwrap();
    let mut core = Core::new(&dir, QaOptions::default());
    core.open(&piece).unwrap();
    core.library.entry_mut(&piece).unwrap().title = "Stück Pop in Bb (80 BPM)".into();
    let shown = title(&core);
    assert_ne!(shown, "Stück Pop in Bb (80 BPM)");

    core.rename_piece(&piece, &shown);
    assert_eq!(core.library.entry(&piece).unwrap().name, None);
    let _ = std::fs::remove_dir_all(dir);
}
