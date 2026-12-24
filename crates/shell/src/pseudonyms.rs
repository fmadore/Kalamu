//! A document's pseudonymised copy (#214) as both shells make it: the project chooses the text
//! a document is read in, the engine reads it (corrections and speakers' names applied, nothing
//! frozen), the dictionary replaces. The copy is made each time it is asked for and never
//! stored; only the replacements and the names left as written are, in the dictionary's tables,
//! which no project file carries. The copy's file holds its text alone: no `provenance.json`,
//! which would name the original file.

use kalamu_core::{DictionaryError, DocumentId, EntryId, ProjectId};
use kalamu_dictionary::{Dictionary, PseudonymisedCopy};
use kalamu_engine::Engine;
use kalamu_projects::{Projects, TextOf};
use serde::Serialize;
use ts_rs::TS;

use super::projects::NotRead;

/// A document's pseudonymised copy, or why there is none yet.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum PseudonymisedDocument {
    Ready {
        copy: PseudonymisedCopy,
    },
    /// Read more than once, with no reading preferred: the researcher chooses one first.
    Undecided,
    /// Nothing has been read into text from it yet.
    NoText,
}

/// The text a document is read in, with its title.
pub enum Read {
    Text { title: String, text: String },
    Undecided,
    NoText,
}

/// The text `document` is read in: its preferred (or only) result's corrected text, or its own
/// words when it is a text file nothing has read.
pub fn read(
    projects: &Projects,
    engine: &Engine,
    project: ProjectId,
    document: DocumentId,
) -> Result<Read, NotRead> {
    let Some(chosen) = projects.document_texts(project, &[document])?.pop() else {
        return Ok(Read::NoText);
    };
    let text = match chosen.text {
        TextOf::Result {
            job_id,
            setup_id,
            source_id,
        } => engine.corrected_text(job_id, setup_id, source_id)?,
        TextOf::Own(source) => engine.own_text(&source)?,
        TextOf::Undecided => return Ok(Read::Undecided),
        TextOf::Nothing => return Ok(Read::NoText),
    };
    if text.trim().is_empty() {
        return Ok(Read::NoText);
    }
    Ok(Read::Text {
        title: chosen.title,
        text,
    })
}

/// The text of a document whose copy was shown: refused when there is none any more.
fn shown_text(
    projects: &Projects,
    engine: &Engine,
    project: ProjectId,
    document: DocumentId,
) -> Result<String, NotRead> {
    match read(projects, engine, project, document)? {
        Read::Text { text, .. } => Ok(text),
        Read::Undecided | Read::NoText => Err(DictionaryError::CopyChanged.into()),
    }
}

/// A document's pseudonymised copy, the names the researcher left as written on its text kept
/// as written.
pub fn document(
    projects: &Projects,
    engine: &Engine,
    dictionary: &Dictionary,
    project: ProjectId,
    document: DocumentId,
) -> Result<PseudonymisedDocument, NotRead> {
    Ok(match read(projects, engine, project, document)? {
        Read::Text { title, text } => PseudonymisedDocument::Ready {
            copy: dictionary.pseudonymise(project, document, &title, &text)?,
        },
        Read::Undecided => PseudonymisedDocument::Undecided,
        Read::NoText => PseudonymisedDocument::NoText,
    })
}

/// Leaves a name of a document's copy as written (`leave`), or replaces it again, and keeps
/// the choice: the name starting at the byte `at` of the text whose fingerprint is `sha256`,
/// found as `entry` and written `written`, as the copy shown placed it. Refused when the text
/// or the dictionary no longer place that name there.
#[allow(clippy::too_many_arguments)] // the name's place, each part its own argument
pub fn leave_as_written(
    projects: &Projects,
    engine: &Engine,
    dictionary: &Dictionary,
    project: ProjectId,
    document: DocumentId,
    sha256: &str,
    name: (u32, EntryId, &str),
    leave: bool,
) -> Result<(), NotRead> {
    let text = shown_text(projects, engine, project, document)?;
    Ok(dictionary.leave_as_written(project, document, &text, sha256, name, leave)?)
}

/// The copy's text as it was shown, to write to a file: `sha256` is the fingerprint of the text
/// it was made from, `made_with` that of the dictionary's replacements and the names left as
/// written that made it. Refused when the text changed since, when there is no text any more,
/// or when the dictionary no longer makes the copy shown: the file written is always the copy
/// the researcher read.
pub fn exported_text(
    projects: &Projects,
    engine: &Engine,
    dictionary: &Dictionary,
    project: ProjectId,
    document: DocumentId,
    sha256: &str,
    made_with: &str,
) -> Result<String, NotRead> {
    let text = shown_text(projects, engine, project, document)?;
    Ok(dictionary.pseudonymised_text(project, document, &text, sha256, made_with)?)
}

/// The pseudonymised copy shown for a document frozen as a text a new analysis reads
/// (*Analyse this pseudonymised copy…*), the document and its text left unchanged. The copy goes
/// under the document's title with the names replaced, never the original file's name, since a
/// model is told what a text is called and the results are named after it. A result's speakers
/// keep their roles under their pseudonyms. Refused, as an export is, when the text or the
/// dictionary no longer make the copy shown (`sha256`, `made_with`), or when there is no text any
/// more.
pub fn snapshot(
    projects: &Projects,
    engine: &Engine,
    dictionary: &Dictionary,
    project: ProjectId,
    document: DocumentId,
    sha256: &str,
    made_with: &str,
) -> Result<kalamu_core::SourceFile, NotRead> {
    let Some(chosen) = projects.document_texts(project, &[document])?.pop() else {
        return Err(DictionaryError::CopyChanged.into());
    };
    let file_name = format!(
        "{}-pseudonymised.txt",
        kalamu_core::ordered::file_name_of(&dictionary.copied_title(project, &chosen.title)?)
    );
    match chosen.text {
        TextOf::Result {
            job_id,
            setup_id,
            source_id,
        } => {
            let text = engine.corrected_text(job_id, setup_id, source_id)?;
            let copy =
                dictionary.pseudonymised_text(project, document, &text, sha256, made_with)?;
            let mut roles = std::collections::BTreeMap::new();
            if let Some(piece) = engine
                .source_pieces(job_id, source_id)?
                .into_iter()
                .find(|p| p.setup_id == setup_id)
            {
                let resolved = kalamu_core::speakers::resolved_speaker_roles(
                    &piece.speaker_names,
                    &piece.speaker_roles,
                );
                let mapped =
                    dictionary.pseudonymise_labels(project, resolved.keys().map(String::as_str))?;
                roles.extend(mapped.into_iter().zip(resolved.into_values()));
            }
            Ok(engine.snapshot_pseudonymised(
                job_id,
                setup_id,
                source_id,
                file_name,
                copy,
                made_with.to_string(),
                roles,
            )?)
        }
        TextOf::Own(source) => {
            let text = engine.own_text(&source)?;
            let copy =
                dictionary.pseudonymised_text(project, document, &text, sha256, made_with)?;
            Ok(engine.snapshot_pseudonymised_own(&source, file_name, copy)?)
        }
        TextOf::Undecided | TextOf::Nothing => Err(DictionaryError::CopyChanged.into()),
    }
}
