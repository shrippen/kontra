//! Reading linked folders beside the page.

use super::library_view::wait_walked;
use super::*;
use crate::folders::Walked;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Lets `held_walk` end.
static RELEASED: AtomicBool = AtomicBool::new(false);
/// `held_walk` has ended.
static WALKED: AtomicBool = AtomicBool::new(false);

/// A share that answers only once released; gives up after a while, so that a caller waiting
/// for it fails instead of hanging.
fn held_walk(_: &Path) -> Walked {
    let until = Instant::now() + Duration::from_secs(10);
    while !RELEASED.load(Ordering::SeqCst) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    WALKED.store(true, Ordering::SeqCst);
    Walked::default()
}

/// The page opens while a slow share is read: asking for the walk returns before it ends.
/// Not by the clock: a busy Windows runner took longer than 300 ms without waiting for it.
#[test]
fn a_slow_walk_does_not_block_the_caller() {
    let dir = temp_dir("slow");
    let tabs = dir.join("tabs");
    std::fs::create_dir_all(&tabs).unwrap();
    let mut core = Core::new(&dir, QaOptions::default());
    core.walk_with(held_walk);
    core.link_folder(&tabs).unwrap();
    core.library_rescan();
    let _ = core.library_json("all", "title", "none", "");
    core.tick();
    assert!(!WALKED.load(Ordering::SeqCst), "waited for the walk");
    assert!(!core.library_changed(), "not done yet");
    RELEASED.store(true, Ordering::SeqCst);
    wait_walked(&mut core);
    let _ = std::fs::remove_dir_all(dir);
}
