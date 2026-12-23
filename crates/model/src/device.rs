//! Audio and MIDI devices as plain data: what the drivers list and the layers above show.

/// Output device id of a timer-driven output without sound (endurance tests, LH-NF-04).
pub const NULL_DEVICE: &str = "kontra:null";

/// What the last audio thread got (reported by the hardware check).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Priority {
    /// No audio stream ran yet.
    Unknown,
    Realtime,
    /// Refused (no RLIMIT_RTPRIO): blocks may get lost under load at small quanta.
    Normal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Input,
    Output,
}

/// Why audio, a device or a file behind it failed; the user interfaces word it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    NoInput,
    NoOutput,
    /// The system refused the device (LH-EIN-15).
    Denied,
    Busy,
    /// Unplugged while in use, or switched off.
    Gone,
    /// The device does not take the sample format, rate or channels.
    Format,
    FileMissing,
    FileUnreadable,
    FileFormat,
    FileEmpty,
    NoMidi,
    /// Unknown: only the system's own words say it.
    Other,
}

/// A device that failed while running, with the system's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFault {
    pub fault: Fault,
    pub message: String,
}

impl From<&str> for DeviceFault {
    fn from(message: &str) -> DeviceFault {
        DeviceFault {
            fault: Fault::Other,
            message: message.to_string(),
        }
    }
}

impl std::fmt::Display for DeviceFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// How a device is connected; used for hints (Bluetooth adds latency, USB is likely an interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    BuiltIn,
    Usb,
    /// A USB input without an output (webcam): not the bass interface. An interface also plays
    /// back (LH-EIN-02).
    UsbMicrophone,
    Bluetooth,
    Hdmi,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub direction: Direction,
    pub is_default: bool,
    pub connection: Connection,
    pub sample_rate: u32,
    pub channels: u16,
    /// Opened through ALSA while PipeWire runs: the card has no PipeWire node (lost after
    /// "device busy"); replugging or restarting WirePlumber brings the node back.
    pub past_pipewire: bool,
}

/// A MIDI input port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiPort {
    /// Stable within a session (midir's port id).
    pub id: String,
    pub name: String,
}

/// What Kontra was built as: it decides which licences apply (LH-NF-11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build {
    Linux,
    Windows,
    /// With Steinberg's ASIO SDK (GPLv3): the Windows package.
    WindowsAsio,
}
