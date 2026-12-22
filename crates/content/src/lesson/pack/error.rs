//! Why a course package does not read.

use crate::lesson::LessonError;
use thiserror::Error;

/// A package that cannot be read at all; what reads but does not fit is in `problems`.
#[derive(Debug, Error, PartialEq)]
pub enum PackError {
    #[error(transparent)]
    Lesson(#[from] LessonError),
    #[error("{0}")]
    Archive(String),
    /// The package file does not read: gone, or no rights.
    #[error("{1}")]
    Io(std::io::ErrorKind, String),
    /// No archive at all, or above `MAX_COURSE_BYTES`.
    #[error("{0}")]
    Damaged(String),
    /// Made for a later Kontra (format version); said as such, not as a parse error.
    #[error("version {0} is newer than this Kontra")]
    Newer(u64),
}

impl PackError {
    pub(super) fn archive(reason: impl Into<String>) -> PackError {
        PackError::Archive(reason.into())
    }
}
