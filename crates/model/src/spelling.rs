//! Note names: reading "F#" or "B♭" from text, and the name a score writes for a note.

use crate::pitch::Pitch;
use serde::{Deserialize, Serialize};

const SEMITONES: i32 = 12;
/// Letters of a note name, C to B.
const LETTERS: i32 = 7;
/// Double sharps and flats are the most a score writes.
const MAX_ALTER: i8 = 2;
/// Semitones of C, D, E, F, G, A, B above C.
const NATURALS: [i32; LETTERS as usize] = [0, 2, 4, 5, 7, 9, 11];
/// Places of C, D, E, F, G, A, B on the line of fifths (C = 0, G = 1, F = -1).
const FIFTHS: [i32; LETTERS as usize] = [0, 2, 4, -1, 1, 3, 5];
/// Letters from a note to its fifth (C → G).
const LETTERS_PER_FIFTH: i32 = 4;

/// The name a score writes for a note, e.g. F sharp rather than G flat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spelling {
    /// 0..=6 for C D E F G A B.
    letter: u8,
    /// -2..=2 semitones.
    alter: i8,
}

impl Spelling {
    pub fn new(letter: u8, alter: i8) -> Option<Spelling> {
        let valid = i32::from(letter) < LETTERS && (-MAX_ALTER..=MAX_ALTER).contains(&alter);
        valid.then_some(Spelling { letter, alter })
    }

    /// The name at `place` on the line of fifths, e.g. 6 = F sharp, -2 = B flat.
    pub fn from_fifths(place: i32) -> Option<Spelling> {
        let letter = (place * LETTERS_PER_FIFTH).rem_euclid(LETTERS);
        let alter = (place + 1).div_euclid(LETTERS);
        Spelling::new(u8::try_from(letter).ok()?, i8::try_from(alter).ok()?)
    }

    /// The name `fifths` further along, as a transposed key signature moves.
    pub fn shifted(self, fifths: i32) -> Option<Spelling> {
        let place = FIFTHS[usize::from(self.letter) % FIFTHS.len()];
        Spelling::from_fifths(place + LETTERS * i32::from(self.alter) + fifths)
    }

    /// Whether this names the pitch, in any octave. A stale name (moved pitch) does not.
    pub fn names(self, pitch: Pitch) -> bool {
        let natural = NATURALS[usize::from(self.letter) % NATURALS.len()];
        (natural + i32::from(self.alter)).rem_euclid(SEMITONES) == i32::from(pitch.0) % SEMITONES
    }

    pub fn letter(self) -> u8 {
        self.letter
    }

    pub fn alter(self) -> i8 {
        self.alter
    }
}

/// A note name read from the start of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadNote<'a> {
    /// Pitch class, C = 0.
    pub class: u8,
    /// The letter, upper case A to G.
    pub letter: char,
    /// +1 for a sharp, -1 for a flat, 0 for none.
    pub shift: i8,
    /// What follows the name ("m7" in "F#m7").
    pub rest: &'a str,
}

/// Reads a note name at the start of `text`: an upper case letter A to G, then `#` or `♯`
/// (sharp) or `b` or `♭` (flat). Lower case and German "H" are no names here; callers that
/// want them normalise first.
pub fn read_note(text: &str) -> Option<ReadNote<'_>> {
    let mut chars = text.chars();
    let letter = chars.next()?;
    let natural: i32 = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (shift, rest) = if let Some(r) = rest.strip_prefix(['#', '♯']) {
        (1, r)
    } else if let Some(r) = rest.strip_prefix(['b', '♭']) {
        (-1, r)
    } else {
        (0, rest)
    };
    let class = u8::try_from((natural + i32::from(shift)).rem_euclid(SEMITONES)).ok()?;
    Some(ReadNote {
        class,
        letter,
        shift,
        rest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_letter_accidental_and_rest() {
        let note = read_note("Bb7").unwrap();
        assert_eq!(
            (note.class, note.letter, note.shift, note.rest),
            (10, 'B', -1, "7")
        );

        let note = read_note("F♯m").unwrap();
        assert_eq!(
            (note.class, note.letter, note.shift, note.rest),
            (6, 'F', 1, "m")
        );

        assert_eq!(read_note("Cb").unwrap().class, 11);
        assert_eq!(read_note("B#").unwrap().class, 0);
    }

    #[test]
    fn spellings_move_along_the_fifths() {
        let f_sharp = Spelling::new(3, 1).unwrap();
        assert_eq!(Spelling::from_fifths(6), Some(f_sharp));
        assert_eq!(Spelling::from_fifths(-2), Spelling::new(6, -1));
        assert_eq!(f_sharp.shifted(2), Spelling::new(4, 1));
        assert_eq!(f_sharp.shifted(-7), Spelling::new(3, 0));
        assert_eq!(Spelling::from_fifths(20), None);
        assert!(f_sharp.names(Pitch(30)) && !f_sharp.names(Pitch(31)));
    }

    #[test]
    fn rejects_lower_case_german_h_and_junk() {
        for text in ["", "c", "H", "x", "#"] {
            assert_eq!(read_note(text), None, "{text}");
        }
    }
}
