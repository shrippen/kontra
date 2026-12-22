//! The standby's part of every tick: which devices to hold open, and opening them. It runs in
//! the window's thread, so it never lists devices itself (`device_lists`).

use super::{standby_input, RETRY};
use crate::device_lists::Lists;
use crate::input_choice::chosen_output;
use crate::mixer::gains;
use crate::{Core, InputKind};
use kontra_session::{InputChoice, LiveMonitor, LiveSetup};
use std::time::Instant;

/// The devices the standby took over from a mode, chosen by a list that may be old.
#[derive(Debug, PartialEq)]
pub(crate) struct Held {
    since: Instant,
    input: String,
    output: Option<String>,
}

impl Held {
    pub(crate) fn of(input: String, output: Option<String>) -> Self {
        Self {
            since: Instant::now(),
            input,
            output,
        }
    }
}

impl Core {
    /// Once per tick: drops a monitor whose device failed, opens one when the devices are idle.
    pub(crate) fn tick_standby(&mut self) {
        let failed = self
            .standby
            .monitor
            .as_mut()
            .is_some_and(|m| !m.poll().is_empty());
        if failed {
            self.standby.monitor = None;
            self.standby.retry_at = Some(Instant::now() + RETRY);
            self.standby.unconfirmed = None;
        }
        if self.standby.monitor.is_some() {
            return self.confirm_held();
        }
        // Devices a mode left go to the standby or close: none stay open where the standby
        // holds nothing (before the setup, a recording, the laptop jack without a choice;
        // review #290).
        if !self.may_stand_by() {
            if self.idle() {
                self.drop_rig();
            }
            return;
        }
        if self.stand_by_parked() {
            return;
        }
        // A list on its way, asked for at start, will do for the first try.
        let first = self.listing_since().unwrap_or_else(Instant::now);
        let due = *self.standby.retry_at.get_or_insert(first);
        if Instant::now() < due {
            return;
        }
        // No list helps here: a mode's devices (the laptop's microphone) close at once.
        let unchosen = self.settings.input_kind == InputKind::LaptopJack
            && self.settings.input_device.is_none();
        if self.fallback_input.is_none() && (self.lost.is_some() || unchosen) {
            return self.hold_nothing();
        }
        // Listed in the background: a later tick goes on.
        let Some(lists) = self.lists_since(due) else {
            return;
        };

        let Some(input) = self.standby_choice(&lists) else {
            return self.hold_nothing();
        };
        self.standby.no_input = false;
        let setup = self.monitor_setup(input, &lists);
        let gains = gains(&self.settings, &self.plugins);
        let opened = match self.take_rig(&setup) {
            Some(rig) => Some(Ok(LiveMonitor::on(rig, &self.instrument(), gains))),
            None => LiveMonitor::start(&setup, &self.instrument(), gains),
        };
        match opened {
            Some(Ok(monitor)) => {
                self.standby.monitor = Some(monitor);
                self.standby.retry_at = None;
            }
            Some(Err(_)) | None => self.standby.retry_at = Some(Instant::now() + RETRY),
        }
    }

    /// No input to hold open now; the next try is due later.
    fn hold_nothing(&mut self) {
        self.drop_rig();
        // A lost input waits for the player's answer: the offer says so, not this.
        self.standby.no_input = self.lost.is_none();
        self.standby.retry_at = Some(Instant::now() + RETRY);
    }

    /// The devices a mode left go to the standby at once, without a new listing (the bass would
    /// be silent meanwhile), when they are the ones to hold open by the last list. That list may
    /// be from before the run, so a new one confirms them. True when they did.
    fn stand_by_parked(&mut self) -> bool {
        if self.standby.rig.is_none() {
            return false;
        }
        let Some(lists) = self.last_lists() else {
            return false;
        };
        let Some(input) = self.standby_choice(&lists) else {
            return false;
        };
        let setup = self.monitor_setup(input.clone(), &lists);
        if !self.parked_fits(&setup) {
            return false;
        }
        self.hold_parked(Held::of(input, setup.output_device));
        true
    }

    /// Monitors on the parked devices, unconfirmed.
    pub(crate) fn hold_parked(&mut self, held: Held) {
        let Some(rig) = self.standby.rig.take() else {
            return;
        };
        let gains = gains(&self.settings, &self.plugins);
        self.standby.monitor = Some(LiveMonitor::on(rig, &self.instrument(), gains));
        self.standby.unconfirmed = Some(held);
        self.standby.no_input = false;
        self.standby.retry_at = None;
    }

    /// A new list may show other devices to hold (the chosen one was plugged in during the run):
    /// the ones held then close, and the next tick opens the right ones by that list.
    fn confirm_held(&mut self) {
        let Some(since) = self.standby.unconfirmed.as_ref().map(|held| held.since) else {
            return;
        };
        let Some(lists) = self.lists_since(since) else {
            return;
        };
        let Some(held) = self.standby.unconfirmed.take() else {
            return;
        };

        let output = chosen_output(self.settings.output_device.as_deref(), &lists.outputs);
        if self.standby_choice(&lists) == Some(held.input) && output == held.output {
            return;
        }
        self.standby.monitor = None;
        self.standby.retry_at = Some(since);
    }

    /// The input of `lists` to hold open (`standby_input`).
    fn standby_choice(&self, lists: &Lists) -> Option<String> {
        standby_input(
            self.fallback_input.as_deref(),
            self.lost.is_some(),
            self.settings.input_device.as_deref(),
            &self.answered(lists.inputs.clone()),
            self.settings.input_kind,
        )
    }

    /// The run's devices with `input`, without backing track.
    fn monitor_setup(&self, input: String, lists: &Lists) -> LiveSetup {
        LiveSetup {
            input: InputChoice::Device {
                id: Some(input),
                channel: None,
            },
            output_device: chosen_output(self.settings.output_device.as_deref(), &lists.outputs),
            source: self.source(),
            backing: None,
            original: None,
            backing_cache: None,
            onset_gate_db: self.settings.onset_gate_db,
        }
    }
}
