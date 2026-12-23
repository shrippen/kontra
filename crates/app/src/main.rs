//! Kontra desktop app. Arguments (all optional, for QA runs and screenshots, see planung/QA.md):
//!
//! ```text
//! kontra [--open FILE] [--page library|practice|tuner|settings] [--input-file WAV]
//!        [--input-profile laptop-jack] [--autoplay] [--screenshot PNG] [--screenshot-after MS]
//!        [--quit-after MS] [--theme kante|kante-light|system] [--language de|en]
//!        [--mode play|song|wait|workshop] [--view lane|tab|notation|combined|keys] [--calibrate]
//!        [--loop-bars FROM-TO] [--probe] [--remove-bass]
//! kontra --probe-plugin FILE      (internal: the plugin search checks one file, prints a JSON line)
//!
//! Window size for QA (e.g. a 1280×720 beamer at 150 %): Qt's own `-qwindowgeometry 853x480`
//! with `QT_SCALE_FACTOR=1.5`.
//! ```

mod args;
mod bridge;
#[cfg(debug_assertions)]
mod live_qml;
mod probe;
mod qt_env;
mod translator;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::path::PathBuf;

/// The app id: the desktop file's name without `.desktop`.
const APP_ID: &str = "io.github.shrippen.Kontra";

const MAIN_QML: &str = "qrc:/qt/qml/io/github/shrippen/kontra/qml/Main.qml";

/// Development only (LH-LRN-21): set, a debug build loads its pages from `crates/app/qml` on
/// disk instead of the compiled ones and builds the current page again when a file there
/// changes (live_qml.rs). Release builds have neither.
const LIVE_QML_VAR: &str = "KONTRA_LIVE_QML";
/// Kante's translations, below a folder of `qml_dirs`.
const KANTE_WORDS: &str = "Kante/i18n";

/// Qt's platform theme, read before the app starts.
const THEME_VAR: &str = "QT_QPA_PLATFORMTHEME";

/// Qt's portal theme. KDE's theme gives an app without widgets no native file dialog; Qt's QML
/// stand-in then clashes with Breeze (binding loops, TypeErrors). The portal theme shows the
/// desktop's own dialog and keeps KDE's colours and icons.
const PORTAL_THEME: &str = "xdgdesktopportal";

/// Qt Quick Controls' style, read before the app starts.
const STYLE_VAR: &str = "QT_QUICK_CONTROLS_STYLE";

/// The style Kante's skins sit on where the desktop brings none of its own (Windows: the
/// native style cannot be skinned, a spin box stayed white on the dark page).
const PLAIN_STYLE: &str = "Fusion";

/// Exit status for a wrong command line (sysexits EX_USAGE).
const EXIT_USAGE: i32 = 64;

fn main() {
    // The plugin search probes one file per process, before Qt and audio (LH-EIN-20).
    if probe::answer() {
        return;
    }
    // Before Qt and audio: help or a typo never opens the input (QA 27.10.).
    let options = args::AppArgs::from_env();
    if options.help {
        print!("{}", args::USAGE);
        return;
    }
    if let Some(option) = options.unknown {
        eprint!("kontra: unknown option {option}\n\n{}", args::USAGE);
        std::process::exit(EXIT_USAGE);
    }
    if let Some(theme) = platform_theme(std::env::var_os(THEME_VAR)) {
        qt_env::ffi::set_qt_env(THEME_VAR, theme);
    }
    if let Some(style) = controls_style(std::env::var_os(STYLE_VAR)) {
        qt_env::ffi::set_qt_env(STYLE_VAR, style);
    }
    let mut app = QGuiApplication::new();
    // Kirigami's own texts in Kontra's language (round 12: "Close Sidebar" in German Kontra),
    // and Kante's.
    for dir in qml_dirs() {
        translator::ffi::add_kante_words(&dir.join(KANTE_WORDS).to_string_lossy());
    }
    let language = args::AppArgs::from_env()
        .language
        .unwrap_or_else(|| kontra_appcore::startup_language(&kontra_appcore::data_dir()).into());
    translator::ffi::install_kirigami_translator(&language);
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut app) = app.as_mut() {
        app.as_mut().set_application_name(&QString::from("Kontra"));
        app.as_mut()
            .set_organization_domain(&QString::from("shrippen.github.io"));
    }
    // Wayland compositors find the window icon (packaging/io.github.shrippen.Kontra.svg)
    // through the desktop file of this name. Only when it is installed: Qt registers the name with the
    // desktop portal, which warns about an unknown one (a run from the source tree).
    if desktop_file_installed() {
        QGuiApplication::set_desktop_file_name(&QString::from(APP_ID));
    }
    if let Some(mut engine) = engine.as_mut() {
        for dir in qml_dirs() {
            engine
                .as_mut()
                .add_import_path(&QString::from(dir.to_string_lossy().as_ref()));
        }
        // Without this a broken UI leaves a process without a window that never exits.
        engine
            .as_mut()
            .on_object_creation_failed(|_, url| {
                eprintln!("kontra: could not load {}", url.to_qstring());
                std::process::exit(1);
            })
            .release();
        translator::ffi::translate_engine(engine.as_mut());
        engine.as_mut().load(&main_qml());
        #[cfg(debug_assertions)]
        if let Some(dir) = live_qml_dir() {
            live_qml::ffi::watch_live_qml(engine.as_mut(), &dir.to_string_lossy());
        }
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}

