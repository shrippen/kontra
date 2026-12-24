//! Where a piece of the library came from (LH-BIB-17). Computed from the path, never stored:
//! moving a file between places changes its origin, and progress follows the song id, so it
//! stays.
//!
//! ```text
//! bundled exercises ─────────────────► Exercise
//! data folder, exercises/ ───────────► Exercise   (generated exercises)
//! data folder, pieces/ ──────────────► Generated  (pieces in a form, from a style or a plan)
//! inside a linked folder ────────────► Folder     (the longest linked folder wins)
//! download folder ───────────────────► Download
//! anything else ─────────────────────► Imported
//! ```

use crate::bundled::{EXERCISES_DIR, PIECES_DIR};
use crate::package::UNPACK_DIR;
use crate::{Catalog, Core, Language, Library};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Origin {
    Exercise,
    Generated,
    Download,
    Imported,
    Folder,
}

impl Origin {
    /// In the order the tree and the group headers show them.
    pub(crate) const ALL: [Origin; 5] = [
        Origin::Exercise,
        Origin::Generated,
        Origin::Download,
        Origin::Imported,
        Origin::Folder,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Origin::Exercise => "exercise",
            Origin::Generated => "generated",
            Origin::Download => "download",
            Origin::Imported => "imported",
            Origin::Folder => "folder",
        }
    }

    pub(crate) fn from_key(key: &str) -> Option<Origin> {
        Origin::ALL.into_iter().find(|o| o.key() == key)
    }
}

/// The places an origin is read from.
#[derive(Debug, Clone, Default)]
pub(crate) struct Places {
    /// Bundled exercises and the bundled demo piece.
    pub(crate) bundled: Vec<PathBuf>,
    pub(crate) exercises: PathBuf,
    pub(crate) pieces: PathBuf,
    pub(crate) downloads: Option<PathBuf>,
    pub(crate) folders: Vec<PathBuf>,
}

/// What `Places::classify` found: the origin and, for a linked folder, which one.
pub(crate) struct Found<'a> {
    pub(crate) origin: Origin,
    pub(crate) root: Option<&'a Path>,
}

impl Places {
    pub(crate) fn classify(&self, path: &Path) -> Found<'_> {
        let plain = |origin| Found { origin, root: None };
        if self.bundled.iter().any(|b| path.starts_with(b)) || path.starts_with(&self.exercises) {
            return plain(Origin::Exercise);
        }
        if path.starts_with(&self.pieces) {
            return plain(Origin::Generated);
        }

        // Nested links (`~/tabs` and `~/tabs/bass`): the inner one names the folder.
        let root = self
            .folders
            .iter()
            .filter(|f| path.starts_with(f))
            .max_by_key(|f| f.components().count());
        if let Some(root) = root {
            return Found {
                origin: Origin::Folder,
                root: Some(root),
            };
        }
        if self.downloads.as_ref().is_some_and(|d| path.starts_with(d)) {
            return plain(Origin::Download);
        }
        plain(Origin::Imported)
    }
}

impl Core {
    /// Whether the player keeps the file at `path`: not bundled, generated or unpacked into
    /// Kontra's own data, where a file dialog has no business starting.
    pub fn is_own_file(&self, path: &Path) -> bool {
        if path.starts_with(self.data_dir.join(UNPACK_DIR)) {
            return false;
        }
        let origin = self.places().classify(path).origin;
        !matches!(origin, Origin::Exercise | Origin::Generated)
    }

    pub(crate) fn places(&self) -> Places {
        Places {
            bundled: vec![Self::exercises_dir(), Self::demo_path()],
            exercises: self.data_dir.join(EXERCISES_DIR),
            pieces: self.data_dir.join(PIECES_DIR),
            downloads: self.downloads.clone(),
            folders: self.library.linked_folders.clone(),
        }
    }
}

/// Pieces in a form were written to `exercises/` before they had `pieces/` (13.11.2026).
/// Moves those a style made (named "Stück …" or "… piece", the catalogs' `exercise.name.song`)
/// and lets the library follow; progress is keyed by song id and needs nothing. A file already
/// at the target stays where it is, so a second start finds nothing to do. Pieces from a plan
/// have free titles and cannot be told from exercises by name: only a title that happens to
/// start with "Stück " or contain " piece" moves, the others stay. A wrong move is harmless: the
/// file changes its origin only. True if a piece moved (the caller saves the library).
pub(crate) fn move_old_pieces(data_dir: &Path, library: &mut Library) -> bool {
    let from_dir = data_dir.join(EXERCISES_DIR);
    let to_dir = data_dir.join(PIECES_DIR);
    // The fixed text around `{style}`: "Stück " before it in German, " piece" after it in English.
    let patterns: Vec<(String, String)> = [Language::German, Language::English]
        .into_iter()
        .filter_map(|l| {
            let text = Catalog::new(l).tr("exercise.name.song", &[]);
            let (before, after) = text.split_once("{style}")?;
            Some((before.to_string(), after.to_string()))
        })
        .filter(|(before, after)| !before.is_empty() || !after.is_empty())
        .collect();
    let Ok(files) = std::fs::read_dir(&from_dir) else {
        return false;
    };
    let mut moved = false;
    for file in files.flatten().map(|f| f.path()) {
        let name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let is_piece = patterns.iter().any(|(before, after)| {
            name.starts_with(before.as_str()) && name.contains(after.as_str())
        });
        let target = to_dir.join(name);
        if !is_piece || target.exists() || std::fs::create_dir_all(&to_dir).is_err() {
            continue;
        }
        if std::fs::rename(&file, &target).is_ok() {
            library.rename_path(&file, &target);
            moved = true;
        }
    }
    moved
}
