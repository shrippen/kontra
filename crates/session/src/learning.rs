//! Lernen (LH-LRN-07 to -13, `planung/LERNEN.md`): the course for the instrument profile, lessons
//! and glossary resolved for it, tones placed on it, and what the learner has done.
//!
//! ```text
//! Lessons (content) ──Learning::new(instrument)──▶ course(), doc(unit, lang): variants resolved
//!                                                  place(tones): pitches in the instrument's range
//! LearnStore ──load/save──▶ LearnState { units: id → pages seen, done }
//! ```

use crate::progress::ProgressError;
use kontra_content::lesson::{
    Block, Course, CoursePack, Doc, Lang, Lessons, Page, Term, Tones, Unit,
};
use kontra_model::{Instrument, Pitch};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub use kontra_content::lesson;

mod upgrade;

const ANY: &str = "any";
const STATE_FILE: &str = "learning.json";
const OCTAVE: u8 = 12;

/// Lessons seen through one instrument profile.
#[derive(Debug, Clone)]
pub struct Learning {
    lessons: Lessons,
    scopes: &'static [&'static str],
    /// The course the player chose; empty or not for this profile: the first that is.
    chosen: String,
    /// The package each term comes from, by position in `lessons.terms`; "" for bundled ones.
    term_sources: Vec<String>,
}

impl Learning {
    pub fn new(lessons: Lessons, instrument: &Instrument) -> Learning {
        Learning {
            term_sources: vec![String::new(); lessons.terms.len()],
            lessons,
            scopes: lesson::scopes(instrument.kind),
            chosen: String::new(),
        }
    }

    /// The lessons Kontra brings, seen through `instrument`; `None` only if the embedded files
    /// are broken (a test guards that).
    pub fn bundled(instrument: &Instrument) -> Option<Learning> {
        Some(Learning::new(Lessons::bundled().ok()?, instrument))
    }

    /// The bundled lessons and those of added courses in one pool (LH-LRN-14): courses after
    /// the bundled one, units and terms side by side (added ones carry their prefix). `chosen`
    /// is the course to learn.
    pub fn with_courses(
        instrument: &Instrument,
        packs: &[CoursePack],
        chosen: &str,
    ) -> Option<Learning> {
        let mut lessons = Lessons::bundled().ok()?;
        let mut sources = vec![String::new(); lessons.terms.len()];
        for pack in packs {
            lessons.courses.extend(pack.lessons.courses.iter().cloned());
            lessons.units.extend(pack.lessons.units.iter().cloned());
            lessons.terms.extend(pack.lessons.terms.iter().cloned());
            sources.extend(pack.lessons.terms.iter().map(|_| pack.manifest.id.clone()));
        }
        let mut learning = Learning::new(lessons, instrument);
        learning.chosen = chosen.to_string();
        learning.term_sources = sources;
        Some(learning)
    }

    /// Whether something scoped `scope` is meant for this profile.
    pub fn fits(&self, scope: &str) -> bool {
        self.scopes.contains(&scope)
    }

    /// The chosen course if it is for this profile, else the first that is.
    pub fn course(&self) -> Option<&Course> {
        self.courses()
            .find(|c| c.id == self.chosen)
            .or_else(|| self.courses().next())
    }

    /// Every course for this profile, the bundled one first.
    pub fn courses(&self) -> impl Iterator<Item = &Course> {
        self.lessons.courses.iter().filter(|c| self.fits(&c.scope))
    }

    pub fn unit(&self, id: &str) -> Option<&Unit> {
        self.lessons.unit(id)
    }

    pub fn terms(&self) -> &[Term] {
        &self.lessons.terms
    }

    pub fn term(&self, id: &str) -> Option<&Term> {
        self.lessons.term(id)
    }

