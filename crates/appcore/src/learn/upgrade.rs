//! What the first start with a new lesson format has to say and move (issue #433).

use crate::Core;
use kontra_session::CourseStore;
use std::collections::BTreeSet;

impl Core {
    /// Names the added courses that no longer read: they are not silently gone.
    pub(crate) fn name_unread_courses(&mut self) {
        for (path, error) in CourseStore::new(&self.data_dir).unread() {
            let args = [
                ("reason", self.course_error(&error)),
                ("file", path.display().to_string()),
            ];
            let text = self.tr("courses.skipped", &args);
            self.notice.push_back(text);
        }
    }

    /// Moves answers kept by position to their question's id, once; those without a question
    /// any more are named.
    pub(crate) fn upgrade_answers(&mut self) {
        let store = self.learn_store();
        // A damaged file stays as it is rather than being overwritten with less.
        let Ok(mut state) = store.load() else {
            return;
        };
        let Some(learning) = self.learning() else {
            return;
        };
        let Some(lost) = state.upgrade(&learning) else {
            return;
        };
        if let Err(e) = store.save(&state) {
            eprintln!("kontra: {e}");
            return;
        }
        if lost.is_empty() {
            return;
        }

        let count = lost.len().to_string();
        let lessons: BTreeSet<String> = lost.into_iter().collect();
        let lessons: Vec<String> = lessons.into_iter().collect();
        let args = [("count", count), ("lessons", lessons.join(", "))];
        let text = self.tr("learn.answers.lost", &args);
        self.notice.push_back(text);
    }
}

#[cfg(test)]
mod tests {
    use crate::{Core, QaOptions};
    use serde_json::{json, Value};
    use std::fs;
    use std::path::PathBuf;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kontra-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn started(dir: &std::path::Path) -> (Core, String) {
        let mut core = Core::new(dir, QaOptions::default());
        let notice = core.take_notice().unwrap_or_default();
        (core, notice)
    }

    /// (page, block) of the lesson's first question.
    fn place_of_question(lesson: &Value) -> (usize, usize) {
        let pages = lesson["pages"].as_array().unwrap();
        let found = pages.iter().enumerate().find_map(|(p, page)| {
            let blocks = page["blocks"].as_array()?;
            Some((p, blocks.iter().position(|b| b["kind"] == "question")?))
        });
        found.unwrap()
    }

    /// Issue #433: the answers kept by position are moved once; what has no question is named.
    #[test]
    fn old_answers_move_at_the_first_start() {
        let dir = temp("old-answers");
        let file = dir.join("learning.json");
        let old = json!({ "units": {}, "questions": {
            "septime/1/0": { "box": 2, "due_unix": 5 },
            "weber.weg/1/0": { "box": 1, "due_unix": 5 } } });
        let (core, _) = started(&dir);
        let lesson: Value = serde_json::from_str(&core.lesson_json("septime")).unwrap();
        let at = place_of_question(&lesson);
        let old = old
            .to_string()
            .replace("septime/1/0", &format!("septime/{}/{}", at.0, at.1));
        fs::write(&file, old).unwrap();

        let (core, notice) = started(&dir);
        assert!(notice.contains("weber.weg"), "{notice}");
        let state: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let keys: Vec<&String> = state["questions"].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["septime/minor-steps"]);
        assert_eq!(state["questions"]["septime/minor-steps"]["box"], 2);
        let review: Value = serde_json::from_str(&core.review_json()).unwrap();
        assert_eq!(review["questions"][0]["lesson"]["id"], "septime");

        let (_, again) = started(&dir);
        assert!(!again.contains("weber.weg"), "once: {again}");
        let _ = fs::remove_dir_all(dir);
    }

    /// A course added before questions had ids is named, not silently gone.
    #[test]
    fn a_course_that_no_longer_reads_is_named() {
        use kontra_session::lesson::{new_course, pack, Author};
        let dir = temp("unread-course");
        let author = Author {
            provider: "Studio Weber".into(),
            license: "CC-BY-4.0".into(),
        };
        let src = dir.join("src");
        new_course(&src, "weber", &author).unwrap();
        let unit = src.join("units/weber.start/de.md");
        let text = fs::read_to_string(&unit).unwrap();
        fs::write(&unit, text + "::: question\nQ?\n- [x] a\n- [ ] b\n:::\n").unwrap();
        fs::create_dir_all(dir.join("courses")).unwrap();
        fs::write(dir.join("courses/weber.kontrakurs"), pack(&src).unwrap()).unwrap();

        let (_, notice) = started(&dir);
        assert!(notice.contains("units/weber.start/de.md:"), "{notice}");
        assert!(notice.contains("::: question id="), "{notice}");
        assert!(notice.contains("weber.kontrakurs"), "{notice}");
        let _ = fs::remove_dir_all(dir);
    }
}
