//! All user data in one open JSON file (LH-FOR-03): settings, library with setlists, progress,
//! quiz and learning state.
//!
//! ```text
//! { "format": "kontra-data", "version": 1, "exported_unix": …,
//!   "settings": {…settings.json}, "library": {…library.json}, "progress": [{…song}, …],
//!   "quiz": {…quiz.json}, "learning": {…learning.json} }
//! ```
//!
//! Import either merges (keeps the own settings, adds unknown pieces and setlists, joins runs,
//! quiz and learning state) or replaces what the file holds.

use crate::quiz_stats::{self, QuizStats};
use crate::store::{Library, Settings};
use crate::{save, Core};
use kontra_session::{LearnState, LearnStore, ProgressError, SongProgress};
use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "kontra-data";
pub const VERSION: u32 = 1;
/// Song ids are FNV-1a hashes as 16 hex digits; anything else could leave the progress folder.
const SONG_ID_LEN: usize = 16;

/// How an import treats what is already there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataImport {
    Merge,
    Replace,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bundle {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub exported_unix: u64,
    pub settings: Settings,
    pub library: Library,
    #[serde(default)]
    pub progress: Vec<SongProgress>,
    /// Fretboard quiz: range and answers per place (LH-LRN-18); `None` in files from before,
    /// which leaves the own statistics alone.
    #[serde(default)]
    pub quiz: Option<QuizStats>,
    /// Lessons done and questions answered (LH-LRN-10); `None` in files from before (#427),
    /// which leaves the own state alone.
    #[serde(default)]
    pub learning: Option<LearnState>,
}

/// Why a file cannot be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleError {
    /// Not JSON or not Kontra's structure.
    Unreadable,
    /// Written by a newer Kontra.
    Newer(u32),
    /// A progress entry with an id that is not a song id.
    BadSongId,
}

/// What a merge or replace changed, for the report.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Merged {
    pub pieces: usize,
    pub setlists: usize,
    pub runs: usize,
}

impl Bundle {
    pub fn parse(text: &str) -> Result<Bundle, BundleError> {
        let mut bundle: Bundle = serde_json::from_str(text).map_err(|_| BundleError::Unreadable)?;
        bundle.settings.migrate();
        if bundle.format != FORMAT {
            return Err(BundleError::Unreadable);
        }
        if bundle.version > VERSION {
            return Err(BundleError::Newer(bundle.version));
        }
        let valid = |id: &str| id.len() == SONG_ID_LEN && id.bytes().all(|b| b.is_ascii_hexdigit());
        if !bundle.progress.iter().all(|p| valid(&p.song_id)) {
            return Err(BundleError::BadSongId);
        }
        Ok(bundle)
    }
}

impl Core {
    /// Takes the quiz statistics of a backup, if it has them; merging keeps the own range.
    pub(crate) fn import_quiz(
        &mut self,
        from: Option<QuizStats>,
        how: DataImport,
    ) -> Result<(), String> {
        let Some(from) = from else {
            return Ok(());
        };
        let file = self.data_dir.join(quiz_stats::FILE);
        let quiz = match how {
            DataImport::Replace => from,
            DataImport::Merge => save::load::<QuizStats>(&file).merged(from),
        };
        save::save(&file, &quiz).map_err(|e| self.write_error(&e))?;
        self.quiz = None;
        Ok(())
    }

    /// The learning state to export, and what the report says of it; a damaged file is left
    /// out, so that "replace" does not empty the other side.
    pub(crate) fn export_learning(&self) -> (Option<LearnState>, String) {
        match LearnStore::new(&self.data_dir).load() {
            Ok(state) => (Some(state), self.tr("data.learning.in", &[])),
            Err(e) => (None, self.unread_learning("data.learning.unread.export", e)),
        }
    }

    /// Takes the learning state of a backup, if it has one, and returns what the report says
    /// of it. Its answers by position move as at a start. Merging leaves a damaged own file
    /// as it is.
    pub(crate) fn import_learning(
        &mut self,
        from: Option<LearnState>,
        how: DataImport,
    ) -> Result<String, String> {
        let Some(from) = from else {
            return Ok(self.tr("data.learning.none", &[]));
        };
        let store = LearnStore::new(&self.data_dir);
        let state = match how {
            DataImport::Replace => from,
            DataImport::Merge => match store.load() {
                Ok(mut own) => {
                    own.merge(from);
                    own
                }
                Err(e) => return Ok(self.unread_learning("data.learning.unread.import", e)),
            },
        };
        store.save(&state).map_err(|e| self.progress_error(&e))?;
        self.upgrade_answers();
        if how == DataImport::Merge {
            self.finish_merged()?;
        }
        Ok(self.tr("data.learning.in", &[]))
    }

    /// The text `key` about the own learning file that does not read, with its path.
    fn unread_learning(&self, key: &str, error: ProgressError) -> String {
        let (ProgressError::Io { path, .. } | ProgressError::Format { path, .. }) = error;
        self.tr(key, &[("path", path.display().to_string())])
    }
}

/// Adds pieces and setlists of `from` that `into` does not know (by path and by name).
pub fn merge_library(into: &mut Library, from: Library) -> Merged {
    let mut merged = Merged::default();
    for entry in from.recent {
        if into.entry(&entry.path).is_none() {
            into.recent.push(entry);
            merged.pieces += 1;
        }
    }
    for list in from.setlists {
        if !into.setlists.iter().any(|s| s.name == list.name) {
            into.setlists.push(list);
            merged.setlists += 1;
        }
    }
    for folder in from.linked_folders {
        if !into.linked_folders.contains(&folder) {
            into.linked_folders.push(folder);
        }
    }
    // Beat maps of backing tracks (LH-BIB-06) come along where the own library has none.
    for (path, map) in from.beat_maps {
        into.beat_maps.entry(path).or_insert(map);
    }
    merged
}

