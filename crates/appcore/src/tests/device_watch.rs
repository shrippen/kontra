//! The checks of every tick never list devices in the thread of the window (N5).

use super::*;
use crate::standby::Held;
use crate::unplug::Lost;
use kontra_model::{Connection, DeviceInfo, NULL_DEVICE};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// No device of this machine: opening it fails at once. The output is the null one, so no
/// test opens a real device.
const INPUT: &str = "kontra-test:interface";
const PATIENCE: Duration = Duration::from_secs(20);

thread_local! {
    /// Listings made in this thread.
    static LISTED_HERE: Cell<usize> = const { Cell::new(0) };
}

fn counted(direction: Direction) -> Vec<DeviceInfo> {
    LISTED_HERE.set(LISTED_HERE.get() + 1);
    vec![DeviceInfo {
        id: INPUT.into(),
        name: "Interface".into(),
        direction,
        is_default: true,
        connection: Connection::Usb,
        sample_rate: 48_000,
        channels: 2,
        past_pipewire: false,
    }]
}

fn core(name: &str) -> (Core, PathBuf) {
    let dir = temp_dir(name);
    let mut core = Core::new(&dir, QaOptions::default());
    core.list_devices_with(counted);
    core.update_settings(|s| {
        s.setup_done = true;
        s.output_device = Some(NULL_DEVICE.into());
    });
    LISTED_HERE.set(0);
    (core, dir)
}

/// Ticks until `done`; a hang fails the test.
fn tick_until(core: &mut Core, mut done: impl FnMut(&mut Core, &[UiEvent]) -> bool) {
    let until = Instant::now() + PATIENCE;
    loop {
        let events = core.tick();
        if done(core, &events) {
            return;
        }
        assert!(Instant::now() < until, "nothing happened");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The standby looked for its input every five seconds and listed inputs and outputs there.
#[test]
fn the_standby_lists_in_the_background() {
    let (mut core, dir) = core("standby-lists");
    core.keep_devices_open();
    // The input it finds does not open here: tried, it waits for the next try.
    let start = Instant::now();
    tick_until(&mut core, |core, _| core.standby.waits_past(start));
    assert_eq!(LISTED_HERE.get(), 0);
    let _ = std::fs::remove_dir_all(dir);
}

/// A lost input was looked for every two seconds the same way.
#[test]
fn a_lost_input_is_looked_for_in_the_background() {
    let (mut core, dir) = core("lost-lists");
    core.lost = Some(Lost::of(Some(INPUT.into())));
    tick_until(&mut core, |_, events| {
        events.iter().any(|e| matches!(e, UiEvent::InputBack(_)))
    });
    assert_eq!(LISTED_HERE.get(), 0);
    let _ = std::fs::remove_dir_all(dir);
}

/// A list from before the loss still shows the device: it does not count as back.
#[test]
fn an_old_list_brings_nothing_back() {
    let (mut core, dir) = core("lost-old");
    core.relist_devices();
    tick_until(&mut core, |core, _| core.devices_poll());
    core.list_devices_with(|_| Vec::new());
    core.lost = Some(Lost::of(Some(INPUT.into())));

    let until = Instant::now() + Duration::from_secs(3);
    while Instant::now() < until {
        let back = core
            .tick()
            .into_iter()
            .any(|e| matches!(e, UiEvent::InputBack(_)));
        assert!(!back);
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The first list, asked for at start, is the one the standby waits for: no second one.
#[test]
fn the_standby_waits_for_the_list_on_its_way() {
    static LISTED: AtomicUsize = AtomicUsize::new(0);
    let (mut core, dir) = core("standby-first");
    core.list_devices_with(|direction| {
        LISTED.fetch_add(1, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(50));
        counted(direction)
    });
    core.keep_devices_open();
    core.list_devices_early();
    let start = Instant::now();
    tick_until(&mut core, |core, _| core.standby.waits_past(start));
    // Inputs and outputs, once.
    assert_eq!(LISTED.load(Ordering::Relaxed), 2);
    let _ = std::fs::remove_dir_all(dir);
}

/// The devices of a mode go to the standby by the last list, which may be old: an output
/// plugged in during the run must not wait for the next one (review #387).
#[test]
fn a_new_list_corrects_the_taken_devices() {
    let (mut core, dir) = core("standby-confirm");
    core.keep_devices_open();
    let take = dir.join("take.wav");
    kontra_session::write_mono_wav(&take, &vec![0.0; 48_000 * 6], 48_000).unwrap();
    core.qa.input_file = Some(take);
    core.start_tuner().unwrap();
    core.stop_tuner();
    core.qa.input_file = None;

    // Held with the right devices: they stay.
    core.hold_parked(Held::of(INPUT.into(), Some(NULL_DEVICE.into())));
    tick_until(&mut core, |core, _| !core.standby.is_unconfirmed());
    assert!(core.is_standing_by());

    // Held on the system's output while the chosen one is back.
    core.release_standby();
    core.hold_parked(Held::of(INPUT.into(), None));
    tick_until(&mut core, |core, _| !core.standby.is_unconfirmed());
    assert!(!core.is_standing_by());
    let _ = std::fs::remove_dir_all(dir);
}