    /// Every text of term `id` for this profile with the package it comes from ("" bundled),
    /// bundled first: several courses may explain the same term (LH-LRN-14). A text for another
    /// instrument is left out ("oktave" for keys on a bass); one for `any` stays.
    pub fn term_texts(&self, id: &str) -> Vec<(&Term, &str)> {
        self.lessons
            .terms
            .iter()
            .zip(&self.term_sources)
            .filter(|(t, _)| t.id == id && self.fits(&t.scope))
            .map(|(t, source)| (t, source.as_str()))
            .collect()
    }

    /// A unit's or term's text in `lang` (or the first one there is), with only the variants for
    /// this profile left, their blocks in place of the variant.
    pub fn doc(&self, texts: &BTreeMap<Lang, Doc>, lang: Lang) -> Option<Doc> {
        let doc = texts.get(&lang).or_else(|| texts.values().next())?;
        let pages = doc
            .pages
            .iter()
            .map(|p| Page {
                title: p.title.clone(),
                blocks: self.resolve(&p.blocks),
            })
            .collect();
        Some(Doc {
            title: doc.title.clone(),
            pages,
        })
    }

    fn resolve(&self, blocks: &[Block]) -> Vec<Block> {
        let mut out = Vec::new();
        for block in blocks {
            match block {
                Block::Variant { scope, blocks } if self.fits(scope) => {
                    out.extend(self.resolve(blocks));
                }
                Block::Variant { .. } => {}
                other => out.push(other.clone()),
            }
        }
        out
    }

    /// Key of a unit's state: knowledge for every instrument (`any`) is shared across courses;
    /// what the hands learn counts per instrument (`id@e-bass`).
    pub fn state_key(&self, unit: &Unit) -> String {
        match (unit.scope.as_str(), self.scopes.first()) {
            (ANY, _) | (_, None) => unit.id.clone(),
            (_, Some(instrument)) => format!("{}@{instrument}", unit.id),
        }
    }
}

/// Pitches of `tones` on `instrument`: the root lowest in its range, the steps above it. Steps
/// outside the range are left out.
pub fn place(tones: &Tones, instrument: &Instrument) -> Vec<Pitch> {
    placed(tones, instrument)
        .into_iter()
        .map(|(_, pitch)| pitch)
        .collect()
}

/// Where to show `tones` on a string instrument: (step index, string, fret) per tone, on
/// `tones.string` if given, else the lowest fret. The index keeps each tone with its label; tones
/// that do not fit are left out; keyboards get none.
pub fn positions(tones: &Tones, instrument: &Instrument) -> Vec<(usize, u8, u8)> {
    let open = |string: u8| instrument.pitch_at(string, 0).map(|p| p.0 % OCTAVE);
    placed(tones, instrument)
        .into_iter()
        .filter_map(|(step, pitch)| {
            let all = instrument.positions(pitch);
            let at = match tones.string {
                Some(wanted) => all.into_iter().find(|&(s, _)| open(s) == Some(wanted)),
                None => all.into_iter().min_by_key(|&(_, fret)| fret),
            };
            at.map(|(string, fret)| (step, string, fret))
        })
        .collect()
}

/// Each step's index and pitch, if it lies in the instrument's range; the index finds the
/// step's label, length and accent.
pub fn placed(tones: &Tones, instrument: &Instrument) -> Vec<(usize, Pitch)> {
    let Some((low, high)) = instrument.range() else {
        return Vec::new();
    };
    let up = (tones.root + OCTAVE - low.0 % OCTAVE) % OCTAVE;
    let root = i32::from(low.0) + i32::from(up);
    let range = i32::from(low.0)..=i32::from(high.0);
    tones
        .steps
        .iter()
        .enumerate()
        .filter(|(_, s)| range.contains(&(root + **s)))
        .filter_map(|(i, s)| u8::try_from(root + s).ok().map(|p| (i, Pitch(p))))
        .collect()
}

/// What the learner has done in one unit.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct UnitState {
    /// Pages seen, by index.
    #[serde(default)]
    pub pages: BTreeSet<usize>,
    /// When the last page was reached (seconds since the Unix epoch).
    #[serde(default)]
    pub done_unix: Option<u64>,
}

