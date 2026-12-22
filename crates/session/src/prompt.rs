//! What ear training plays.

use kontra_model::Pitch;

/// One tone of an ear-training prompt: pitch, start after the prompt begins, length and
/// loudness (0..=1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PromptTone {
    pub pitch: Pitch,
    pub at_s: f64,
    pub duration_s: f64,
    pub velocity: f32,
}
