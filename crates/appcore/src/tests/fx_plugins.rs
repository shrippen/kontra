//! Plugins in the effect chain (LH-EIN-20, LH-EIN-21): adding, parameters, what is saved, a
//! plugin that is gone, and the search. The test plugin is the one of `crates/test-clap-gain`
//! (built as an example by `cargo test --workspace`).

use super::*;
use kontra_session::plugin_host::{probe_here, PluginFormat, ProbeCommand, ScanReport};
use serde_json::Value;
use std::sync::atomic::{AtomicU32, Ordering};

const GAIN_PARAM: &str = "p7";
const GAIN_MAX: f64 = 4.0;
/// The test plugin's trigger and answer (`GAIN_TRIGGER`, `GAIN_REPORTED` in its crate).
const TRIGGER_GAIN: f64 = 3.5;
const REPORTED_GAIN: f64 = 0.5;
/// The gain the test plugin is slow to close with (`GAIN_SLOW_CLOSE`).
const SLOW_CLOSE_GAIN: f64 = 3.125;

/// The built CLAP gain plugin as `<name>.clap` in the target folder (the host recognises plugin
/// files by that extension).
fn gain_file() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let exe = std::env::current_exe().expect("test binary path");
    // The profile folder (`target/debug`) holds `examples/`; the test binary lies below it in
    // `deps/`, or since Cargo 1.100 in `build/<crate>/<hash>/out/`.
    let profile = exe
        .ancestors()
        .find(|dir| dir.join("examples").is_dir())
        .expect("target folder");
    let built = profile.join("examples").join(format!(
        "{}kontra_clap_gain{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    ));
    assert!(
        built.exists(),
        "{} is missing: `cargo test --workspace` builds the test plugins",
        built.display()
    );
    let dir = profile.join("plugin-tests").join(format!(
        "appcore-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("folder");
    let file = dir.join("kontra_clap_gain.clap");
    std::fs::copy(&built, &file).expect("copy plugin");
    file
}

/// A core whose last scan found the gain plugin.
fn core_with_plugin(name: &str) -> Core {
    let mut core = Core::new(&temp_dir(name), QaOptions::default());
    find_gain(&mut core);
    core
}

/// Gives `core` a last scan that found the gain plugin.
fn find_gain(core: &mut Core) {
    let plugins = probe_here(PluginFormat::Clap, &gain_file()).expect("probe");
    core.plugins.set_report(ScanReport {
        plugins,
        broken: Vec::new(),
        categories_read: true,
    });
}

fn effects(core: &Core) -> Value {
    serde_json::from_str(&core.effects_json()).unwrap()
}

/// "add" of a found plugin, waited for: the hint it gave, if any.
fn add_plugin(core: &mut Core, key: &str) -> Option<String> {
    if let Some(hint) = core.edit_effects("add", 0, key, 0.0) {
        return Some(hint);
    }
    settle_adding(core)
}

/// Waits for a plugin "add" to finish: the hint it ended with, if any.
fn settle_adding(core: &mut Core) -> Option<String> {
    let start = std::time::Instant::now();
    loop {
        for event in core.poll_effects() {
            if let UiEvent::Message(text) = event {
                return Some(text);
            }
        }
        if effects(core)["adding"]
            .as_str()
            .unwrap_or_default()
            .is_empty()
        {
            return None;
        }
        assert!(
            start.elapsed() < std::time::Duration::from_secs(5),
            "add never ended"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn a_found_plugin_becomes_a_slot_with_sliders() {
    let mut core = core_with_plugin("fx-plugin-add");
    let json = effects(&core);
    assert_eq!(json["plugins"][0]["name"], "Kontra Test Gain");
    assert_eq!(json["plugins"][0]["format"], "CLAP");
    let key = json["plugins"][0]["key"].as_str().unwrap().to_string();

    assert!(add_plugin(&mut core, &key).is_none());
    let slot = &effects(&core)["slots"][0];
    assert_eq!(slot["kind"], "plugin");
    assert_eq!(slot["name"], "Kontra Test Gain");
    assert_eq!(slot["problem"], "");
    let gain = &slot["values"][0];
    assert_eq!(gain["key"], GAIN_PARAM);
    // Default 1 on a range of 0 to 4: a quarter of the slider.
    assert_eq!(gain["value"], 0.25);

    // The middle of the slider is half of the range, in the plugin's own units.
    core.edit_effects("set", 0, GAIN_PARAM, 0.5);
    let param = &core.settings().plugins[0].params[0];
    assert_eq!(param.value, GAIN_MAX / 2.0);
    assert_eq!(effects(&core)["slots"][0]["values"][0]["value"], 0.5);
}

#[test]
fn the_plugin_and_its_values_survive_a_restart() {
    let mut core = core_with_plugin("fx-plugin-keep");
    add_plugin(&mut core, "plugin:0");
    core.edit_effects("add", 0, "reverb", 0.0);
    core.edit_effects("set", 0, GAIN_PARAM, 0.5);
    let saved = core.settings().clone();
    let dir = core.data_dir.clone();
    drop(core);

    let again = Core::new(&dir, QaOptions::default());
    assert_eq!(again.settings().plugins, saved.plugins);
    assert_eq!(again.settings().monitor_chain, saved.monitor_chain);
    // The test plugin's state is its gain as four bytes; the settings hold it as text.
    assert_eq!(saved.plugins[0].state, 1.0f32.to_le_bytes());
    let text = std::fs::read_to_string(dir.join("settings.json")).unwrap();
    assert!(text.contains("\"AACAPw==\""), "{text}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn removing_the_slot_removes_the_plugin() {
    let mut core = core_with_plugin("fx-plugin-remove");
    add_plugin(&mut core, "plugin:0");
    add_plugin(&mut core, "plugin:0");
    let ids: Vec<u32> = core.settings().plugins.iter().map(|p| p.id).collect();
    assert_eq!(
        ids,
        [1, 2],
        "two slots, two instances with their own values"
    );

    core.edit_effects("remove", 0, "", 0.0);
    let ids: Vec<u32> = core.settings().plugins.iter().map(|p| p.id).collect();
    assert_eq!(ids, [2]);
    core.neutral_shaping();
    assert!(core.settings().plugins.is_empty());
}

#[test]
fn a_plugin_that_does_not_load_is_not_added() {
    let mut core = core_with_plugin("fx-plugin-broken");
    let mut report = core.plugins.report().clone();
    report.plugins[0].path = "/nonexistent/gone.clap".into();
    core.plugins.set_report(report);

    let hint = add_plugin(&mut core, "plugin:0").unwrap();
    assert!(hint.contains("Kontra Test Gain"), "{hint}");
    assert!(core.settings().monitor_chain.is_empty());
    assert!(core.settings().plugins.is_empty());
}

#[test]
fn a_plugin_that_is_gone_says_so_and_the_chain_stays() {
    let mut core = core_with_plugin("fx-plugin-gone");
    add_plugin(&mut core, "plugin:0");
    core.edit_effects("add", 0, "reverb", 0.0);
    core.reconfigure(|s| s.plugins[0].path = "/nonexistent/gone.clap".into());

    let json = effects(&core);
    assert!(!json["slots"][0]["problem"].as_str().unwrap().is_empty());
    assert_eq!(json["slots"][1]["problem"], "");
    assert_eq!(json["slots"].as_array().unwrap().len(), 2);
}

#[test]
fn a_reason_from_the_engine_reaches_the_slot() {
    let mut core = core_with_plugin("fx-plugin-reason");
    add_plugin(&mut core, "plugin:0");
    let id = core.settings().plugins[0].id;
    // The engine notes it when it cannot load an instance for a chain.
    core.plugins.problems.note(id, "the plugin crashed".into());
    let problem = effects(&core)["slots"][0]["problem"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(problem.contains("the plugin crashed"), "{problem}");
}

/// Review #262: a removed plugin's reason stayed noted, and the next plugin, given the same id,
/// showed it.
#[test]
fn a_new_plugin_shows_no_old_reason() {
    let mut core = core_with_plugin("fx-plugin-old-reason");
    add_plugin(&mut core, "plugin:0");
    let id = core.settings().plugins[0].id;
    core.plugins.problems.note(id, "the plugin crashed".into());
    core.edit_effects("remove", 0, "", 0.0);

    add_plugin(&mut core, "plugin:0");
    assert_eq!(effects(&core)["slots"][0]["problem"], "");
}

/// Review #262: plugin values showed as "2.00" in German too.
#[test]
fn a_plugin_value_reads_in_the_language() {
    let mut core = core_with_plugin("fx-plugin-shown");
    core.update_settings(|s| s.language = Some("de".into()));
    add_plugin(&mut core, "plugin:0");
    let shown = |core: &Core| effects(core)["slots"][0]["values"][0]["shown"].clone();
    assert_eq!(
        shown(&core),
        "1",
        "the default gain, without trailing zeros"
    );
    core.edit_effects("set", 0, GAIN_PARAM, 0.375);
    assert_eq!(shown(&core), "1,5");
    core.update_settings(|s| s.language = Some("en".into()));
    assert_eq!(shown(&core), "1.5");
}

#[test]
fn the_search_runs_in_the_background_and_is_kept() {
    let dir = temp_dir("fx-plugin-scan");
    let mut core = Core::new(&dir, QaOptions::default());
    // A probe that calls every file broken: nothing of the system is loaded.
    core.plugins.set_probe(ProbeCommand {
        program: "sh".into(),
        args: vec!["-c".into(), "echo '{\"Failed\":\"for the test\"}'".into()],
    });
    // Not the machine's plugin folders: what is installed there must not change the test.
    core.plugins.set_files(vec![dir.join("one.clap")]);
    core.edit_effects("scan", 0, "", 0.0);
    assert!(effects(&core)["scan"]["running"].as_bool().unwrap());

    let start = std::time::Instant::now();
    // Progress is news too; the search is over when the page no longer sees it running.
    while effects(&core)["scan"]["running"].as_bool().unwrap() {
        assert!(start.elapsed().as_secs() < 30, "the search does not end");
        core.poll_effects();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!effects(&core)["scan"]["running"].as_bool().unwrap());
    assert!(dir.join("plugins.json").exists());

    // Found plugins and broken files come back after a restart, without a new search.
    let kept = core.plugins.report().clone();
    let again = Core::new(&dir, QaOptions::default());
    assert_eq!(again.plugins.report(), &kept);
    let _ = std::fs::remove_dir_all(dir);
}

/// The search showed only "Searching …" until its end. Before the fix: "no progress while the
/// search runs" (`scan.done`, `scan.total` and the file's name were not in the scan JSON).
#[test]
fn the_search_shows_its_progress() {
    let dir = temp_dir("fx-plugin-scan-progress");
    let mut core = Core::new(&dir, QaOptions::default());
    // Two files that are never loaded: the probe is a shell that answers slowly with no plugins.
    core.plugins
        .set_files(vec!["first.clap".into(), "second.clap".into()]);
    core.plugins.set_probe(ProbeCommand {
        program: "sh".into(),
        args: vec!["-c".into(), "sleep 0.3; echo '{\"Plugins\":[]}'".into()],
    });
    core.edit_effects("scan", 0, "", 0.0);

    let mut shown = Vec::new();
    let start = std::time::Instant::now();
    while effects(&core)["scan"]["running"].as_bool().unwrap() {
        assert!(start.elapsed().as_secs() < 30, "the search does not end");
        if !core.poll_effects().is_empty() {
            shown.push(effects(&core)["scan"].clone());
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let midway = shown
        .iter()
        .find(|s| s["running"] == true && s["total"] == 2 && s["done"] == 1)
        .expect("no progress while the search runs");
    let text = midway["text"].as_str().unwrap();
    assert!(text.contains("second"), "the file being probed: {text}");
    assert!(text.contains('2'), "the count: {text}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_chain_latency_is_a_line_for_the_page() {
    let core = Core::new(&temp_dir("fx-latency"), QaOptions::default());
    assert_eq!(effects(&core)["latencyText"], "", "nothing runs: no line");
    assert_eq!(core.latency_text(Some(0.0)), "", "no delay: no line");
    assert_eq!(core.latency_text(None), "");

    let line = core.latency_text(Some(1.33));
    assert!(line.contains("1.3") || line.contains("1,3"), "{line}");
}

/// FX5: a value the plugin changed by itself (the engine reports it as plugin id, parameter id,
/// value) lands in the settings, the slider follows, and it is there after a restart.
#[test]
fn a_change_made_by_the_plugin_is_saved() {
    let mut core = core_with_plugin("fx-plugin-own-change");
    add_plugin(&mut core, "plugin:0");
    let id = core.settings().plugins[0].id;
    let param = 7;

    assert!(core.take_plugin_changes(&[(id, param, 0.5)]));
    assert_eq!(core.settings().plugins[0].params[0].value, 0.5);
    // 0.5 of a range of 0 to 4.
    assert_eq!(effects(&core)["slots"][0]["values"][0]["value"], 0.125);

    // The same value again is no news; a plugin or parameter that is not there is ignored.
    assert!(!core.take_plugin_changes(&[(id, param, 0.5)]));
    assert!(!core.take_plugin_changes(&[(id + 1, param, 1.0), (id, param + 1, 1.0)]));
    assert_eq!(core.settings().plugins[0].params[0].value, 0.5);

    let dir = core.data_dir.clone();
    drop(core);
    let again = Core::new(&dir, QaOptions::default());
    assert_eq!(again.settings().plugins[0].params[0].value, 0.5);
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #268: the tuner plays the chain too ("Bass hören" on a cable), but its plugins'
/// own changes never reached the settings.
#[test]
fn a_change_in_the_tuner_is_saved() {
    let mut core = core_with_plugin("fx-plugin-tuner-change");
    let take = core.data_dir.join("take.wav");
    kontra_session::write_mono_wav(&take, &vec![0.0; 48_000], 48_000).unwrap();
    core.qa.input_file = Some(take);
    core.update_settings(|s| s.monitor = true);
    add_plugin(&mut core, "plugin:0");
    core.start_tuner().unwrap();

    // The test plugin answers this gain with its own change to GAIN_REPORTED (0.5).
    let trigger = (TRIGGER_GAIN / GAIN_MAX) as f32;
    core.edit_effects("set", 0, GAIN_PARAM, f64::from(trigger));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while core.settings().plugins[0].params[0].value != REPORTED_GAIN {
        assert!(
            std::time::Instant::now() < deadline,
            "the tuner's change never arrived"
        );
        let _ = core.poll_effects();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    core.stop_tuner();
    let _ = std::fs::remove_dir_all(core.data_dir.clone());
}

/// LH-EIN-20: a marker left in the data folder means Kontra died while loading that plugin; its
/// slot is off at the next start, with a notice, until the player switches it on.
#[test]
fn a_plugin_that_took_kontra_down_stays_off() {
    let mut core = core_with_plugin("fx-plugin-crash");
    core.update_settings(|s| s.language = Some("en".into()));
    add_plugin(&mut core, "plugin:0");
    let dir = core.data_dir.clone();
    let spec = core.settings().plugins[0].clone();
    assert!(core.settings().monitor_chain.slots()[0].on);
    drop(core);

    // What the plugin thread leaves behind when the process dies inside the plugin.
    let marker = dir.join("plugin-loading.marker");
    std::fs::write(&marker, format!("{}\n{}", spec.path.display(), spec.plugin)).unwrap();

    let mut core = Core::new(&dir, QaOptions::default());
    assert!(!core.settings().monitor_chain.slots()[0].on, "switched off");
    assert!(!marker.exists(), "the marker is taken note of once");
    let problem = effects(&core)["slots"][0]["problem"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(problem.contains("stopped while loading"), "{problem}");

    // Saved: the next start finds it off as well, and the player can switch it on again.
    let again = Core::new(&dir, QaOptions::default());
    assert!(!again.settings().monitor_chain.slots()[0].on);
    core.edit_effects("on", 0, "", 1.0);
    assert!(core.settings().monitor_chain.slots()[0].on);
    assert_eq!(effects(&core)["slots"][0]["problem"], "");
}

/// The data folder of a test that runs a second time as a process of its own.
const CHILD_DIR: &str = "KONTRA_TEST_CHILD_DIR";

/// Runs the test `name` of this file again, as a process of its own on the data folder `dir`.
fn run_child(name: &str, dir: &Path) -> std::process::ExitStatus {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("tests::fx_plugins::{name}")])
        .env(CHILD_DIR, dir)
        .status()
        .unwrap()
}

/// Adds the plugin the last scan of `core` found and plays the tuner through it, until the
/// plugin has processed audio.
fn play_plugin(core: &mut Core) {
    let take = core.data_dir.join("take.wav");
    kontra_session::write_mono_wav(&take, &vec![0.0; 48_000], 48_000).unwrap();
    core.qa.input_file = Some(take);
    core.update_settings(|s| s.monitor = true);
    add_plugin(core, "plugin:0");
    core.start_tuner().unwrap();

    // The test plugin answers this gain with its own change: it runs.
    let trigger = (TRIGGER_GAIN / GAIN_MAX) as f32;
    core.edit_effects("set", 0, GAIN_PARAM, f64::from(trigger));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while core.settings().plugins[0].params[0].value != REPORTED_GAIN {
        assert!(std::time::Instant::now() < deadline, "the plugin never ran");
        let _ = core.poll_effects();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Whether a list of running plugins lies in `dir`.
fn lists_running_plugins(dir: &Path) -> bool {
    let entries = std::fs::read_dir(dir).unwrap();
    entries.flatten().any(|e| {
        e.file_name()
            .to_string_lossy()
            .starts_with("plugin-running")
    })
}

/// LH-EIN-20: a plugin that took Kontra down while playing came back switched on, only a crash
/// while loading was noted. Every plugin that ran is off: nothing tells which one it was.
#[test]
fn plugins_running_at_a_crash_are_off() {
    // The child: plays two plugins and dies, as by a crash in the audio thread.
    if let Some(dir) = std::env::var_os(CHILD_DIR) {
        let mut core = Core::new(Path::new(&dir), QaOptions::default());
        find_gain(&mut core);
        add_plugin(&mut core, "plugin:0");
        play_plugin(&mut core);
        std::process::abort();
    }

    let dir = temp_dir("fx-plugin-running-crash");
    let status = run_child("plugins_running_at_a_crash_are_off", &dir);
    assert!(!status.success(), "the child did not die");

    let mut core = Core::new(&dir, QaOptions::default());
    core.update_settings(|s| s.language = Some("en".into()));
    let on: Vec<bool> = core
        .settings()
        .monitor_chain
        .slots()
        .iter()
        .map(|s| s.on)
        .collect();
    assert_eq!(on, [false, false], "switched off");
    let problem = effects(&core)["slots"][0]["problem"].to_string();
    assert!(problem.contains("ended unexpectedly"), "{problem}");
    assert!(!lists_running_plugins(&dir), "taken note of once");
    let again = Core::new(&dir, QaOptions::default());
    assert!(!again.settings().monitor_chain.slots()[0].on);
    let _ = std::fs::remove_dir_all(dir);
}

/// A second Kontra on the same data folder is no crash of the first; a clean end leaves no
/// plugin noted, nor does removing one.
#[test]
fn running_plugins_of_a_live_kontra_stay_on() {
    let mut core = core_with_plugin("fx-plugin-running-twice");
    play_plugin(&mut core);
    let dir = core.data_dir.clone();
    assert!(lists_running_plugins(&dir), "noted while it runs");

    let second = Core::new(&dir, QaOptions::default());
    assert!(second.settings().monitor_chain.slots()[0].on);
    drop(second);
    assert!(lists_running_plugins(&dir), "the first one's note stays");

    core.stop_tuner();
    drop(core);
    assert!(!lists_running_plugins(&dir), "ended cleanly");
    let again = Core::new(&dir, QaOptions::default());
    assert!(again.settings().monitor_chain.slots()[0].on);
    let _ = std::fs::remove_dir_all(dir);
}

/// Review #436: a plugin slower to close than Kontra waits at its end left its list behind, so
/// every start switched it off.
#[test]
fn a_slow_close_at_the_end_blames_nobody() {
    // The child: a whole run of Kontra, whose program ends while the plugin still closes.
    if let Some(dir) = std::env::var_os(CHILD_DIR) {
        let mut core = Core::new(Path::new(&dir), QaOptions::default());
        find_gain(&mut core);
        play_plugin(&mut core);
        core.edit_effects("set", 0, GAIN_PARAM, SLOW_CLOSE_GAIN / GAIN_MAX);
        // Until a block brought the value to the plugin.
        std::thread::sleep(std::time::Duration::from_millis(300));
        core.stop_tuner();
        let start = std::time::Instant::now();
        drop(core);
        let waited = start.elapsed().as_secs_f64();
        assert!((2.0..3.0).contains(&waited), "the end took {waited} s");
        return;
    }

    let dir = temp_dir("fx-plugin-slow-close");
    let status = run_child("a_slow_close_at_the_end_blames_nobody", &dir);
    assert!(status.success(), "the child failed");

    let core = Core::new(&dir, QaOptions::default());
    assert!(core.settings().monitor_chain.slots()[0].on, "switched off");
    let _ = std::fs::remove_dir_all(dir);
}

/// A marker that names another plugin changes nothing.
#[test]
fn a_marker_of_another_plugin_leaves_the_slot_on() {
    let mut core = core_with_plugin("fx-plugin-crash-other");
    add_plugin(&mut core, "plugin:0");
    let dir = core.data_dir.clone();
    drop(core);
    std::fs::write(
        dir.join("plugin-loading.marker"),
        "/elsewhere/other.clap\nother",
    )
    .unwrap();

    let core = Core::new(&dir, QaOptions::default());
    assert!(core.settings().monitor_chain.slots()[0].on);
}

/// FX5: "Window" on a plugin slot while no player runs the chain says when it opens; on a
/// built-in effect it does nothing.
#[test]
fn a_plugin_window_needs_the_running_chain() {
    let mut core = core_with_plugin("fx-plugin-window");
    let key = effects(&core)["plugins"][0]["key"]
        .as_str()
        .unwrap()
        .to_string();
    add_plugin(&mut core, &key);
    core.edit_effects("add", 0, "reverb", 0.0);

    let hint = core.edit_effects("window", 0, "", 0.0);
    assert_eq!(hint, Some(core.tr("fx.window.off", &[])));
    assert_eq!(core.edit_effects("window", 1, "", 0.0), None);
}

/// FX4: a value shows with the plugin's own text and unit once the plugin gave one for exactly
/// that value; before, and for another value, the number.
#[test]
fn values_show_the_plugins_text() {
    let mut core = core_with_plugin("fx-plugin-texts");
    let key = effects(&core)["plugins"][0]["key"]
        .as_str()
        .unwrap()
        .to_string();
    add_plugin(&mut core, &key);
    let id = core.settings().plugins[0].id;
    let shown = |core: &Core| effects(core)["slots"][0]["values"][0]["shown"].clone();
    assert_eq!(shown(&core), "1");

    assert!(core.plugins.note_texts(vec![(id, 7, 1.0, "1.00 x".into())]));
    assert!(
        !core.plugins.note_texts(vec![(id, 7, 1.0, "1.00 x".into())]),
        "no news"
    );
    assert_eq!(shown(&core), "1.00 x");

    core.edit_effects("set", 0, GAIN_PARAM, 0.5);
    assert_eq!(shown(&core), "2", "a text for another value does not fit");
}

/// Review #277: a plugin that gets the id of a removed one does not show the old one's texts.
#[test]
fn a_reused_id_starts_without_texts() {
    let mut core = core_with_plugin("fx-plugin-texts-reuse");
    let key = effects(&core)["plugins"][0]["key"]
        .as_str()
        .unwrap()
        .to_string();
    add_plugin(&mut core, &key);
    let id = core.settings().plugins[0].id;
    core.plugins
        .note_texts(vec![(id, 7, 1.0, "old text".into())]);

    core.edit_effects("remove", 0, "", 0.0);
    add_plugin(&mut core, &key);
    assert_eq!(core.settings().plugins[0].id, id, "the id comes back");
    assert_eq!(effects(&core)["slots"][0]["values"][0]["shown"], "1");
}

/// FX4: "add" does not wait for the plugin thread (it may be loading another plugin for
/// seconds): the mixer says the plugin is being added, the slot comes once it is described.
#[test]
fn adding_a_plugin_does_not_wait() {
    let mut core = core_with_plugin("fx-plugin-async");
    assert!(core.edit_effects("add", 0, "plugin:0", 0.0).is_none());
    assert!(core.settings().monitor_chain.is_empty(), "not yet");
    let adding = effects(&core)["adding"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(adding.contains("Kontra Test Gain"), "{adding}");

    let hint = settle_adding(&mut core);
    assert_eq!(hint, None);
    assert_eq!(core.settings().monitor_chain.slots().len(), 1);
    assert_eq!(effects(&core)["adding"], "");
}

/// Review #278: "Neutral" or a loaded chain while a plugin is being added: the plugin does not
/// come back into the new chain.
#[test]
fn a_new_chain_drops_the_plugin_being_added() {
    let mut core = core_with_plugin("fx-plugin-async-neutral");
    assert!(core.edit_effects("add", 0, "plugin:0", 0.0).is_none());
    core.neutral_shaping();
    assert_eq!(settle_adding(&mut core), None);
    assert!(core.settings().monitor_chain.is_empty());

    core.edit_effects("add", 0, "reverb", 0.0);
    core.edit_effects("save", 0, "Hall", 0.0);
    assert!(core.edit_effects("add", 0, "plugin:0", 0.0).is_none());
    core.edit_effects("load", 0, "", 0.0);
    assert_eq!(settle_adding(&mut core), None);
    assert_eq!(
        core.settings().monitor_chain.slots().len(),
        1,
        "only the reverb"
    );
}

/// A hand-made plugin entry; nothing is loaded.
fn listed(name: &str, categories: &[&str]) -> kontra_session::plugin_host::PluginInfo {
    kontra_session::plugin_host::PluginInfo {
        format: PluginFormat::Clap,
        id: name.to_string(),
        name: name.to_string(),
        vendor: "Acme".to_string(),
        path: PathBuf::from(format!("{name}.clap")),
        ports: Default::default(),
        categories: categories.iter().map(|c| c.to_string()).collect(),
    }
}

fn core_listing(name: &str, plugins: Vec<kontra_session::plugin_host::PluginInfo>) -> Core {
    let mut core = Core::new(&temp_dir(name), QaOptions::default());
    core.plugins.set_report(ScanReport {
        plugins,
        broken: Vec::new(),
        categories_read: false,
    });
    core
}

/// Like `core_listing`, but the report comes from a scan that reads categories.
fn core_scanned(name: &str, plugins: Vec<kontra_session::plugin_host::PluginInfo>) -> Core {
    let mut core = core_listing(name, plugins.clone());
    core.plugins.set_report(ScanReport {
        plugins,
        broken: Vec::new(),
        categories_read: true,
    });
    core
}

fn count_of(fx: &Value, group: &str) -> Option<u64> {
    let groups = fx["groups"].as_array().unwrap();
    let found = groups.iter().find(|g| g["key"] == group);
    found.map(|g| g["count"].as_u64().unwrap())
}

#[test]
fn entries_carry_their_group() {
    let core = core_listing("fx-group", vec![listed("Squash", &["Fx", "Dynamics"])]);
    let fx = effects(&core);

    let reverb = fx["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["key"] == "reverb");
    assert_eq!(reverb.unwrap()["group"], "space");
    assert_eq!(fx["plugins"][0]["group"], "dynamics");
}

#[test]
fn groups_count_built_ins_and_plugins() {
    let plugins = vec![
        listed("Squash", &["Fx", "Dynamics"]),
        listed("Glue", &["compressor"]),
        listed("Mystery", &[]),
    ];
    let fx = effects(&core_listing("fx-counts", plugins));

    assert_eq!(count_of(&fx, "dynamics"), Some(2));
    assert_eq!(count_of(&fx, "other"), Some(1));
    // Overdrive and Fuzz.
    assert_eq!(count_of(&fx, "distortion"), Some(2));
    // Nothing in this group: no chip.
    assert_eq!(count_of(&fx, "analysis"), None);
    // The first chip is the first group in display order, named in the page's language.
    assert_eq!(fx["groups"][0]["key"], "dynamics");
    let name = fx["groups"][0]["name"].as_str().unwrap();
    assert!(!name.is_empty() && name != "fx.group.dynamics", "{name}");
}

#[test]
fn a_search_without_categories_asks_for_a_rescan() {
    let old = effects(&core_listing(
        "fx-old",
        vec![listed("A", &[]), listed("B", &[])],
    ));
    assert_eq!(old["needsRescan"], true);

    let mixed = effects(&core_listing(
        "fx-new",
        vec![listed("A", &[]), listed("B", &["Fx"])],
    ));
    assert_eq!(mixed["needsRescan"], false);

    // A scan that reads categories and finds none (a VST 3 without IPluginFactory2): no hint.
    let bare = effects(&core_scanned("fx-bare", vec![listed("A", &[])]));
    assert_eq!(bare["needsRescan"], false);

    let none = effects(&core_listing("fx-none", Vec::new()));
    assert_eq!(none["needsRescan"], false);
}
