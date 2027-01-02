//! A subtitle file opened to be imported as a transcript (#674): read once, for its words and
//! its fingerprint alike, and the recording it may be of looked for beside it. What the file
//! says is read in `core` ([`kalamu_core::captions`]).

use std::path::{Path, PathBuf};

use kalamu_core::captions::{self, Captions};
use kalamu_core::{InputKind, SourceFile, SourceId};
use sha2::{Digest, Sha256};

use crate::expand::is_a_programs;
use crate::{MediaError, modified_ms};

/// The file as a source, and the subtitles it holds. Its name does not matter, only what is in
/// it; one with a subtitle that cannot be read is refused, saying which.
pub fn open(path: &Path) -> Result<(SourceFile, Captions), MediaError> {
    let read_err = |e: std::io::Error| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let metadata = std::fs::metadata(path).map_err(read_err)?;
    let bytes = std::fs::read(path).map_err(read_err)?;
    let captions = captions::read(&bytes)?;
    let source = SourceFile {
        id: SourceId::new(),
        path: path.display().to_string(),
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        sha256: hex::encode(Sha256::digest(&bytes)),
        size_bytes: bytes.len() as u64,
        modified_ms: modified_ms(&metadata),
        kind: InputKind::Captions,
        page_count: None,
        duration_ms: Some(captions.span().1),
        split_spreads: false,
        even_out_volume: false,
        dense_pages: None,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: Vec::new(),
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        imported: None,
        imported_ocr: None,
        read_as: Some(captions.read_as),
    };
    Ok((source, captions))
}

/// The recording that lies beside a subtitle file under its name, or its name without what says
/// its language (`interview.fr.srt` beside `interview.mp3`): offered to the researcher, who
/// alone knows whether it is the one. The whole name first, then the first in order.
pub fn recording_beside(path: &Path) -> Option<PathBuf> {
    let whole = stem(path)?;
    let short = whole
        .rsplit_once('.')
        .filter(|(name, said)| !name.is_empty() && says_a_language(said))
        .map(|(name, _)| name.to_string());
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty());
    let mut recordings: Vec<PathBuf> = std::fs::read_dir(folder.unwrap_or(Path::new(".")))
        .ok()?
        .flatten()
        .filter(|entry| !is_a_programs(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .filter(|path| {
            matches!(
                InputKind::from_path(path),
                Some(InputKind::Audio | InputKind::Video)
            )
        })
        .collect();
    recordings.sort();
    let named = |wanted: &str| {
        let found = recordings
            .iter()
            .find(|r| stem(r).as_deref() == Some(wanted));
        found.filter(|path| path.is_file()).cloned()
    };
    named(&whole).or_else(|| named(&short?))
}

/// A file's name without its extension, letter case aside.
fn stem(path: &Path) -> Option<String> {
    Some(path.file_stem()?.to_string_lossy().to_lowercase())
}

/// Whether the end of a name is a language's code, with its region or script (`fr`, `pt-br`,
/// `zh_hans`): the only word a subtitle file's name has that its recording's has not.
fn says_a_language(said: &str) -> bool {
    let mut parts = said.split(['-', '_']);
    let letters = |part: &str| part.chars().all(|c| c.is_ascii_alphabetic());
    parts
        .next()
        .is_some_and(|code| matches!(code.len(), 2 | 3) && letters(code))
        && parts.all(|part| matches!(part.len(), 2..=4) && part.chars().all(char::is_alphanumeric))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use kalamu_core::captions::CaptionFormat;

    const SRT: &str = "1\r\n00:00:01,000 --> 00:00:03,500\r\nBonjour à tous.\r\n";

    #[test]
    fn a_subtitle_file_is_a_source_that_says_what_it_held() {
        let dir = tempfile::tempdir().unwrap();
        // Its first words say what it is, whatever its name.
        let path = dir.path().join("entretien.vtt");
        std::fs::write(&path, SRT).unwrap();
        let (source, captions) = open(&path).unwrap();
        assert_eq!(captions.format, CaptionFormat::Srt);
        assert_eq!(captions.cues.len(), 1);
        assert_eq!(source.kind, InputKind::Captions);
        assert_eq!(source.file_name, "entretien.vtt");
        assert_eq!(source.duration_ms, Some(3_500));
        assert_eq!(source.size_bytes, SRT.len() as u64);
        assert_eq!(source.sha256, crate::hash_file(&path).unwrap());
        assert!(crate::check_unchanged(&source).is_ok());
    }

    #[test]
    fn a_subtitle_file_that_cannot_be_read_says_where() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.srt");
        std::fs::write(
            &path,
            format!("{SRT}\r\n2\r\n00:00:0x,000 --> 00:00:05,000\r\nOui."),
        )
        .unwrap();
        let refused = open(&path).unwrap_err();
        assert!(matches!(refused, MediaError::Captions(_)));
        assert!(
            refused.to_string().starts_with("subtitle 2, line 6"),
            "{refused}"
        );
        assert!(matches!(
            open(&dir.path().join("none.srt")),
            Err(MediaError::Read { .. })
        ));
    }

    #[test]
    fn the_recording_of_the_same_name_is_found_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        for name in [
            "Entretien 3.mp3",
            "Entretien 3.pdf",
            "._Entretien 3.aac",
            "talk.v2.mp4",
            "talk.mov",
            "talk.wav",
        ] {
            std::fs::write(at(name), b"bytes").unwrap();
        }
        let beside = |name: &str| recording_beside(&at(name));
        assert_eq!(beside("entretien 3.srt"), Some(at("Entretien 3.mp3")));
        assert_eq!(beside("entretien 3.fr.vtt"), Some(at("Entretien 3.mp3")));
        assert_eq!(beside("entretien 3.pt-BR.srt"), Some(at("Entretien 3.mp3")));
        assert_eq!(beside("talk.v2.srt"), Some(at("talk.v2.mp4")));
        assert_eq!(beside("talk.en.srt"), Some(at("talk.mov")));
        // Another word at its end is not a language's: another recording's, perhaps.
        assert_eq!(beside("talk.part.srt"), None);
        assert_eq!(beside("talk.v3.srt"), None);
        assert_eq!(beside("entretien.srt"), None);
    }
}
