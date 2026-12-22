//! Why something failed, in the user's language: each error of the layers below as the
//! `{reason}` of a message ("Audio-Problem: kein Eingang gefunden"). Unknown faults keep the
//! system's own words.

use crate::Core;
use kontra_model::{DeviceFault, Fault, HttpError, PluginFault, PluginProblem, SecretError};
use kontra_session::lesson::PackError;
use kontra_session::{CourseError, EngineError, ImportError, LiveError, ProgressError};
use std::io::ErrorKind;

impl Core {
    pub(crate) fn io_reason(&self, e: &std::io::Error) -> String {
        let key = match e.kind() {
            ErrorKind::NotFound => "reason.io.missing",
            ErrorKind::PermissionDenied => "reason.io.denied",
            ErrorKind::StorageFull => "reason.io.full",
            ErrorKind::ReadOnlyFilesystem => "reason.io.readonly",
            ErrorKind::AlreadyExists | ErrorKind::NotADirectory => "reason.io.blocked",
            ErrorKind::IsADirectory => "reason.io.folder",
            _ => return e.to_string(),
        };
        self.tr(key, &[])
    }

    /// The whole message of a failed write.
    pub(crate) fn write_error(&self, e: &std::io::Error) -> String {
        self.tr("data.error.write", &[("reason", self.io_reason(e))])
    }

    /// The whole message of progress that could not be written.
    pub(crate) fn progress_error(&self, e: &ProgressError) -> String {
        match e {
            ProgressError::Io { source, .. } => self.write_error(source),
            other => self.tr("data.error.write", &[("reason", other.to_string())]),
        }
    }

    /// The whole message of a package that could not be written.
    pub(crate) fn package_error(&self, e: &ImportError) -> String {
        match e {
            ImportError::Io(io) => self.write_error(io),
            other => self.tr("data.error.write", &[("reason", other.to_string())]),
        }
    }

    pub(crate) fn http_reason(&self, e: &HttpError) -> String {
        match e {
            HttpError::Offline(_) => self.tr("reason.http.offline", &[]),
            HttpError::Timeout => self.tr("reason.http.timeout", &[]),
            HttpError::Status(status) | HttpError::StatusBody(status, _) => {
                self.tr("reason.http.status", &[("status", status.to_string())])
            }
            HttpError::Failed(_) | HttpError::NotSupported => e.to_string(),
        }
    }

    /// An error in the course's content keeps its text, file and line: the author needs the place.
    pub(crate) fn course_reason(&self, e: &CourseError) -> String {
        match e {
            CourseError::Io { source, .. } => self.io_reason(source),
            CourseError::Http(h) => self.http_reason(h),
            CourseError::Ended => self.tr("reason.fetch.ended", &[]),
            CourseError::Pack(PackError::Io(kind, text)) => {
                self.io_reason(&std::io::Error::new(*kind, text.clone()))
            }
            CourseError::Pack(PackError::Damaged(_)) => self.tr("reason.pack.damaged", &[]),
            other => other.to_string(),
        }
    }

    pub(crate) fn secret_reason(&self, e: &SecretError) -> String {
        match e {
            SecretError::NotFound => self.tr("reason.secret.missing", &[]),
            SecretError::Unavailable => self.tr("llm.key.error.unavailable", &[]),
            SecretError::Failed(message) => message.clone(),
        }
    }

    /// The text of a known fault; `None` for one only the system can word.
    fn known_fault(&self, fault: Fault) -> Option<String> {
        let key = match fault {
            Fault::NoInput => "reason.audio.noinput",
            Fault::NoOutput => "reason.audio.nooutput",
            Fault::Denied => "reason.audio.denied",
            Fault::Busy => "reason.audio.busy",
            Fault::Gone => "reason.audio.gone",
            Fault::Format => "reason.audio.format",
            Fault::FileMissing => "reason.file.missing",
            Fault::FileUnreadable => "reason.file.unreadable",
            Fault::FileFormat => "reason.file.format",
            Fault::FileEmpty => "reason.file.empty",
            Fault::NoMidi => "reason.midi.none",
            Fault::Other => return None,
        };
        Some(self.tr(key, &[]))
    }

    pub(crate) fn fault_reason(&self, e: &DeviceFault) -> String {
        self.known_fault(e.fault)
            .unwrap_or_else(|| e.message.clone())
    }

