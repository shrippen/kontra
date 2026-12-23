//! Content layer: imports Guitar Pro (3-8), MIDI, MusicXML and MuseScore files into `Arrangement`s and
//! generates tabs for notes without string and fret.
//!
//! ```text
//! import_file / import_bytes ─→ ImportResult ─tracks()/suggested()─→ arrangement(track)
//!                                                                      └→ assign_tab
//! ```
//! Malformed input yields an `ImportError`, never a panic.

mod build;
mod bytes;
mod error;
pub mod exercise;
mod gp;
mod harmonic;
pub mod lesson;
mod midi;
mod mscx;
mod musicxml;
mod package;
#[cfg(feature = "schema")]
mod schema;
mod score;
mod swing;
mod tab;
mod transpose;
mod unroll;
mod xml;
mod zip;

pub use error::ImportError;
pub use package::{
    read_package, write_package, Manifest, Package, PackageBacking, PackageLoop,
    PACKAGE_AUDIO_MAX_BYTES, PACKAGE_FORMAT, PACKAGE_VERSION,
};
#[cfg(feature = "schema")]
pub use schema::json_schemas;
pub use tab::assign_tab;
pub use transpose::{transpose, TRANSPOSE_MAX};

use kontra_model::Arrangement;
use score::Score;
use std::io::Read;
use std::path::Path;

/// Files larger than this are refused before reading (scores are kilobytes to a few MB).
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const GP_MAGIC: &[u8] = b"FICHIER GUITAR PRO";
const MIDI_MAGIC: &[u8] = b"MThd";
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
const GP7_SCORE: &str = "Content/score.gpif";
const MSCX_SUFFIX: &str = ".mscx";
/// Bytes searched for a MusicXML root element.
const XML_SNIFF: usize = 4096;
/// The extension that names MusicXML but also every other XML file.
const PLAIN_XML: &str = "xml";
/// Root elements of MusicXML, with the `<`.
const ROOTS: [&[u8]; 2] = [b"<score-partwise", b"<score-timewise"];

/// Supported file formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// Guitar Pro 3, 4, 5 (`.gp3`, `.gp4`, `.gp5`).
    GuitarPro,
    /// Guitar Pro 6 (`.gpx`).
    GuitarPro6,
    /// Guitar Pro 7 and 8 (`.gp`).
    GuitarPro7,
    /// Standard MIDI file (`.mid`, `.midi`).
    Midi,
    /// Uncompressed MusicXML (`.musicxml`, `.xml`).
    MusicXml,
    /// Compressed MusicXML (`.mxl`).
    MusicXmlZip,
    /// MuseScore 3 or 4, uncompressed (`.mscx`).
    MuseScore,
    /// MuseScore 3 or 4 (`.mscz`), what MuseScore saves by default.
    MuseScoreZip,
}

