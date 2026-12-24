//! QA round 2 (planung/qa/RUNDE-2.md), library findings.

use super::library_view::wait_walked;
use super::*;
use crate::{store, RecentEntry};
use serde_json::Value;

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// A core with `dir/tabs` linked and walked.
fn linked(dir: &Path) -> Core {
    let mut core = Core::new(dir, QaOptions::default());
    core.link_folder(&dir.join("tabs")).unwrap();
    wait_walked(&mut core);
    core
}

/// Q2-07: a file of a linked folder could only get into a setlist after it was opened once.
#[test]
fn setlist_takes_a_never_opened_file() {
    let dir = temp_dir("q2-07");
    let piece = dir.join("tabs").join("etude.mid");
    std::fs::create_dir_all(dir.join("tabs")).unwrap();
    std::fs::copy(demo(), &piece).unwrap();
    let mut core = linked(&dir);

    core.setlist_create("Gig");
    core.setlist_add("Gig", &piece);

    let lists = json(&core.setlists_json());
    assert_eq!(lists[0]["pieces"].as_array().unwrap().len(), 1, "{lists}");
    core.open_from_setlist("Gig", 0).unwrap();
    assert_eq!(core.loaded_path(), Some(piece.as_path()));
    let _ = std::fs::remove_dir_all(dir);
}

/// Q2-10: a damaged file stood in the list like any song.
#[test]
fn a_damaged_file_is_marked() {
    let dir = temp_dir("q2-10");
    std::fs::create_dir_all(dir.join("tabs")).unwrap();
    std::fs::write(dir.join("tabs").join("broken.gp5"), b"no score").unwrap();
    std::fs::copy(demo(), dir.join("tabs").join("fine.mid")).unwrap();
    let mut core = linked(&dir);

    let page = json(&core.library_json("folder", "title", "none", ""));
    let rows = page["rows"].as_array().unwrap();
    let marks: Vec<(&str, bool)> = rows
        .iter()
        .map(|r| (r["format"].as_str().unwrap(), r["unreadable"] == true))
        .collect();
    assert_eq!(marks, [("GP5", true), ("MID", false)], "{rows:?}");

    // It does not get into a setlist, and the player is told why.
    core.setlist_create("Gig");
    let why = core.setlist_add("Gig", &dir.join("tabs").join("broken.gp5"));
    assert!(why.is_some());
    let _ = std::fs::remove_dir_all(dir);
}

/// Q2-16: with a dot in the folder's path the dialog added no ending, and the package was not
/// found again.
#[test]
fn saved_files_get_their_ending() {
    let dir = temp_dir("q2-16").join("v1.2");
    std::fs::create_dir_all(&dir).unwrap();
    let mut core = Core::new(&dir.join("data"), QaOptions::default());
    core.open(&demo()).unwrap();

    let name = "Emre - a-Moll Viertel";
    core.export_package(&demo(), &dir.join(name), PackageAudio::Link)
        .unwrap();
    assert!(dir.join(format!("{name}.kontra")).is_file(), "package");
    core.export_data(&dir.join("daten")).unwrap();
    assert!(dir.join("daten.json").is_file(), "data");

    // An ending already there is not doubled.
    core.export_data(&dir.join("zwei.JSON")).unwrap();
    assert!(dir.join("zwei.JSON").is_file());

    // The dialog asked about "keep", not about "keep.json": that file stays.
    std::fs::write(dir.join("keep.json"), "mine").unwrap();
    assert!(core.export_data(&dir.join("keep")).is_err());
    assert_eq!(
        std::fs::read_to_string(dir.join("keep.json")).unwrap(),
        "mine"
    );
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// The "unreadable" marks of the linked folder's rows, by format.
fn marks(core: &Core) -> Vec<bool> {
    let page = json(&core.library_json("folder", "title", "none", ""));
    let rows = page["rows"].as_array().unwrap();
    rows.iter().map(|r| r["unreadable"] == true).collect()
}

/// Review #447: a failed read stayed in the cache until the file changed, also when a new
/// version of Kontra reads the format or the rights were given meanwhile.
#[test]
fn a_failure_is_not_remembered_over_a_restart() {
    let dir = temp_dir("q2-10-restart");
    std::fs::create_dir_all(dir.join("tabs")).unwrap();
    std::fs::copy(demo(), dir.join("tabs").join("fine.mid")).unwrap();
    drop(linked(&dir));

    // As a version that could not read the file left the cache.
    let cache = store::cache_dir(&dir).join("library-meta.json");
    let mut known = json(&std::fs::read_to_string(&cache).unwrap());
    for entry in known.as_object_mut().unwrap().values_mut() {
        entry["meta"] = Value::Null;
    }
    std::fs::write(&cache, known.to_string()).unwrap();

    assert_eq!(marks(&linked(&dir)), [false]);
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #447: a file that could not be read at all (rights, a drive) is not called damaged.
#[test]
fn a_read_error_is_no_damage() {
    let dir = temp_dir("q2-10-io");
    // A folder where a file is expected: reading fails, also for root.
    let piece = dir.join("locked.mid");
    std::fs::create_dir_all(&piece).unwrap();
    let mut core = Core::new(&dir, QaOptions::default());
    core.library.add_known(RecentEntry {
        path: piece,
        title: "Locked".into(),
        ..Default::default()
    });
    core.library_rescan();
    while core.meta_busy() {
        core.library_changed();
    }

    let page = json(&core.library_json("own", "title", "none", "Locked"));
    assert_eq!(page["rows"][0]["unreadable"], false, "{page}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #447: a file that opens after all loses the mark.
#[test]
fn opening_takes_the_mark_away() {
    let dir = temp_dir("q2-10-open");
    let piece = dir.join("tabs").join("later.mid");
    std::fs::create_dir_all(dir.join("tabs")).unwrap();
    std::fs::write(&piece, b"no score").unwrap();
    let mut core = linked(&dir);
    assert_eq!(marks(&core), [true]);

    std::fs::copy(demo(), &piece).unwrap();
    core.open(&piece).unwrap();
    assert_eq!(marks(&core), [false]);
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #447: in a Flatpak the portal grants exactly the chosen name; a file of another
/// name beside it is silently dropped.
#[test]
fn a_portal_path_keeps_its_name() {
    let dir = temp_dir("q2-16-portal");
    let core = Core::new(&dir, QaOptions::default());
    for chosen in [
        "/run/user/1000/doc/1f2e/Sicherung",
        "/run/flatpak/doc/1f2e/Sicherung",
    ] {
        let path = core.save_path(Path::new(chosen), &["json"]).unwrap();
        assert_eq!(path, Path::new(chosen));
    }
    // Not the portal: a folder that only looks alike.
    let path = core.save_path(Path::new("/home/a/doc/x/Sicherung"), &["json"]);
    assert_eq!(path.unwrap(), Path::new("/home/a/doc/x/Sicherung.json"));
    let _ = std::fs::remove_dir_all(dir);
}
