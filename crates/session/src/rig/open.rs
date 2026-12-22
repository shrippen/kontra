//! Opening a rig: on its own clock, or in tests on one that moves only by hand.

use super::{Devices, InputState, InputTap, OnOutputError, Rig, RigOutput};
use crate::live::{input_kind, monitor_config, InputChoice, LiveOutput, LiveSetup};
use crate::{EngineError, Gains};
use kontra_engine::{Clock, Event, Input, NullOutput, Output, Player};
use kontra_model::Instrument;
use std::sync::mpsc::{channel, Sender};

/// The rate of an output that plays nothing.
const SILENT_RATE: u32 = 48_000;

/// Tests: the clock of a rig fed by a recording. It moves only by `advance`, which returns when
/// the recording is analysed up to the new time: a busy machine changes nothing.
#[derive(Debug, Clone)]
pub struct StepClock(Clock);

impl StepClock {
    pub fn advance(&self, by_s: f64) {
        self.0.advance(by_s);
    }
}

impl Rig {
    /// The devices of `setup` on a clock moved by hand.
    pub fn open_stepped(
        setup: &LiveSetup,
        instrument: &Instrument,
    ) -> Result<(Rig, StepClock), EngineError> {
        let clock = Clock::stepped();
        let devices = Devices {
            input: setup.input.clone(),
            output: RigOutput::Device(setup.output_device.clone()),
            source: setup.source,
        };
        let rig = Rig::open_on(
            clock.clone(),
            devices,
            OnOutputError::Fail,
            InputTap::Player,
            instrument,
            Gains::default(),
        )?;
        Ok((rig, StepClock(clock)))
    }

    /// As `open`, on `clock`.
    pub(super) fn open_on(
        clock: Clock,
        mut devices: Devices,
        on_error: OnOutputError,
        tap: InputTap,
        instrument: &Instrument,
        gains: Gains,
    ) -> Result<Rig, EngineError> {
        let (sender, events) = channel();
        let mut player = match start_player(&devices.input, &devices.output, &clock, &sender) {
            Ok(player) => player,
            Err(e) if on_error == OnOutputError::Fail => return Err(e),
            Err(_) => {
                devices.output = RigOutput::Silent;
                None
            }
        };
        if let Some(player) = player.as_mut() {
            player.set_gains(gains.into());
        }

        let input = Input::start(
            &input_kind(&devices.input),
            instrument,
            devices.source,
            &clock,
            sender.clone(),
            player.as_mut().filter(|_| tap == InputTap::Player),
        )?;
        Ok(Rig {
            devices,
            tap,
            clock,
            output: live_output(player),
            input: Some(input),
            events,
            sender,
            waiting: None,
            state: InputState::Running,
            retell: None,
        })
    }
}

/// The player for `output`; `None` for silence.
pub(super) fn start_player(
    input: &InputChoice,
    output: &RigOutput,
    clock: &Clock,
    sender: &Sender<Event>,
) -> Result<Option<Player>, EngineError> {
    let RigOutput::Device(device) = output else {
        return Ok(None);
    };
    let config = monitor_config(input, device.as_deref());
    Ok(Player::start(&config, clock, sender.clone()).map(Some)?)
}

pub(super) fn live_output(player: Option<Player>) -> LiveOutput {
    match player {
        Some(player) => LiveOutput::Device(Box::new(player)),
        None => LiveOutput::Silent(NullOutput {
            sample_rate: SILENT_RATE,
        }),
    }
}