/// Joins the runs of one song; a run already there (same end time and length) is not doubled.
/// Returns how many runs were added.
pub fn merge_runs(into: &mut SongProgress, from: SongProgress) -> usize {
    let mut added = 0;
    for run in from.runs {
        let known = into
            .runs
            .iter()
            .any(|r| r.finished_unix == run.finished_unix && r.practice_s == run.practice_s);
        if !known {
            into.runs.push(run);
            added += 1;
        }
    }
    into.runs.sort_by_key(|r| r.finished_unix);
    added
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{RecentEntry, Setlist};
    use kontra_session::Run;

    fn entry(path: &str) -> RecentEntry {
        RecentEntry {
            path: path.into(),
            title: path.into(),
            artist: String::new(),
            track: 0,
            last_unix: 0,
            song_id: String::new(),
            backing: None,
            backing_offset_s: 0.0,
            view: None,
            tags: Vec::new(),
            sections: Default::default(),
            densities: Default::default(),
            transpose_semitones: 0,
            backing_without_bass: false,
            loops: Vec::new(),
            last_loop: None,
            target_speed: None,
            tempo_bpm: None,
            name: None,
        }
    }

    fn run(unix: u64) -> Run {
        Run {
            aborted: false,
            spread_ms: None,
            muted_in_time: None,
            finished_unix: unix,
            practice_s: 60.0,
            speed: 1.0,
            hit_rate: 0.8,
            mode: "song".into(),
            section: None,
            hardest_bars: Vec::new(),
            hesitant_bars: Vec::new(),
            bars: Vec::new(),
        }
    }

    #[test]
    fn rejects_foreign_newer_and_unsafe_files() {
        assert_eq!(Bundle::parse("{ nope"), Err(BundleError::Unreadable));
        let mut bundle = Bundle {
            format: FORMAT.into(),
            version: VERSION,
            exported_unix: 0,
            settings: Settings::default(),
            library: Library::default(),
            progress: Vec::new(),
            quiz: None,
            learning: None,
        };
        let text = |b: &Bundle| serde_json::to_string(b).unwrap();
        assert!(Bundle::parse(&text(&bundle)).is_ok());
        bundle.version = VERSION + 1;
        assert_eq!(
            Bundle::parse(&text(&bundle)),
            Err(BundleError::Newer(VERSION + 1))
        );
        bundle.version = VERSION;
        bundle.progress.push(SongProgress {
            song_id: "../../evil".into(),
            title: String::new(),
            artist: String::new(),
            runs: Vec::new(),
        });
        assert_eq!(Bundle::parse(&text(&bundle)), Err(BundleError::BadSongId));
        bundle.format = "other".into();
        assert_eq!(Bundle::parse(&text(&bundle)), Err(BundleError::Unreadable));
    }

    /// A backup from before the chain (LH-EIN-19) holds overdrive and width as numbers; they
    /// import as slots, not lost at the next save.
    #[test]
    fn an_old_backup_brings_its_drive_and_width() {
        let text = serde_json::json!({
            "format": FORMAT,
            "version": VERSION,
            "settings": { "monitor_drive": 0.5, "monitor_width": 0.25 },
            "library": {},
        })
        .to_string();
        let bundle = Bundle::parse(&text).unwrap();
        assert_eq!(bundle.settings.monitor_chain.slots().len(), 2);
        assert_eq!(
            (
                bundle.settings.monitor_drive(),
                bundle.settings.monitor_width()
            ),
            (0.5, 0.25)
        );
    }

    #[test]
    fn merge_adds_only_unknown_pieces_lists_and_runs() {
        let mut own = Library {
            linked_folders: vec!["/tabs".into()],
            beat_maps: Default::default(),
            recent: vec![entry("a")],
            setlists: vec![Setlist {
                name: "Freitag".into(),
                pieces: vec!["a".into()],
            }],
        };
        let other = Library {
            linked_folders: vec!["/tabs".into(), "/bass".into()],
            beat_maps: Default::default(),
            recent: vec![entry("a"), entry("b")],
            setlists: vec![
                Setlist {
                    name: "Freitag".into(),
                    pieces: Vec::new(),
                },
                Setlist {
                    name: "Probe".into(),
                    pieces: vec!["b".into()],
                },
            ],
        };
        let merged = merge_library(&mut own, other);
        assert_eq!((merged.pieces, merged.setlists), (1, 1));
        assert_eq!(own.setlists[0].pieces.len(), 1, "own setlist kept");
        let folders: Vec<_> = own.linked_folders.iter().map(|p| p.to_str()).collect();
        assert_eq!(
            folders,
            [Some("/tabs"), Some("/bass")],
            "joined, none twice"
        );

        let mut song = SongProgress {
            song_id: "0123456789abcdef".into(),
            title: "Riff".into(),
            artist: String::new(),
            runs: vec![run(5)],
        };
        let incoming = SongProgress {
            runs: vec![run(1), run(5)],
            ..song.clone()
        };
        assert_eq!(merge_runs(&mut song, incoming), 1);
        let times: Vec<u64> = song.runs.iter().map(|r| r.finished_unix).collect();
        assert_eq!(times, [1, 5]);
    }
}
