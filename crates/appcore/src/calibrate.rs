//! Latency (LH-EIN-05, LH-EIN-14): by cable (loopback) or "play on the click".
//!
//! ```text
//! cable:     output ─► input        loopback_ms = system latency ─► latency (from Loopback)
//! on click:  click ─► player ─► in  click_ms = latency + lean
//!            with a cable value:    lean = click_ms − loopback_ms, latency stays
//!            without:               latency = click_ms (from Click, holds the lean)
//! ```
//!
//! Each combination of devices keeps its measurement (`store/measurement.rs`).

use crate::store::{AudioPath, LatencyFrom, Settings};
use crate::{Core, UiEvent, CALIBRATION_LEAD_S};
use kontra_model::{DeviceInfo, Direction, MidiPort, NULL_DEVICE};
use kontra_session::{
    CalibrationResult, InputChoice, LiveCalibration, LiveLoopback, LiveSetup, LoopbackResult,
    Pocket, Side, Summary,
};

/// Input of a recording fed in for QA: it stands for the device chosen, whichever file.
const FILE_INPUT: &str = "file";

/// Unicode minus: "−14 ms" reads as a number, "-14 ms" as a dash.
const MINUS: &str = "\u{2212}";

/// Whether a choice of the player stands for other devices than before.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Switch {
    Same,
    Other,
}

impl Core {
    fn calibration_setup(&mut self) -> LiveSetup {
        // A cable value from other devices is no base for a lean.
        self.check_audio_path();
        self.stop_live();
        self.end_tuner();
        self.end_ear();
        self.input.stopped(crate::input_state::InputUse::Ear);
        if let Some(calibration) = self.calibration.take() {
            self.park(calibration.into_rig());
        }
        self.loopback = None;
        self.level.reset();
        LiveSetup {
            input: self.input_choice(),
            output_device: self.output_device(),
            source: self.source(),
            backing: None,
            original: None,
            backing_cache: None,
            onset_gate_db: self.settings.onset_gate_db,
        }
    }

    /// Starts "play on the click" (LH-EIN-05): 8 clicks from one second after the input starts.
    pub fn start_calibration(&mut self) -> Result<(), String> {
        let setup = self.calibration_setup();
        let instrument = self.instrument();
        self.release_standby();
        let calibration = match self.take_rig(&setup) {
            Some(rig) => {
                let gains = kontra_session::Gains::default();
                LiveCalibration::on(rig, &setup, &instrument, gains, CALIBRATION_LEAD_S)
            }
            None => LiveCalibration::start(&setup, &instrument, CALIBRATION_LEAD_S)
                .map_err(|e| self.tr("error.audio", &[("reason", self.engine_reason(&e))]))?,
        };
        self.calibration = Some(calibration);
        Ok(())
    }

    /// Starts the measurement by cable: twelve tones from the output into the input.
    pub fn start_loopback(&mut self) -> Result<(), String> {
        let setup = self.calibration_setup();
        let instrument = self.instrument();
        self.release_standby();
        // The loopback records on devices of its own (aligned to their first sample).
        self.drop_rig();
        let loopback = LiveLoopback::start(&setup, &instrument)
            .map_err(|e| self.tr("error.audio", &[("reason", self.engine_reason(&e))]))?;
        self.loopback = Some(loopback);
        Ok(())
    }

    pub fn is_calibrating(&self) -> bool {
        self.calibration.is_some() || self.loopback.is_some()
    }

    /// The calibration's click last passed: −4..−1 count-in, 0..7 measured.
    pub fn calibration_beat(&self) -> Option<i32> {
        self.calibration.as_ref()?.beat()
    }

    /// The finished measurement, if one ended since the last tick.
    pub(crate) fn poll_calibration(&mut self) -> Option<UiEvent> {
        if let Some(result) = self.calibration.as_mut().and_then(LiveCalibration::poll) {
            let gate_db = self
                .calibration
                .as_ref()
                .and_then(LiveCalibration::onset_gate_db);
            if let Some(calibration) = self.calibration.take() {
                self.park(calibration.into_rig());
            }
            if let Some(gate_db) = gate_db {
                self.floor_measured(gate_db);
            }
            return Some(self.calibrated(result));
        }
        let result = self.loopback.as_mut().and_then(LiveLoopback::poll)?;
        self.loopback = None;
        Some(self.looped(result))
    }

    /// Keeps the onset gate from the count-in for this input (LH-EIN-16), also when too few
    /// plucks came for a latency.
    fn floor_measured(&mut self, gate_db: f32) {
        self.check_audio_path();
        let on = self.audio_path();
        self.update_settings(|s| {
            s.onset_gate_db = Some(gate_db);
            s.measured_on = Some(on);
        });
    }

