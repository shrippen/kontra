//! Library: recent pieces, tags, folder import and setlists (LH-BIB-04).

use crate::{piece_name, Core, Opened, RecentEntry, Setlist};
use kontra_session::{import_file, openable_extensions, FileKind, ProgressStore};
use serde_json::json;
use std::path::{Path, PathBuf};

/// What choosing a backing track did to the loaded piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackingChange {
    /// Nothing the page shows of the piece changed: loop, building blocks and the summary of
    /// a finished run stay. Also when nothing was set (no piece, a name that cannot be kept).
    Kept,
    /// The page starts over: a run under way was ended, or a beat map went and the piece
    /// was loaded again at its own tempo.
    StartOver,
}

impl Core {
    /// Glob patterns for the open dialog (`*.gp *.mid ...`): what the importer reads.
    pub fn open_filter(&self) -> String {
        let patterns: Vec<String> = openable_extensions()
            .iter()
            .map(|e| format!("*.{e}"))
            .collect();
        patterns.join(" ")
    }

    /// What an import says about its count.
    pub fn imported_text(&self, added: usize) -> String {
        let key = match added {
            1 => "library.imported.one",
            _ => "library.imported",
        };
        self.tr(key, &[("n", added.to_string())])
    }

    /// Sets (or with `None` removes) the backing track of the loaded piece. An error: the
    /// piece could not be loaded again without the old recording's beat map.
    pub fn set_backing(
        &mut self,
        path: Option<PathBuf>,
        offset_s: f64,
    ) -> Result<BackingChange, String> {
        // A name the library cannot keep never gets in (the caller says why: `keepable`).
        if path.as_deref().is_some_and(|p| self.keepable(p).is_err()) {
            return Ok(BackingChange::Kept);
        }
        let Some(loaded) = self.loaded_path().map(Path::to_path_buf) else {
            return Ok(BackingChange::Kept);
        };
        self.cancel_stems_of(&loaded);

        // The beat map belongs to the recording it was heard in (QA J13): with another file
        // or none it goes. The same file again keeps the map and the place it gave.
        let same_file = self
            .library
            .entry(&loaded)
            .is_some_and(|e| e.backing == path);
        let mapped = self.library.beat_maps.contains_key(&loaded);
        let map_goes = mapped && !same_file;
        if map_goes {
            self.library.beat_maps.remove(&loaded);
        }

        if let Some(entry) = self.library.entry_mut(&loaded) {
            entry.backing = path;
            entry.backing_without_bass = false;
            if !(mapped && same_file) {
                entry.backing_offset_s = offset_s;
            }
        }
        // A finished run leaves its summary on the page; one under way ends here.
        let under_way = self
            .live
            .as_ref()
            .is_some_and(|l| !l.practice().session().is_finished());
        let finished_at = (self.live.is_some() && !under_way).then(|| self.position_s());
        self.stop_live();
        if map_goes {
            // Saves, and loads the piece again at its own tempo. Loading drops the loop, so
            // only then (review #240).
            return self.apply_beat_map().map(|()| BackingChange::StartOver);
        }
        self.save_library();
        if under_way {
            return Ok(BackingChange::StartOver);
        }
        self.finished_at_s = finished_at.or(self.finished_at_s);
        Ok(BackingChange::Kept)
    }

    /// Where the run stands; a finished run that a chosen recording ended stays where it was.
    pub fn position_s(&self) -> f64 {
        let Some(live) = self.live.as_ref() else {
            return self.finished_at_s.unwrap_or(0.0);
        };
        live.practice().position_s()
    }

    /// Audio dropouts since Kontra started, over all runs (LH-NF-04).
    pub fn xruns(&self) -> u64 {
        self.xruns_done + self.live.as_ref().map_or(0, |live| live.xruns())
    }