impl FileKind {
    /// Every extension the importer reads, lower case: the one list behind
    /// [`FileKind::from_extension`], the folder import and the open dialog.
    pub const EXTENSIONS: &'static [(&'static str, FileKind)] = &[
        ("gp3", FileKind::GuitarPro),
        ("gp4", FileKind::GuitarPro),
        ("gp5", FileKind::GuitarPro),
        ("gpx", FileKind::GuitarPro6),
        ("gp", FileKind::GuitarPro7),
        ("mid", FileKind::Midi),
        ("midi", FileKind::Midi),
        ("kar", FileKind::Midi),
        ("musicxml", FileKind::MusicXml),
        ("xml", FileKind::MusicXml),
        ("mxl", FileKind::MusicXmlZip),
        ("mscx", FileKind::MuseScore),
        ("mscz", FileKind::MuseScoreZip),
    ];

    /// Kind from the file extension, case-insensitive.
    pub fn from_extension(extension: &str) -> Option<FileKind> {
        let extension = extension.to_ascii_lowercase();
        Self::EXTENSIONS
            .iter()
            .find(|(known, _)| *known == extension)
            .map(|(_, kind)| *kind)
    }

    /// Kind of the file at `path` as far as a folder walk needs it: by extension, but a plain
    /// `.xml` only if its start says MusicXML (most XML files are not). Reads at most
    /// `XML_SNIFF` bytes; a file that cannot be read counts by its extension.
    pub fn of_file(path: &Path) -> Option<FileKind> {
        let extension = path.extension()?.to_str()?;
        let kind = Self::from_extension(extension)?;
        if !extension.eq_ignore_ascii_case(PLAIN_XML) {
            return Some(kind);
        }
        let mut head = Vec::new();
        // Unreadable: the extension decides, so the import names the file and the reason.
        let read = std::fs::File::open(path)
            .and_then(|file| file.take(XML_SNIFF as u64).read_to_end(&mut head));
        if read.is_err() {
            return Some(kind);
        }
        has_musicxml_root(&head).then_some(kind)
    }

    /// Kind from the first bytes; zip archives are told apart by their content.
    fn sniff(data: &[u8]) -> Option<FileKind> {
        if data.get(1..).is_some_and(|d| d.starts_with(GP_MAGIC)) {
            return Some(FileKind::GuitarPro);
        }
        if data.starts_with(b"BCFZ") || data.starts_with(b"BCFS") {
            return Some(FileKind::GuitarPro6);
        }
        if data.starts_with(MIDI_MAGIC) {
            return Some(FileKind::Midi);
        }
        if data.starts_with(ZIP_MAGIC) {
            let archive = zip::Zip::open(data).ok()?;
            if archive.names().any(|n| n == GP7_SCORE) {
                return Some(FileKind::GuitarPro7);
            }
            if archive.names().any(|n| n.ends_with(MSCX_SUFFIX)) {
                return Some(FileKind::MuseScoreZip);
            }
            return Some(FileKind::MusicXmlZip);
        }
        let head = String::from_utf8_lossy(&data[..data.len().min(XML_SNIFF)]).into_owned();
        if head.contains("<score-partwise") || head.contains("<score-timewise") {
            return Some(FileKind::MusicXml);
        }
        if head.contains("<museScore") {
            return Some(FileKind::MuseScore);
        }
        None
    }
}

/// Whether the root element in `head` is `score-partwise` or `score-timewise`: after a byte
/// order mark, an XML declaration, comments and a DOCTYPE, which are skipped.
fn has_musicxml_root(head: &[u8]) -> bool {
    let mut rest = head.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(head);
    loop {
        rest = rest.trim_ascii_start();
        let end = if rest.starts_with(b"<?") {
            find(rest, b"?>")
        } else if rest.starts_with(b"<!--") {
            find(rest, b"-->")
        } else if rest.starts_with(b"<!DOCTYPE") {
            doctype_end(rest)
        } else {
            break;
        };
        let Some(end) = end else {
            return false;
        };
        rest = &rest[end..];
    }
    ROOTS.iter().any(|root| {
        rest.strip_prefix(*root)
            .and_then(|after| after.first())
            .is_some_and(|c| c.is_ascii_whitespace() || *c == b'>' || *c == b'/')
    })
}

/// Index after the first `needle` in `hay`.
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + needle.len())
}

/// Index after the `>` that closes a DOCTYPE; one with an internal subset (`[ ... ]`) ends
/// after the `]`.
fn doctype_end(doctype: &[u8]) -> Option<usize> {
    let close = doctype.iter().position(|b| *b == b'>')?;
    let Some(open) = doctype
        .iter()
        .position(|b| *b == b'[')
        .filter(|o| *o < close)
    else {
        return Some(close + 1);
    };
    let subset_end = open + doctype[open..].iter().position(|b| *b == b']')?;
    let close = subset_end + doctype[subset_end..].iter().position(|b| *b == b'>')?;
    Some(close + 1)
}

/// One track (part) of an imported file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackInfo {
    name: String,
    is_bass: bool,
    strings: usize,
    percussion: bool,
}

