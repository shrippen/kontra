//! Sounds of the glossary (LH-LRN-09): every "listen" starts, and rhythm and accents reach the
//! prompt.

use super::*;
use serde_json::Value;

/// The terms with a picture and a sound (Kontra-13).
const TERMS: [&str; 10] = [
    "leersaite",
    "bund",
    "halbton",
    "terz",
    "quinte",
    "oktave",
    "dreiklang",
    "shuffle",
    "hammer-on",
    "ghost-note",
];
/// Prompt times are sums of binary fractions; this is far below a sample.
const EXACT_S: f64 = 1e-9;

/// A core that hears a silent recording, never the microphone.
fn core(name: &str) -> (Core, PathBuf) {
    let dir = temp_dir(name);
    let take = dir.join("take.wav");
    kontra_session::write_mono_wav(&take, &vec![0.0; 48_000], 48_000).unwrap();
    let qa = QaOptions {
        input_file: Some(take),
        laptop_jack: false,
    };
    (Core::new(&dir, qa), dir)
}

fn listen_blocks(core: &Core, id: &str) -> Vec<usize> {
    let entry: Value = core.glossary_json(id).parse().unwrap();
    let blocks = entry["blocks"].as_array().unwrap();
    (0..blocks.len())
        .filter(|&i| blocks[i]["kind"] == "listen")
        .collect()
}

fn prompt(core: &mut Core, id: &str) -> Vec<kontra_session::PromptTone> {
    let block = listen_blocks(core, id)[0];
    core.term_ear(id, block).unwrap();
    core.ear.as_ref().unwrap().question.tones.clone()
}

#[test]
fn every_sounding_term_plays() {
    let (mut core, dir) = core("glossary-play");
    for id in TERMS {
        let blocks = listen_blocks(&core, id);
        assert!(!blocks.is_empty(), "{id} has nothing to listen to");
        for block in blocks {
            core.term_ear(id, block).unwrap();
            assert!(
                !core.ear.as_ref().unwrap().question.tones.is_empty(),
                "{id}"
            );
        }
    }
    core.ear_stop();
    let _ = std::fs::remove_dir_all(dir);
}

/// The labels are fret numbers, the tones are not: in a lower tuning no picture, not a wrong one.
/// Each place is marked once, however often it sounds.
#[test]
fn fret_numbers_name_their_fret_in_every_tuning() {
    let (mut core, dir) = core("glossary-tuning");
    let mut marks = |tuning: &str| -> Vec<String> {
        core.update_settings(|s| s.tuning = TuningPreset::from_key(tuning).unwrap());
        let mut all = Vec::new();
        for id in ["leersaite", "bund", "ghost-note"] {
            let entry: Value = core.glossary_json(id).parse().unwrap();
            for block in entry["blocks"].as_array().unwrap() {
                let places = block["positions"].as_array().into_iter().flatten();
                all.extend(places.map(|p| {
                    let label = p["label"].as_str().unwrap().trim_matches(['(', ')']);
                    assert_eq!(label, p["fret"].to_string(), "{id} in {tuning}");
                    label.to_string()
                }));
            }
        }
        all
    };
    assert_eq!(marks("standard"), ["0", "0", "1", "2", "2", "0"]);
    assert!(marks("half-down").is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn rhythm_and_accents_reach_the_prompt() {
    let (mut core, dir) = core("glossary-rhythm");

    // Shuffle: long, short.
    let tones = prompt(&mut core, "shuffle");
    let long = tones[1].at_s - tones[0].at_s;
    let short = tones[2].at_s - tones[1].at_s;
    assert!((long - 2.0 * short).abs() < EXACT_S, "{tones:?}");

    // Ghost note: quieter and shorter than the struck note before it.
    let tones = prompt(&mut core, "ghost-note");
    assert!(tones[1].velocity < tones[0].velocity, "{tones:?}");
    assert!(tones[1].duration_s < tones[0].duration_s, "{tones:?}");

    // Hammer-on: the struck note holds until the softer second one sounds.
    let tones = prompt(&mut core, "hammer-on");
    let held = tones[0].at_s + tones[0].duration_s;
    assert!((held - tones[1].at_s).abs() < EXACT_S, "{tones:?}");
    assert!(tones[1].velocity < tones[0].velocity, "{tones:?}");

    core.ear_stop();
    let _ = std::fs::remove_dir_all(dir);
}
