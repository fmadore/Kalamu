//! Files as they are added to a job or a project: the fingerprint of each, what it is, and what may
//! hurt its reading, all from one opening of it. New job is given folders of thousands.

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use kalamu_core::{
    InputKind, InputWarning, SourceFile, SourceId, StopSignal, TextReading, WarningKind,
};
use sha2::{Digest, Sha256};

use crate::at_once::{parallel, workers};
use crate::ffmpeg::{Ffmpeg, Probe};
use crate::image_source::Shape;
use crate::pdf::PdfSource;
use crate::text_source::{TextSource, extension};
use crate::{MediaError, audio, checks, hash_file, modified_ms, wav};

/// A file read whole that is heavier than this waits for the one before it: several of them held
/// at once would fill a small computer's memory.
const HEAVY: u64 = 64 << 20;

/// Hashes a file and works out what it is. FFmpeg, when there is one, gives the length of
/// recordings and videos; without it, a WAV file's header gives its own.
pub fn inspect(path: &Path, ffmpeg: Option<&Ffmpeg>) -> Result<SourceFile, MediaError> {
    Ok(look_at(path, ffmpeg)?.0)
}

/// Every file of `paths` inspected, with its input checks ([`crate::OpenSource::warnings`], and
/// for a recording what FFmpeg hears of it), in the order given, several at a time. `completed`
/// adds to a source what is known of it elsewhere, its pages' preparations, before it is checked.
pub fn inspect_all(
    paths: &[impl AsRef<Path> + Sync],
    ffmpeg: Option<&Ffmpeg>,
    completed: impl Fn(&mut SourceFile) + Sync,
) -> Vec<Result<(SourceFile, Vec<InputWarning>), MediaError>> {
    let heavy = Mutex::new(());
    let one = |path: &Path| {
        let _alone = is_heavy(path).then(|| heavy.lock().unwrap_or_else(PoisonError::into_inner));
        let (mut source, seen) = look_at(path, ffmpeg)?;
        completed(&mut source);
        let warnings = seen.warnings(&source, ffmpeg);
        Ok((source, warnings))
    };
    let all = parallel(paths, workers(), &StopSignal::default(), |path| {
        let path = path.as_ref();
        // A file a library stops on is refused alone, not with the folder it came in.
        catch_unwind(AssertUnwindSafe(|| one(path))).unwrap_or_else(|_| Err(unreadable(path)))
    });
    all.unwrap_or_else(|_| {
        let lost = paths.iter().map(|path| Err(unreadable(path.as_ref())));
        lost.collect()
    })
}

fn unreadable(path: &Path) -> MediaError {
    MediaError::Read {
        path: path.display().to_string(),
        message: "its reader stopped on it".into(),
    }
}

/// Whether a file is held in memory while it is looked at, and is heavy.
fn is_heavy(path: &Path) -> bool {
    let streamed = matches!(
        InputKind::from_path(path),
        Some(InputKind::Audio | InputKind::Video)
    );
    !streamed && std::fs::metadata(path).is_ok_and(|file| file.len() > HEAVY)
}

/// What was opened to see what a file is, for its checks to be read from.
enum Seen {
    Pdf(Box<PdfSource>),
    Image(Shape),
    /// What there is to say of a text.
    Text(Option<WarningKind>),
    Recording(Option<Probe>),
    /// A file whose job says it cannot be read.
    Nothing,
}

impl Seen {
    fn warnings(self, source: &SourceFile, ffmpeg: Option<&Ffmpeg>) -> Vec<InputWarning> {
        let kinds = match self {
            Self::Pdf(pdf) => checks::pdf_warnings(&pdf),
            Self::Image(shape) => {
                checks::image_warnings(&shape.prepared_by(&source.prepared, &source.sha256))
            }
            Self::Text(warning) => warning.into_iter().collect(),
            Self::Recording(probe) => {
                let path = Path::new(&source.path);
                audio::warnings(path, source.kind, probe.as_ref(), ffmpeg)
            }
            Self::Nothing => Vec::new(),
        };
        kinds
            .into_iter()
            .map(|kind| InputWarning {
                source_id: source.id,
                kind,
            })
            .collect()
    }
}

fn look_at(path: &Path, ffmpeg: Option<&Ffmpeg>) -> Result<(SourceFile, Seen), MediaError> {
    let read_err = |e: std::io::Error| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let kind = InputKind::from_path(path).ok_or(MediaError::UnsupportedKind)?;
    let metadata = std::fs::metadata(path).map_err(read_err)?;
    let (mut page_count, mut dense_pages, mut duration_ms, mut read_as) = (None, None, None, None);
    let (sha256, seen) = match kind {
        InputKind::Pdf | InputKind::Image | InputKind::Text => {
            // Read whole for what it is, so its fingerprint is taken from the same bytes.
            let bytes = std::fs::read(path).map_err(read_err)?;
            let sha256 = hex::encode(Sha256::digest(&bytes));
            let seen = match kind {
                InputKind::Pdf => {
                    let pdf = PdfSource::named(&bytes, path)?;
                    drop(bytes);
                    page_count = Some(pdf.page_count());
                    // How many pages are a newspaper's small print, which an estimate prices as
                    // such whatever the prompt.
                    dense_pages = Some(pdf.dense_pages());
                    read_as = Some(TextReading::PdfByPlace);
                    Seen::Pdf(Box::new(pdf))
                }
                InputKind::Image => match Shape::read(Cursor::new(&bytes), &extension(path)) {
                    Ok(shape) => {
                        page_count = Some(shape.page_count());
                        Seen::Image(shape)
                    }
                    Err(_) => Seen::Nothing,
                },
                _ => {
                    let text = TextSource::open(path)?;
                    // A word processor's file that cannot be read now is read in full once it can.
                    let reading = text.reading_of(&bytes).ok();
                    read_as = reading.or_else(|| text.reading_once_read());
                    Seen::Text(text.warning_of(&bytes))
                }
            };
            (sha256, seen)
        }
        InputKind::Audio | InputKind::Video => {
            let sha256 = hash_file(path)?;
            let probe = audio::probe(path, ffmpeg);
            // A length FFmpeg does not give (none found, or a file whose container does not say
            // it) is left unknown, never zero, so that a recording is never priced as lasting no
            // time; a WAV file's header gives its own.
            duration_ms = probe.as_ref().map(|p| p.duration_ms).filter(|&ms| ms > 0);
            if kind == InputKind::Audio {
                duration_ms = duration_ms.or_else(|| wav::duration_ms(path));
            }
            (sha256, Seen::Recording(probe))
        }
        InputKind::YouTube => (hash_file(path)?, Seen::Nothing),
    };
    let source = SourceFile {
        id: SourceId::new(),
        path: path.display().to_string(),
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        sha256,
        size_bytes: metadata.len(),
        modified_ms: modified_ms(&metadata),
        kind,
        page_count,
        duration_ms,
        split_spreads: false,
        even_out_volume: false,
        dense_pages,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: Vec::new(),
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        read_as,
    };
    Ok((source, seen))
}

#[cfg(test)]
mod tests;
