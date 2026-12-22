//! What the "new piece" dialog was last used with (LH-BIB-14): the settings keep it, the
//! dialog opens with it.

use crate::{exercise, Core};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;

/// Semitones of an octave; a key is one of them, 0 = C.
const KEYS: u8 = 12;
/// E, the bass's lowest string.
const KEY_DEFAULT: u8 = 4;

/// The choices as their keys, e.g. "funk", "hard", 9, "long".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PieceChoice {
    style: String,
    level: String,
    key: u8,
    length: String,
}

impl Default for PieceChoice {
    fn default() -> Self {
        PieceChoice {
            style: exercise::Style::Pop.key().into(),
            level: exercise::Level::default().key().into(),
            key: KEY_DEFAULT,
            length: exercise::Length::default().key().into(),
        }
    }
}

impl PieceChoice {
    /// The choice with every unknown value of a stored file replaced by its default.
    fn checked(&self) -> Self {
        let mut checked = self.clone();
        let default = Self::default();
        if exercise::Style::from_key(&checked.style).is_none() {
            checked.style = default.style;
        }
        if exercise::Level::from_key(&checked.level).is_none() {
            checked.level = default.level;
        }
        if checked.key >= KEYS {
            checked.key = default.key;
        }
        if exercise::Length::from_key(&checked.length).is_none() {
            checked.length = default.length;
        }
        checked
    }
}

impl Core {
    /// `choices_json` plus `piece`, the "new piece" dialog's last choice.
    pub fn choices_with_piece(&self) -> String {
        let mut all = json!(null);
        if let Ok(choices) = serde_json::from_str(&Core::choices_json()) {
            all = choices;
        }
        all["piece"] = json!(self.settings.piece.checked());
        all.to_string()
    }

    /// `generate_exercise` for the "new piece" dialog: a piece made keeps its choices for the
    /// next time.
    pub fn generate_chosen_piece(
        &mut self,
        spec: &exercise::ExerciseSpec,
    ) -> Result<PathBuf, String> {
        let path = self.generate_exercise(spec)?;
        if let exercise::ExerciseKind::Song(style, level) = spec.kind {
            self.settings.piece = PieceChoice {
                style: style.key().into(),
                level: level.key().into(),
                key: spec.key,
                length: spec.length.key().into(),
            };
            self.save_settings();
        }
        Ok(path)
    }
}
