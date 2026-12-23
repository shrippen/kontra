//! Plugins for the effect chain (LH-EIN-20, LH-EIN-21): finding them, what the mixer lists of
//! them, and what the engine gets.
//!
//! ```text
//! "Plugins suchen" ─► thread ─► one `kontra --probe-plugin <file>` process per file ─► report
//!                                                      (crash or hang: file marked broken)
//! report ─► plugins.json (data folder) ─► "Effekt hinzufügen" lists the plugins found
//! add    ─► describe_plugin_later (loads it once on the plugin thread: parameters, state)
//!        ─► poll_effects / finish_adding ─► Settings.plugins + a slot ("Neutral", "load": dropped)
//! Settings.plugins ─► PluginBank in the Gains ─► engine builds the instances
//! ```
//!
//! The probe is this program itself: packages ship only `kontra`, and `main` answers
//! `--probe-plugin <file>` before Qt starts (`probe_plugin_line`).

use crate::save;
use crate::store::Settings;
use kontra_model::{EffectKind, ParamSpec, PluginSpec};
use kontra_session::plugin_host::{self, PluginFormat, PluginInfo, ProbeCommand, ScanReport};
use kontra_session::{PendingSpec, PluginBank, PluginProblems, PluginRack};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// The argument that makes `kontra` probe one plugin file and print the answer.
pub const PROBE_FLAG: &str = "--probe-plugin";

/// A plugin file that does not answer within this is broken.
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// The last scan, in the data folder.
const CACHE_FILE: &str = "plugins.json";

/// Left in the data folder while a plugin's code runs (loading, describing): if it is still
/// there at the next start, Kontra died inside that plugin (LH-EIN-20).
const CRASH_MARKER_FILE: &str = "plugin-loading.marker";
/// How long Kontra waits at its end for loads to finish and plugins to close.
const SETTLE_PATIENCE: Duration = Duration::from_secs(2);

const FORMATS: [PluginFormat; 2] = [PluginFormat::Clap, PluginFormat::Vst3];

/// The body of the probe process: what `PROBE_FLAG` prints for `path` (one line of JSON).
pub fn probe_plugin_line(path: &Path) -> String {
    plugin_host::probe_answer(path)
}

/// Where a running scan stands: `done` of `total` files are probed, `name` is being probed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScanProgress {
    pub(crate) done: usize,
    pub(crate) total: usize,
    pub(crate) name: String,
    pub(crate) found: usize,
}

/// What the scan thread tells the page.
enum ScanMessage {
    Progress(ScanProgress),
    Done(ScanReport),
}

/// What a plugin did when Kontra stopped without ending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Crash {
    Loading,
    Running,
}

/// What the mixer knows about plugins: the last scan, a scan that runs, and why slots are
/// bypassed.
#[derive(Debug, Default)]
pub(crate) struct Plugins {
    /// Why plugin slots sound dry; filled by the engine, shown in the mixer.
    pub(crate) problems: PluginProblems,
    /// How often `problems` had changed when the page last looked.
    seen_problems: u64,
    /// Plugins (by `PluginSpec::id`) switched off at the start because Kontra did not end.
    pub(crate) crashed: BTreeMap<u32, Crash>,
    /// The plugin an "add" is loading to describe it (FX4: the page does not wait).
    pub(crate) adding: Option<PendingSpec>,
    /// The plugins' own texts for values, by (plugin id, parameter id): the value they are for
    /// and the text with its unit (FX4).
    texts: BTreeMap<(u32, u32), (f64, String)>,
    crash_marker: PathBuf,
    report: ScanReport,
    running: Option<mpsc::Receiver<ScanMessage>>,
    cache: PathBuf,
    /// Why the last save of `cache` failed, until `Core` has told the player.
    cache_failure: Option<std::io::Error>,
    /// The program that probes a file; `None`: this program.
    probe: Option<ProbeCommand>,
    /// The files to scan instead of the plugin folders; only tests set it.
    files: Option<Vec<PathBuf>>,
    /// Where the running scan stands; `None` before it knows its files.
    progress: Option<ScanProgress>,
    /// The chain latency the page shows, in tenths of a ms; `None` while nothing plays.
    shown_latency: Option<i64>,
    /// The plugin instances every player shares (Runde 20: a switch of players loads nothing).
    rack: PluginRack,
}