    pub fn recent_json(&self) -> String {
        let store = self.progress_store();
        let list: Vec<_> = self
            .library
            .recent
            .iter()
            .map(|e| {
                let progress = store.load_id(&e.song_id);
                let best = progress.as_ref().and_then(|p| p.best_hit_rate());
                let minutes = progress.as_ref().map_or(0.0, |p| p.practice_s() / 60.0);
                // When it was played, not opened (`last_unix` follows every opening).
                let last_run = progress
                    .as_ref()
                    .and_then(|p| p.runs.iter().map(|r| r.finished_unix).max());
                let title = self.library_title(e);
                // Lossy: a name that is not text must not end the program (review #235).
                let path = e.path.to_string_lossy();
                json!({ "path": path, "title": title, "artist": e.artist, "best": best, "practiceMin": minutes, "lastUnix": e.last_unix, "lastRunUnix": last_run, "tags": e.tags, "hasBacking": e.backing.is_some() })
            })
            .collect();
        serde_json::Value::Array(list).to_string()
    }

    /// Sets the tags of the piece at `path` (LH-BIB-04): trimmed, without empty or repeated ones.
    pub fn set_tags(&mut self, path: &Path, tags: &[String]) {
        let mut clean: Vec<String> = Vec::new();
        for tag in tags.iter().map(|t| t.trim()) {
            if !tag.is_empty() && !clean.iter().any(|c| c.eq_ignore_ascii_case(tag)) {
                clean.push(tag.to_string());
            }
        }
        let Some(entry) = self.library.entry_mut(path) else {
            return;
        };
        entry.tags = clean;
        self.save_library();
    }

    /// Gives the piece at `path` the player's own name (LH-BIB-17); empty or the file's title
    /// takes it back. Bundled exercises keep their translated title.
    pub fn rename_piece(&mut self, path: &Path, name: &str) {
        if self.is_bundled(path) {
            return;
        }
        let name = name.trim();
        let Some(entry) = self.library.entry(path) else {
            return;
        };
        // The dialog offers the title as shown, its key in the player's notation.
        let shown = self.printed_title(path, &entry.title);
        let own = !name.is_empty() && name != entry.title && name != shown;
        if let Some(entry) = self.library.entry_mut(path) {
            entry.name = own.then(|| name.to_string());
        }
        self.save_library();
    }

    /// Every tag in the library, sorted, for suggestions.
    pub fn tags_json(&self) -> String {
        let mut tags: Vec<&String> = self.library.recent.iter().flat_map(|e| &e.tags).collect();
        tags.sort_by_key(|t| t.to_lowercase());
        tags.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        json!(tags).to_string()
    }

    /// Adds every score in `dir` to the library without playing it (LH-BIB-04, J-B1); with
    /// `as_setlist` also a setlist named after the folder, in file name order. Returns how many
    /// were added and, for each file that failed, its name and the reason in the user's language.
    pub fn import_folder(
        &mut self,
        dir: &Path,
        as_setlist: bool,
    ) -> (usize, Vec<(String, String)>) {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .map(|entries| entries.filter_map(Result::ok).map(|e| e.path()).collect())
            .unwrap_or_default();
        files.retain(|p| FileKind::of_file(p).is_some());
        files.sort();
        let (added, failed) = self.add_files(&files);
        if as_setlist && !added.is_empty() {
            let name = dir
                .file_name()
                .map_or_else(|| "Setlist".into(), |n| n.to_string_lossy().into());
            self.library.setlists.retain(|s| s.name != name);
            self.library.setlists.push(Setlist {
                name,
                pieces: added.clone(),
            });
        }
        self.save_library();
        (added.len(), failed)
    }