    /// A known fault keeps the name of the device or file: "take.wav: die Datei fehlt".
    pub(crate) fn engine_reason(&self, e: &EngineError) -> String {
        let Some(reason) = self.known_fault(e.fault()) else {
            return e.to_string();
        };
        match e.subject() {
            Some(name) => format!("{name}: {reason}"),
            None => reason,
        }
    }

    pub(crate) fn live_reason(&self, e: &LiveError) -> String {
        match e {
            LiveError::Input(e) | LiveError::Setup(e) => self.engine_reason(e),
        }
    }

    pub(crate) fn plugin_reason(&self, problem: &PluginProblem) -> String {
        let key = match problem.fault {
            PluginFault::NotFound => "reason.plugin.missing",
            PluginFault::Unlisted => "reason.plugin.unlisted",
            PluginFault::NotAnEffect => "reason.plugin.effect",
            PluginFault::TooManyChannels => "reason.plugin.channels",
            PluginFault::Load => "reason.plugin.load",
            PluginFault::Other => return problem.message.clone(),
        };
        self.tr(key, &[])
    }
}

#[cfg(test)]
mod tests {
    use crate::bundled::EXERCISES_DIR;
    use crate::{Core, QaOptions, UiEvent};
    use kontra_model::{
        DeviceFault, Direction, Fault, HttpError, PluginFault, PluginProblem, SecretError,
    };
    use kontra_session::exercise::bundled_specs;
    use kontra_session::lesson::{LessonError, PackError};
    use kontra_session::{CourseError, ImportError, PracticeEvent, ProgressError};
    use std::io::{Error, ErrorKind};
    use std::path::{Path, PathBuf};

    const RAW: &str = "raw system text";

