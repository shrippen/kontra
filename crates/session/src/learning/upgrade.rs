//! Answers from before questions had ids (issue #433) were kept by position, "unit/page/block".
//! They move to "unit/id", read off the lesson as this version has it, once that lesson is
//! loaded; until then (a course removed or not reading) they wait as they are.
//!
//! Both this and `finish_open` read lessons of every instrument: one state holds them all.

use super::{LearnState, Learning, QuestionRef, Recall};
use kontra_content::lesson::{self, Block, Doc, Lang};
use kontra_model::InstrumentKind;

const KINDS: [InstrumentKind; 4] = [
    InstrumentKind::Fretted,
    InstrumentKind::Fretless,
    InstrumentKind::Double,
    InstrumentKind::Keys,
];

impl LearnState {
    /// Rekeys the answers kept by position in `learning`'s lessons to their question's id.
    /// `None`: nothing changed. Else the lessons (unit ids) of the answers with no question at
    /// their place, one per answer: those are dropped, a guess could give them to another one.
    pub fn upgrade(&mut self, learning: &Learning) -> Option<Vec<String>> {
        let loaded = |unit: &str| unit.split('@').next().and_then(|id| learning.unit(id));
        let old: Vec<(String, String, usize, usize)> = self
            .questions
            .keys()
            .filter_map(|key| by_position(key))
            .filter(|(_, unit, _, _)| loaded(unit).is_some())
            .collect();
        if old.is_empty() {
            return None;
        }

        // Variants move positions: the player's instrument first, then the others (another
        // one's answers; fretted and fretless also share their keys).
        let profiles = profiles(learning);
        let mut lost = Vec::new();
        for (key, unit, page, block) in old {
            let Some(recall) = self.questions.remove(&key) else {
                continue;
            };
            match question_at(&profiles, &unit, page, block) {
                // A backup may have brought an answer under the id already.
                Some(found) => self.keep_later(found.key(), recall),
                None => lost.push(unit.split('@').next().unwrap_or_default().to_string()),
            }
        }
        Some(lost)
    }

    /// Applies `finish` to every unit of a loaded lesson not done yet, dated by the latest
    /// answer to its questions: pages carry no time, and that answer is the latest one known.
    /// Without a question, `now_unix`.
    pub fn finish_open(&mut self, learning: &Learning, now_unix: u64) {
        let profiles = profiles(learning);
        let open: Vec<String> = self
            .units
            .iter()
            .filter(|(_, unit)| unit.done_unix.is_none())
            .map(|(key, _)| key.clone())
            .collect();
        for key in open {
            let Some(doc) = doc_of(&profiles, &key) else {
                continue;
            };
            let answered = QuestionRef::all(&key, &doc)
                .iter()
                .filter_map(|q| self.questions.get(&q.key()))
                .map(Recall::answered_unix)
                .max();
            self.finish(&key, &doc, answered.unwrap_or(now_unix));
        }
    }
}

/// `learning` as it is, then as each instrument sees it.
fn profiles(learning: &Learning) -> Vec<Learning> {
    let others = KINDS.map(|kind| Learning {
        scopes: lesson::scopes(kind),
        ..learning.clone()
    });
    std::iter::once(learning.clone()).chain(others).collect()
}

/// The lesson with state key `key`, seen through the first of `profiles` that keys it so.
fn doc_of(profiles: &[Learning], key: &str) -> Option<Doc> {
    let id = key.split('@').next()?;
    profiles.iter().find_map(|learning| {
        let unit = learning
            .unit(id)
            .filter(|u| learning.fits(&u.scope) && learning.state_key(u) == key)?;
        // Every language has the same blocks.
        learning.doc(&unit.texts, Lang::En)
    })
}

/// (key, unit key, page, block) of a key by position; `None` for a key by id.
fn by_position(key: &str) -> Option<(String, String, usize, usize)> {
    let mut parts = key.rsplitn(3, '/');
    let block = parts.next()?.parse().ok()?;
    let page = parts.next()?.parse().ok()?;
    Some((key.to_string(), parts.next()?.to_string(), page, block))
}

/// The question at (`page`, `block`) of the unit with state key `key`, seen through the first of
/// `profiles` that has one there.
fn question_at(profiles: &[Learning], key: &str, page: usize, block: usize) -> Option<QuestionRef> {
    // Not only the first profile with the unit: fretted and fretless key it alike.
    profiles.iter().find_map(|learning| {
        let doc = doc_of(std::slice::from_ref(learning), key)?;
        match doc.pages.get(page)?.blocks.get(block)? {
            Block::Question(q) => Some(QuestionRef::new(key, &q.id)),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use kontra_content::lesson::Lessons;
    use kontra_model::Instrument;

    const DE: &str = "# T\nid: t\nfor: strings\n\n## P\n::: variant for=fretless\nOhne.\n:::\n::: question id=press\nQ?\n- [x] a\n- [ ] b\n:::\n";

    #[test]
    fn answers_by_position_move_to_their_id() {
        let lessons = Lessons::parse(&[("units/t/de.md", DE)]).unwrap();
        let learning = Learning::new(lessons, &Instrument::default_bass());
        let old = r#"{"questions": {
            "t@e-bass/0/0": {"box": 2, "due_unix": 7},
            "t@e-bass/4/0": {"box": 1, "due_unix": 7},
            "gone/0/0": {"box": 1, "due_unix": 7}}}"#;
        let mut state: LearnState = serde_json::from_str(old).unwrap();

        assert_eq!(state.upgrade(&learning), Some(vec!["t".into()]));
        assert!(
            state.questions.contains_key("gone/0/0"),
            "not loaded: waits"
        );
        let found = QuestionRef::new("t@e-bass", "press");
        assert_eq!(state.due(7), std::slice::from_ref(&found));
        assert_eq!(state.upgrade(&learning), None, "once");

        // Read on the fretless bass, where the variant's text comes first.
        let text = old.replace("/0/0\": {\"box\": 2", "/0/1\": {\"box\": 2");
        let mut state: LearnState = serde_json::from_str(&text).unwrap();
        state.upgrade(&learning);
        assert!(state.settled(&found));
    }
}