/// The learner's state over all units, keyed by `Learning::state_key`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LearnState {
    #[serde(default)]
    pub units: BTreeMap<String, UnitState>,
    /// Questions answered, keyed by `QuestionRef::key` (LH-LRN-10).
    #[serde(default)]
    questions: BTreeMap<String, Recall>,
}

/// A question in a lesson: unit (its state key) and the question's id, so pages added around it
/// leave its answer alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRef {
    pub unit: String,
    pub id: String,
}

impl QuestionRef {
    /// Every question of `doc`, the text of the unit with state key `unit`.
    pub fn all(unit: &str, doc: &Doc) -> Vec<QuestionRef> {
        let blocks = doc.pages.iter().flat_map(|page| &page.blocks);
        blocks
            .filter_map(|block| match block {
                Block::Question(q) => Some(QuestionRef::new(unit, &q.id)),
                _ => None,
            })
            .collect()
    }

    pub fn new(unit: &str, id: &str) -> QuestionRef {
        QuestionRef {
            unit: unit.to_string(),
            id: id.to_string(),
        }
    }

    /// Where the question is in `doc`: (page, block on that page).
    pub fn at(&self, doc: &Doc) -> Option<(usize, usize)> {
        let asks = |block: &Block| matches!(block, Block::Question(q) if q.id == self.id);
        let pages = doc.pages.iter().enumerate();
        pages
            .filter_map(|(p, page)| Some((p, page.blocks.iter().position(asks)?)))
            .next()
    }

    /// "septime/half-steps"; neither unit keys nor ids hold a "/".
    fn key(&self) -> String {
        format!("{}/{}", self.unit, self.id)
    }

    fn from_key(key: &str) -> Option<QuestionRef> {
        // A key by position ("unit/3/0", its lesson not loaded yet) is no question.
        let (unit, id) = key.split_once('/')?;
        (!id.contains('/')).then(|| QuestionRef::new(unit, id))
    }
}

/// How an answer went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Right,
    Wrong,
}

/// Days until a question comes back, by box: each right answer moves it one box on, a wrong
/// one back to the start (Leitner). Box 0 is "wrong last time".
///
/// ```text
/// box     0   1   2   3    4
/// days    1   3   7   21   60
/// ```
const RECALL_DAYS: [u64; 5] = [1, 3, 7, 21, 60];
const SECONDS_PER_DAY: u64 = 86_400;

/// When a question comes back.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
struct Recall {
    #[serde(rename = "box")]
    level: usize,
    due_unix: u64,
    /// When the last answer was given, if it was right ("Kann ich schon" asks for that).
    #[serde(default)]
    right_unix: Option<u64>,
}

impl Recall {
    /// When the last answer was given: a right one is noted, a wrong one set `due_unix` its
    /// box's days ahead.
    fn answered_unix(&self) -> u64 {
        let days = RECALL_DAYS[self.level.min(RECALL_DAYS.len() - 1)];
        let asked = self.due_unix.saturating_sub(days * SECONDS_PER_DAY);
        self.right_unix.unwrap_or(asked)
    }
}

impl LearnState {
    /// Joins the state from another computer (data import, LH-FOR-03): pages add up, a unit
    /// done on either is done, and of two answers to a question the later one counts. Not the
    /// higher box: that would undo a later wrong answer; at worst a question comes back early.
    pub fn merge(&mut self, from: LearnState) {
        for (key, other) in from.units {
            let unit = self.units.entry(key).or_default();
            unit.pages.extend(other.pages);
            unit.done_unix = unit.done_unix.into_iter().chain(other.done_unix).min();
        }
        for (key, recall) in from.questions {
            self.keep_later(key, recall);
        }
    }

    /// Stores `recall` under `key` unless the answer there is as late or later.
    fn keep_later(&mut self, key: String, recall: Recall) {
        let later = |old: &Recall| old.answered_unix() >= recall.answered_unix();
        if !self.questions.get(&key).is_some_and(later) {
            self.questions.insert(key, recall);
        }
    }

