//! The same file under two paths is one piece (QA 27.10., M24): one entry, one progress. The
//! user's files are never touched; only the library's entries join.
//!
//! ```text
//!  opened, imported ──► known under another path? ──► that entry
//!  page opens ──► thread: equal files among entries and linked folders ──► tick ──► entries join
//! ```

use crate::store::{Library, RecentEntry};
use crate::Core;
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// Bytes compared at a time.
const BLOCK: usize = 64 * 1024;

/// Paths of one and the same content, in the order they were given.
type Twins = Vec<PathBuf>;

#[derive(Debug, Default)]
pub(crate) struct Job {
    running: Option<Receiver<Vec<Twins>>>,
    /// Asked during a compare: it compares once more after that.
    again: bool,
    /// Files of linked folders whose content the library lists already: shown only in their
    /// folder.
    copies: HashSet<PathBuf>,
}

impl Core {
    /// The path the library knows this file by: `path` itself, or that of an entry with the
    /// same content, a bundled exercise before others. An exercise is always itself: its goal
    /// and its tick hang on its path. An error for a name it cannot keep (`keepable`).
    pub(crate) fn known_path(&self, path: &Path) -> Result<PathBuf, String> {
        self.keepable(path)?;
        if self.library.entry(path).is_some() || self.is_bundled(path) {
            return Ok(path.to_path_buf());
        }
        let twin = self
            .library
            .recent
            .iter()
            .filter(|e| same_content(&e.path, path))
            .min_by_key(|e| !self.is_bundled(&e.path));
        Ok(twin.map_or_else(|| path.to_path_buf(), |e| e.path.clone()))
    }

    /// A copy of a file the library lists elsewhere; never an entry itself.
    pub(crate) fn is_copy(&self, path: &Path) -> bool {
        self.folders.twins.copies.contains(path) && self.library.entry(path).is_none()
    }

    /// Looks in the background for equal files among the entries and the linked folders.
    pub(crate) fn find_twins(&mut self) {
        if self.folders.twins.running.is_some() {
            self.folders.twins.again = true;
            return;
        }
        let entries = self.library.recent.iter().map(|e| e.path.clone());
        let files = self.walked_files().into_iter().cloned();
        let mut seen = HashSet::new();
        let paths: Vec<PathBuf> = entries
            .chain(files)
            .chain(self.bundled_files())
            .filter(|p| seen.insert(p.clone()))
            .collect();

        let (tell, result) = channel();
        std::thread::spawn(move || {
            // The core may be gone; nobody waits then.
            let _ = tell.send(twins(paths));
        });
        self.folders.twins.running = Some(result);
    }

    /// True while files are compared.
    #[cfg(test)]
    pub(crate) fn twins_busy(&self) -> bool {
        self.folders.twins.running.is_some()
    }

    /// Joins the entries of equal files once they are found; true when the page changed.
    pub(crate) fn take_twins(&mut self) -> bool {
        let Some(job) = self.folders.twins.running.as_ref() else {
            return false;
        };
        let found = match job.try_recv() {
            Ok(found) => found,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Vec::new(),
        };
        self.folders.twins.running = None;
        if std::mem::take(&mut self.folders.twins.again) {
            self.find_twins();
        }

        let mut joined = false;
        let mut copies = HashSet::new();
        for twins in found {
            joined |= self.join_entries(&twins);
            copies.extend(self.surplus(twins));
        }
        if joined {
            self.save_library();
        }
        let changed = joined || copies != self.folders.twins.copies;
        self.folders.twins.copies = copies;
        changed
    }

    /// The files among `twins` that would list a piece a second time: all without an entry
    /// when an entry or a bundled exercise has it, else all but the first.
    fn surplus(&self, mut twins: Twins) -> Vec<PathBuf> {
        let lists = |p: &PathBuf| self.is_bundled(p) || self.library.entry(p).is_some();
        let listed = twins.iter().any(lists);
        twins.retain(|p| !lists(p));
        twins.into_iter().skip(usize::from(!listed)).collect()
    }

    /// One entry for the entries among `twins`. Kept: a bundled exercise (its title and goal
    /// come from its path), else the last played. Two stay two where `same_piece` says so, and
    /// while one of them is loaded: its notes and recording must not change under the player.
    fn join_entries(&mut self, twins: &Twins) -> bool {
        let mut entries: Vec<RecentEntry> = twins
            .iter()
            .filter_map(|p| self.library.entry(p).cloned())
            .collect();
        let loaded = |e: &RecentEntry| self.loaded_path() == Some(e.path.as_path());
        if entries.iter().any(loaded) {
            return false;
        }
        entries.sort_by_key(|e| (!self.is_bundled(&e.path), !was_opened(e)));
        let mut joined = false;
        let mut kept: Vec<RecentEntry> = Vec::new();
        for entry in entries {
            // An exercise cannot be renamed: a copy with the player's name stays beside it.
            let one = |k: &&mut RecentEntry| {
                let name_lost = entry.name.is_some() && self.is_bundled(&k.path);
                !name_lost && self.library.same_piece(k, &entry)
            };
            let Some(keep) = kept.iter_mut().find(one) else {
                kept.push(entry);
                continue;
            };
            if !self.join_progress(keep, &entry) {
                continue;
            }
            self.library.join(keep, &entry);
            joined = true;
        }
        joined
    }

