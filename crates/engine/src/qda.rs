//! REFI-QDA project exports (#285 + whole-project #ethno): per-job (`qda_project`) and
//! whole-project (`project_qda`) with variables, cases, notes, collection sets and reconciled
//! theme codes ([`kalamu_core::qda`]). From what is stored only: nothing is sent, nothing changes.
//!
//! A document that cannot be there is among the project's `left_out`, with why, for the shell to
//! say: one with nothing to read, and one whose text is no longer the one its quotations were
//! found in, whose places would hold other words.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use kalamu_core::qda::{
    self, Proposed, QdaCase, QdaDocument, QdaLeftOut, QdaLeftOutWhy, QdaNote, QdaProject, QdaSet,
    QdaVariable,
};
pub use kalamu_core::qda::{ProjectQdaDoc, ProjectQdaInput};
use kalamu_core::{
    DescriptionField, Field, Job, JobId, MemoTarget, SetupId, SourceFile, SourceId, StoreError,
    TextOf, Timestamp,
};
use kalamu_media::MediaError;

use crate::{Engine, EngineError};

/// A document as an exchange holds it, or why it cannot.
type Exchanged = Result<QdaDocument, QdaLeftOutWhy>;

/// The jobs an export has read, each once for all its documents.
type JobsRead = BTreeMap<JobId, Job>;

/// Why a document whose file `error` met is left out: logged too, with what the system said.
fn unread(file_name: &str, error: &MediaError) -> QdaLeftOutWhy {
    tracing::warn!(source = %file_name, error = %error, "text missing for QDA export");
    match error {
        MediaError::Changed => QdaLeftOutWhy::Changed,
        _ => QdaLeftOutWhy::Unreadable,
    }
}

/// The text a job read in `source`, whose places its quotations are: refused when the file has
/// changed since, as a job reading it again would be.
fn text_read(source: &SourceFile) -> Result<String, MediaError> {
    kalamu_media::check_unchanged(source)?;
    kalamu_media::TextSource::of_job(source)?.text()
}