    fn calibrated(&mut self, result: CalibrationResult) -> UiEvent {
        let (latency_ms, spread_ms) = match result {
            CalibrationResult::Measured {
                latency_ms,
                spread_ms,
            } => (latency_ms.round(), spread_ms),
            CalibrationResult::TooFew { matched } => {
                return UiEvent::Calibrated {
                    latency_ms: None,
                    text: self.tr("calibration.few", &[("matched", matched.to_string())]),
                }
            }
            CalibrationResult::Unsteady { .. } => {
                return UiEvent::Calibrated {
                    latency_ms: None,
                    text: self.tr("calibration.unsteady", &[]),
                }
            }
        };

        // With a cable value the clicks measure the lean; the latency stays (R4).
        self.check_audio_path();
        if self.settings.latency_from == LatencyFrom::Loopback {
            let on = self.audio_path();
            self.reconfigure(|s| {
                s.click_ms = Some(latency_ms);
                s.measured_on = Some(on);
            });
            return UiEvent::Calibrated {
                latency_ms: None,
                text: self.lean_text(),
            };
        }

        // Without one the clicks are the latency, lean included; a lean ahead of a short
        // latency gives a median before the click, no latency is below zero.
        let click_ms = latency_ms;
        let latency_ms = latency_ms.max(0.0);
        let on = self.audio_path();
        self.reconfigure(|s| {
            s.measured_on = Some(on);
            s.click_ms = Some(click_ms);
            s.latency_ms = latency_ms;
            s.latency_from = LatencyFrom::Click;
        });
        let text = self.tr(
            "calibration.done",
            &[
                ("ms", format!("{latency_ms:.0}")),
                ("spread", format!("{spread_ms:.0}")),
            ],
        );
        UiEvent::Calibrated {
            latency_ms: Some(latency_ms),
            text,
        }
    }

    /// "Deine Neigung: −14 ms, du spielst vor dem Klick. Die Latenz bleibt 20 ms …"
    fn lean_text(&self) -> String {
        let lean = self.lean_ms().unwrap_or_default().round();
        let key = if lean < 0.0 {
            "calibration.lean.early"
        } else if lean > 0.0 {
            "calibration.lean.late"
        } else {
            "calibration.lean.none"
        };
        let ms = format!("{:.0}", self.settings.latency_ms);
        self.tr(key, &[("lean", signed_ms(lean)), ("ms", ms)])
    }

    fn looped(&mut self, result: LoopbackResult) -> UiEvent {
        let latency_ms = match result {
            LoopbackResult::Measured { latency_ms, .. } => latency_ms.round(),
            LoopbackResult::Silent { heard } => {
                return UiEvent::Calibrated {
                    latency_ms: None,
                    text: self.tr(
                        "calibration.loopback.silent",
                        &[("heard", heard.to_string())],
                    ),
                }
            }
            LoopbackResult::Uneven { spread_ms } => {
                return UiEvent::Calibrated {
                    latency_ms: None,
                    text: self.tr(
                        "calibration.loopback.uneven",
                        &[("spread", format!("{spread_ms:.0}"))],
                    ),
                }
            }
        };

        // A lean comes only from clicks after this cable value (review #202).
        self.check_audio_path();
        let on = self.audio_path();
        self.reconfigure(|s| {
            s.measured_on = Some(on);
            s.click_ms = None;
            s.loopback_ms = Some(latency_ms);
            s.latency_ms = latency_ms;
            s.latency_from = LatencyFrom::Loopback;
        });
        let text = self.tr(
            "calibration.loopback.done",
            &[("ms", format!("{latency_ms:.0}"))],
        );
        UiEvent::Calibrated {
            latency_ms: Some(latency_ms),
            text,
        }
    }

    /// The player's lean at the clicks (click − loopback), when both were measured and the
    /// cable value is in use: −14 = 14 ms before the click.
    pub fn lean_ms(&self) -> Option<f64> {
        let s = &self.settings;
        if s.latency_from != LatencyFrom::Loopback {
            return None;
        }
        Some(s.click_ms? - s.loopback_ms?)
    }

    /// Where the latency comes from, in words, for next to its value; "" when typed in.
    pub fn latency_note(&self) -> String {
        match (self.settings.latency_from, self.lean_ms()) {
            (LatencyFrom::Manual, _) => String::new(),
            (LatencyFrom::Click, _) => self.tr("latency.from.click", &[]),
            (LatencyFrom::Loopback, None) => self.tr("latency.from.loopback", &[]),
            (LatencyFrom::Loopback, Some(lean)) => {
                self.tr("latency.from.loopback.lean", &[("lean", signed_ms(lean))])
            }
        }
    }

    /// The latency note, saying so when the measurement is kept for these devices.
    pub fn latency_line(&self) -> String {
        let note = self.latency_note();
        if note.is_empty() || !self.settings.is_remembered() {
            return note;
        }
        self.tr("settings.latency.kept", &[("note", note)])
    }

    /// Takes the measurement of the devices in use, resolved as a start resolves them (an
    /// automatic choice picked another interface, a chosen one is gone); none without one.
    pub(crate) fn check_audio_path(&mut self) {
        if self.measures_nothing() {
            return;
        }
        let on = self.audio_path();
        self.use_path(on);
    }

    /// As `check_audio_path` on the device lists already there: for the window, which must not
    /// wait for a listing.
    pub(crate) fn check_listed_path(&mut self) {
        if self.measures_nothing() {
            return;
        }
        let on = self.listed_path();
        self.use_path(on);
    }

