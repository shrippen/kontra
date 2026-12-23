//! What was learned so far, for the progress page (LH-FOR-01).

use crate::Core;
use kontra_session::lesson::Chapter;
use kontra_session::Learning;
use serde_json::{json, Value};

impl Core {
    /// Chapters with a finished lesson, course by course: `[{course, number, title, done,
    /// total, lessons: [title]}]`; `course` is its title, "" while there is only one. A
    /// finished lesson is progress before the first run (QA Q1-09).
    pub(crate) fn lessons_learned(&self) -> Vec<Value> {
        let Some(learning) = self.learning() else {
            return Vec::new();
        };
        let several = learning.courses().count() > 1;
        let mut found = Vec::new();
        for course in learning.courses() {
            let title = if several {
                self.course_title(&course.id)
            } else {
                String::new()
            };
            for (i, chapter) in course.chapters.iter().enumerate() {
                let lessons = self.titles_learned(&learning, chapter);
                if lessons.is_empty() {
                    continue;
                }
                found.push(json!({
                    "course": title,
                    "number": i + 1,
                    "title": chapter.titles.get(&self.learn_lang()),
                    "done": lessons.len(),
                    "total": chapter.units.len(),
                    "lessons": lessons,
                }));
            }
        }
        found
    }

    /// The titles of the finished lessons in `chapter`.
    fn titles_learned(&self, learning: &Learning, chapter: &Chapter) -> Vec<String> {
        let state = self.learn_state();
        let units = chapter.units.iter().filter_map(|id| learning.unit(id));
        units
            .filter(|unit| state.done(&learning.state_key(unit)))
            .filter_map(|unit| learning.doc(&unit.texts, self.learn_lang()))
            .map(|doc| doc.title)
            .collect()
    }
}
