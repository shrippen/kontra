use super::*;
use crate::device_lists::ListDevices;
use crate::QaOptions;

/// A core on a fresh data folder with the silent output.
fn core(name: &str) -> (Core, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("kontra-cal-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut core = file_core(&dir);
    core.update_settings(|s| s.output_device = Some("kontra:null".into()));
    (core, dir)
}

fn clicks(latency_ms: f64) -> CalibrationResult {
    CalibrationResult::Measured {
        latency_ms,
        spread_ms: 1.0,
    }
}

fn cable(latency_ms: f64) -> LoopbackResult {
    LoopbackResult::Measured {
        latency_ms,
        spread_ms: 0.5,
    }
}

// Review #202: a player 30 ms ahead at 20 ms latency is heard 10 ms before the click; the
// latency is clamped to 0, the click value keeps −10 for a later lean.
#[test]
fn keeps_the_click_median_unclamped() {
    let (mut core, dir) = core("unclamped");
    core.calibrated(clicks(-10.0));
    assert_eq!(core.settings.latency_ms, 0.0);
    assert_eq!(core.settings.click_ms, Some(-10.0));
    let _ = std::fs::remove_dir_all(dir);
}

// Review #202: a click value from before the cable is no lean; only clicks after it are.
#[test]
fn cable_forgets_earlier_clicks() {
    let (mut core, dir) = core("cable-after");
    core.calibrated(clicks(-10.0));
    core.looped(cable(20.0));
    assert_eq!(core.lean_ms(), None);
    assert_eq!(core.latency_note(), core.tr("latency.from.loopback", &[]));
    core.calibrated(clicks(-10.0));
    assert_eq!(core.lean_ms(), Some(-30.0));
    let _ = std::fs::remove_dir_all(dir);
}

/// A profile measured by cable (20 ms) and on the clicks (5 ms) on `on`.
fn measured_profile(name: &str, on: AudioPath) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kontra-cal-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut core = file_core(&dir);
    core.update_settings(|s| s.output_device = Some(kontra_model::NULL_DEVICE.into()));
    core.update_settings(|s| {
        s.latency_ms = 20.0;
        s.latency_from = LatencyFrom::Loopback;
        s.loopback_ms = Some(20.0);
        s.click_ms = Some(5.0);
        s.measured_on = Some(on);
    });
    dir
}

/// A core fed by a file: its input resolves without any device.
fn file_core(dir: &std::path::Path) -> Core {
    let qa = QaOptions {
        input_file: Some(dir.join("take.wav")),
        laptop_jack: false,
    };
    Core::new(dir, qa)
}

