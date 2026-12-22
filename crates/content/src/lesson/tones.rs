//! The tones of a figure, listen or try block:
//! `root=A steps="0 7" labels="1 5"`, on listen also `rhythm="2 1"` and `accents="n g"`.

use super::parse::{note_class, words};
use super::{Tones, Touch};
use std::collections::BTreeMap;

/// Longest relative length of `rhythm=`: eight units are two seconds of ear training.
const MAX_LENGTH: u8 = 8;

pub(super) fn tones(attrs: &BTreeMap<String, String>) -> Result<Tones, String> {
    let root = attrs.get("root").ok_or("root= missing")?;
    let root = note_class(root).ok_or(format!("unknown note {root}"))?;
    let steps = match attrs.get("steps") {
        Some(steps) => steps
            .split_whitespace()
            .map(|s| {
                s.parse::<i32>()
                    .map_err(|_| format!("step {s} is no number"))
            })
            .collect::<Result<Vec<_>, _>>()?,
        None => vec![0],
    };
    let labels = attrs.get("labels").map(|l| words(l)).unwrap_or_default();
    if !labels.is_empty() && labels.len() != steps.len() {
        return Err("labels= needs one label per step".to_string());
    }
    let string = match attrs.get("string") {
        Some(name) => Some(note_class(name).ok_or(format!("unknown string {name}"))?),
        None => None,
    };
    let rhythm = per_step(attrs, "rhythm", length)?;
    if !rhythm.is_empty() && rhythm.len() != steps.len() {
        return Err("rhythm= needs one length per step".to_string());
    }
    let touches = per_step(attrs, "accents", touch)?;
    if !touches.is_empty() && touches.len() != steps.len() {
        return Err("accents= needs one accent per step".to_string());
    }
    Ok(Tones {
        root,
        steps,
        labels,
        string,
        rhythm,
        touches,
    })
}

/// The words of attribute `key`, each read by `read`; none without the attribute.
fn per_step<T>(
    attrs: &BTreeMap<String, String>,
    key: &str,
    read: fn(&str) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let text = attrs.get(key).map(String::as_str).unwrap_or_default();
    text.split_whitespace().map(read).collect()
}

fn length(word: &str) -> Result<u8, String> {
    word.parse()
        .ok()
        .filter(|n| (1..=MAX_LENGTH).contains(n))
        .ok_or(format!("length {word}: 1 to {MAX_LENGTH}"))
}

fn touch(word: &str) -> Result<Touch, String> {
    match word {
        "n" => Ok(Touch::Normal),
        "g" => Ok(Touch::Ghost),
        "h" => Ok(Touch::Hammer),
        _ => Err(format!("accent {word}: n, g or h")),
    }
}