    /// Marks page `page` seen.
    pub fn see(&mut self, key: &str, page: usize) {
        let unit = self.units.entry(key.to_string()).or_default();
        unit.pages.insert(page);
    }

    /// Finishes the unit with the text `doc` once its last page was seen and none of its
    /// questions is open: a tick means learned, not leafed through (QA Q1-03).
    pub fn finish(&mut self, key: &str, doc: &Doc, now_unix: u64) {
        let open = QuestionRef::all(key, doc).iter().any(|q| !self.settled(q));
        let Some(unit) = self.units.get_mut(key) else {
            return;
        };
        if !open && unit.pages.contains(&doc.pages.len().saturating_sub(1)) {
            unit.done_unix.get_or_insert(now_unix);
        }
    }

    /// Whether `question` was answered, right or wrong, or its unit is done without it (known
    /// already, or learned before answers counted).
    pub fn settled(&self, question: &QuestionRef) -> bool {
        self.done(&question.unit) || self.questions.contains_key(&question.key())
    }

    pub fn done(&self, key: &str) -> bool {
        self.units.get(key).is_some_and(|u| u.done_unix.is_some())
    }

    /// Records an answer to `question`; it comes back after its box's days. A right answer
    /// before the question is due (the lesson read again) keeps its box.
    pub fn answer(&mut self, question: &QuestionRef, answer: Answer, now_unix: u64) {
        let key = question.key();
        let new = !self.questions.contains_key(&key);
        let recall = self.questions.entry(key).or_default();
        let early = !new && now_unix < recall.due_unix;
        recall.right_unix = match answer {
            Answer::Right => Some(now_unix),
            Answer::Wrong => None,
        };
        if answer == Answer::Right && early {
            return;
        }

        recall.level = match answer {
            Answer::Right => (recall.level + 1).min(RECALL_DAYS.len() - 1),
            Answer::Wrong => 0,
        };
        recall.due_unix = now_unix + RECALL_DAYS[recall.level] * SECONDS_PER_DAY;
    }

    /// Whether the last answer to `question` was right and given at `since_unix` or later.
    pub fn right_since(&self, question: &QuestionRef, since_unix: u64) -> bool {
        self.questions
            .get(&question.key())
            .and_then(|r| r.right_unix)
            .is_some_and(|at| at >= since_unix)
    }

    /// Finishes a unit without its pages read ("Kann ich schon", LH-LRN-10).
    pub fn pass(&mut self, key: &str, now_unix: u64) {
        let unit = self.units.entry(key.to_string()).or_default();
        unit.done_unix.get_or_insert(now_unix);
    }

    /// Questions due at `now_unix`, the longest waiting first.
    pub fn due(&self, now_unix: u64) -> Vec<QuestionRef> {
        let mut due: Vec<(u64, QuestionRef)> = self
            .questions
            .iter()
            .filter(|(_, r)| r.due_unix <= now_unix)
            .filter_map(|(key, r)| Some((r.due_unix, QuestionRef::from_key(key)?)))
            .collect();
        due.sort_by_key(|(at, _)| *at);
        due.into_iter().map(|(_, q)| q).collect()
    }
}

/// `learning.json` in the data folder.
#[derive(Debug, Clone)]
pub struct LearnStore {
    path: PathBuf,
}

impl LearnStore {
    pub fn new(dir: &Path) -> LearnStore {
        LearnStore {
            path: dir.join(STATE_FILE),
        }
    }

