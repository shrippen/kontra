//! What the first start with a new lesson format has to say and move (issue #433).

use crate::{unix_now, Core};
use kontra_session::lesson::PackError;
use kontra_session::{CourseError, CourseStore};
use std::collections::BTreeSet;
use std::path::Path;

impl Core {
    /// Reads the added courses and names those that do not read: they are not silently gone.
    pub(crate) fn load_courses(&mut self) {
        let (courses, unread) = CourseStore::new(&self.data_dir).read();
        self.courses = courses;
        for (path, error) in unread {
            let text = self.skipped_course(&path, &error);
            self.notice.push_back(text);
        }
    }

    /// Why the added course at `path` is left out, with the advice that fits the reason.
    fn skipped_course(&self, path: &Path, error: &CourseError) -> String {
        let file = ("file", path.display().to_string());
        match error {
            CourseError::Pack(PackError::Newer(version)) => {
                let version = ("version", version.to_string());
                self.tr("courses.skipped.newer", &[version, file])
            }
            CourseError::Pack(PackError::Io(..)) => {
                let reason = ("reason", self.course_reason(error));
                self.tr("courses.skipped.io", &[reason, file])
            }
            _ => {
                let reason = ("reason", self.course_error(error));
                self.tr("courses.skipped", &[reason, file])
            }
        }
    }

    /// Ticks off the lessons that two computers learned together (data import, LH-FOR-03):
    /// pages from one, answers from the other. Not while a course folder is open, as above.
    pub(crate) fn finish_merged(&mut self) -> Result<(), String> {
        if self.previewing_course() {
            return Ok(());
        }
        let store = self.learn_store();
        let (Ok(mut state), Some(learning)) = (store.load(), self.learning()) else {
            return Ok(());
        };
        state.finish_open(&learning, unix_now());
        store.save(&state).map_err(|e| self.progress_error(&e))
    }

