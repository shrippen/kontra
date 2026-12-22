//! Where the misses are (ROADMAP F2): the hardest bars and the stretch to practise.

use super::bar_tallies;
use crate::matcher::NoteResult;
use kontra_model::Arrangement;

const HARDEST_BARS: usize = 3;
/// Longest stretch offered for practice: a phrase, short enough to loop.
const HARD_WINDOW_BARS: usize = 4;

#[derive(Clone, Copy)]
struct MissedBar {
    bar: usize,
    misses: u32,
    judged: u32,
}

/// Bars of the arrangement with at least one missed note, in bar order.
fn missed_bars(results: &[NoteResult], arrangement: &Arrangement) -> Vec<MissedBar> {
    bar_tallies(results)
        .into_iter()
        .map(|t| MissedBar {
            bar: t.bar as usize,
            misses: t.judged - t.hits,
            judged: t.judged,
        })
        .filter(|m| m.misses > 0 && m.bar < arrangement.bars.len())
        .collect()
}

pub(super) fn hardest_bars(results: &[NoteResult], arrangement: &Arrangement) -> Vec<usize> {
    // Most missed notes first: 6 of 8 missed is harder than 1 of 1. The share missed breaks ties.
    let share = |m: &MissedBar| f64::from(m.misses) / f64::from(m.judged);
    let mut bars = missed_bars(results, arrangement);
    bars.sort_by(|a, b| {
        b.misses
            .cmp(&a.misses)
            .then(share(b).total_cmp(&share(a)))
            .then(a.bar.cmp(&b.bar))
    });
    bars.into_iter().take(HARDEST_BARS).map(|m| m.bar).collect()
}

/// First and last bar of at most `HARD_WINDOW_BARS` bars in a row with the most misses, cut to
/// bars with misses; the earlier one wins a tie. E.g. misses per bar `4 0 0 0 0 2 2 2` → bars 5 to 7.
/// It never runs over a repeat's jump: "bars 8 to 1" names no place in the score.
pub(super) fn hardest_window(
    results: &[NoteResult],
    arrangement: &Arrangement,
) -> Option<(usize, usize)> {
    let missed = missed_bars(results, arrangement);
    let mut best: Option<(u32, usize, usize)> = None;
    for (i, first) in missed.iter().enumerate() {
        let mut misses = 0;
        let mut last = first.bar;
        let end = printed_end(arrangement, first.bar);
        for m in missed[i..].iter().take_while(|m| m.bar < end) {
            misses += m.misses;
            last = m.bar;
        }
        if best.is_none_or(|(most, _, _)| misses > most) {
            best = Some((misses, first.bar, last));
        }
    }
    best.map(|(_, from, to)| (from, to))
}

/// The bar after the longest window from `first` whose bars stand in a row in the score.
fn printed_end(arrangement: &Arrangement, first: usize) -> usize {
    let bars = arrangement.bars.iter().skip(first).take(HARD_WINDOW_BARS);
    let start = arrangement.bars[first].source_index;
    let in_row = (start..)
        .zip(bars)
        .take_while(|(i, b)| b.source_index == *i);
    first + in_row.count()
}

#[cfg(test)]
mod tests {
    use crate::matcher::{NoteResult, Outcome};
    use crate::summary::Summary;
    use kontra_model::{Arrangement, Instrument, Note, Pitch, TICKS_PER_QUARTER};

    const BEATS: usize = 4;

    /// The window of a run over `bars` bars of four quarters, with `missed[bar]` of the four
    /// notes of each bar missed (bars past `missed` are all hit).
    fn window(bars: usize, missed: &[usize]) -> Option<(usize, usize)> {
        window_of(bars, missed, bars)
    }

    /// The same with the bars from `repeat` on repeating those from the start.
    fn window_of(bars: usize, missed: &[usize], repeat: usize) -> Option<(usize, usize)> {
        let mut arrangement = Arrangement::new("Window", Instrument::default_bass());
        for i in 0..(bars * BEATS) as u64 {
            let note = Note::new(i * TICKS_PER_QUARTER, TICKS_PER_QUARTER, Pitch(28));
            arrangement.notes.push(note);
        }
        arrangement.normalize();
        for (i, bar) in arrangement.bars.iter_mut().enumerate() {
            bar.source_index = (i % repeat) as u32;
        }

        let results: Vec<NoteResult> = (0..bars * BEATS)
            .map(|i| {
                let outcome = if i % BEATS < missed.get(i / BEATS).copied().unwrap_or(0) {
                    Outcome::Missed
                } else {
                    Outcome::Hit
                };
                NoteResult {
                    pass: 0,
                    note: Some(i),
                    bar: Some(i / BEATS),
                    outcome,
                    offset_ms: None,
                    cents: None,
                    position_s: 0.0,
                }
            })
            .collect();
        Summary::from_results(&results, &arrangement).hardest_window
    }

    #[test]
    fn densest_stretch_beats_worst_bar() {
        // Bar 0 alone has 4 misses, bars 6 to 8 have 6.
        assert_eq!(window(12, &[4, 0, 0, 0, 0, 0, 2, 2, 2]), Some((6, 8)));
        // At most four bars.
        assert_eq!(window(8, &[1, 1, 1, 1, 1, 1]), Some((0, 3)));
    }

    #[test]
    fn clean_edges_are_cut() {
        assert_eq!(window(8, &[0, 0, 1, 0, 1]), Some((2, 4)));
    }

    #[test]
    fn earlier_stretch_wins_a_tie() {
        assert_eq!(window(12, &[0, 1, 0, 0, 0, 0, 0, 0, 0, 1]), Some((1, 1)));
    }

    #[test]
    fn short_piece_ends_at_last_bar() {
        assert_eq!(window(2, &[1, 2]), Some((0, 1)));
    }

    #[test]
    fn a_repeat_ends_the_stretch() {
        // Bars 0 to 3 twice; the misses are around the jump.
        assert_eq!(window_of(8, &[0, 0, 1, 1, 1, 0], 4), Some((2, 3)));
    }

    #[test]
    fn clean_run_has_no_window() {
        assert_eq!(window(4, &[]), None);
    }
}