// Review #202 round 2: with automatic choice the settings stay, the device changes. A
// start that resolves another input forgets the measurements; the hint may show again.
#[test]
fn other_resolved_device_forgets() {
    let usb = AudioPath {
        input: Some("alsa:front:CARD=USB,DEV=0".into()),
        output: Some(kontra_model::NULL_DEVICE.into()),
        kind: crate::InputKind::Line,
    };
    let dir = measured_profile("resolved-other", usb);
    let core = file_core(&dir);
    let s = &core.settings;
    assert_eq!((s.loopback_ms, s.click_ms), (None, None));
    assert_eq!(s.latency_from, LatencyFrom::Manual);
    assert_eq!(s.latency_ms, 20.0, "the value stays as a starting point");
    assert_eq!(core.lean_ms(), None);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn same_resolved_device_keeps() {
    let dir = std::env::temp_dir().join(format!("kontra-cal-probe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut probe = file_core(&dir);
    probe.update_settings(|s| s.output_device = Some(kontra_model::NULL_DEVICE.into()));
    let here = probe.audio_path();
    drop(probe);
    let _ = std::fs::remove_dir_all(&dir);

    let dir = measured_profile("resolved-same", here);
    let core = file_core(&dir);
    assert_eq!(core.settings.latency_from, LatencyFrom::Loopback);
    assert_eq!(core.lean_ms(), Some(-15.0));
    let _ = std::fs::remove_dir_all(dir);
}

// Review #202: another device has another latency; its measurements no longer hold.
#[test]
fn device_change_forgets_measurements() {
    let (mut core, dir) = core("device");
    core.looped(cable(20.0));
    core.calibrated(clicks(5.0));
    core.update_settings(|s| s.output_device = Some("kontra:null".into()));
    assert_eq!(core.lean_ms(), Some(-15.0), "same device: kept");

    core.reconfigure(|s| s.input_device = Some("other".into()));
    let s = &core.settings;
    assert_eq!((s.loopback_ms, s.click_ms), (None, None));
    assert_eq!(s.latency_from, LatencyFrom::Manual);
    assert_eq!(s.latency_ms, 20.0, "the value stays as a starting point");
    let _ = std::fs::remove_dir_all(dir);
}

// LH-EIN-05, issue #434: a measurement stays with its devices; back on them it holds again.
#[test]
fn back_on_the_device_its_measurement_holds() {
    let (mut core, dir) = core("back");
    core.reconfigure(|s| s.input_device = Some("a".into()));
    core.looped(cable(20.0));
    core.calibrated(clicks(5.0));

    core.reconfigure(|s| s.input_device = Some("b".into()));
    assert_eq!(core.settings.loopback_ms, None, "nothing measured on b");
    core.looped(cable(33.0));

    core.reconfigure(|s| s.input_device = Some("a".into()));
    assert_eq!(core.settings.latency_ms, 20.0);
    assert_eq!(core.settings.latency_from, LatencyFrom::Loopback);
    assert_eq!(core.lean_ms(), Some(-15.0));
    let _ = std::fs::remove_dir_all(dir);
}

// LH-EIN-05: the measurements survive a restart.
#[test]
fn measurements_survive_restart() {
    let (mut core, dir) = core("restart");
    core.looped(cable(20.0));
    assert!(core.latency_line().contains("gemerkt") || core.latency_line().contains("kept"));
    core.reconfigure(|s| s.input_device = Some("b".into()));
    assert_eq!(core.latency_line(), "", "nothing measured on b");
    core.floor_measured(-55.0);
    assert_eq!(core.settings.latency_ms, 20.0, "typed-in start value");
    drop(core);

    let mut core = file_core(&dir);
    assert_eq!(core.settings.loopback_ms, None);
    core.reconfigure(|s| s.input_device = None);
    assert_eq!(core.settings.loopback_ms, Some(20.0));
    assert_eq!(core.settings.onset_gate_db, None, "the floor was b's");
    core.reconfigure(|s| s.input_device = Some("b".into()));
    assert_eq!(core.settings.onset_gate_db, Some(-55.0));
    assert_eq!(core.settings.latency_from, LatencyFrom::Manual);
    let _ = std::fs::remove_dir_all(dir);
}

// Issue #434: the single measurement of older files stays with the devices it was made on,
// also when others are in use at the first start.
#[test]
fn old_measurement_waits_for_its_devices() {
    let on = AudioPath {
        input: Some("file:a".into()),
        output: Some(kontra_model::NULL_DEVICE.into()),
        kind: crate::InputKind::Line,
    };
    let dir = measured_profile("old", on);
    let file = dir.join("settings.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
    old.as_object_mut().unwrap().remove("measurements");
    std::fs::write(&file, old.to_string()).unwrap();

    let mut core = file_core(&dir);
    assert_eq!(core.settings.loopback_ms, None, "other devices in use");
    core.reconfigure(|s| s.input_device = Some("a".into()));
    assert_eq!(core.lean_ms(), Some(-15.0));
    let _ = std::fs::remove_dir_all(dir);
}

// A replaced interface under the automatic choice: the old one's measurement waits.
#[test]
fn replugged_interface_has_its_measurement() {
    let (mut core, dir) = core("replug");
    core.qa.input_file = None;
    core.list_devices_with(scarlett);
    core.looped(cable(20.0));

    core.list_devices_with(behringer);
    core.check_audio_path();
    assert_eq!(core.settings.loopback_ms, None);
    core.looped(cable(30.0));

    core.list_devices_with(scarlett);
    core.check_audio_path();
    assert_eq!(core.settings.latency_ms, 20.0);
    let _ = std::fs::remove_dir_all(dir);
}

thread_local! {
    /// Listings made on this thread; a background listing counts on its own.
    static LISTED_HERE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn counted(direction: Direction) -> Vec<DeviceInfo> {
    LISTED_HERE.with(|n| n.set(n.get() + 1));
    scarlett(direction)
}

/// A core at real devices with a cable value of 20 ms on the Scarlett.
fn measured_core(name: &str) -> (Core, std::path::PathBuf) {
    let (mut core, dir) = core(name);
    core.qa.input_file = None;
    core.update_settings(|s| s.output_device = None);
    core.list_devices_with(counted);
    core.looped(cable(20.0));
    LISTED_HERE.with(|n| n.set(0));
    (core, dir)
}

fn wait_for_lists(core: &mut Core) {
    let started = std::time::Instant::now();
    while !core.devices_poll() && started.elapsed().as_secs() < 10 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

// Review #439: with a measurement, new lists and a choice listed again on the window's
// thread, about 690 ms under ALSA, every 5 s.
#[test]
fn new_lists_and_a_choice_list_in_the_background() {
    let (mut core, dir) = measured_core("background");
    core.relist_devices();
    wait_for_lists(&mut core);
    core.reconfigure(|s| s.input_device = Some("other".into()));
    assert_eq!(LISTED_HERE.with(std::cell::Cell::get), 0);
    assert_eq!(core.settings.loopback_ms, Some(20.0), "the same Scarlett");
    let _ = std::fs::remove_dir_all(dir);
}

// Review #439: before the first list a choice decides nothing; the lists do, when they come.
#[test]
fn a_choice_before_the_first_list_waits_for_it() {
    let (mut core, dir) = measured_core("unlisted");
    core.reconfigure(|s| s.input_device = Some("other".into()));
    assert_eq!(LISTED_HERE.with(std::cell::Cell::get), 0);
    assert_eq!(core.settings.loopback_ms, None, "not known yet");

    wait_for_lists(&mut core);
    assert_eq!(core.settings.loopback_ms, Some(20.0));
    let _ = std::fs::remove_dir_all(dir);
}

// Review #439: an older file, the same devices at the first start, then another choice.
#[test]
fn old_measurement_survives_a_first_choice() {
    let on = AudioPath {
        input: Some("file:".into()),
        output: Some(kontra_model::NULL_DEVICE.into()),
        kind: crate::InputKind::Line,
    };
    let dir = measured_profile("old-same", on);
    let file = dir.join("settings.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
    old.as_object_mut().unwrap().remove("measurements");
    std::fs::write(&file, old.to_string()).unwrap();

    let mut core = file_core(&dir);
    let line = core.latency_line();
    assert!(line.contains("gemerkt") || line.contains("kept"), "{line}");
    core.reconfigure(|s| s.input_device = Some("b".into()));
    core.reconfigure(|s| s.input_device = None);
    assert_eq!(core.settings.loopback_ms, Some(20.0));
    let _ = std::fs::remove_dir_all(dir);
}

// A backup replaces the data, not what was measured on this computer.
#[test]
fn a_backup_keeps_this_computers_measurements() {
    let (mut core, dir) = core("backup");
    core.looped(cable(20.0));
    let backup = dir.join("backup.json");
    core.export_data(&backup).unwrap();
    core.looped(cable(25.0));
    core.reconfigure(|s| s.input_device = Some("b".into()));
    core.looped(cable(30.0));
    core.reconfigure(|s| s.input_device = None);

    core.import_data(&backup, crate::DataImport::Replace)
        .unwrap();
    assert_eq!(core.settings.latency_ms, 25.0);
    core.reconfigure(|s| s.input_device = Some("b".into()));
    assert_eq!(core.settings.latency_ms, 30.0);
    let _ = std::fs::remove_dir_all(dir);
}

fn vanished(_: Direction) -> Vec<DeviceInfo> {
    Vec::new()
}

// An id that is not kept (ALSA) must survive a background list that misses the device
// (busy under ALSA): only a start decides, as before.
#[test]
fn a_background_list_does_not_drop_what_is_not_kept() {
    let (mut core, dir) = core("vague");
    core.qa.input_file = None;
    core.update_settings(|s| s.output_device = None);
    core.list_devices_with(card);
    core.looped(cable(20.0));
    core.list_devices_with(vanished);
    core.relist_devices();
    wait_for_lists(&mut core);
    assert_eq!(core.settings.loopback_ms, Some(20.0));
    let _ = std::fs::remove_dir_all(dir);
}

fn card(direction: Direction) -> Vec<DeviceInfo> {
    interface("alsa:front:CARD=USB,DEV=0", direction)
}

fn scarlett(direction: Direction) -> Vec<DeviceInfo> {
    interface("pipewire:alsa_input.usb-Scarlett-00", direction)
}

fn behringer(direction: Direction) -> Vec<DeviceInfo> {
    interface("pipewire:alsa_input.usb-Behringer-00", direction)
}

fn interface(id: &str, direction: Direction) -> Vec<DeviceInfo> {
    vec![DeviceInfo {
        id: id.into(),
        name: id.into(),
        direction,
        is_default: true,
        connection: kontra_model::Connection::Usb,
        sample_rate: 48_000,
        channels: 2,
        past_pipewire: false,
    }]
}

#[test]
fn a_port_id_becomes_the_keyboards_name() {
    let mut s = Settings {
        measured_on: Some(AudioPath {
            input: Some("128:0".into()),
            output: Some(NULL_DEVICE.into()),
            kind: crate::InputKind::Midi,
        }),
        ..Settings::default()
    };
    let ports = [MidiPort {
        id: "128:0".into(),
        name: "Keys".into(),
    }];
    name_midi_port(&mut s, &ports);
    assert_eq!(s.measured_on.and_then(|on| on.input), Some("Keys".into()));
}

// Review #202: another MIDI keyboard has another latency too.
#[test]
fn midi_port_change_forgets_measurements() {
    let (mut core, dir) = core("midi");
    core.update_settings(|s| s.input_kind = crate::InputKind::Midi);
    core.calibrated(clicks(5.0));
    assert_eq!(core.settings.latency_from, LatencyFrom::Click);

    core.choose_midi("Other Keys");
    let s = &core.settings;
    assert_eq!(s.click_ms, None, "{:?}", s.latency_from);
    assert_eq!(s.latency_from, LatencyFrom::Manual);
    let _ = std::fs::remove_dir_all(dir);
}

// LH-EIN-16: the gate from the count-in goes into every start on this input; another
// input forgets it.
#[test]
fn floor_gate_holds_per_device() {
    let (mut core, dir) = core("gate");
    core.floor_measured(-55.0);
    assert_eq!(core.settings.onset_gate_db, Some(-55.0));
    assert_eq!(core.live_setup().onset_gate_db, Some(-55.0));
    core.check_audio_path();
    assert_eq!(core.settings.onset_gate_db, Some(-55.0), "same input: kept");

    core.reconfigure(|s| s.input_device = Some("other".into()));
    assert_eq!(core.settings.onset_gate_db, None);
    let _ = std::fs::remove_dir_all(dir);
}

// Review #210: choosing the keyboard Kontra already used (the first) is no switch.
#[test]
fn same_keyboard_by_name_keeps() {
    let before = Settings {
        click_ms: Some(5.0),
        latency_from: LatencyFrom::Click,
        ..Settings::default()
    };
    let mut after = before.clone();
    after.midi_port = Some("Keys".into());

    let ports = [MidiPort {
        id: "128:0".into(),
        name: "Keys".into(),
    }];
    forget_on_switch(&before, &mut after, &ports);
    assert_eq!(after.click_ms, Some(5.0));
    assert_eq!(after.latency_from, LatencyFrom::Click);
}

#[test]
fn signs_whole_ms() {
    assert_eq!(signed_ms(-14.4), "\u{2212}14");
    assert_eq!(signed_ms(6.0), "+6");
    assert_eq!(signed_ms(0.3), "0");
}

// Review #439: ids that are not kept (ALSA) are not in the list; a backup must not replace them.
#[test]
fn a_backup_leaves_an_unkept_measurement() {
    let (mut core, dir) = core("backup-alsa");
    core.qa.input_file = None;
    core.update_settings(|s| s.output_device = None);
    core.list_devices_with(card);
    core.looped(cable(20.0));
    let backup = dir.join("backup.json");
    core.export_data(&backup).unwrap();
    core.looped(cable(25.0));

    core.import_data(&backup, crate::DataImport::Replace)
        .unwrap();
    assert_eq!(core.settings.latency_ms, 25.0);
    assert_eq!(core.settings.loopback_ms, Some(25.0));
    let _ = std::fs::remove_dir_all(dir);
}

/// A backup from a computer with ALSA: 80 ms by cable, on a card slot.
fn alsa_backup(core: &Core, dir: &std::path::Path) -> std::path::PathBuf {
    let file = dir.join("alsa.json");
    core.export_data(&file).unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    let mut backup: serde_json::Value = serde_json::from_str(&text).unwrap();
    let settings = &mut backup["settings"];
    settings["latency_ms"] = 80.0.into();
    settings["latency_from"] = "Loopback".into();
    settings["loopback_ms"] = 80.0.into();
    settings["measured_on"] = serde_json::json!({
        "input": "alsa:front:CARD=USB,DEV=0",
        "output": "alsa:front:CARD=USB,DEV=0",
        "kind": "Line",
    });
    settings["measurements"] = serde_json::json!([]);
    std::fs::write(&file, backup.to_string()).unwrap();
    file
}

// Review #439: another computer's unkept measurement is never taken into use.
#[test]
fn a_backups_unkept_measurement_is_not_used() {
    let (mut core, dir) = core("backup-foreign");
    core.looped(cable(20.0));
    let backup = alsa_backup(&core, &dir);
    core.import_data(&backup, crate::DataImport::Replace)
        .unwrap();
    assert_eq!(core.settings.latency_ms, 20.0);
    assert_eq!(core.settings.loopback_ms, Some(20.0));
    let _ = std::fs::remove_dir_all(dir);
}

// Without an own measurement its value is at most a typed-in start.
#[test]
fn a_backups_unkept_value_is_only_a_start() {
    let (mut core, dir) = core("backup-start");
    let backup = alsa_backup(&core, &dir);
    core.import_data(&backup, crate::DataImport::Replace)
        .unwrap();
    assert_eq!(core.settings.latency_ms, 80.0);
    assert_eq!(core.settings.latency_from, LatencyFrom::Manual);
    assert_eq!(core.settings.loopback_ms, None);
    assert_eq!(core.settings.measured_on, None);
    let _ = std::fs::remove_dir_all(dir);
}

/// What one side of a restore holds for the devices in use.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Holds {
    Nothing,
    Gate,
    Value,
}

/// Latency, its source, cable value, onset gate; then cable value and gate of the list entry.
type Restored = (
    f64,
    LatencyFrom,
    Option<f64>,
    Option<f32>,
    Option<(Option<f64>, Option<f32>)>,
);

/// Puts `holds` into use: the latency `typed` in, or `value` measured by cable.
fn hold(core: &mut Core, holds: Holds, typed: f64, value: f64, gate: f32) {
    let on = core.audio_path();
    core.update_settings(|s| {
        s.forget();
        s.latency_ms = typed;
        if holds == Holds::Nothing {
            return;
        }
        s.onset_gate_db = Some(gate);
        s.measured_on = Some(on);
        if holds == Holds::Value {
            s.latency_ms = value;
            s.latency_from = LatencyFrom::Loopback;
            s.loopback_ms = Some(value);
        }
    });
}

/// "Ersetzen" on the same devices: `theirs` from the backup onto `mine`.
fn restored(mine: Holds, theirs: Holds, list: ListDevices) -> Restored {
    let (mut core, dir) = core(&format!("table-{mine:?}-{theirs:?}"));
    core.qa.input_file = None;
    core.update_settings(|s| s.output_device = None);
    core.list_devices_with(list);
    let backup = dir.join("backup.json");
    hold(&mut core, theirs, 30.0, 80.0, -60.0);
    core.export_data(&backup).unwrap();
    core.update_settings(|s| s.measurements.clear());
    hold(&mut core, mine, 10.0, 20.0, -50.0);

    core.import_data(&backup, crate::DataImport::Replace)
        .unwrap();
    core.relist_devices();
    wait_for_lists(&mut core);

    let now = core.settings.clone();
    let mut listed = now.clone();
    listed.recall(&core.audio_path());
    let entry = listed
        .measured_on
        .is_some()
        .then_some((listed.loopback_ms, listed.onset_gate_db));
    let _ = std::fs::remove_dir_all(dir);
    (
        now.latency_ms,
        now.latency_from,
        now.loopback_ms,
        now.onset_gate_db,
        entry,
    )
}

// Review #439: only a cable or click value is a measurement; a noise floor alone never wins
// over one, in use or in the list.
#[test]
fn a_backup_restores_by_what_each_side_holds() {
    use Holds::{Gate, Nothing, Value};
    use LatencyFrom::{Loopback, Manual};

    let (own, theirs) = (Some(-50.0), Some(-60.0));
    let mine = (20.0, Loopback, Some(20.0), own);
    let listed_mine = Some((Some(20.0), own));

    // Ids that name the devices: (mine, backup, expected).
    let kept: [(Holds, Holds, Restored); 9] = [
        (Nothing, Nothing, (30.0, Manual, None, None, None)),
        (
            Nothing,
            Gate,
            (30.0, Manual, None, theirs, Some((None, theirs))),
        ),
        (
            Nothing,
            Value,
            (
                80.0,
                Loopback,
                Some(80.0),
                theirs,
                Some((Some(80.0), theirs)),
            ),
        ),
        (Gate, Nothing, (30.0, Manual, None, own, Some((None, own)))),
        (Gate, Gate, (30.0, Manual, None, own, Some((None, own)))),
        (
            Gate,
            Value,
            (80.0, Loopback, Some(80.0), own, Some((Some(80.0), own))),
        ),
        (
            Value,
            Nothing,
            (mine.0, mine.1, mine.2, mine.3, listed_mine),
        ),
        (Value, Gate, (mine.0, mine.1, mine.2, mine.3, listed_mine)),
        (Value, Value, (mine.0, mine.1, mine.2, mine.3, listed_mine)),
    ];
    // ALSA: nothing is listed, and the backup's is never used.
    let unkept: [(Holds, Holds, Restored); 9] = [
        (Nothing, Nothing, (30.0, Manual, None, None, None)),
        (Nothing, Gate, (30.0, Manual, None, None, None)),
        (Nothing, Value, (80.0, Manual, None, None, None)),
        (Gate, Nothing, (30.0, Manual, None, own, None)),
        (Gate, Gate, (30.0, Manual, None, own, None)),
        (Gate, Value, (80.0, Manual, None, own, None)),
        (Value, Nothing, (mine.0, mine.1, mine.2, mine.3, None)),
        (Value, Gate, (mine.0, mine.1, mine.2, mine.3, None)),
        (Value, Value, (mine.0, mine.1, mine.2, mine.3, None)),
    ];

    let mut wrong = Vec::new();
    for (list, rows) in [(scarlett as ListDevices, kept), (card, unkept)] {
        for (mine, theirs, expected) in rows {
            let got = restored(mine, theirs, list);
            if got != expected {
                let ids = list(Direction::Input)[0].id.clone();
                wrong.push(format!(
                    "{ids} {mine:?}×{theirs:?}: {got:?}, not {expected:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// The same in the list, for devices not in use when the backup comes.
#[test]
fn a_listed_floor_does_not_hide_the_backups_measurement() {
    let (mut core, dir) = core("listed-floor");
    core.reconfigure(|s| s.input_device = Some("b".into()));
    core.looped(cable(20.0));
    let backup = dir.join("backup.json");
    core.export_data(&backup).unwrap();
    core.update_settings(|s| {
        s.measurements.clear();
        s.forget();
    });
    core.floor_measured(-50.0);
    core.reconfigure(|s| s.input_device = None);

    core.import_data(&backup, crate::DataImport::Replace)
        .unwrap();
    core.reconfigure(|s| s.input_device = Some("b".into()));
    assert_eq!(core.settings.loopback_ms, Some(20.0));
    assert_eq!(core.settings.latency_ms, 20.0);
    assert_eq!(core.settings.onset_gate_db, Some(-50.0));
    let _ = std::fs::remove_dir_all(dir);
}