    fn core(name: &str, language: &str, qa: QaOptions) -> (Core, PathBuf) {
        let dir = std::env::temp_dir().join(format!("kontra-why-{name}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let mut core = Core::new(&dir, qa);
        core.update_settings(|s| s.language = Some(language.into()));
        (core, dir)
    }

    fn german(name: &str) -> (Core, PathBuf) {
        core(name, "de", QaOptions::default())
    }

    /// The reason is worded in each language: no key, no text of the system.
    fn assert_worded(name: &str, reason: impl Fn(&Core) -> String) {
        let (de, dir) = german(&format!("{name}-de"));
        let (en, other) = core(&format!("{name}-en"), "en", QaOptions::default());
        let (de, en) = (reason(&de), reason(&en));

        assert_ne!(de, en, "{name}");
        for text in [&de, &en] {
            assert!(!text.contains("reason.") && !text.contains(RAW), "{text}");
            assert!(!text.contains('{'), "{text}");
        }
        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_dir_all(other);
    }

    #[test]
    fn each_file_system_kind_is_worded() {
        for kind in [
            ErrorKind::NotFound,
            ErrorKind::PermissionDenied,
            ErrorKind::StorageFull,
            ErrorKind::ReadOnlyFilesystem,
            ErrorKind::AlreadyExists,
            ErrorKind::NotADirectory,
            ErrorKind::IsADirectory,
        ] {
            assert_worded("io", |c| c.io_reason(&Error::new(kind, RAW)));
        }
    }

    #[test]
    fn each_web_fault_is_worded() {
        for fault in [
            HttpError::Offline(RAW.into()),
            HttpError::Timeout,
            HttpError::Status(404),
            HttpError::StatusBody(500, RAW.into()),
        ] {
            assert_worded("http", |c| c.http_reason(&fault));
        }
    }

    #[test]
    fn each_course_fault_is_worded() {
        let io = CourseError::Io {
            path: "x".into(),
            source: Error::from(ErrorKind::NotFound),
        };
        for fault in [
            io,
            CourseError::Http(HttpError::Timeout),
            CourseError::Ended,
            CourseError::Pack(PackError::Damaged(RAW.into())),
            CourseError::Pack(PackError::Io(ErrorKind::NotFound, RAW.into())),
        ] {
            assert_worded("course", |c| c.course_reason(&fault));
        }
    }

    // The author of a course needs file and line.
    #[test]
    fn a_lesson_error_keeps_its_place() {
        let (core, dir) = german("lesson");
        let lesson = LessonError {
            file: "units/a/de.md".into(),
            line: 3,
            reason: RAW.into(),
        };
        let reason = core.course_reason(&CourseError::Pack(PackError::Lesson(lesson)));
        assert_eq!(reason, format!("units/a/de.md:3: {RAW}"));
        let content = PackError::Archive("manifest.json missing".into());
        let reason = core.course_reason(&CourseError::Pack(content));
        assert_eq!(reason, "manifest.json missing");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_secret_is_worded() {
        assert_worded("secret", |c| c.secret_reason(&SecretError::NotFound));
        assert_worded("store", |c| c.secret_reason(&SecretError::Unavailable));
    }

    #[test]
    fn each_device_fault_is_worded() {
        for fault in [
            Fault::NoInput,
            Fault::NoOutput,
            Fault::Denied,
            Fault::Busy,
            Fault::Gone,
            Fault::Format,
            Fault::FileMissing,
            Fault::FileUnreadable,
            Fault::FileFormat,
            Fault::FileEmpty,
            Fault::NoMidi,
        ] {
            let message = RAW.to_string();
            let e = DeviceFault { fault, message };
            assert_worded("device", |c| c.fault_reason(&e));
        }
    }

    #[test]
    fn each_plugin_fault_is_worded() {
        for fault in [
            PluginFault::NotFound,
            PluginFault::Unlisted,
            PluginFault::NotAnEffect,
            PluginFault::TooManyChannels,
            PluginFault::Load,
        ] {
            let message = RAW.to_string();
            let problem = PluginProblem { fault, message };
            assert_worded("plugin", |c| c.plugin_reason(&problem));
        }
    }

    #[test]
    fn unknown_faults_keep_the_systems_words() {
        let (core, dir) = german("unknown");
        assert_eq!(core.io_reason(&Error::other(RAW)), RAW);
        assert_eq!(core.http_reason(&HttpError::Failed(RAW.into())), RAW);
        assert_eq!(core.secret_reason(&SecretError::Failed(RAW.into())), RAW);
        assert_eq!(core.fault_reason(&RAW.into()), RAW);
        assert_eq!(core.plugin_reason(&RAW.into()), RAW);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_failed_save_says_why_in_german() {
        let (mut core, dir) = german("save");
        core.tell_save("x.json", Err(Error::from(ErrorKind::StorageFull)));
        let text = core.take_notice().unwrap_or_default();
        assert!(text.contains("der Speicher ist voll"), "{text}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failed_writes_say_why_in_german() {
        let (core, dir) = german("write");
        let full = || Error::from(ErrorKind::StorageFull);
        let progress = ProgressError::Io {
            path: "x".into(),
            source: full(),
        };
        for text in [
            core.write_error(&full()),
            core.progress_error(&progress),
            core.package_error(&ImportError::Io(full())),
        ] {
            assert_eq!(text, "Speichern ging nicht: der Speicher ist voll");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_course_file_says_why_in_german() {
        let (core, dir) = german("preview");
        let json = core.course_preview(Path::new("/nonexistent/x.kontrakurs"));
        assert!(json.contains("Datei oder Ordner fehlt"), "{json}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_lost_backing_says_why_in_german() {
        let (mut core, dir) = german("backing");
        let demo = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/demo/etude-1.mid"
        );
        core.open(Path::new(demo)).unwrap();
        let lost = PathBuf::from("/nonexistent/song.mp3");
        core.set_backing(Some(lost), 0.0).unwrap();
        let text = core.backing_analyse().unwrap_err();
        assert_eq!(text, "song.mp3: die Datei fehlt");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_blocked_exercise_folder_says_why_in_german() {
        let (mut core, dir) = german("exercise");
        let _ = std::fs::remove_dir_all(dir.join(EXERCISES_DIR));
        std::fs::write(dir.join(EXERCISES_DIR), "").unwrap();
        let (_, spec) = bundled_specs().into_iter().next().unwrap();
        let text = core.generate_exercise(&spec).unwrap_err();
        assert_eq!(text, "Speichern ging nicht: eine Datei steht im Weg");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_input_file_says_why_in_german() {
        let qa = QaOptions {
            input_file: Some("/nonexistent/take.wav".into()),
            ..QaOptions::default()
        };
        let (mut core, dir) = core("tuner", "de", qa);
        let text = core.start_tuner().unwrap_err();
        assert_eq!(text, "Audio-Problem: take.wav: die Datei fehlt");
        assert_eq!(core.input_detail(), "take.wav: die Datei fehlt");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_lost_device_says_why_in_german() {
        let (core, dir) = german("lost");
        let fault = DeviceFault {
            fault: Fault::Gone,
            message: "Device disconnected".into(),
        };
        let event = core.translate(PracticeEvent::Error(Direction::Input, fault));
        let reason = "getrennt oder ausgeschaltet".to_string();
        assert_eq!(event, Some(UiEvent::DeviceLost(Direction::Input, reason)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