impl Engine {
    /// The job `id`, from those `read` for this export or from the store.
    fn job_read<'r>(&self, read: &'r mut JobsRead, id: JobId) -> Result<&'r Job, EngineError> {
        Ok(match read.entry(id) {
            Entry::Occupied(job) => job.into_mut(),
            Entry::Vacant(place) => place.insert(self.store.job(id)?),
        })
    }

    /// Reads one document's text, provenance description and coded passages from a finished set-up.
    fn job_qda_document(
        &self,
        job: &Job,
        setup_id: SetupId,
        source_id: SourceId,
        doc_title: Option<&str>,
        labels: &BTreeMap<(String, String), String>,
    ) -> Result<Exchanged, EngineError> {
        let Some(setup) = job.setups.iter().find(|s| s.id == setup_id) else {
            return Ok(Err(QdaLeftOutWhy::NoAnswer));
        };
        let Some(source) = job.sources.iter().find(|s| s.id == source_id) else {
            return Ok(Err(QdaLeftOutWhy::NoAnswer));
        };
        let fields: &[Field] = setup
            .prompt
            .schema
            .as_ref()
            .map_or(&[], |s| s.fields.as_slice());
        let model = self
            .current_catalog()
            .models
            .iter()
            .find(|m| m.provider == setup.provider && m.id == setup.model)
            .map_or_else(|| setup.model.clone(), |m| m.name.clone());
        let preset = setup.prompt.preset_name.trim();
        let analysis = format!("Kalamu: {preset}");
        let pieces = self.store.source_pieces(job.id, setup_id, source_id)?;
        let corrections = self.store.source_corrections(job.id, setup_id, source_id)?;
        let mut mine: Vec<_> = pieces
            .iter()
            .filter(|p| p.status.is_finished() && !p.piece.is_window())
            .collect();
        mine.sort_by_key(|p| p.index);

        let mut answers = None;
        for piece in mine {
            if let Some(found) = self.store.answers(piece, &corrections)? {
                answers = Some(found);
                break;
            }
        }
        let Some(answers) = answers else {
            return Ok(Err(QdaLeftOutWhy::NoAnswer));
        };
        let checked = corrections.iter().any(|c| c.reviewed);
        let text = match text_read(source) {
            Ok(text) => text,
            Err(e) => return Ok(Err(unread(&source.file_name, &e))),
        };
        let passages = qda::passages_with_labels(
            fields,
            &answers,
            Proposed {
                analysis: &analysis,
                model: &model,
                checked,
            },
            labels,
        );
        // A quotation is the text's own words at its place: where it is not, this is another
        // text, whatever the file's date and size say.
        let chars: Vec<char> = text.chars().collect();
        if !passages.iter().all(|p| p.covers(&chars)) {
            return Ok(Err(unread(&source.file_name, &MediaError::Changed)));
        }
        Ok(Ok(QdaDocument {
            name: doc_title
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map_or_else(|| titled(source), String::from),
            about: format!(
                "{}. Analysed in Kalamu by {model} with “{preset}”, {}.",
                source.file_name,
                if checked {
                    "checked by the researcher"
                } else {
                    "not checked by the researcher"
                }
            ),
            passages,
            text,
        }))
    }

    /// The analysis `setup_id` of the job `job_id` as a REFI-QDA project made by `origin`
    /// (`Kalamu` and its version): its documents in the job's order, each with the answers of its first
    /// piece read, corrected, and whether the researcher marked it as checked. A source with no
    /// answer, or whose text is not the one read or can no longer be, is among those left out.
    pub fn qda_project(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        origin: &str,
    ) -> Result<QdaProject, EngineError> {
        let job = self.store.job(job_id)?;
        if !job.setups.iter().any(|s| s.id == setup_id) {
            return Err(EngineError::Store(StoreError::NotFound));
        }
        let empty = BTreeMap::new();
        let mut documents = Vec::new();
        let mut left_out = Vec::new();
        for source in &job.sources {
            match self.job_qda_document(&job, setup_id, source.id, None, &empty)? {
                Ok(document) => documents.push(document),
                Err(why) => left_out.push(QdaLeftOut {
                    name: titled(source),
                    why,
                }),
            }
        }
        Ok(QdaProject {
            name: job.name.clone(),
            made_at: Timestamp::now(),
            origin: origin.to_string(),
            documents,
            variables: Vec::new(),
            cases: Vec::new(),
            notes: Vec::new(),
            sets: Vec::new(),
            left_out,
        })
    }

    /// A project's document in what it is read in, with nothing coded: no analysis of it has an
    /// answer.
    fn text_qda_document(
        &self,
        read: &mut JobsRead,
        title: &str,
        text: &TextOf,
    ) -> Result<Exchanged, EngineError> {
        let (text, about) = match text {
            TextOf::Result {
                job_id,
                setup_id,
                source_id,
            } => {
                let job = self.job_read(read, *job_id)?;
                let Some(source) = job.sources.iter().find(|s| s.id == *source_id) else {
                    return Ok(Err(QdaLeftOutWhy::NoText));
                };
                let about = format!(
                    "{}. Transcript exported without analysis.",
                    source.file_name
                );
                (self.corrected_text(*job_id, *setup_id, *source_id)?, about)
            }
            TextOf::Own(source) => match self.own_text(source) {
                Ok(text) => {
                    let about = format!("{}. Text exported without analysis.", source.file_name);
                    (text, about)
                }
                Err(EngineError::Media(e)) => return Ok(Err(unread(&source.file_name, &e))),
                Err(e) => return Err(e),
            },
            TextOf::Undecided => return Ok(Err(QdaLeftOutWhy::Undecided)),
            TextOf::Nothing => return Ok(Err(QdaLeftOutWhy::NoText)),
        };
        if text.trim().is_empty() {
            return Ok(Err(QdaLeftOutWhy::NoText));
        }
        Ok(Ok(QdaDocument {
            name: title.to_string(),
            about,
            passages: Vec::new(),
            text,
        }))
    }

    /// Exports an entire project as REFI-QDA: coded interview documents with reconciled dictionary
    /// theme labels, documents no analysis has read in the text they are read in, archival and
    /// fieldwork variables, one case per document, researcher analytic memos as `<Notes>`, and
    /// collections/tags as `<Sets>`. A document with no text to give is among those left out.
    pub fn project_qda(
        &self,
        input: ProjectQdaInput,
        origin: &str,
    ) -> Result<QdaProject, EngineError> {
        let mut read = JobsRead::new();
        let mut documents = Vec::new();
        let mut left_out = Vec::new();
        let mut cases = Vec::new();
        let mut set_members: BTreeMap<(String, String, String), Vec<usize>> = BTreeMap::new();
        let mut used_fields: BTreeMap<DescriptionField, ()> = BTreeMap::new();

        for doc in &input.documents {
            let analysed = match doc.analysis {
                Some((job_id, setup_id, source_id)) => {
                    let job = self.job_read(&mut read, job_id)?;
                    let title = Some(doc.title.as_str());
                    self.job_qda_document(job, setup_id, source_id, title, &input.labels)?
                }
                None => Err(QdaLeftOutWhy::NoAnswer),
            };
            let exchanged = match analysed {
                Err(QdaLeftOutWhy::NoAnswer) => {
                    self.text_qda_document(&mut read, &doc.title, &doc.text)?
                }
                analysed => analysed,
            };
            let idx = documents.len();
            match exchanged {
                Ok(document) => documents.push(document),
                Err(why) => {
                    left_out.push(QdaLeftOut {
                        name: doc.title.clone(),
                        why,
                    });
                    continue;
                }
            }

            let mut values = Vec::new();
            for field in DescriptionField::ALL {
                if let Some(val) = doc
                    .metadata
                    .get(&field)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                {
                    used_fields.insert(field, ());
                    values.push((field.as_str().to_string(), val.to_string()));
                }
            }
            let case_name = doc
                .metadata
                .get(&DescriptionField::Interlocutor)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map_or_else(|| doc.title.clone(), |who| format!("{who} — {}", doc.title));
            cases.push(QdaCase {
                name: case_name,
                about: doc
                    .metadata
                    .get(&DescriptionField::Setting)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
                source_indices: vec![idx],
                values,
            });

            for col in &doc.collections {
                set_members
                    .entry((
                        format!("collection:{col}"),
                        col.clone(),
                        "Project collection".into(),
                    ))
                    .or_default()
                    .push(idx);
            }
            for tag in &doc.tags {
                set_members
                    .entry((
                        format!("tag:{tag}"),
                        format!("Tag: {tag}"),
                        "Document tag".into(),
                    ))
                    .or_default()
                    .push(idx);
            }
        }

        let variables = DescriptionField::ALL
            .into_iter()
            .filter(|f| used_fields.contains_key(f))
            .map(|f| QdaVariable {
                key: f.as_str().to_string(),
                name: variable_label(f).to_string(),
                about: None,
            })
            .collect();

        let notes = input
            .memos
            .iter()
            .map(|m| {
                let target_prefix = match &m.target {
                    MemoTarget::Document { .. } => "Document memo",
                    MemoTarget::Theme { theme } => {
                        return QdaNote {
                            key: m.id.to_string(),
                            name: if m.title.is_empty() {
                                format!("Theme: {theme}")
                            } else {
                                format!("{} (Theme: {theme})", m.title)
                            },
                            body: m.body.clone(),
                            created_at: m.created_at,
                        };
                    }
                    MemoTarget::Quotation { .. } => "Quotation memo",
                    MemoTarget::Job { .. } => "Job memo",
                };
                QdaNote {
                    key: m.id.to_string(),
                    name: if m.title.is_empty() {
                        target_prefix.to_string()
                    } else {
                        m.title.clone()
                    },
                    body: m.body.clone(),
                    created_at: m.created_at,
                }
            })
            .collect();

        let sets = set_members
            .into_iter()
            .map(|((key, name, about), source_indices)| QdaSet {
                key,
                name,
                about: Some(about),
                source_indices,
            })
            .collect();

        Ok(QdaProject {
            name: input.name,
            made_at: Timestamp::now(),
            origin: origin.to_string(),
            documents,
            variables,
            cases,
            notes,
            sets,
            left_out,
        })
    }
}