// Kontra ends (Core drops `plugins` after its players): let the plugin thread finish a load, so
// no crash marker stays, and close the plugins before the program goes.
impl Drop for Plugins {
    fn drop(&mut self) {
        // The players are gone, so every processor is parked: the instances close now, and the
        // settle below waits for that too.
        drop(std::mem::take(&mut self.rack));
        let _ = plugin_host::settle(SETTLE_PATIENCE);
    }
}

impl Plugins {
    /// Keeps the plugins' texts; true when one is new.
    pub(crate) fn note_texts(&mut self, texts: Vec<(u32, u32, f64, String)>) -> bool {
        let mut news = false;
        for (plugin, param, value, text) in texts {
            let entry = (value, text);
            let known = self.texts.insert((plugin, param), entry.clone());
            news |= known.as_ref() != Some(&entry);
        }
        news
    }

    /// Forgets the texts of plugin `id`: the id may name another plugin now.
    pub(crate) fn forget_texts(&mut self, id: u32) {
        self.texts.retain(|(plugin, _), _| *plugin != id);
    }

    /// The plugin's text for `value` of a parameter, if it gave one for exactly that value.
    pub(crate) fn text_of(&self, plugin: u32, param: u32, value: f64) -> Option<&str> {
        let (known, text) = self.texts.get(&(plugin, param))?;
        (*known == value).then_some(text.as_str())
    }

    /// With the last scan of `data_dir`, if any.
    pub(crate) fn new(data_dir: &Path) -> Plugins {
        let cache = data_dir.join(CACHE_FILE);
        Plugins {
            problems: PluginProblems::default(),
            seen_problems: 0,
            crashed: BTreeMap::new(),
            adding: None,
            texts: BTreeMap::new(),
            crash_marker: data_dir.join(CRASH_MARKER_FILE),
            report: save::load(&cache),
            running: None,
            cache,
            cache_failure: None,
            probe: None,
            files: None,
            progress: None,
            shown_latency: None,
            rack: PluginRack::default(),
        }
    }

    /// As `new`, and if the last run did not end, switches the slots of the plugins to blame
    /// off in `settings` and lists them in `crashed` (the caller saves), so they stay off until
    /// the player switches them on. A marker of a load names the one plugin; without it every
    /// plugin that ran is to blame, as nothing tells them apart.
    pub(crate) fn start(data_dir: &Path, settings: &mut Settings) -> Plugins {
        let mut plugins = Plugins::new(data_dir);
        let loading = plugin_host::crashed(&plugins.crash_marker);
        plugin_host::clear_crash(&plugins.crash_marker);
        let running = plugin_host::take_running(&plugins.crash_marker);
        let (crash, blamed) = match loading {
            Some(plugin) => (Crash::Loading, vec![plugin]),
            None => (Crash::Running, running),
        };

        let ids: Vec<u32> = settings
            .plugins
            .iter()
            .filter(|p| blamed.iter().any(|(f, id)| p.path == *f && p.plugin == *id))
            .map(|p| p.id)
            .collect();
        for slot in settings.monitor_chain.slots_mut() {
            if slot.kind != EffectKind::Plugin || !ids.contains(&slot.plugin) {
                continue;
            }
            // A slot the player had off did not run: nothing to tell about it.
            if crash == Crash::Running && !slot.on {
                continue;
            }
            slot.on = false;
            plugins.crashed.insert(slot.plugin, crash);
        }
        plugins
    }

    /// Whether the chain latency changed in the digit the page shows (0.1 ms), or appeared or
    /// went away; remembers it.
    pub(crate) fn latency_moved(&mut self, latency_ms: Option<f64>) -> bool {
        // Below a tenth the page shows no line, like nothing playing.
        let tenths = latency_ms
            .map(|ms| (ms * TENTHS_PER_MS).round() as i64)
            .filter(|t| *t > 0);
        let moved = tenths != self.shown_latency;
        self.shown_latency = tenths;
        moved
    }

    /// The plugins of the settings for the engine, which loads them with a crash marker.
    pub(crate) fn bank(&self, settings: &Settings) -> PluginBank {
        PluginBank::new(settings.plugins.clone(), self.problems.clone())
            .with_crash_marker(self.crash_marker.clone())
            .with_rack(self.rack.clone())
    }

    pub(crate) fn crash_marker(&self) -> &Path {
        &self.crash_marker
    }

    /// Whether the reasons for bypassed slots changed since the last call (a plugin finished
    /// loading, or failed to).
    pub(crate) fn problems_moved(&mut self) -> bool {
        let now = self.problems.revision();
        let moved = now != self.seen_problems;
        self.seen_problems = now;
        moved
    }