    fn measures_nothing(&self) -> bool {
        let s = &self.settings;
        s.measurements.is_empty()
            && s.loopback_ms.is_none()
            && s.click_ms.is_none()
            && s.onset_gate_db.is_none()
    }

    fn use_path(&mut self, on: AudioPath) {
        if self.settings.measured_on.as_ref() == Some(&on) {
            return;
        }

        // Kept first: a file from before the list holds only the one in use.
        let mut next = self.settings.clone();
        next.remember();
        next.recall(&on);
        if next != self.settings {
            self.update_settings(|s| *s = next);
        }
    }

    /// The devices in use now; lists them anew.
    pub(crate) fn audio_path(&self) -> AudioPath {
        let list = self.device_lister();
        self.path_from(&list)
    }

    /// The devices in use as last listed.
    pub(crate) fn listed_path(&self) -> AudioPath {
        self.path_from(&|direction| self.listed(direction))
    }

    /// Resolved like a start resolves them. A keyboard goes by name (its port id changes when
    /// it is plugged in again).
    fn path_from(&self, list: &dyn Fn(Direction) -> Vec<DeviceInfo>) -> AudioPath {
        // `None` is the system default, which can change by itself: its id counts.
        let input = match self.input_choice() {
            InputChoice::Device { id: None, .. } => default_of(list(Direction::Input)),
            InputChoice::Device { id, .. } => id,
            InputChoice::File { .. } => Some(self.file_input()),
            InputChoice::Midi { .. } => Some(self.midi_port_name()).filter(|n| !n.is_empty()),
        };
        let output = match self.settings.output_device.as_deref() {
            Some(NULL_DEVICE) => Some(NULL_DEVICE.into()),
            saved => {
                let devices = list(Direction::Output);
                crate::chosen_output(saved, &devices).or_else(|| default_of(devices))
            }
        };
        AudioPath {
            input,
            output,
            kind: self.settings.input_kind,
        }
    }

    fn file_input(&self) -> String {
        let s = &self.settings;
        let chosen = match s.input_kind {
            crate::InputKind::Midi => &s.midi_port,
            _ => &s.input_device,
        };
        format!("{FILE_INPUT}:{}", chosen.as_deref().unwrap_or_default())
    }

    /// The side for "Neu kalibrieren?" (LH-EIN-14). Never with a cable value: that holds no
    /// lean, so a steady lean in the run is the player's (LH-BEW-09), not the latency's.
    pub(crate) fn latency_hint(&self, s: &Summary, pocket: Pocket) -> Option<Side> {
        if self.settings.latency_from == LatencyFrom::Loopback {
            return None;
        }
        s.recalibrate(pocket)
    }
}

/// Another input or output (device or connection) has another latency: the measurement in use
/// goes out of use (the list keeps it). The value stays as a starting point, typed in from now on
/// (review #202).
/// `ports`: the MIDI inputs listed; a choice naming the keyboard already used is no switch
/// (review #210).
pub(crate) fn forget_on_switch(
    before: &Settings,
    after: &mut Settings,
    ports: &[MidiPort],
) -> Switch {
    let same = before.input_device == after.input_device
        && before.output_device == after.output_device
        && before.input_kind == after.input_kind
        && midi_key(ports, before) == midi_key(ports, after);
    if same {
        return Switch::Same;
    }
    after.forget();
    Switch::Other
}

/// The MIDI device a choice stands for: the port it resolves to, else the name chosen (a
/// missing device is another wish).
fn midi_key(ports: &[MidiPort], s: &Settings) -> Option<String> {
    let chosen = s.midi_port.as_deref();
    match crate::pick_midi(ports, chosen) {
        (Some(i), crate::MidiChoice::Found) => ports.get(i).map(|p| p.id.clone()),
        _ => chosen.map(str::to_string),
    }
}

/// A keyboard's measurement from before went by port id: by name from now on, if that port is
/// still the one.
pub(crate) fn name_midi_port(s: &mut Settings, ports: &[MidiPort]) {
    let Some(on) = s.measured_on.as_mut() else {
        return;
    };
    if on.kind != crate::InputKind::Midi {
        return;
    }
    if let Some(port) = ports.iter().find(|p| on.input.as_ref() == Some(&p.id)) {
        on.input = Some(port.name.clone());
    }
}

/// The id of the system's default device, if one is listed.
fn default_of(devices: Vec<DeviceInfo>) -> Option<String> {
    devices.into_iter().find(|d| d.is_default).map(|d| d.id)
}

/// Whole ms with sign: "−14 ms", "+6 ms", "0 ms".
fn signed_ms(ms: f64) -> String {
    let ms = ms.round();
    if ms < 0.0 {
        return format!("{MINUS}{:.0}", -ms);
    }
    if ms > 0.0 {
        return format!("+{ms:.0}");
    }
    "0".into()
}

#[cfg(test)]
mod tests {
    use super::*;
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

    // LH-EIN-05: the measurements survive a restart; the one from before the list too.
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
}
