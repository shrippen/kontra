//! The About section's licence list (LH-NF-11): what this program is made of, for each package
//! Kontra ships as.

use crate::Core;
use kontra_model::Build;
use kontra_session::BUILD;
use serde_json::{json, Value};

/// Crates linked into the app and their licences, from `scripts/licences.py`.
const LINUX: &str = include_str!("../licences.json");
const WINDOWS: &str = include_str!("../licences-windows.json");

/// The C++ runtime DLLs next to the Windows program.
const RUNTIME: &str = "Microsoft Visual C++ Runtime";

impl Core {
    /// `{"text": …, "main": […], "crates": […]}`: Kontra and the parts with a licence of their
    /// own kind (Qt, KDE Frameworks, the ASIO SDK), then every crate, each as
    /// `{"name", "version", "license"}`.
    pub fn licences_json(&self) -> String {
        self.licences_of(BUILD).to_string()
    }

    pub(crate) fn licences_of(&self, build: Build) -> Value {
        let part = |name: &str, licence: String| json!({ "name": name, "version": "", "license": licence });
        let mut main = vec![
            json!({ "name": "Kontra", "version": env!("CARGO_PKG_VERSION"), "license": env!("CARGO_PKG_LICENSE") }),
            part("Qt 6", self.tr("about.lgpl", &[])),
            part("KDE Frameworks 6 (Kirigami)", self.tr("about.lgpl", &[])),
        ];
        // FFmpeg comes with Qt's own Windows build, the runtime with the package script
        // (packaging/windows/NOTICE.txt).
        if build != Build::Linux {
            main.push(part("FFmpeg", self.tr("about.lgpl21", &[])));
            main.push(part(RUNTIME, self.tr("about.microsoft", &[])));
        }
        if build == Build::WindowsAsio {
            main.push(part("Steinberg ASIO SDK", "GPL-3.0".into()));
        }

        let text = match build {
            Build::WindowsAsio => "about.text.asio",
            Build::Linux | Build::Windows => "about.text",
        };
        let crates = match build {
            Build::Linux => LINUX,
            Build::Windows | Build::WindowsAsio => WINDOWS,
        };
        let crates: Value = serde_json::from_str(crates).unwrap_or_default();
        json!({ "text": self.tr(text, &[]), "main": main, "crates": crates })
    }
}
