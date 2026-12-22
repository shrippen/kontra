//! Titles of generated pieces as the window shows them. The file keeps its ASCII key ("in Bb",
//! progress is keyed by the title); an uppercase heading made that "IN BB".

use super::{EXERCISES_DIR, PIECES_DIR};
use crate::Core;
use std::path::Path;

impl Core {
    /// `title` of the file at `path`; a generated one's key in the chosen spelling:
    /// "Dur-Tonleiter in Bb (60 BPM)" → "… in B♭ (…)", German "… in B (…)". Others unchanged.
    pub(crate) fn printed_title(&self, path: &Path, title: &str) -> String {
        let generated = [EXERCISES_DIR, PIECES_DIR]
            .iter()
            .any(|dir| path.starts_with(self.data_dir.join(dir)));
        if !generated {
            return title.to_string();
        }
        // The key stands last before the tempo: "… in Bbm (100 BPM)".
        let Some((head, tail)) = title.rsplit_once(" in ") else {
            return title.to_string();
        };
        let Some((key, rest)) = tail.split_once(" (") else {
            return title.to_string();
        };
        if !is_key(key) {
            return title.to_string();
        }
        format!("{head} in {} ({rest}", self.note_label(key))
    }

    /// `printed_title` of the loaded piece.
    pub(crate) fn loaded_printed_title(&self) -> Option<String> {
        let path = self.loaded_path()?;
        let arrangement = self.arrangement()?;
        Some(self.printed_title(path, &arrangement.title))
    }
}

/// "C", "F#", "Bbm": a note letter, at most one sign, "m" for minor.
fn is_key(key: &str) -> bool {
    let mut chars = key.chars();
    let letter = chars.next().is_some_and(|c| ('A'..='G').contains(&c));
    letter && matches!(chars.as_str(), "" | "b" | "#" | "m" | "bm" | "#m")
}