fn variable_label(field: DescriptionField) -> &'static str {
    match field {
        DescriptionField::Repository => "Repository",
        DescriptionField::Fonds => "Fonds",
        DescriptionField::Series => "Series",
        DescriptionField::File => "File",
        DescriptionField::Shelfmark => "Shelfmark",
        DescriptionField::Creator => "Creator",
        DescriptionField::Date => "Date",
        DescriptionField::Url => "URL",
        DescriptionField::Citation => "Citation",
        DescriptionField::Rights => "Rights",
        DescriptionField::Interlocutor => "Interlocutor",
        DescriptionField::InterlocutorRole => "Interlocutor role",
        DescriptionField::Site => "Site",
        DescriptionField::Setting => "Setting",
        DescriptionField::InterviewLanguages => "Interview languages",
        DescriptionField::Interpreter => "Interpreter",
        DescriptionField::Consent => "Consent",
        DescriptionField::InterviewNumber => "Interview number",
    }
}

/// What a job's source is called: its title, else its file's name without the extension.
fn titled(source: &SourceFile) -> String {
    source
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map_or_else(|| stem(&source.file_name), String::from)
}

/// A file's name without its extension: a frozen text's `.txt`.
fn stem(file_name: &str) -> String {
    std::path::Path::new(file_name).file_stem().map_or_else(
        || file_name.to_string(),
        |s| s.to_string_lossy().into_owned(),
    )
}
