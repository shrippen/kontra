//! What a run has counted: read it, or start over after it was saved.

use super::Session;
use crate::improv::OpenRun;
use crate::technique::TechniqueResult;

impl Session {
    /// Technique results so far (LH-BEW-06), in the order they were judged.
    pub fn technique_results(&self) -> &[TechniqueResult] {
        self.techniques.results()
    }

    /// Drops what has been counted so far, so the next summary holds only what follows: the
    /// run up to here is saved already. Clock, loop and judged notes stay as they are.
    pub fn forget_counted(&mut self) {
        self.results.clear();
        self.scored.clear();
        self.struck.clear();
        self.strings.clear();
        self.heard.clear();
        self.ends.forget();
        self.techniques.forget_results();
        self.played_speed = None;
        if self.open.is_some() {
            self.open = Some(OpenRun::new(&self.arrangement));
        }
    }
}
