//! The works a job's publications cite (#664), of every document or of one: gathered as the
//! researcher left them, and written as one file for a reference manager or LaTeX, with the
//! table that says where each was read beside it. No model is called, and nothing is looked up.

use std::path::{Path, PathBuf};

use kalamu_core::bibliography::{DocumentReferences, ReferenceCounts, ReferenceLosses};
use kalamu_core::{AnalysisSchema, ExportFormat, Job, SetupId, SourceId};
use kalamu_engine::{Engine, EngineError};
use kalamu_export::references;

use crate::exports::{Asked, ExportLedger, TableNotWritten, write_table};

/// The formats one file of a job's references is written in, with the ending each is given: the
/// workbook alone, or the workbook beside a file reference managers read.
pub const FILE_FORMATS: [(ExportFormat, &str); 4] = [
    (ExportFormat::Bibtex, "bib"),
    (ExportFormat::Ris, "ris"),
    (ExportFormat::CslJson, "json"),
    (ExportFormat::Xlsx, "xlsx"),
];

/// The format a file named so is written in, by its ending (`.bib`, any case); `None` for any
/// other ending.
pub fn format_of(path: &Path) -> Option<ExportFormat> {
    let ending = path.extension()?.to_str()?.to_lowercase();
    let of = FILE_FORMATS.iter().find(|(_, e)| *e == ending);
    of.map(|(format, _)| *format)
}

/// The references read under a set-up in each of a job's documents, or in `only` one of them,
/// in the job's order.
pub fn read(
    engine: &Engine,
    job: &Job,
    setup: SetupId,
    only: Option<SourceId>,
) -> Result<Vec<DocumentReferences>, EngineError> {
    let documents = job.sources.iter().map(|source| source.id);
    documents
        .filter(|id| only.is_none_or(|only| only == *id))
        .map(|id| engine.references(job.id, setup, id))
        .collect()
}

/// How many references each of a job's documents has under a set-up, in the job's order. A
/// document is let go once counted: a job may hold thousands.
pub fn counted(
    engine: &Engine,
    job: &Job,
    setup: SetupId,
) -> Result<Vec<(SourceId, ReferenceCounts)>, EngineError> {
    let documents = job.sources.iter().map(|source| source.id);
    documents
        .map(|id| Ok((id, engine.references(job.id, setup, id)?.counts)))
        .collect()
}

/// What writing a job's references came to.
#[derive(Debug)]
pub struct WrittenBibliography {
    /// The file chosen first, each with whether it went under another name than the one chosen
    /// ([`write_table`]).
    pub files: Vec<(PathBuf, bool)>,
    /// Those of every document together.
    pub counts: ReferenceCounts,
    /// What the file could not hold of them; nothing for the workbook.
    pub lost: ReferenceLosses,
}

/// Writes the references of `documents`, read with `schema`, at `path` in one of
/// [`FILE_FORMATS`]: those left out in the table alone, those still to check in both.
pub fn write(
    path: &Path,
    format: ExportFormat,
    documents: &[DocumentReferences],
    schema: &AnalysisSchema,
    ledger: &ExportLedger,
) -> Result<WrittenBibliography, TableNotWritten> {
    let table = references::table(documents, schema);
    let (asked, lost) = match format {
        ExportFormat::Xlsx => (Asked::Workbook, ReferenceLosses::default()),
        format => {
            let ending = FILE_FORMATS.iter().find(|(f, _)| *f == format);
            let ending = ending.map_or(format.extension(), |(_, ending)| ending);
            let included = documents
                .iter()
                .flat_map(|document| &document.references)
                .filter(|reference| !reference.left_out);
            let written = references::write(format, included)
                .map_err(|e| TableNotWritten::Made(e.to_string()))?;
            (Asked::File(ending, written.bytes), written.lost)
        }
    };
    Ok(WrittenBibliography {
        files: write_table(path, asked, &table, ledger)?,
        counts: counts(documents),
        lost,
    })
}

/// How many references the documents have together, and what became of them.
pub fn counts(documents: &[DocumentReferences]) -> ReferenceCounts {
    let each = documents.iter().map(|document| document.counts);
    each.fold(ReferenceCounts::default(), ReferenceCounts::and)
}
