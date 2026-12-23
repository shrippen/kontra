//! Daily practice: a round of about ten minutes out of what is there (LH-LRN-22).
//!
//! ```text
//! home JSON ──parts()──► Parts ──plan()──► [quiz, passage, passage, lesson] ──► Round (step 2/4)
//! ```
//! The minutes are a guide; the player moves on himself. A round is not stored.

use crate::Core;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;

/// Length of a round; the guide for the steps' minutes.
const ROUND_MIN: u32 = 10;
/// Guide for the warm-up and for each step between it and the closing one.
const SHORT_MIN: u32 = 2;
/// Passages in one round.
const PASSAGES: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Quiz,
    Passage,
    Lesson,
    Exercise,
    Piece,
}

/// What the player does with the daily round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DailyMove {
    Start,
    Next,
    Stop,
}

/// One step and where it leads: `path` (pieces, exercises), `bar` (passages), `id` (lesson).
#[derive(Debug, Clone, Serialize)]
struct Step {
    kind: Kind,
    title: String,
    minutes: u32,
    path: String,
    bar: u64,
    id: String,
    /// A passage due again is checked without notes; a spot of the last days is looped.
    due: bool,
}

impl Step {
    fn new(kind: Kind, title: &str) -> Step {
        Step {
            kind,
            title: title.into(),
            minutes: SHORT_MIN,
            path: String::new(),
            bar: 0,
            id: String::new(),
            due: false,
        }
    }
}

/// The piece played last: none yet, its file gone, or there to play.
enum Last {
    Never,
    Gone,
    Piece(Step),
}

/// What a round can be made of.
struct Parts {
    quiz: Step,
    due: Vec<Step>,
    spots: Vec<Step>,
    last: Last,
    lesson: Option<Step>,
    exercise: Option<Step>,
}

/// The round under way; `at` counts from 0.
#[derive(Debug)]
pub(crate) struct Round {
    steps: Vec<Step>,
    at: usize,
}

impl Round {
    /// The round at its next step; none after the last one.
    fn advance(mut self) -> Option<Round> {
        self.at += 1;
        (self.at < self.steps.len()).then_some(self)
    }

    fn json(&self) -> String {
        json!({ "at": self.at + 1, "count": self.steps.len(), "step": self.steps.get(self.at) })
            .to_string()
    }
}

/// Warm-up, then due passages (else recent spots, else the last piece), then the next lesson
/// (else the next exercise), which takes the rest of the time.
fn plan(parts: Parts) -> Vec<Step> {
    let mut middle = if parts.due.is_empty() {
        parts.spots
    } else {
        parts.due
    };
    middle.truncate(PASSAGES);

    // Without spots: the last piece; if its file is gone, the next exercise.
    if middle.is_empty() {
        middle.extend(match parts.last {
            Last::Never => None,
            Last::Gone => parts.exercise.clone(),
            Last::Piece(piece) => Some(piece),
        });
    }

    // No lesson left: the next exercise, unless it is in the round already as a whole.
    let closing = parts.lesson.or_else(|| {
        parts.exercise.filter(|e| {
            middle
                .iter()
                .all(|m| m.kind == Kind::Passage || m.path != e.path)
        })
    });

    let mut steps = vec![parts.quiz];
    steps.append(&mut middle);
    steps.extend(closing);

    let planned: u32 = steps.iter().map(|s| s.minutes).sum();
    if let Some(last) = steps.last_mut() {
        last.minutes += ROUND_MIN.saturating_sub(planned);
    }
    steps
}

impl Core {
    /// Starts, moves on or ends the daily round. The step to show as
    /// `{"at", "count", "step": {kind, title, minutes, path, bar, id, due}}`, "" without a round.
    /// The steps are fixed at the start: what gets done meanwhile does not reorder them.
    pub fn daily(&mut self, action: DailyMove) -> String {
        self.daily = match action {
            DailyMove::Start => Some(Round {
                steps: self.daily_steps(),
                at: 0,
            }),
            DailyMove::Next => self.daily.take().and_then(Round::advance),
            DailyMove::Stop => None,
        };
        self.daily.as_ref().map_or_else(String::new, Round::json)
    }

    fn daily_steps(&self) -> Vec<Step> {
        // The time zone matters for the streak only.
        let home: Value = serde_json::from_str(&self.home_json(0)).unwrap_or_default();
        plan(self.daily_parts(&home))
    }