    /// Whether the library can keep `path`: its files are JSON, which holds text only. A name
    /// that is not UTF-8 (from an old stick or archive) is refused with what to do; before it
    /// opened, the library was never saved again and listing the pieces crashed (review #235).
    pub fn keepable(&self, path: &Path) -> Result<(), String> {
        if path.to_str().is_some() {
            return Ok(());
        }
        let name = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into());
        Err(self.tr("error.file.name", &[("name", name)]))
    }

    /// Where a file the player saves goes: with one of `endings`, else the first is added
    /// ("Gig" → "Gig.kontra"; Qt's dialog adds none where a folder name has a dot). An error
    /// when a file has the completed name: the dialog never asked about that one. A name from
    /// the document portal stays as it is (`in_portal`).
    pub(crate) fn save_path(&self, path: &Path, endings: &[&str]) -> Result<PathBuf, String> {
        let ended = path
            .extension()
            .is_some_and(|x| endings.iter().any(|e| x.eq_ignore_ascii_case(e)));
        if ended || in_portal(path) {
            return Ok(path.to_path_buf());
        }
        let mut full = path.as_os_str().to_owned();
        full.push(".");
        full.push(endings.first().copied().unwrap_or_default());
        let full = PathBuf::from(full);
        if full.exists() {
            let name = crate::file_name(&full);
            return Err(self.tr("error.file.exists", &[("name", name)]));
        }
        Ok(full)
    }

    /// Adds scores to the library without playing them; returns the added paths and, per
    /// failed file, its name and the reason in the user's language.
    pub(crate) fn add_files(&mut self, files: &[PathBuf]) -> (Vec<PathBuf>, Vec<(String, String)>) {
        let mut added = Vec::new();
        let mut failed = Vec::new();
        for path in files.iter().cloned() {
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into());
            let known = self.known_path(&path);
            let path = known.clone().unwrap_or(path);
            let arrangement = known
                .and_then(|_| import_file(&path).map_err(|e| self.import_error(&e)))
                .and_then(|i| {
                    i.arrangement(i.suggested().unwrap_or(0))
                        .map_err(|e| self.import_error(&e))
                });
            match arrangement {
                Ok(a) => {
                    let title = piece_name(&a.title, &path);
                    self.library.add_known(RecentEntry {
                        path: path.clone(),
                        title,
                        artist: a.artist.clone(),
                        track: 0,
                        last_unix: 0,
                        song_id: ProgressStore::song_id(&a),
                        tempo_bpm: Some(a.tempo.bpm_at(0)),
                        ..Default::default()
                    });
                    // Two copies in one folder are one piece.
                    if !added.contains(&path) {
                        added.push(path);
                    }
                }
                Err(reason) => failed.push((name, reason)),
            }
        }
        (added, failed)
    }

    pub fn setlist_create(&mut self, name: &str) {
        let name = name.trim();
        if !name.is_empty() && self.library.setlist_mut(name).is_none() {
            self.library.setlists.push(Setlist {
                name: name.to_string(),
                pieces: Vec::new(),
            });
            self.save_library();
        }
    }

    pub fn setlist_delete(&mut self, name: &str) {
        self.library.setlists.retain(|s| s.name != name);
        self.save_library();
    }

    /// Adds the loaded piece to the end of `name`.
    pub fn setlist_add_loaded(&mut self, name: &str) {
        let Some(path) = self.loaded_path().map(Path::to_path_buf) else {
            return;
        };
        if let Some(list) = self.library.setlist_mut(name) {
            list.pieces.push(path);
            self.save_library();
        }
    }

    /// Adds a piece of the library to a setlist without opening it (QA 14.10., P2: only the
    /// loaded piece could be added, so every song had to be opened first). A file never opened
    /// gets its entry here (QA round 2, Q2-07). Returns why a file could not be added.
    pub fn setlist_add(&mut self, name: &str, path: &Path) -> Option<String> {
        let path = match self.library.entry(path) {
            Some(entry) => entry.path.clone(),
            None => {
                if !self.unopened_files().any(|file| file == path) {
                    return None;
                }
                let (added, failed) = self.add_files(&[path.to_path_buf()]);
                let Some(path) = added.into_iter().next() else {
                    return failed
                        .first()
                        .map(|(name, reason)| format!("{name}: {reason}"));
                };
                path
            }
        };
        if let Some(list) = self.library.setlist_mut(name) {
            list.pieces.push(path);
            self.save_library();
        }
        None
    }

    pub fn setlist_remove(&mut self, name: &str, index: usize) {
        if let Some(list) = self.library.setlist_mut(name) {
            if index < list.pieces.len() {
                list.pieces.remove(index);
                self.save_library();
            }
        }
    }

    /// Moves the piece at `from` one place up (`-1`) or down (`1`).
    pub fn setlist_move(&mut self, name: &str, from: usize, step: i32) {
        if let Some(list) = self.library.setlist_mut(name) {
            let to = from as i64 + i64::from(step);
            if from < list.pieces.len() && (0..list.pieces.len() as i64).contains(&to) {
                list.pieces.swap(from, to as usize);
                self.save_library();
            }
        }
    }

    /// Opens piece `index` of setlist `name` and remembers the position for `next_in_setlist`.
    pub fn open_from_setlist(&mut self, name: &str, index: usize) -> Result<Opened, String> {
        let path = self
            .library
            .setlists
            .iter()
            .find(|s| s.name == name)
            .and_then(|s| s.pieces.get(index))
            .cloned()
            .ok_or("no such piece")?;
        let opened = self.open(&path)?;
        self.active_setlist = Some((name.to_string(), index));
        Ok(opened)
    }

    /// Title of the next piece in the active setlist, if any.
    pub fn next_title(&self) -> Option<String> {
        let (name, index) = self.active_setlist.as_ref()?;
        let list = self.library.setlists.iter().find(|s| &s.name == name)?;
        let path = list.pieces.get(index + 1)?;
        Some(self.piece_title(path))
    }

    /// Title of the loaded piece as the library shows it.
    pub fn loaded_title(&self) -> String {
        let path = self.loaded_path();
        if let Some(entry) = path.and_then(|p| self.library.entry(p)) {
            return self.library_title(entry);
        }
        path.and_then(|p| self.plan_title(p))
            .or_else(|| self.loaded_printed_title())
            .unwrap_or_default()
    }

    /// A setlist piece's title: as the library shows it; without an entry a
    /// bundled exercise as in the plan, else the file name.
    fn piece_title(&self, path: &Path) -> String {
        if let Some(entry) = self.library.entry(path) {
            return self.library_title(entry);
        }
        self.plan_title(path).unwrap_or_else(|| {
            path.file_stem()
                .map_or_else(String::new, |s| s.to_string_lossy().into())
        })
    }

    /// Opens the next piece of the active setlist.
    pub fn open_next(&mut self) -> Result<Opened, String> {
        let (name, index) = self.active_setlist.clone().ok_or("no setlist")?;
        self.open_from_setlist(&name, index + 1)
    }

    pub fn setlists_json(&self) -> String {
        let lists: Vec<serde_json::Value> = self
            .library
            .setlists
            .iter()
            .map(|l| {
                let pieces: Vec<serde_json::Value> = l
                    .pieces
                    .iter()
                    .map(|p| {
                        let e = self.library.entry(p);
                        json!({
                            "path": p,
                            "title": self.piece_title(p),
                            "artist": e.map_or_else(String::new, |e| e.artist.clone()),
                            "missing": !p.exists(),
                        })
                    })
                    .collect();
                json!({ "name": l.name, "pieces": pieces })
            })
            .collect();
        serde_json::Value::Array(lists).to_string()
    }

    pub(super) fn apply_beat_map(&mut self) -> Result<(), String> {
        self.save_library();
        let track = self.loaded.as_ref().map_or(0, |l| l.track);
        self.reload(track)
    }
}

/// A file the Flatpak's document portal handed over (`/run/user/1000/doc/<id>/<name>`): it
/// grants exactly that name, and a file of another name beside it is silently dropped.
fn in_portal(path: &Path) -> bool {
    let of_user = path
        .strip_prefix("/run/user")
        .is_ok_and(|rest| rest.iter().nth(1).is_some_and(|part| part == "doc"));
    of_user || path.starts_with("/run/flatpak/doc")
}