    pub(crate) fn report(&self) -> &ScanReport {
        &self.report
    }

    pub(crate) fn is_scanning(&self) -> bool {
        self.running.is_some()
    }

    /// Starts a scan in the background; false if one runs already.
    pub(crate) fn scan(&mut self) -> bool {
        if self.running.is_some() {
            return false;
        }
        let probe = self.probe.clone().or_else(own_probe);
        let only = self.files.clone();
        let (tx, rx) = mpsc::channel();
        self.running = Some(rx);
        self.progress = None;
        std::thread::spawn(move || {
            let mut report = ScanReport {
                categories_read: true,
                ..ScanReport::default()
            };
            let Some(probe) = probe else {
                let _ = tx.send(ScanMessage::Done(report));
                return;
            };
            let files = only.unwrap_or_else(|| {
                FORMATS
                    .iter()
                    .flat_map(|f| plugin_host::installed(*f))
                    .collect()
            });
            for (done, file) in files.iter().enumerate() {
                let name = file
                    .file_stem()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                let found = report.plugins.len();
                let _ = tx.send(ScanMessage::Progress(ScanProgress {
                    done,
                    total: files.len(),
                    name,
                    found,
                }));
                let mut part = plugin_host::scan(std::slice::from_ref(file), &probe, PROBE_TIMEOUT);
                report.plugins.append(&mut part.plugins);
                report.broken.append(&mut part.broken);
            }
            let _ = tx.send(ScanMessage::Done(report));
        });
        true
    }

    /// Where the running scan stands.
    pub(crate) fn progress(&self) -> Option<&ScanProgress> {
        self.progress.as_ref()
    }

    /// True when the scan moved on (a new file) or has finished; a finished scan's result is
    /// kept and saved.
    pub(crate) fn poll(&mut self) -> bool {
        let Some(running) = self.running.as_ref() else {
            return false;
        };
        let mut moved = false;
        let finished = loop {
            match running.try_recv() {
                Ok(ScanMessage::Progress(progress)) => {
                    self.progress = Some(progress);
                    moved = true;
                }
                Ok(ScanMessage::Done(report)) => break report,
                Err(mpsc::TryRecvError::Empty) => return moved,
                Err(mpsc::TryRecvError::Disconnected) => break ScanReport::default(),
            }
        };
        self.running = None;
        self.progress = None;
        self.cache_failure = save::save(&self.cache, &finished).err();
        self.report = finished;
        true
    }

    /// Uses `report` as the result of a scan (a test, or a scan made elsewhere).
    #[cfg(test)]
    pub(crate) fn set_report(&mut self, report: ScanReport) {
        self.report = report;
    }

    /// Scans these files instead of the plugin folders (a test must not touch the real ones).
    #[cfg(test)]
    pub(crate) fn set_files(&mut self, files: Vec<PathBuf>) {
        self.files = Some(files);
    }

    #[cfg(test)]
    pub(crate) fn set_probe(&mut self, probe: ProbeCommand) {
        self.probe = Some(probe);
    }
}

/// This program as the probe; `None` if it cannot find itself.
fn own_probe() -> Option<ProbeCommand> {
    Some(ProbeCommand {
        program: std::env::current_exe().ok()?,
        args: vec![PROBE_FLAG.into()],
    })
}

/// The plugin of a list entry `plugin:<n>` as the mixer offers it (`n` counts the found ones).
pub(crate) fn found_at<'a>(report: &'a ScanReport, key: &str) -> Option<&'a PluginInfo> {
    let n: usize = key.strip_prefix(PLUGIN_KEY)?.parse().ok()?;
    report.plugins.get(n)
}

/// The latency line shows one decimal.
const TENTHS_PER_MS: f64 = 10.0;

/// What the key of an addable plugin starts with, then its number in the scan.
pub(crate) const PLUGIN_KEY: &str = "plugin:";

/// The key of a parameter slider of a plugin slot (`p<id>`).
pub(crate) fn param_key(id: u32) -> String {
    format!("p{id}")
}

/// A new plugin id: one more than the largest.
pub(crate) fn next_id(plugins: &[PluginSpec]) -> u32 {
    plugins.iter().map(|p| p.id).max().unwrap_or(0) + 1
}