    /// The start page's line about today's round, e.g. "Griffbrett-Quiz · 2 Stellen · Lektion: …".
    pub(crate) fn daily_preview(&self, home: &Value) -> Value {
        let steps = plan(self.daily_parts(home));
        let passages = steps.iter().filter(|s| s.kind == Kind::Passage).count();

        let mut told: Vec<String> = Vec::new();
        for step in &steps {
            let title = [("title", step.title.clone())];
            told.push(match step.kind {
                Kind::Quiz => step.title.clone(),
                // All passages in one entry.
                Kind::Passage if told.len() > 1 => continue,
                Kind::Passage if passages == 1 => self.tr("daily.passage.one", &[]),
                Kind::Passage => self.tr("daily.passage.many", &[("count", passages.to_string())]),
                Kind::Lesson => self.tr("daily.lesson", &title),
                Kind::Exercise => self.tr("daily.exercise", &title),
                Kind::Piece => self.tr("daily.piece", &title),
            });
        }
        json!({ "summary": told.join(" · ") })
    }

    /// The parts of a round out of the start page's data (`home_json`).
    fn daily_parts(&self, home: &Value) -> Parts {
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let piece = |kind, v: &Value| {
            v.is_object().then(|| Step {
                path: text(&v["path"]),
                ..Step::new(kind, &text(&v["title"]))
            })
        };
        let passage = |v: &Value, bar: &Value, due| {
            let bar = bar.as_u64().unwrap_or_default();
            let args = [("title", text(&v["title"])), ("bar", bar.to_string())];
            Step {
                path: text(&v["path"]),
                bar,
                due,
                ..Step::new(Kind::Passage, &self.tr("home.repeat.bar", &args))
            }
        };
        let list = |v: &Value| v.as_array().cloned().unwrap_or_default();

        let spots = &home["spots"];
        let lesson = &home["lesson"];
        Parts {
            quiz: Step::new(Kind::Quiz, &self.tr("daily.quiz", &[])),
            due: list(&home["repeat"])
                .iter()
                .map(|r| passage(r, &r["bar"], true))
                .collect(),
            spots: list(&spots["bars"])
                .iter()
                .map(|bar| passage(spots, bar, false))
                .collect(),
            last: match piece(Kind::Piece, &home["last"]) {
                None => Last::Never,
                Some(p) if !Path::new(&p.path).exists() => Last::Gone,
                Some(p) => Last::Piece(p),
            },
            lesson: lesson.is_object().then(|| Step {
                id: text(&lesson["id"]),
                ..Step::new(Kind::Lesson, &text(&lesson["title"]))
            }),
            exercise: piece(Kind::Exercise, &home["next"]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::QaOptions;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kontra-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn step(kind: Kind, path: &str) -> Step {
        Step {
            path: path.into(),
            ..Step::new(kind, path)
        }
    }

    fn parts() -> Parts {
        Parts {
            quiz: Step::new(Kind::Quiz, "Quiz"),
            due: Vec::new(),
            spots: Vec::new(),
            last: Last::Never,
            lesson: Some(step(Kind::Lesson, "lesson")),
            exercise: Some(step(Kind::Exercise, "exercise")),
        }
    }

    fn told(steps: &[Step]) -> Vec<(Kind, &str, u32)> {
        steps
            .iter()
            .map(|s| (s.kind, s.path.as_str(), s.minutes))
            .collect()
    }

    #[test]
    fn warm_up_two_due_passages_then_the_lesson() {
        let steps = plan(Parts {
            due: ["a", "b", "c"].map(|p| step(Kind::Passage, p)).into(),
            spots: vec![step(Kind::Passage, "spot")],
            last: Last::Piece(step(Kind::Piece, "last")),
            ..parts()
        });
        assert_eq!(
            told(&steps),
            [
                (Kind::Quiz, "", 2),
                (Kind::Passage, "a", 2),
                (Kind::Passage, "b", 2),
                (Kind::Lesson, "lesson", 4),
            ]
        );
    }

    #[test]
    fn spots_replace_due_passages_and_the_last_piece_replaces_spots() {
        let steps = plan(Parts {
            spots: vec![step(Kind::Passage, "spot")],
            last: Last::Piece(step(Kind::Piece, "last")),
            ..parts()
        });
        assert_eq!(steps[1].path, "spot");
        assert_eq!(steps.len(), 3);

        let steps = plan(Parts {
            last: Last::Piece(step(Kind::Piece, "last")),
            ..parts()
        });
        assert_eq!(
            told(&steps),
            [
                (Kind::Quiz, "", 2),
                (Kind::Piece, "last", 2),
                (Kind::Lesson, "lesson", 6),
            ]
        );
    }

    #[test]
    fn a_last_piece_that_is_gone_gives_the_next_exercise() {
        let steps = plan(Parts {
            last: Last::Gone,
            ..parts()
        });
        assert_eq!(steps[1].kind, Kind::Exercise);
        assert_eq!(steps[2].kind, Kind::Lesson);
    }

    #[test]
    fn without_progress_the_quiz_and_the_first_lesson() {
        let steps = plan(parts());
        assert_eq!(
            told(&steps),
            [(Kind::Quiz, "", 2), (Kind::Lesson, "lesson", 8)]
        );
    }

    #[test]
    fn without_a_lesson_the_next_exercise_closes_once() {
        let steps = plan(Parts {
            lesson: None,
            ..parts()
        });
        assert_eq!(
            told(&steps),
            [(Kind::Quiz, "", 2), (Kind::Exercise, "exercise", 8)]
        );

        // The exercise is the middle already: not twice.
        let steps = plan(Parts {
            lesson: None,
            last: Last::Gone,
            ..parts()
        });
        assert_eq!(
            told(&steps),
            [(Kind::Quiz, "", 2), (Kind::Exercise, "exercise", 8)]
        );
    }

    /// A spot out of the exercise that is due next is one bar: the whole exercise still closes.
    #[test]
    fn a_spot_of_the_next_exercise_keeps_the_exercise() {
        let steps = plan(Parts {
            lesson: None,
            spots: vec![step(Kind::Passage, "exercise")],
            ..parts()
        });
        assert_eq!(
            told(&steps),
            [
                (Kind::Quiz, "", 2),
                (Kind::Passage, "exercise", 2),
                (Kind::Exercise, "exercise", 6),
            ]
        );
    }

    #[test]
    fn nothing_left_keeps_ten_minutes() {
        let steps = plan(Parts {
            lesson: None,
            exercise: None,
            ..parts()
        });
        assert_eq!(told(&steps), [(Kind::Quiz, "", ROUND_MIN)]);
    }

    #[test]
    fn a_round_moves_on_and_ends_after_the_last_step() {
        let mut core = Core::new(&temp_dir("daily"), QaOptions::default());
        core.update_settings(|s| s.language = Some("de".into()));
        let told = |text: String| -> Value { serde_json::from_str(&text).unwrap_or_default() };

        let round = told(core.daily(DailyMove::Start));
        assert_eq!((&round["at"], &round["count"]), (&json!(1), &json!(2)));
        assert_eq!(round["step"]["kind"], "quiz");
        let round = told(core.daily(DailyMove::Next));
        assert_eq!(round["at"], 2);
        assert_eq!(round["step"]["id"], "bass-teile");
        assert_eq!(core.daily(DailyMove::Next), "");

        core.daily(DailyMove::Start);
        assert_eq!(core.daily(DailyMove::Stop), "");
        assert_eq!(core.daily(DailyMove::Next), "", "no round to move on");
    }

    #[test]
    fn home_lists_the_steps_of_the_day() {
        let mut core = Core::new(&temp_dir("daily-home"), QaOptions::default());
        core.update_settings(|s| s.language = Some("de".into()));
        let home: Value = serde_json::from_str(&core.home_json(0)).unwrap_or_default();
        let summary = home["daily"]["summary"].as_str().unwrap_or_default();
        assert!(
            summary.starts_with("Griffbrett-Quiz · Lektion: "),
            "{summary}"
        );
    }

    /// A due passage of the start page, as `home_json` lists it.
    #[test]
    fn a_due_passage_is_a_step() {
        let home = json!({
            "repeat": [{ "path": "/a.gp", "title": "A", "bar": 3 }],
            "spots": null, "last": null, "lesson": null,
            "next": { "path": "/x.mid", "title": "X" },
        });
        let core = Core::new(&temp_dir("daily-due"), QaOptions::default());
        let steps = plan(core.daily_parts(&home));
        assert_eq!(steps[1].kind, Kind::Passage);
        assert_eq!((steps[1].bar, steps[1].due), (3, true));
        assert_eq!(steps[2].path, "/x.mid");
    }
}
