//! Lowest layer: talks to sound and MIDI devices and the web, reads/writes audio and MIDI files, lists the
//! download folder and runs the external stem separator. No music logic here.

mod audio;
mod file;
mod folder;
mod http;
mod midi;
#[cfg(target_os = "linux")]
mod pipewire;
pub mod plugins;
mod secrets;
mod separator;
mod urls;

pub use audio::{
    audio_priority, list_devices, monitor_rate, AudioError, InputStream, OutputStream, StreamConfig,
};
pub use file::{read_audio, write_wav, AudioBuffer, FileError};
pub use folder::{cache_dir_of, data_dir_of, download_dir, recent_files, RecentFile};
pub use http::{FileHttp, Http, HttpError, Web};
pub use midi::{list_midi_inputs, open_midi, read_midi_notes, MidiConnection, MidiError, MidiNote};
pub use secrets::{Keychain, MemoryStore, SecretError, SecretStore};
pub use separator::{find_separator, in_sandbox, SeparationJob, Separator, SeparatorError};
pub use urls::{file_url, local_path};

use kontra_model::Build;

/// What this program was built as; only a Windows build knows the feature `asio`.
pub const BUILD: Build = if cfg!(all(windows, feature = "asio")) {
    Build::WindowsAsio
} else if cfg!(windows) {
    Build::Windows
} else {
    Build::Linux
};
