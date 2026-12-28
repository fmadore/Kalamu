//! A publication's bibliography (#664) as the files reference managers and LaTeX read, and as a
//! table that says where each reference was read. Every one is made from the references as the
//! researcher left them ([`kalamu_core::bibliography`]), with no model asked and nothing looked
//! up. One they left out is in the table alone; one still to check is written, and counted.
//!
//! - [`bibtex`], [`ris`] and [`csl`] write each reference as its format has it; what a format
//!   cannot hold is counted ([`ReferenceLosses`]) and stays in the table.
//! - [`table`] has a row per reference: its key, its document, the pages and the places on them
//!   it was read from, its cells, and what there is to check.
//!
//! The citation key joins them: a reference has the same one in every file, in its document's
//! own and in a whole job's.

use kalamu_core::bibliography::{DocumentReferences, Listed, ReferenceLosses};
use kalamu_core::{
    CitedReference, ExportDocument, ExportError, ExportFormat, Exporter, ReferencePart, Task,
};

mod bibtex;
mod csl;
mod ris;
mod table;
mod when;
mod work;

pub(crate) use table::json;
pub use table::table;
use work::Work;

/// BibTeX, for LaTeX, Zotero and JabRef: UTF-8, the characters LaTeX gives a meaning escaped.
pub struct BibtexExporter;

/// RIS, for Zotero, EndNote and Mendeley.
pub struct RisExporter;

/// CSL JSON, for Zotero, Pandoc and anything that cites with a CSL style.
pub struct CslJsonExporter;

macro_rules! exporters {
    ($($exporter:ty => $format:expr),*) => {$(
        impl Exporter for $exporter {
            fn format(&self) -> ExportFormat {
                $format
            }

            fn supports(&self, task: Task) -> bool {
                task == Task::Analysis
            }

            fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
                of_document($format, doc)
            }
        }
    )*};
}

exporters! {
    BibtexExporter => ExportFormat::Bibtex,
    RisExporter => ExportFormat::Ris,
    CslJsonExporter => ExportFormat::CslJson
}

/// A document's own file: refused for an analysis that reads no bibliography.
fn of_document(format: ExportFormat, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
    let read = doc
        .references
        .as_ref()
        .ok_or(ExportError::Unsupported("References"))?;
    let included = read.references.iter().filter(|r| !r.left_out);
    Ok(write(format, included)?.bytes)
}

/// References written in one format, with what it could not hold of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenReferences {
    pub bytes: Vec<u8>,
    pub written: u32,
    pub lost: ReferenceLosses,
}

/// `references` in BibTeX, RIS or CSL JSON, in their order: one document's or a whole job's.
pub fn write<'a>(
    format: ExportFormat,
    references: impl IntoIterator<Item = &'a CitedReference>,
) -> Result<WrittenReferences, ExportError> {
    let works: Vec<Work> = references.into_iter().map(Work::of).collect();
    let mut lost = ReferenceLosses::default();
    for work in &works {
        work.count(&mut lost);
    }
    let bytes = match format {
        ExportFormat::Bibtex => bibtex::write(&works, &mut lost),
        ExportFormat::Ris => ris::write(&works, &mut lost),
        ExportFormat::CslJson => csl::write(&works)?,
        _ => return Err(ExportError::Unsupported("References")),
    };
    Ok(WrittenReferences {
        bytes,
        written: works.len() as u32,
        lost,
    })
}

/// A document's references for a text to read: each as it is printed, or as the researcher
/// corrected it, with those they left out gone and a page that could not be read marked in its
/// place. `None` for any other document, and for a bibliography that keeps no printed words.
pub(crate) fn list(doc: &ExportDocument) -> Option<Vec<String>> {
    let read: &DocumentReferences = doc.references.as_ref()?;
    kalamu_core::bibliography::column(doc.setup.prompt.schema.as_ref()?, ReferencePart::Printed)?;
    let lines = read.in_order().into_iter().filter_map(|listed| {
        let line = match listed {
            Listed::Reference(reference) if reference.left_out => return None,
            Listed::Reference(reference) => reference.printed(),
            Listed::Unread(page) => {
                format!(
                    "Page {}: {}",
                    page.piece.label(),
                    crate::not_read(page.reason.as_deref().unwrap_or_default())
                )
            }
        };
        (!line.is_empty()).then_some(line)
    });
    Some(lines.collect())
}