    /// Moves answers kept by position to their question's id, as far as their lessons are
    /// loaded; those without a question any more are named. Not while a course folder is open:
    /// its draft must not take answers (LH-LRN-21).
    pub(crate) fn upgrade_answers(&mut self) {
        if self.previewing_course() {
            return;
        }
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

    /// Issue #433: the answers kept by position move to their id; an unloaded lesson's wait.
    #[test]
    fn old_answers_move_at_the_first_start() {
        let dir = temp("old-answers");
        let file = dir.join("learning.json");
        let old = json!({ "units": {}, "questions": {
            "septime/1/0": { "box": 2, "due_unix": 5 },
            "weber.weg/1/0": { "box": 1, "due_unix": 5 },
            "intervall/9/0": { "box": 1, "due_unix": 5 } } });
        let (core, _) = started(&dir);
        let lesson: Value = serde_json::from_str(&core.lesson_json("septime")).unwrap();
        let at = place_of_question(&lesson);
        let old = old
            .to_string()
            .replace("septime/1/0", &format!("septime/{}/{}", at.0, at.1));
        fs::write(&file, old).unwrap();

        let (core, notice) = started(&dir);
        assert!(
            notice.contains("(Lektionen: intervall)") || notice.contains("(lessons: intervall)"),
            "{notice}"
        );
        let state: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let keys: Vec<&String> = state["questions"].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["septime/minor-steps", "weber.weg/1/0"]);
        assert_eq!(state["questions"]["septime/minor-steps"]["box"], 2);
        let review: Value = serde_json::from_str(&core.review_json()).unwrap();
        assert_eq!(review["questions"][0]["lesson"]["id"], "septime");

        let (_, again) = started(&dir);
        assert!(!again.contains("intervall"), "once: {again}");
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

    /// The new course "weber" in `dir/src` with a question below its text, packed to `to`;
    /// `attrs` follows "::: question".
    fn course_asking(dir: &std::path::Path, attrs: &str, to: &std::path::Path) {
        use kontra_session::lesson::{new_course, pack, Author};
        let author = Author {
            provider: "Studio Weber".into(),
            license: "CC-BY-4.0".into(),
        };
        let src = dir.join("src");
        let _ = fs::remove_dir_all(&src);
        new_course(&src, "weber", &author).unwrap();
        for lang in ["de", "en"] {
            let unit = src.join(format!("units/weber.start/{lang}.md"));
            let text = fs::read_to_string(&unit).unwrap();
            let question = format!("::: question{attrs}\nQ?\n- [x] a\n- [ ] b\n:::\n");
            fs::write(&unit, text + &question).unwrap();
        }
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::write(to, pack(&src).unwrap()).unwrap();
    }

    fn answers(dir: &std::path::Path) -> Value {
        let text = fs::read_to_string(dir.join("learning.json")).unwrap();
        serde_json::from_str::<Value>(&text).unwrap()["questions"].clone()
    }

    /// Review of #440: the first start dropped the answers of a course that did not load.
    #[test]
    fn answers_of_an_unloaded_course_stay() {
        let dir = temp("unloaded-stays");
        course_asking(&dir, "", &dir.join("courses/weber.kontrakurs"));
        let old = json!({ "weber.start/0/1": { "box": 2, "due_unix": 5 } });
        let state = json!({ "units": {}, "questions": old });
        fs::write(dir.join("learning.json"), state.to_string()).unwrap();

        let (core, notice) = started(&dir);
        assert_eq!(answers(&dir)["weber.start/0/1"]["box"], 2);
        assert!(!notice.contains("weber.start)"), "not named lost: {notice}");
        let review: Value = serde_json::from_str(&core.review_json()).unwrap();
        assert_eq!(review["questions"], json!([]));
        assert_eq!(core.review_count(10), 0);
        let _ = fs::remove_dir_all(dir);
    }

    /// Review of #440: adding the new edition brings answer and date under the id, at once.
    #[test]
    fn an_added_edition_takes_the_answers_over() {
        let dir = temp("edition-takes");
        course_asking(&dir, "", &dir.join("courses/weber.kontrakurs"));
        let old = json!({ "weber.start/0/1": { "box": 2, "due_unix": 5 } });
        let state = json!({ "units": {}, "questions": old });
        fs::write(dir.join("learning.json"), state.to_string()).unwrap();
        let (mut core, _) = started(&dir);

        let new = dir.join("new.kontrakurs");
        course_asking(&dir, " id=lesson-file", &new);
        assert_eq!(core.course_add(&new), "");
        let moved = &answers(&dir)["weber.start/lesson-file"];
        assert_eq!(
            (moved["box"].as_u64(), moved["due_unix"].as_u64()),
            (Some(2), Some(5))
        );
        assert_eq!(core.review_count(10), 1);
        let _ = fs::remove_dir_all(dir);
    }

    /// Review of #440: a newer format asked to delete the file.
    #[test]
    fn a_newer_course_asks_for_a_newer_kontra() {
        use kontra_session::lesson::{new_course, pack, Author};
        let dir = temp("newer-course");
        let author = Author {
            provider: "Studio Weber".into(),
            license: "CC-BY-4.0".into(),
        };
        let src = dir.join("src");
        new_course(&src, "weber", &author).unwrap();
        let manifest = src.join("manifest.json");
        let text = fs::read_to_string(&manifest).unwrap();
        let mut json: Value = serde_json::from_str(&text).unwrap();
        json["version"] = json!(9);
        fs::write(&manifest, json.to_string()).unwrap();
        fs::create_dir_all(dir.join("courses")).unwrap();
        fs::write(dir.join("courses/weber.kontrakurs"), pack(&src).unwrap()).unwrap();

        let (core, notice) = started(&dir);
        let file = dir.join("courses").join("weber.kontrakurs");
        let file = file.display().to_string();
        let args = [("version", "9".to_string()), ("file", file)];
        assert_eq!(notice, core.tr("courses.skipped.newer", &args));
        let _ = fs::remove_dir_all(dir);
    }
}
