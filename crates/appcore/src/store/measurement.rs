//! Measurements kept per combination of devices (LH-EIN-05): the one in use stays in the
//! settings' own fields, the others wait in a list until their devices are used again.
//!
//! ```text
//! settings.{latency…, measured_on} ──remember──► measurements: [current, …]
//!          ▲                                          │
//!          └───────────── recall(devices in use) ◄────┘
//! ```

use super::{AudioPath, LatencyFrom, Settings};
use serde::{Deserialize, Serialize};

/// Combinations kept, the last used first: one player has a few, the list must not grow.
const MAX_KEPT: usize = 16;

/// Ids that name a card slot or a driver rather than a device ("alsa:front:CARD=USB,DEV=0" fits
/// many interfaces, "asio:…" whatever the driver serves): nothing is kept for them.
const VAGUE_PREFIXES: [&str; 2] = ["alsa:", "asio:"];

/// What was measured on one combination of devices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Measurement {
    on: AudioPath,
    latency_ms: f64,
    latency_from: LatencyFrom,
    loopback_ms: Option<f64>,
    click_ms: Option<f64>,
    onset_gate_db: Option<f32>,
}

/// A noise floor alone says nothing about the latency: only a cable or click value measures it.
fn measures(loopback_ms: Option<f64>, click_ms: Option<f64>) -> bool {
    loopback_ms.is_some() || click_ms.is_some()
}

/// Whether the ids tell these devices from others.
fn distinct(on: &AudioPath) -> bool {
    [&on.input, &on.output].iter().all(|id| {
        id.as_deref()
            .is_some_and(|id| !VAGUE_PREFIXES.iter().any(|p| id.starts_with(p)))
    })
}

impl Settings {
    /// Puts the measurement in use into the list, in place of the one of the same devices.
    pub(crate) fn remember(&mut self) {
        let Some(on) = self.measured_on.clone().filter(distinct) else {
            return;
        };
        let measurement = Measurement {
            on,
            latency_ms: self.latency_ms,
            latency_from: self.latency_from,
            loopback_ms: self.loopback_ms,
            click_ms: self.click_ms,
            onset_gate_db: self.onset_gate_db,
        };
        self.measurements.retain(|m| m.on != measurement.on);
        self.measurements.insert(0, measurement);
        self.measurements.truncate(MAX_KEPT);
    }

    /// For settings from a backup: what was measured on this computer (`own`) stays, in use
    /// and in the list. The backup adds the kept ones of other devices, also where this
    /// computer only has a noise floor; that floor stays.
    pub(crate) fn keep_measurements(&mut self, own: &Settings) {
        self.remember();
        // Never the backup's in use: its latency is at most a start, as typed in.
        self.forget();

        let mut kept = own.measurements.clone();
        for mut theirs in std::mem::take(&mut self.measurements) {
            let Some(mine) = kept.iter_mut().find(|m| m.on == theirs.on) else {
                kept.push(theirs);
                continue;
            };
            if !measures(mine.loopback_ms, mine.click_ms) {
                theirs.onset_gate_db = mine.onset_gate_db.or(theirs.onset_gate_db);
                *mine = theirs;
            }
        }
        kept.truncate(MAX_KEPT);
        self.measurements = kept;

        let Some(on) = own.measured_on.clone() else {
            return;
        };
        if measures(own.loopback_ms, own.click_ms) {
            self.latency_ms = own.latency_ms;
            self.latency_from = own.latency_from;
            self.loopback_ms = own.loopback_ms;
            self.click_ms = own.click_ms;
        } else if self.measurements.iter().any(|m| m.on == on) {
            self.recall(&on);
            return;
        }
        self.onset_gate_db = own.onset_gate_db;
        self.measured_on = Some(on);
    }

    /// Takes the measurement of `on` into use; without one, none is.
    pub(crate) fn recall(&mut self, on: &AudioPath) {
        self.forget();
        let Some(m) = self.measurements.iter().find(|m| m.on == *on).cloned() else {
            return;
        };

        if measures(m.loopback_ms, m.click_ms) {
            self.latency_ms = m.latency_ms;
            self.latency_from = m.latency_from;
        }
        self.loopback_ms = m.loopback_ms;
        self.click_ms = m.click_ms;
        self.onset_gate_db = m.onset_gate_db;
        self.measured_on = Some(m.on);
    }

    /// Takes the measurement out of use; the latency stays, as if typed in.
    pub(crate) fn forget(&mut self) {
        self.loopback_ms = None;
        self.click_ms = None;
        self.onset_gate_db = None;
        self.measured_on = None;
        self.latency_from = LatencyFrom::Manual;
    }

    /// Whether the measurement in use is in the list, so it comes back after another device.
    pub(crate) fn is_remembered(&self) -> bool {
        self.measured_on
            .as_ref()
            .is_some_and(|on| self.measurements.iter().any(|m| m.on == *on))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::InputKind;

    /// Settings with a cable value of `ms` measured on `input`.
    fn measure(s: &mut Settings, input: &str, ms: f64) {
        s.latency_ms = ms;
        s.latency_from = LatencyFrom::Loopback;
        s.loopback_ms = Some(ms);
        s.measured_on = Some(path(input));
        s.remember();
    }

    fn path(input: &str) -> AudioPath {
        AudioPath {
            input: Some(input.into()),
            output: Some("pipewire:alsa_output.a".into()),
            kind: InputKind::Line,
        }
    }

    #[test]
    fn keeps_the_last_used_ones() {
        let mut s = Settings::default();
        for i in 0..=MAX_KEPT {
            measure(&mut s, &format!("pipewire:{i}"), i as f64);
        }
        assert_eq!(s.measurements.len(), MAX_KEPT);

        s.recall(&path("pipewire:0"));
        assert_eq!(s.loopback_ms, None, "the oldest went");
        s.recall(&path("pipewire:1"));
        assert_eq!(s.loopback_ms, Some(1.0));
    }

    #[test]
    fn a_new_measurement_replaces_only_its_own() {
        let mut s = Settings::default();
        measure(&mut s, "pipewire:a", 20.0);
        measure(&mut s, "pipewire:b", 30.0);
        measure(&mut s, "pipewire:a", 25.0);
        assert_eq!(s.measurements.len(), 2);

        s.recall(&path("pipewire:b"));
        assert_eq!(s.latency_ms, 30.0);
        s.recall(&path("pipewire:a"));
        assert_eq!(s.latency_ms, 25.0);
    }

    // A card slot or a driver may stand for another device next time: better not measured.
    #[test]
    fn vague_ids_are_not_kept() {
        let mut s = Settings::default();
        for id in ["alsa:front:CARD=USB,DEV=0", "asio:Focusrite USB ASIO"] {
            measure(&mut s, id, 20.0);
            assert!(!s.is_remembered(), "{id}");
        }
        assert!(s.measurements.is_empty());
    }
}