/// The main page: compiled in, or in a debug build with `LIVE_QML_VAR` set, from disk.
fn main_qml() -> QUrl {
    let Some(dir) = live_qml_dir() else {
        return QUrl::from(MAIN_QML);
    };
    let file = dir.join("Main.qml");
    eprintln!("kontra: pages from {}, reloaded on change", file.display());
    QUrl::from(kontra_appcore::file_url(&file).as_str())
}

/// The QML folder on disk when pages load from there (debug build, `LIVE_QML_VAR` set).
fn live_qml_dir() -> Option<PathBuf> {
    if !cfg!(debug_assertions) || std::env::var_os(LIVE_QML_VAR).is_none() {
        return None;
    }
    Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("qml"))
}

/// True if `<APP_ID>.desktop` is in an XDG applications folder (installed, or a Flatpak).
fn desktop_file_installed() -> bool {
    let file = format!("{APP_ID}.desktop");
    let home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    let system =
        std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    home.into_iter()
        .chain(std::env::split_paths(&system))
        .any(|dir| dir.join("applications").join(&file).exists())
}

/// Where Kante's QML folder lives: `KONTRA_QML_DIR`, next to the binary (`../share/kontra/qml`)
/// or, in development, in the crate.
fn qml_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::var_os("KONTRA_QML_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    if let Some(installed) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.join("../share/kontra/qml")))
    {
        dirs.push(installed);
    }
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("qml"));
    dirs.into_iter()
        .filter(|d| d.join("Kante/qmldir").exists())
        .collect()
}

/// The theme to set: the portal, unless the user chose one. Only where there are portals:
/// Windows and macOS show their own dialogs anyway.
fn platform_theme(current: Option<std::ffi::OsString>) -> Option<&'static str> {
    if !cfg!(target_os = "linux") || current.is_some_and(|t| !t.is_empty()) {
        return None;
    }

    Some(PORTAL_THEME)
}

/// The controls style to set: on Linux the desktop's (none set here); elsewhere Fusion, unless
/// the user chose one.
fn controls_style(current: Option<std::ffi::OsString>) -> Option<&'static str> {
    if cfg!(target_os = "linux") || current.is_some_and(|s| !s.is_empty()) {
        return None;
    }

    Some(PLAIN_STYLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review #245: the QML module was renamed and `MAIN_QML` kept the old address; Kontra
    /// would have come up without a window. The address follows the module's name.
    #[test]
    fn main_qml_lies_in_the_module() {
        let build = include_str!("../build.rs");
        let module = build
            .split("QmlModule::new(\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap();
        let wanted = format!("qrc:/qt/qml/{}/qml/Main.qml", module.replace('.', "/"));
        assert_eq!(MAIN_QML, wanted);
    }

    /// Win5: the packed program took Windows' native style (a white spin box on the dark page).
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn plain_style_off_linux() {
        assert_eq!(controls_style(None), Some(PLAIN_STYLE));
        assert_eq!(controls_style(Some("Basic".into())), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_desktops_style_on_linux() {
        assert_eq!(controls_style(None), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn portal_theme_by_default() {
        assert_eq!(platform_theme(None), Some(PORTAL_THEME));
    }

    #[test]
    fn user_theme_kept() {
        assert_eq!(platform_theme(Some("kde".into())), None);
    }
}
