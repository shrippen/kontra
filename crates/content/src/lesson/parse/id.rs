//! The `id=` of a question: learned answers are kept under it (`lessons/README.md`), so every
//! question needs one and no two in a file share it.

use super::{Block, LessonError, Reader};
use std::collections::BTreeMap;

impl Reader<'_> {
    /// The question block opened on `line`, with the id from its attributes.
    pub(super) fn identified(
        &mut self,
        attrs: &BTreeMap<String, String>,
        line: usize,
    ) -> Result<Block, LessonError> {
        let Some(id) = attrs.get("id") else {
            let reason = "a question needs id=, e.g. ::: question id=half-steps";
            return Err(self.err_at(line, reason));
        };
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if id.is_empty() || !id.chars().all(plain) {
            return Err(self.err_at(line, "a question id takes a-z, 0-9 and -"));
        }
        if !self.ids.insert(id.clone()) {
            return Err(self.err_at(line, &format!("question id {id} is used twice")));
        }
        self.question(id.clone(), line)
    }
}

#[cfg(test)]
mod tests {
    use super::super::unit;

    /// The line and reason a unit with these blocks is refused with.
    fn refused(blocks: &str) -> (usize, String) {
        let text = format!("# T\nid: t\n\n## P\n{blocks}");
        let error = unit("u/de.md", &text).err().map(|e| (e.line, e.reason));
        error.unwrap_or_default()
    }

    fn question(open: &str) -> String {
        format!("::: question{open}\nQ?\n- [x] a\n- [ ] b\n:::\n")
    }

    #[test]
    fn a_question_needs_an_id_of_its_own() {
        let missing = "a question needs id=, e.g. ::: question id=half-steps";
        assert_eq!(refused(&question("")), (5, missing.to_string()));

        let twice = question(" id=a") + &question(" id=a");
        assert_eq!(
            refused(&twice),
            (10, "question id a is used twice".to_string())
        );

        // In a variant too: an answer must not serve two questions.
        let variant = format!(
            "{}::: variant for=fretless\n{}:::\n",
            question(" id=a"),
            question(" id=a")
        );
        assert_eq!(refused(&variant).0, 11);

        let plain = "a question id takes a-z, 0-9 and -";
        assert_eq!(refused(&question(" id=a/1")), (5, plain.to_string()));
    }
}