    /// The stored state; nothing stored yet is an empty one.
    pub fn load(&self) -> Result<LearnState, ProgressError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(LearnState::default()),
            Err(source) => {
                return Err(ProgressError::Io {
                    path: self.path.clone(),
                    source,
                })
            }
        };
        serde_json::from_str(&text).map_err(|source| ProgressError::Format {
            path: self.path.clone(),
            source,
        })
    }

    /// Writes atomically (temp file, then rename).
    pub fn save(&self, state: &LearnState) -> Result<(), ProgressError> {
        let io = |path: &Path| {
            let path = path.to_path_buf();
            move |source| ProgressError::Io { path, source }
        };
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(io(dir))?;
        }
        let text = serde_json::to_string_pretty(state).map_err(|source| ProgressError::Format {
            path: self.path.clone(),
            source,
        })?;
        let temp = self.path.with_extension("json.tmp");
        fs::write(&temp, text).map_err(io(&temp))?;
        fs::rename(&temp, &self.path).map_err(io(&self.path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kontra_model::InstrumentKind;

    const DE: &str = "# Greifen\nid: greifen\nfor: strings\n\n## Seite\nAlle.\n::: variant for=fretted\nBünde.\n:::\n::: variant for=fretless\nOhne.\n:::\n";
    const COURSE: &str = r#"{"id": "bass", "for": "bass", "chapters": [{"id": "a", "de": "A", "en": "A", "units": ["greifen"]}]}"#;

    fn lessons() -> Lessons {
        Lessons::parse(&[("courses/bass.json", COURSE), ("units/greifen/de.md", DE)]).unwrap()
    }

    fn tones(root: u8, steps: &[i32], string: Option<u8>) -> Tones {
        Tones {
            root,
            steps: steps.to_vec(),
            labels: Vec::new(),
            string,
            ..Tones::default()
        }
    }

    #[test]
    fn keeps_only_the_profiles_variants() {
        let learning = Learning::new(lessons(), &Instrument::default_bass());
        assert_eq!(learning.course().map(|c| c.id.as_str()), Some("bass"));
        let unit = learning.unit("greifen").unwrap();
        let doc = learning.doc(&unit.texts, Lang::En).unwrap();
        assert_eq!(
            doc.pages[0].blocks.len(),
            2,
            "text and the fretted variant's text"
        );
        assert_eq!(learning.state_key(unit), "greifen@e-bass");
    }

    #[test]
    fn keys_bass_gets_the_course_but_not_string_lessons() {
        let keys = Instrument::keyboard(InstrumentKind::Keys, Pitch(28), Pitch(67)).unwrap();
        let learning = Learning::new(lessons(), &keys);
        assert!(learning.course().is_some());
        assert!(!learning.fits("strings"));
    }

    #[test]
    fn places_the_root_lowest_in_range() {
        let bass = Instrument::default_bass();
        // A with a minor seventh: A1 (33) and G2 (43).
        assert_eq!(
            place(&tones(9, &[0, 10], None), &bass),
            [Pitch(33), Pitch(43)]
        );
        // E with 15 steps: G2, the open G string.
        assert_eq!(positions(&tones(4, &[15], Some(7)), &bass), [(0, 3, 0)]);
        // Frets 2 to 5 on the A string, not the E string.
        let a = positions(&tones(9, &[2, 3, 4, 5], Some(9)), &bass);
        assert_eq!(a, [(0, 1, 2), (1, 1, 3), (2, 1, 4), (3, 1, 5)]);
    }

    #[test]
    fn keeps_each_tone_with_its_step() {
        let bass = Instrument::default_bass();
        // Five octaves up lies above the bass: no tone, not an unplayable one.
        assert_eq!(place(&tones(9, &[0, 60], None), &bass), [Pitch(33)]);
        // G1 is not on the A string; A1 and B1 keep steps 1 and 2 (and their labels).
        let a = positions(&tones(9, &[-2, 0, 2], Some(9)), &bass);
        assert_eq!(a, [(1, 1, 0), (2, 1, 2)]);
    }

    #[test]
    fn a_passed_check_finishes_the_unit() {
        let mut state = LearnState::default();
        let q = QuestionRef::new("septime", "steps");
        assert!(!state.right_since(&q, 0), "not answered");

        state.answer(&q, Answer::Right, 100);
        assert!(state.right_since(&q, 100));
        assert!(!state.right_since(&q, 101), "answered before the check");
        state.answer(&q, Answer::Wrong, 200);
        assert!(!state.right_since(&q, 0), "the last answer counts");
        // Right again early (box kept), still right for the check.
        state.answer(&q, Answer::Right, 300);
        assert!(state.right_since(&q, 300));

        state.pass("septime", 300);
        assert!(state.done("septime"));
    }

    #[test]
    fn questions_come_back_later_the_better_they_sit() {
        const DAY: u64 = 86_400;
        let mut state = LearnState::default();
        let q = QuestionRef::new("septime", "steps");
        state.answer(&q, Answer::Right, 0);
        assert!(state.due(2 * DAY).is_empty(), "not before three days");
        assert_eq!(state.due(3 * DAY), std::slice::from_ref(&q));

        state.answer(&q, Answer::Right, 3 * DAY);
        assert!(state.due(9 * DAY).is_empty());
        assert_eq!(state.due(10 * DAY).len(), 1, "a week later");

        // Wrong: back to tomorrow, whatever box it was in; sooner than a right first answer.
        state.answer(&q, Answer::Wrong, 10 * DAY);
        assert_eq!(state.due(11 * DAY).len(), 1);
    }

    #[test]
    fn answering_early_does_not_move_a_box_on() {
        const DAY: u64 = 86_400;
        let mut state = LearnState::default();
        let q = QuestionRef::new("septime", "steps");

        // Reading the lesson again the same day: still three days, not 60.
        state.answer(&q, Answer::Right, 0);
        state.answer(&q, Answer::Right, 60);
        state.answer(&q, Answer::Right, 120);
        assert_eq!(state.due(3 * DAY).len(), 1);

        // Wrong still resets, due or not.
        state.answer(&q, Answer::Wrong, 3 * DAY + 60);
        assert_eq!(state.due(4 * DAY + 60).len(), 1);
    }

    #[test]
    fn remembers_what_was_done() {
        let dir = std::env::temp_dir().join(format!("kontra-learn-{}", std::process::id()));
        let store = LearnStore::new(&dir);
        let mut state = store.load().unwrap();
        let page = Page {
            title: String::new(),
            blocks: Vec::new(),
        };
        let doc = Doc {
            title: "Viertel".into(),
            pages: vec![page; 3],
        };
        state.see("viertel", 0);
        state.finish("viertel", &doc, 10);
        assert!(!state.done("viertel"));
        state.see("viertel", 2);
        state.finish("viertel", &doc, 20);
        store.save(&state).unwrap();

        let back = store.load().unwrap();
        assert!(back.done("viertel"));
        assert_eq!(back.units["viertel"].pages.len(), 2);
        let _ = fs::remove_dir_all(dir);
    }

    /// A unit with one page per question in `questions`, in that order.
    fn quiz_doc(questions: &[&str]) -> Doc {
        let pages: String = questions
            .iter()
            .map(|q| format!("\n## {q}\n::: question id={q}\n{q}?\n- [x] a\n- [ ] b\n:::\n"))
            .collect();
        let text = format!("# T\nid: t\n{pages}");
        let lessons = Lessons::parse(&[("units/t/en.md", text.as_str())]).unwrap();
        lessons.units[0].texts[&Lang::En].clone()
    }

    /// Issue #433: answers were kept by page and block, so a page inserted before a question
    /// handed its answer to another one.
    #[test]
    fn an_inserted_page_keeps_the_answers() {
        let old = quiz_doc(&["first", "second"]);
        let mut state = LearnState::default();
        let asked = QuestionRef::all("t", &old);
        state.answer(&asked[0], Answer::Right, 100);
        state.answer(&asked[1], Answer::Wrong, 100);

        let new = quiz_doc(&["new", "first", "second"]);
        let asked = QuestionRef::all("t", &new);
        let settled: Vec<bool> = asked.iter().map(|q| state.settled(q)).collect();
        let right: Vec<bool> = asked.iter().map(|q| state.right_since(q, 100)).collect();
        assert_eq!(settled, [false, true, true], "new, first, second: answered");
        assert_eq!(right, [false, true, false], "new, first, second: right");
    }
}