/// A plugin value to read: up to two decimals, no trailing zeros, the language's decimal mark
/// (2.0 → "2", 1.5 → "1,5" in German).
pub(crate) fn shown_value(value: f64, mark: &str) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    // A value just below zero rounds to "-0".
    let text = if text == "-0" { "0" } else { text };
    text.replace('.', mark)
}

/// The parameter named by a slider key, if the plugin has it.
pub(crate) fn param_mut<'a>(spec: &'a mut PluginSpec, key: &str) -> Option<&'a mut ParamSpec> {
    let id: u32 = key.strip_prefix('p')?.parse().ok()?;
    spec.params.iter_mut().find(|p| p.id == id)
}

/// Where a slider at `unit` (0..=1) puts a parameter.
pub(crate) fn from_unit(param: &ParamSpec, unit: f64) -> f64 {
    param.min + unit.clamp(0.0, 1.0) * (param.max - param.min)
}

/// Where a parameter stands on its slider, 0..=1.
pub(crate) fn to_unit(param: &ParamSpec) -> f64 {
    let span = param.max - param.min;
    if span <= 0.0 {
        return 0.0;
    }
    ((param.value - param.min) / span).clamp(0.0, 1.0)
}

impl crate::Core {
    /// Every tick: finishes a plugin being added (with a hint when it cannot be), and says
    /// "effects changed" once when that happened, a plugin search has finished, the chain's
    /// latency changed (the standby built its chain, a run started or ended, the output went
    /// away), a plugin changed a parameter by itself or gave a value's text.
    pub(crate) fn poll_effects(&mut self) -> Vec<crate::UiEvent> {
        let mut events = Vec::new();
        let added = self.finish_adding();
        if let Some(Some(hint)) = &added {
            events.push(crate::UiEvent::Message(hint.clone()));
        }
        let scanned = self.plugins.poll();
        if let Some(failure) = self.plugins.cache_failure.take() {
            self.tell_save(CACHE_FILE, Err(failure));
        }
        let latency = self.chain_latency_ms();
        let moved = self.plugins.latency_moved(latency);
        let changes = self.plugin_changes();
        let edited = self.take_plugin_changes(&changes);
        let texts = self.plugin_texts();
        let worded = self.plugins.note_texts(texts);
        let reasons = self.plugins.problems_moved();
        if added.is_some() || scanned || moved || edited || reasons || worded {
            events.push(crate::UiEvent::EffectsChanged);
        }
        events
    }

    /// Writes what plugins changed by themselves (their own editor) into the settings and saves
    /// them, so the values survive a restart. No remix: the engine's instance already has the
    /// value (it made it), and it does not get it back. True if a value differs from the
    /// settings.
    pub(crate) fn take_plugin_changes(&mut self, changes: &[(u32, u32, f64)]) -> bool {
        let mut changed = false;
        for &(plugin, param, value) in changes {
            let spec = self.settings.plugins.iter_mut().find(|p| p.id == plugin);
            let Some(param) = spec.and_then(|s| s.params.iter_mut().find(|p| p.id == param)) else {
                continue;
            };
            if param.value == value {
                continue;
            }
            param.value = value;
            changed = true;
        }
        if changed {
            self.save_settings();
        }
        changed
    }
}

#[cfg(test)]
mod shown {
    use super::shown_value;

    /// Review #265: the latency line stayed empty after the standby built its chain, and kept
    /// an old figure after the output went away.
    #[test]
    fn a_new_latency_is_news_once() {
        let dir = std::env::temp_dir().join(format!("kontra-fx-lat-{}", std::process::id()));
        let mut plugins = super::Plugins::new(&dir);
        assert!(
            !plugins.latency_moved(None),
            "nothing plays, as at the start"
        );
        assert!(
            plugins.latency_moved(Some(2.67)),
            "the standby built its chain"
        );
        assert!(!plugins.latency_moved(Some(2.67)));
        assert!(
            !plugins.latency_moved(Some(2.671)),
            "the same to the shown digit"
        );
        assert!(plugins.latency_moved(None), "the output went away");
        assert!(
            !plugins.latency_moved(Some(0.0)),
            "an empty chain shows no line either"
        );
    }

    /// Review #264: a value just below zero read "-0".
    #[test]
    fn no_negative_zero() {
        assert_eq!(shown_value(-0.001, ","), "0");
        assert_eq!(shown_value(-1.5, ","), "-1,5");
        assert_eq!(shown_value(10.0, "."), "10");
    }
}
