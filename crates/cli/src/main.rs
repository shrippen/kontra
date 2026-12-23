//! `kontra-cli`: Kontra's functions on the command line, for development, QA and scripting.
//! Talks only to `kontra-session` (the layer below the UI).

mod args;
mod baseline;
mod check;
mod chords;
mod course;
mod double_stops;
mod ends;
mod korpus;
mod live;
mod misses;
mod plugins;
mod strings;
mod tab;

use args::{Cli, Command};
use clap::Parser;
use kontra_model::{InputSource, Instrument, InstrumentKind, Tuning};
use kontra_session as session;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Devices => devices(),
        Command::Import(a) => import(&a),
        Command::Analyze(a) => analyze(&a),
        Command::Score(a) => score(&a),
        Command::Korpus(a) => korpus::run(&a),
        Command::Practice(a) => live::practice(&a),
        Command::Tune(a) => live::tune(&a),
        Command::Render(a) => render(&a),
        Command::Soak(a) => soak(&a),
        Command::Exercises(a) => exercises(&a),
        Command::Check(a) => check::run(&a),
        Command::Course(a) => course::run(&a),
        Command::Schemas(a) => schemas(&a),
        Command::Piece(a) => piece(&a),
        Command::Plugins(a) => plugins::run(&a),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("kontra-cli: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Errors are shown to people, so they are plain strings.
pub(crate) type CliResult = Result<(), String>;

fn devices() -> CliResult {
    for direction in [
        kontra_model::Direction::Input,
        kontra_model::Direction::Output,
    ] {
        println!("{direction:?}:");
        let list = session::list_devices(direction);
        if list.is_empty() {
            println!("  (none found)");
        }
        for d in list {
            let mark = if d.is_default { "*" } else { " " };
            // An interface without PipeWire node, opened through ALSA directly.
            let route = if d.past_pipewire {
                "  (ALSA, no PipeWire node)"
            } else {
                ""
            };
            println!(
                "{mark} {} — {:?}, {} Hz, {} ch  [{}]{route}",
                d.name, d.connection, d.sample_rate, d.channels, d.id
            );
        }
    }
    Ok(())
}

pub(crate) fn instrument(strings: u8, fretless: bool) -> Result<Instrument, String> {
    let tuning = match strings {
        4 => Tuning::bass4_standard(),
        5 => Tuning::bass5_standard(),
        6 => Tuning::bass6_standard(),
        other => return Err(format!("{other} strings are not supported (4, 5 or 6)")),
    };
    let kind = if fretless {
        InstrumentKind::Fretless
    } else {
        InstrumentKind::Fretted
    };
    Instrument::new(kind, tuning, 24).map_err(|e| e.to_string())
}

pub(crate) fn source(laptop_jack: bool) -> InputSource {
    if laptop_jack {
        InputSource::LaptopJack
    } else {
        InputSource::Line
    }
}

pub(crate) fn load_arrangement(
    path: &std::path::Path,
    track: Option<usize>,
) -> Result<kontra_model::Arrangement, String> {
    let imported = session::import_file(path).map_err(|e| e.to_string())?;
    let track = track
        .or_else(|| imported.suggested())
        .ok_or("no bass track found; choose one with --track (see `import`)")?;
    imported.arrangement(track).map_err(|e| e.to_string())
}

fn import(a: &args::ImportArgs) -> CliResult {
    let imported = session::import_file(&a.file).map_err(|e| e.to_string())?;
    println!("{} — {}", imported.title(), imported.artist());
    for (i, t) in imported.tracks().iter().enumerate() {
        let bass = if t.is_bass() { "bass" } else { "" };
        let pick = if imported.suggested() == Some(i) {
            "→"
        } else {
            " "
        };
        println!("{pick} [{i}] {} ({} strings) {bass}", t.name(), t.strings());
    }
    let Some(track) = a.track.or_else(|| imported.suggested()) else {
        return Err("no bass track recognized; choose one with --track".into());
    };
    let arrangement = imported.arrangement(track).map_err(|e| e.to_string())?;
    println!(
        "track {track}: {} notes, {} bars, {:.1} s, tempo {:.0} BPM, tuning {}",
        arrangement.notes.len(),
        arrangement.bars.len(),
        arrangement.duration_s(),
        arrangement.tempo.bpm_at(0),
        arrangement
            .instrument
            .tuning
            .strings
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    print!("{}", tab::render(&arrangement, a.bars));
    if let Some(out) = &a.json {
        let text = serde_json::to_string_pretty(&arrangement).map_err(|e| e.to_string())?;
        std::fs::write(out, text).map_err(|e| format!("{}: {e}", out.display()))?;
        println!("written: {}", out.display());
    }
    Ok(())
}

/// Writes the bundled exercise set (LH-BIB-08); `testdata/exercises` is its checked-in output.
fn exercises(a: &args::ExercisesArgs) -> CliResult {
    for (level, file, exercise) in kontra_session::exercise::bundled() {
        let dir = a.dir.join(level);
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = dir.join(file);
        std::fs::write(&path, &exercise.midi).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("{}", path.display());
    }
    Ok(())
}

/// Writes the JSON Schemas of package and course files (W8); `schema/` is the checked-in output.
fn schemas(a: &args::SchemasArgs) -> CliResult {
    std::fs::create_dir_all(&a.dir).map_err(|e| format!("{}: {e}", a.dir.display()))?;
    for (name, text) in session::json_schemas().map_err(|e| e.to_string())? {
        let path = a.dir.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("{}", path.display());
    }
    Ok(())
}

/// Renders a piece plan (LH-BIB-14) to a MIDI file, to try a plan by hand.
fn piece(a: &args::PieceArgs) -> CliResult {
    let text =
        std::fs::read_to_string(&a.plan).map_err(|e| format!("{}: {e}", a.plan.display()))?;
    let level = session::exercise::Level::from_key(&a.level)
        .ok_or_else(|| format!("unknown level '{}'", a.level))?;
    let exercise =
        session::exercise::render_piece_json(&text, level, a.seed).map_err(|errors| {
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        })?;
    std::fs::write(&a.out, &exercise.midi).map_err(|e| format!("{}: {e}", a.out.display()))?;
    println!("{}", a.out.display());
    Ok(())
}

fn render(a: &args::RenderArgs) -> CliResult {
    let mut arrangement = load_arrangement(&a.score, a.track)?;
    if a.call_response {
        arrangement = answers(&arrangement)?;
    }
    if a.ring {
        ring(&mut arrangement);
    }
    let mistakes = session::Mistakes {
        offset_ms: a.offset_ms,
        wrong_every: a.wrong_every,
        miss_every: a.miss_every,
        detune_cents: a.detune_cents,
        playing: if a.techniques {
            session::Playing::Articulated {
                plain_every: a.plain_every,
            }
        } else {
            session::Playing::Plucked
        },
        ..Default::default()
    };
    let samples = session::render_performance(&arrangement, a.speed, a.lead_in, mistakes, 48_000);
    session::write_mono_wav(&a.out, &samples, 48_000).map_err(|e| e.to_string())?;
    println!(
        "written: {} ({:.1} s)",
        a.out.display(),
        samples.len() as f64 / 48_000.0
    );
    Ok(())
}

/// Unmuted playing (J-B8): every note sounds up to the next one, over the rests.
fn ring(arrangement: &mut kontra_model::Arrangement) {
    let starts: Vec<u64> = arrangement.notes.iter().map(|n| n.start_ticks).collect();
    for note in &mut arrangement.notes {
        // The next later start: notes of a chord ring together (review #336).
        let Some(next) = starts.iter().find(|s| **s > note.start_ticks) else {
            continue;
        };
        note.duration_ticks = next - note.start_ticks;
    }
}

/// The player's part of call and response: the answers alone, as through a cable.
fn answers(arrangement: &kontra_model::Arrangement) -> Result<kontra_model::Arrangement, String> {
    let mut out = session::call_and_response(arrangement)
        .ok_or("no call and response: the piece needs chord symbols and four bars")?;
    let notes = std::mem::take(&mut out.notes);
    out.notes = notes
        .into_iter()
        .filter(|n| !out.in_call(n.start_ticks))
        .collect();
    Ok(out)
}

/// LH-NF-04: plays for `minutes` and fails above `max_xruns` dropouts.
fn soak(a: &args::SoakArgs) -> CliResult {
    let arrangement = load_arrangement(&a.score, None)?;
    let output = match a.output.as_str() {
        "null" => kontra_model::NULL_DEVICE,
        id => id,
    };
    println!(
        "soak: {:.1} min at {:.0} % on {output} …",
        a.minutes,
        a.speed * 100.0
    );
    let report = run_soak(
        arrangement,
        a.backing.as_deref(),
        a.speed,
        a.minutes,
        Some(output),
    )?;
    println!(
        "xruns: {} in {:.1} min ({} passes)",
        report.xruns,
        report.seconds / 60.0,
        report.passes
    );
    if report.xruns > a.max_xruns {
        return Err(format!("{} xruns (allowed {})", report.xruns, a.max_xruns));
    }
    Ok(())
}

/// Loops `arrangement` for `minutes` with a backing (default: a synthetic performance of it)
/// on `output` (`None`: the default device).
pub(crate) fn run_soak(
    arrangement: kontra_model::Arrangement,
    backing: Option<&std::path::Path>,
    speed: f64,
    minutes: f64,
    output: Option<&str>,
) -> Result<session::SoakReport, String> {
    const RATE: u32 = 48_000;
    let generated = std::env::temp_dir().join(format!("kontra-soak-{}.wav", std::process::id()));
    let backing = match backing {
        Some(path) => path.to_path_buf(),
        None => {
            let samples = session::render_performance(
                &arrangement,
                1.0,
                0.0,
                session::Mistakes::default(),
                RATE,
            );
            session::write_mono_wav(&generated, &samples, RATE).map_err(|e| e.to_string())?;
            generated.clone()
        }
    };
    let report = session::soak(arrangement, Some(&backing), speed, minutes * 60.0, output);
    let _ = std::fs::remove_file(&generated);
    report.map_err(|e| e.to_string())
}

fn analyze(a: &args::AnalyzeArgs) -> CliResult {
    let instrument = instrument(a.strings, a.fretless)?;
    let notes = session::analyze_file(&a.file, &instrument, source(a.laptop_jack), a.laptop_jack)
        .map_err(|e| e.to_string())?;
    if a.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&notes).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    println!(
        "{:>9}  {:<5} {:>7}  {:>5}  {:>7}",
        "onset s", "note", "cents", "conf", "level"
    );
    for n in &notes {
        let pitch = kontra_model::Pitch(n.midi.round().clamp(0.0, 127.0) as u8);
        let cents = (n.midi - n.midi.round()) * 100.0;
        println!(
            "{:>9.3}  {:<5} {:>+7.1}  {:>5.2}  {:>5.1} dB",
            n.onset_s,
            pitch.to_string(),
            cents,
            n.confidence,
            n.level_db
        );
    }
    println!("{} notes", notes.len());
    Ok(())
}

fn score(a: &args::ScoreArgs) -> CliResult {
    let arrangement = load_arrangement(&a.score, a.track)?;
    let notes = session::analyze_file(
        &a.recording,
        &arrangement.instrument,
        source(a.laptop_jack),
        a.laptop_jack,
    )
    .map_err(|e| e.to_string())?;
    let mut settings =
        session::ScoreSettings::defaults(arrangement.instrument.kind, source(a.laptop_jack));
    settings.strictness = a.strictness.into();
    settings.latency_ms = a.latency_ms;
    let scored = session::score_notes(
        &arrangement,
        &notes,
        session::Mode::Song,
        settings,
        a.speed,
        a.offset,
    );
    print_summary(&scored.summary, &arrangement);
    Ok(())
}

pub(crate) fn print_summary(s: &session::Summary, arrangement: &kontra_model::Arrangement) {
    println!(
        "hit rate {:.0} %  ({} of {}; {} wrong, {} missed, {} extra)",
        s.hit_rate * 100.0,
        s.hits,
        s.judged,
        s.wrong,
        s.missed,
        s.extra
    );
    if let (Some(mean), Some(spread)) = (s.told_mean_ms(), s.told_spread_ms()) {
        let tendency = if mean < -5.0 {
            format!("mostly {:.0} ms early", -mean)
        } else if mean > 5.0 {
            format!("mostly {mean:.0} ms late")
        } else {
            "on time".to_string()
        };
        println!("timing: {tendency}, spread ±{spread:.0} ms");
    }
    if let Some(i) = s.intonation {
        println!(
            "intonation: {:+.1} cents on average, spread ±{:.1}",
            i.mean_cent, i.spread_cent
        );
    }
    let max = s.histogram.counts.iter().copied().max().unwrap_or(0).max(1);
    for (i, count) in s.histogram.counts.iter().enumerate() {
        let from = s.histogram.first_bin_ms + i as f64 * s.histogram.bin_ms;
        let bar = "█".repeat((*count as usize * 30).div_ceil(max as usize));
        println!("  {from:>+5.0} ms {bar} {count}");
    }
    if !s.hardest_bars.is_empty() {
        let bars: Vec<String> = s
            .hardest_bars
            .iter()
            .map(|b| {
                arrangement
                    .bars
                    .get(*b)
                    .map_or(b + 1, |bar| bar.source_index as usize + 1)
                    .to_string()
            })
            .collect();
        println!("hardest bars: {}", bars.join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROOVE: [&str; 6] = [
        "..",
        "..",
        "testdata",
        "exercises",
        "1 Einstieg",
        "47 Groove Viertel I-IV-V in A (70 BPM).mid",
    ];

    const STACCATO: [&str; 6] = [
        "..",
        "..",
        "testdata",
        "exercises",
        "8 Technik",
        "151 Groove Staccato auf einem Akkord in E (75 BPM).mid",
    ];

    /// J-B8 input: unmuted, every note sounds up to the next one, over the rests.
    #[test]
    fn ringing_holds_each_note_to_the_next() {
        let score: std::path::PathBuf = std::iter::once(env!("CARGO_MANIFEST_DIR"))
            .chain(STACCATO)
            .collect();
        let mut arrangement = load_arrangement(&score, None).unwrap();
        let rests = arrangement
            .notes
            .windows(2)
            .filter(|w| w[0].start_ticks + w[0].duration_ticks < w[1].start_ticks)
            .count();
        assert!(rests > 0, "the score has rests to ring into");

        ring(&mut arrangement);
        for w in arrangement.notes.windows(2) {
            assert_eq!(w[0].start_ticks + w[0].duration_ticks, w[1].start_ticks);
        }
    }

    /// Review #336: both notes of a chord ring up to the next later note.
    #[test]
    fn ringing_holds_chords_too() {
        use kontra_model::{Instrument, Note, Pitch, TICKS_PER_QUARTER};
        let mut a = kontra_model::Arrangement::new("Chord", Instrument::default_bass());
        a.notes.push(Note::new(0, TICKS_PER_QUARTER / 2, Pitch(28)));
        a.notes.push(Note::new(0, TICKS_PER_QUARTER / 2, Pitch(35)));
        a.notes.push(Note::new(
            4 * TICKS_PER_QUARTER,
            TICKS_PER_QUARTER,
            Pitch(28),
        ));
        a.normalize();

        ring(&mut a);
        assert_eq!(a.notes[0].duration_ticks, 4 * TICKS_PER_QUARTER);
        assert_eq!(a.notes[1].duration_ticks, 4 * TICKS_PER_QUARTER);
    }

    /// J-C12 input: the answers sound, the calls stay silent.
    #[test]
    fn answers_leave_the_calls_silent() {
        let score: std::path::PathBuf = std::iter::once(env!("CARGO_MANIFEST_DIR"))
            .chain(GROOVE)
            .collect();
        let arrangement = load_arrangement(&score, None).unwrap();
        let out = answers(&arrangement).unwrap();

        assert!(!out.calls.is_empty());
        assert!(!out.notes.is_empty());
        assert!(out.notes.iter().all(|n| !out.in_call(n.start_ticks)));
    }
}
