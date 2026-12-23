//! Which plugins run now, noted on disk: a plugin can take the program down long after its
//! load, which is all the crash marker of the load covers (LH-EIN-20). The plugin thread keeps
//! the list; the audio thread has no part in it.
//!
//! ```text
//!  plugin thread  open ─► add ────┐
//!                                 ├─► plugin-running.<n>.marker   "path\nid\n" per instance,
//!                 close ─► remove ┘   locked by its process;      removed with the last one
//!
//!  next start     take_running: a list nobody locks belonged to a run that did not end
//! ```
//!
//! One list per process: the lock goes with the process however it ends, so the list of a
//! second Kontra that still runs is left alone.
//!
//! An end that does not wait for a plugin to close takes the lists with it (`end`).

use std::collections::{BTreeSet, HashMap};
use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const PREFIX: &str = "plugin-running.";
const SUFFIX: &str = ".marker";
/// Lists tried for one of this process: more Kontras than this do not run at once.
const LISTS: u32 = 16;

/// The open instances of the plugin thread, as far as they are noted. Shared with the thread
/// that ends the program; locked only while a list is changed, never while plugin code runs.
#[derive(Debug, Default, Clone)]
pub(super) struct Running(Arc<Mutex<Lists>>);

impl Running {
    /// Notes instance `instance` in the folder of `marker`.
    pub(super) fn add(&self, instance: u64, marker: &Path, path: &Path, id: &str) {
        let Some(dir) = marker.parent() else {
            return;
        };
        let mut lists = self.lock();
        if lists.ended {
            return;
        }
        let entry = format!("{}\n{id}\n", path.display());
        lists.entries.insert(instance, (dir.to_path_buf(), entry));
        // A list that cannot be written only loses the notice after a crash.
        let _ = lists.write(dir);
    }

    /// Takes instance `instance` off its list.
    pub(super) fn remove(&self, instance: u64) {
        let mut lists = self.lock();
        if let Some((dir, _)) = lists.entries.remove(&instance) {
            let _ = lists.write(&dir);
        }
    }

    /// The program ends now, whatever is still open: that is no crash. Removes the lists of
    /// this process; none is written any more.
    pub(super) fn end(&self) {
        let mut lists = self.lock();
        lists.ended = true;
        lists.entries.clear();
        for (_, (path, _locked)) in lists.open.drain() {
            let _ = fs::remove_file(path);
        }
    }

    /// Every change leaves the lists usable, so a poisoned lock is used as it is.
    fn lock(&self) -> MutexGuard<'_, Lists> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Debug, Default)]
struct Lists {
    /// By instance: the folder of its list, and its entry there.
    entries: HashMap<u64, (PathBuf, String)>,
    /// The locked list of each folder.
    open: HashMap<PathBuf, (PathBuf, File)>,
    ended: bool,
}

impl Lists {
    fn write(&mut self, dir: &Path) -> io::Result<()> {
        let entries = self.entries.values();
        let text: String = entries
            .filter(|(of, _)| of == dir)
            .map(|(_, entry)| entry.as_str())
            .collect();
        if text.is_empty() {
            return match self.open.remove(dir) {
                Some((path, _locked)) => fs::remove_file(path),
                None => Ok(()),
            };
        }

        if !self.open.contains_key(dir) {
            let Some(list) = claim(dir) else {
                return Ok(());
            };
            self.open.insert(dir.to_path_buf(), list);
        }
        let Some((_, file)) = self.open.get_mut(dir) else {
            return Ok(());
        };
        // Written over, then cut: the file never reads empty while plugins run.
        file.rewind()?;
        file.write_all(text.as_bytes())?;
        file.set_len(text.len() as u64)
    }
}

/// A list in `dir` for this process, locked. One with entries that nobody locks is left for
/// `take_running`: another Kontra died and nobody has read it yet.
fn claim(dir: &Path) -> Option<(PathBuf, File)> {
    (0..LISTS).find_map(|n| {
        let path = dir.join(format!("{PREFIX}{n}{SUFFIX}"));
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .ok()?;
        file.try_lock().ok()?;
        let free = file.metadata().ok()?.len() == 0;
        free.then_some((path, file))
    })
}

/// The plugins (file, id) that ran in a program that did not end, noted next to `marker`; the
/// lists are removed. Those of a program that still runs stay.
pub fn take_running(marker: &Path) -> Vec<(PathBuf, String)> {
    let Some(Ok(files)) = marker.parent().map(fs::read_dir) else {
        return Vec::new();
    };
    let mut ran = BTreeSet::new();
    for path in files.flatten().map(|f| f.path()) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if !name.starts_with(PREFIX) || !name.ends_with(SUFFIX) {
            continue;
        }
        let Some(text) = dead_list(&path) else {
            continue;
        };
        let mut lines = text.lines();
        while let (Some(file), Some(id)) = (lines.next(), lines.next()) {
            ran.insert((PathBuf::from(file), id.to_string()));
        }
    }
    ran.into_iter().collect()
}

/// The entries of the list at `path` if no process holds it; the file is removed. An empty one
/// stays: a Kontra may be about to lock it.
fn dead_list(path: &Path) -> Option<String> {
    let mut file = File::options().read(true).write(true).open(path).ok()?;
    file.try_lock().ok()?;
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    if text.is_empty() {
        return None;
    }
    let _ = fs::remove_file(path);
    Some(text)
}
