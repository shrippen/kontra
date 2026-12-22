//! Why a device does not open or stops: cpal's error kind as a `Fault`.

use kontra_model::{DeviceFault, Direction, Fault};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("no audio device found for {0:?}")]
    NoDevice(Direction),
    #[error("audio device {name}: {message}")]
    Device {
        name: String,
        message: String,
        fault: Fault,
    },
}

/// What the system says when it refuses a device (ALSA's EACCES or EPERM, the OS text), for
/// errors cpal gives no kind of their own.
const REFUSALS: [&str; 3] = ["EACCES", "EPERM", "Permission denied"];

impl AudioError {
    pub fn fault(&self) -> Fault {
        match self {
            AudioError::NoDevice(Direction::Input) => Fault::NoInput,
            AudioError::NoDevice(Direction::Output) => Fault::NoOutput,
            AudioError::Device {
                message,
                fault: Fault::Other,
                ..
            } if REFUSALS.iter().any(|r| message.contains(r)) => Fault::Denied,
            AudioError::Device { fault, .. } => *fault,
        }
    }

    /// The device's name, if one was found.
    pub fn subject(&self) -> Option<String> {
        match self {
            AudioError::NoDevice(_) => None,
            AudioError::Device { name, .. } => Some(name.clone()),
        }
    }

    /// True if the system refused the device (LH-EIN-15: "permission missing").
    pub fn is_denied(&self) -> bool {
        self.fault() == Fault::Denied
    }
}

fn kind_fault(kind: cpal::ErrorKind) -> Fault {
    match kind {
        cpal::ErrorKind::PermissionDenied => Fault::Denied,
        cpal::ErrorKind::DeviceBusy => Fault::Busy,
        cpal::ErrorKind::DeviceNotAvailable => Fault::Gone,
        cpal::ErrorKind::UnsupportedConfig => Fault::Format,
        _ => Fault::Other,
    }
}

/// A running stream's error; allocates only the message, as before.
pub(super) fn stream_fault(error: &cpal::Error) -> DeviceFault {
    DeviceFault {
        fault: kind_fault(error.kind()),
        message: error.to_string(),
    }
}

pub(super) fn device_error(device: &cpal::Device, error: cpal::Error) -> AudioError {
    use cpal::traits::DeviceTrait;

    let name = device
        .description()
        .map(|d| d.name().to_string())
        .unwrap_or_else(|_| "?".to_string());
    AudioError::Device {
        name,
        fault: kind_fault(error.kind()),
        message: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_device_names_its_side() {
        let input = AudioError::NoDevice(Direction::Input);
        let output = AudioError::NoDevice(Direction::Output);
        assert_eq!(input.fault(), Fault::NoInput);
        assert_eq!(output.fault(), Fault::NoOutput);
    }

    // The kind decides, not the text: cpal's messages name no errno.
    #[test]
    fn tells_the_fault_by_kind() {
        let cases = [
            (cpal::ErrorKind::PermissionDenied, Fault::Denied),
            (cpal::ErrorKind::DeviceBusy, Fault::Busy),
            (cpal::ErrorKind::DeviceNotAvailable, Fault::Gone),
            (cpal::ErrorKind::UnsupportedConfig, Fault::Format),
            (cpal::ErrorKind::BackendError, Fault::Other),
        ];
        for (kind, fault) in cases {
            assert_eq!(stream_fault(&kind.into()).fault, fault, "{kind:?}");
        }
    }
}