    /// The runs of `gone` go to `keep`; false when they could not be moved (disk full).
    fn join_progress(&self, keep: &mut RecentEntry, gone: &RecentEntry) -> bool {
        if gone.song_id.is_empty() || gone.song_id == keep.song_id {
            return true;
        }
        if keep.song_id.is_empty() {
            keep.song_id.clone_from(&gone.song_id);
            return true;
        }
        let shared = self
            .library
            .recent
            .iter()
            .any(|e| e.path != gone.path && e.song_id == gone.song_id);
        shared
            || self
                .progress_store()
                .adopt(&gone.song_id, &keep.song_id)
                .is_ok()
    }
}

impl Library {
    /// Whether two entries of equal files are one piece. Not when they play different tracks
    /// (an entry never opened has none yet: an import writes 0), and not when each has a
    /// recording of its own, or beats set by hand: one entry holds one of them.
    fn same_piece(&self, keep: &RecentEntry, gone: &RecentEntry) -> bool {
        let one_track = keep.track == gone.track || !was_opened(keep) || !was_opened(gone);
        let one_recording = match (&keep.backing, &gone.backing) {
            (Some(a), Some(b)) => a == b && !self.beat_maps.contains_key(&gone.path),
            _ => true,
        };
        one_track && one_recording
    }

    /// `gone` becomes part of `keep`: what `keep` has not set comes from `gone`, and setlists
    /// name `keep`.
    fn join(&mut self, keep: &mut RecentEntry, gone: &RecentEntry) {
        if !was_opened(keep) {
            keep.track = gone.track;
        }
        if keep.name.is_none() {
            keep.name.clone_from(&gone.name);
        }
        keep.last_unix = keep.last_unix.max(gone.last_unix);
        keep.view = keep.view.or(gone.view);
        keep.target_speed = keep.target_speed.or(gone.target_speed);
        keep.last_loop = keep.last_loop.or(gone.last_loop);
        keep.tempo_bpm = keep.tempo_bpm.or(gone.tempo_bpm);
        if keep.transpose_semitones == 0 {
            keep.transpose_semitones = gone.transpose_semitones;
        }
        add_new(&mut keep.tags, &gone.tags, |a, b| a.eq_ignore_ascii_case(b));
        add_new(&mut keep.loops, &gone.loops, |a, b| a == b);
        add_new(&mut keep.densities, &gone.densities, |a, b| {
            a.section == b.section
        });
        add_new(&mut keep.sections, &gone.sections, |a, b| {
            (a.start_s, a.end_s) == (b.start_s, b.end_s)
        });

        // A recording comes with its place in the piece and its beats.
        let map = self.beat_maps.remove(&gone.path);
        if keep.backing.is_none() && gone.backing.is_some() {
            keep.backing.clone_from(&gone.backing);
            keep.backing_offset_s = gone.backing_offset_s;
            keep.backing_without_bass = gone.backing_without_bass;
            if let Some(map) = map {
                self.beat_maps.insert(keep.path.clone(), map);
            }
        }

        let pieces = self.setlists.iter_mut().flat_map(|s| s.pieces.iter_mut());
        for piece in pieces.filter(|p| **p == gone.path) {
            piece.clone_from(&keep.path);
        }
        // The joined one stands where the more recent of the two stood.
        let at = self
            .recent
            .iter()
            .position(|e| e.path == keep.path || e.path == gone.path);
        self.recent
            .retain(|e| e.path != keep.path && e.path != gone.path);
        self.recent.insert(at.unwrap_or(0), keep.clone());
    }
}

fn was_opened(entry: &RecentEntry) -> bool {
    entry.last_unix > 0
}

/// Adds what `from` has and `into` lacks.
fn add_new<T: Clone>(into: &mut Vec<T>, from: &[T], same: impl Fn(&T, &T) -> bool) {
    for item in from {
        if !into.iter().any(|known| same(known, item)) {
            into.push(item.clone());
        }
    }
}

/// Groups `paths` by content. Only files of the same kind and size are read.
fn twins(paths: Vec<PathBuf>) -> Vec<Twins> {
    let mut alike: BTreeMap<(u64, OsString), Vec<Twins>> = BTreeMap::new();
    for path in paths {
        let Some(size) = size_of(&path) else {
            continue;
        };
        let groups = alike.entry((size, kind_of(&path))).or_default();
        match groups.iter_mut().find(|g| same_bytes(&g[0], &path)) {
            Some(group) => group.push(path),
            None => groups.push(vec![path]),
        }
    }
    alike
        .into_values()
        .flatten()
        .filter(|group| group.len() > 1)
        .collect()
}

/// Two files of the same kind with the same bytes; false when one is gone.
fn same_content(a: &Path, b: &Path) -> bool {
    let size = size_of(a);
    size.is_some() && size == size_of(b) && kind_of(a) == kind_of(b) && same_bytes(a, b)
}

/// The size of a file with content; empty files say nothing about being the same piece.
fn size_of(path: &Path) -> Option<u64> {
    let data = std::fs::metadata(path).ok()?;
    Some(data.len()).filter(|size| data.is_file() && *size > 0)
}

fn kind_of(path: &Path) -> OsString {
    path.extension().unwrap_or_default().to_ascii_lowercase()
}

/// A file that cannot be read equals none.
fn same_bytes(a: &Path, b: &Path) -> bool {
    let compare = || -> std::io::Result<bool> {
        let (mut a, mut b) = (std::fs::File::open(a)?, std::fs::File::open(b)?);
        let (mut left, mut right) = (Vec::new(), Vec::new());
        loop {
            left.clear();
            right.clear();
            a.by_ref().take(BLOCK as u64).read_to_end(&mut left)?;
            b.by_ref().take(BLOCK as u64).read_to_end(&mut right)?;
            if left != right || left.is_empty() {
                return Ok(left == right);
            }
        }
    };
    compare().unwrap_or(false)
}
