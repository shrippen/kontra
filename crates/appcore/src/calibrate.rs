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

use crate::store::{AudioPath, InputKind, LatencyFrom, Settings};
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

/// The devices of the measurement that runs.
#[derive(Debug, Default)]
pub(crate) enum Measuring {
    /// No start noted: the devices in use when it ends.
    #[default]
    Unnoted,
    On(AudioPath),
    /// Another choice since the start: the result belongs to neither.
    Switched,
}

/// Whether a choice of the player stands for other devices than before.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Switch {
    Same,
    Other,
}

impl Core {
    fn calibration_setup(&mut self) -> LiveSetup {
        // A cable value from other devices is no base for a lean.
        let on = self.audio_path();
        self.use_path(on.clone());
        self.measuring = Measuring::On(on);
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
        let Some(on) = self.measured_path() else {
            return;
        };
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
        let Some(on) = self.measured_path() else {
            return self.switched();
        };
        if self.settings.latency_from == LatencyFrom::Loopback {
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

    /// The devices the finished measurement was made on, their values taken into use; `None`
    /// after a switch.
    fn measured_path(&mut self) -> Option<AudioPath> {
        let on = match &self.measuring {
            Measuring::Switched => return None,
            Measuring::On(on) => on.clone(),
            Measuring::Unnoted => self.audio_path(),
        };
        self.use_path(on.clone());
        Some(on)
    }

    fn switched(&self) -> UiEvent {
        UiEvent::Calibrated {
            latency_ms: None,
            text: self.tr("settings.latency.switched", &[]),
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
        let Some(on) = self.measured_path() else {
            return self.switched();
        };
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
        // What is not kept stays until a start: a listing in between may miss a busy ALSA card,
        // and the value would be gone for good.
        let unkept = self.settings.measured_on.is_some() && !self.settings.is_remembered();
        if unkept || self.measures_nothing() {
            return;
        }
        if let Some(on) = self.listed_path() {
            self.use_path(on);
        }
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

    /// The devices in use as last listed; `None` while a list it needs is still to come (asked
    /// for here; `devices_poll` then looks again).
    pub(crate) fn listed_path(&mut self) -> Option<AudioPath> {
        let inputs = self.qa.input_file.is_none() && self.settings.input_kind != InputKind::Midi;
        let outputs = self.settings.output_device.as_deref() != Some(NULL_DEVICE);
        if (inputs || outputs) && self.last_lists().is_none() {
            self.relist_devices();
            return None;
        }
        Some(self.path_from(&|direction| self.listed(direction)))
    }

    /// Resolved like a start resolves them. A keyboard goes by name (its port id changes when
    /// it is plugged in again).
    fn path_from(&self, list: &dyn Fn(Direction) -> Vec<DeviceInfo>) -> AudioPath {
        // `None` is the system default, which can change by itself: its id counts.
        let inputs = || self.answered(list(Direction::Input));
        let input = match self.input_choice_in(&inputs) {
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
            InputKind::Midi => &s.midi_port,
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
    if on.kind != InputKind::Midi {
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
mod tests;