impl TrackInfo {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Guess from name, MIDI program, tuning and register.
    pub fn is_bass(&self) -> bool {
        self.is_bass
    }

    /// Strings in the file's tuning; 0 when the format has no tab information.
    pub fn strings(&self) -> usize {
        self.strings
    }

    /// A drum part (MIDI channel 10, MusicXML percussion): nothing to play on a bass.
    pub fn is_percussion(&self) -> bool {
        self.percussion
    }
}

/// A parsed file: lists its tracks and builds an arrangement for the chosen one.
#[derive(Debug, Clone)]
pub struct ImportResult {
    score: Score,
    tracks: Vec<TrackInfo>,
    suggested: Option<usize>,
}

impl ImportResult {
    fn new(score: Score) -> Result<ImportResult, ImportError> {
        if score.parts.iter().all(|p| p.notes().next().is_none()) {
            return Err(ImportError::Empty);
        }
        let scores: Vec<i32> = score.parts.iter().map(build::bass_score).collect();
        let tracks = score
            .parts
            .iter()
            .zip(&scores)
            .map(|(part, value)| TrackInfo {
                name: part.name.clone(),
                is_bass: *value >= build::BASS_THRESHOLD,
                strings: part.tuning.len(),
                percussion: part.percussion,
            })
            .collect();

        // Highest score wins; ties go to the first track.
        let mut suggested: Option<usize> = None;
        for (index, value) in scores.iter().enumerate() {
            if *value < build::BASS_THRESHOLD {
                continue;
            }
            if suggested.is_none_or(|best| *value > scores[best]) {
                suggested = Some(index);
            }
        }
        Ok(ImportResult {
            score,
            tracks,
            suggested,
        })
    }

    pub fn title(&self) -> &str {
        &self.score.title
    }

    pub fn artist(&self) -> &str {
        &self.score.artist
    }

    pub fn tracks(&self) -> &[TrackInfo] {
        &self.tracks
    }

    /// The track most likely to be the bass, if any looks like one.
    pub fn suggested(&self) -> Option<usize> {
        self.suggested
    }

    /// Whether `track` brings its own tuning; without one the app may use the player's instrument.
    pub fn has_tuning(&self, track: usize) -> bool {
        self.score.parts.get(track).is_some_and(build::has_tuning)
    }

    /// Linear arrangement of `track` with repeats unrolled and tab filled in.
    pub fn arrangement(&self, track: usize) -> Result<Arrangement, ImportError> {
        build::arrangement(&self.score, track)
    }
}

/// Reads and parses a file; the format comes from its content, else its extension.
pub fn import_file(path: &Path) -> Result<ImportResult, ImportError> {
    let size = std::fs::metadata(path)?.len();
    if size > MAX_FILE_BYTES {
        return Err(ImportError::TooLarge(size));
    }
    let data = std::fs::read(path)?;
    let by_extension = path
        .extension()
        .and_then(|e| e.to_str())
        .and_then(FileKind::from_extension);
    let kind = FileKind::sniff(&data)
        .or(by_extension)
        .ok_or(ImportError::UnknownFormat)?;
    import_bytes(&data, kind)
}

/// Parses file content of a known kind.
pub fn import_bytes(data: &[u8], kind: FileKind) -> Result<ImportResult, ImportError> {
    let mut score = match kind {
        FileKind::GuitarPro => gp::binary::parse(data)?,
        FileKind::GuitarPro6 => gp::gpx(data)?,
        FileKind::GuitarPro7 => gp::gp7(data)?,
        FileKind::Midi => midi::parse(data)?,
        FileKind::MusicXml => musicxml::parse(data)?,
        FileKind::MusicXmlZip => musicxml::parse_mxl(data)?,
        FileKind::MuseScore => mscx::parse(data)?,
        FileKind::MuseScoreZip => mscx::parse_mscz(data)?,
    };
    swing::apply(&mut score);
    ImportResult::new(score)
}
