//! An analysis whose fields cite the text (`FieldKind::Cited`): its source sent with its turns
//! numbered, and its answer checked against the text before it is kept
//! ([`kalamu_core::analysis::cited`]).
//!
//! The text is the snapshot's when the source was frozen from a result, with the snapshot's
//! turns, or the turns read again from its text when it was frozen before turns were kept; a
//! text file is read in paragraphs, which a word processor's holds one to a line. A scan or a
//! recording given directly has no text to quote, and such a job is refused before anything is
//! sent ([`Engine::check_cited`]). A text longer than the model reads at once is read in parts ([`crate::windows`]); only one the model
//! cannot read even so, a turn of it alone too long, is refused ([`Engine::check_length`]),
//! which the estimate says before Start.
//!
//! The numbered form of the text enters the pieces' cache keys as `cited_turns:<sha256>`, only
//! for set-ups with a cited field: every other key is unchanged.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kalamu_catalog::Catalog;
use kalamu_core::analysis::cited::{self, CitedEdit, CitedError, CitedText};
use kalamu_core::speakers::format_speaker_roles;
use kalamu_core::{
    AnalysisSchema, Correction, InputKind, Job, JobId, PieceRef, PreparedInput, ProcessOutput,
    Setup, SetupId, SetupRequest, SnapshotPart, SourceFile, SourceId, SpeakerRole, Task, Timestamp,
    Turn,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::check::AnswerCheck;
use crate::failure::Failure;
use crate::setup::NewJob;
use crate::{Engine, EngineError};

mod source;
pub use source::CitedSource;

/// A source's text with its parts and turns, and the form the model reads it in.
pub(crate) struct Quotable {
    pub(crate) text: String,
    pub(crate) parts: Vec<SnapshotPart>,
    pub(crate) turns: Vec<Turn>,
    pub(crate) numbered: String,
    pub(crate) speaker_roles: BTreeMap<String, SpeakerRole>,
    fix: String,
}

impl Quotable {
    fn new(
        text: String,
        parts: Vec<SnapshotPart>,
        turns: Vec<Turn>,
        speaker_roles: BTreeMap<String, SpeakerRole>,
    ) -> Self {
        let numbered = cited::numbered(&text, &turns);
        let role_note = format_speaker_roles(&speaker_roles);
        let mut fix = format!(
            "cited_turns:{}",
            kalamu_core::fingerprint::sha256_hex(numbered.as_bytes())
        );
        if let Some(note) = &role_note {
            fix.push_str(":roles:");
            fix.push_str(&kalamu_core::fingerprint::sha256_hex(note.as_bytes()));
        }
        Self {
            text,
            parts,
            turns,
            numbered,
            speaker_roles,
            fix,
        }
    }

    /// The text, its parts and its turns, as quotations are found in them.
    pub(crate) fn doc(&self) -> CitedText<'_> {
        CitedText {
            text: &self.text,
            parts: &self.parts,
            turns: &self.turns,
        }
    }

    /// Added to the cache key of a set-up with a cited field, so an answer read from other
    /// turns (or from the same text sent whole) is never taken for this one.
    pub(crate) fn fix(&self) -> &str {
        &self.fix
    }

    /// The input a cited set-up sends for a piece (the whole document, or one part of a text
    /// too long for its model, [`crate::windows`]), and the check its answer must pass.
    pub(crate) fn call(
        self: &Arc<Self>,
        setup: &Setup,
        piece: &PieceRef,
        stem: &str,
    ) -> Option<Cite> {
        let schema = setup
            .prompt
            .schema
            .clone()
            .filter(|s| cited::has_cited(&s.fields))?;
        let role_suffix = format_speaker_roles(&self.speaker_roles)
            .map(|r| format!("\n\n{r}"))
            .unwrap_or_default();
        let (bytes, file_name, request) = match piece {
            PieceRef::Turns {
                number,
                first,
                last,
            } => (
                cited::windows::window_text(&self.text, &self.turns, *first, *last),
                format!("{stem}-turns-{number}.txt"),
                format!(
                    "{}{}{role_suffix}",
                    cited::request_for(&self.turns),
                    cited::part_request(&self.turns, *first, *last)
                ),
            ),
            _ => (
                self.numbered.clone(),
                format!("{stem}-turns.txt"),
                format!("{}{role_suffix}", cited::request_for(&self.turns)),
            ),
        };
        Some(Cite {
            text: self.clone(),
            schema,
            request,
            refused: AtomicBool::new(false),
            input: PreparedInput {
                piece: piece.clone(),
                mime: "text/plain".into(),
                bytes: bytes.into_bytes().into(),
                file_name,
            },
        })
    }
}

/// Whether a set-up's fields cite the text.
pub(crate) fn cites(setup: &Setup) -> bool {
    setup
        .prompt
        .schema
        .as_ref()
        .is_some_and(|s| cited::has_cited(&s.fields))
}

/// One cited set-up's call: its input, and the check of its answer.
pub(crate) struct Cite {
    text: Arc<Quotable>,
    schema: AnalysisSchema,
    request: String,
    /// An answer to this call was refused, and asked again.
    refused: AtomicBool,
    pub(crate) input: PreparedInput,
}

/// Every quotation looked for in the text: those found kept with their place, speaker and
/// times, the others left out and counted. Refused, and so asked again and billed as any broken
/// answer, only when the model gave quotations and not one of them could be found, and only
/// once: asked the same question of the same text, a model that does so again does so every
/// time (it corrects a badly read page as it copies it), and what it answered is worth more to
/// the researcher, each answer kept apart as not shown by the text, than a failure paid several
/// times.
impl AnswerCheck for Cite {
    fn request(&self) -> Option<&str> {
        Some(&self.request)
    }

    fn check(&self, mut output: ProcessOutput) -> Result<ProcessOutput, String> {
        let doc = CitedText {
            text: &self.text.text,
            parts: &self.text.parts,
            turns: &self.text.turns,
        };
        let counted = cited::cite(&self.schema.fields, &mut output.fields, doc);
        if counted.given > 0 && counted.found == 0 && !self.refused.swap(true, Ordering::Relaxed) {
            return Err(format!(
                "none of the {} quotations the answer gave could be found in the text",
                counted.given
            ));
        }
        output.text = self.schema.render(&output.fields);
        Ok(output)
    }
}

/// The sentence a researcher reads when a cited analysis is given a source with no text to
/// quote.
pub(crate) fn not_text(file: &str) -> String {
    format!(
        "{file} is not a text: quotations can only be found in a transcript or a text. \
         Transcribe or read it first, then analyse the text with Use this text."
    )
}

impl Engine {
    /// The text a cited analysis of this source quotes, when one of the job's set-ups has a
    /// cited field; none for any other job. A source with no text, or a snapshot that can no
    /// longer be read, is refused with the reason.
    pub(crate) fn quotable(
        &self,
        job: &Job,
        source: &SourceFile,
    ) -> Result<Option<Arc<Quotable>>, Failure> {
        if job.task != Task::Analysis || !job.setups.iter().any(cites) {
            return Ok(None);
        }
        self.quotable_text(source).map(|q| Some(Arc::new(q)))
    }

    /// A text source's text with its parts and turns.
    pub(crate) fn quotable_text(&self, source: &SourceFile) -> Result<Quotable, Failure> {
        if source.kind != InputKind::Text {
            return Err(Failure::not_text(&source.file_name));
        }
        let source_reader =
            kalamu_media::TextSource::of_job(source).map_err(|e| Failure::media(&e, source))?;
        if let Some(from) = &source.derived_from {
            let read = source_reader
                .text()
                .map_err(|e| Failure::media(&e, source))?;
            let snapshot = self
                .store
                .snapshot(&from.snapshot_id)
                .map_err(|_| Failure::frozen_unreadable())?;
            let turns = if snapshot.turns.is_empty() {
                kalamu_core::snapshot::turns_of(snapshot.task, &read, &snapshot.parts)
            } else {
                snapshot.turns
            };
            return Ok(Quotable::new(
                read,
                snapshot.parts,
                turns,
                snapshot.speaker_roles,
            ));
        }
        if let Some(chapters) = source_reader
            .chapters()
            .map_err(|e| Failure::media(&e, source))?
        {
            let part_texts: Vec<kalamu_core::snapshot::PartText<'_>> = chapters
                .iter()
                .map(|(piece, text)| kalamu_core::snapshot::PartText {
                    piece,
                    text,
                    reviewed: false,
                    corrected: false,
                    failed: false,
                })
                .collect();
            let (text, parts) = kalamu_core::snapshot::build(&part_texts);
            let turns = kalamu_core::snapshot::turns_by_line(&text, &parts);
            return Ok(Quotable::new(text, parts, turns, BTreeMap::new()));
        }
        let read = source_reader
            .text()
            .map_err(|e| Failure::media(&e, source))?;
        let (text, parts) = kalamu_core::snapshot::plain(&read);
        // A job made before Kalamu kept how its files are read goes on numbering a Word file as
        // it did: its quotations name those numbers.
        let turns = if source
            .read_as
            .is_some_and(kalamu_core::TextReading::a_paragraph_a_line)
        {
            kalamu_core::snapshot::turns_by_line(&text, &parts)
        } else {
            kalamu_core::snapshot::turns_of(Task::Analysis, &text, &parts)
        };
        Ok(Quotable::new(text, parts, turns, BTreeMap::new()))
    }

    /// Refuses a new analysis with a cited field whose sources are not all texts: a scan or a
    /// recording has no words to find a quotation in. The command line asks it before consent and
    /// for a trial run; [`Engine::create_job_for`] asks it again.
    pub fn check_cited(&self, new: &NewJob) -> Result<(), EngineError> {
        for request in &new.setups {
            if let Some(source) = self.without_text(new.task, request, &new.sources)? {
                return Err(EngineError::CitedNeedsText(source.file_name.clone()));
            }
        }
        Ok(())
    }

    /// The first of these sources with no text to quote from yet, when a set-up asked for has a
    /// cited field.
    pub(crate) fn without_text<'a>(
        &self,
        task: Task,
        request: &SetupRequest,
        sources: &'a [SourceFile],
    ) -> Result<Option<&'a SourceFile>, EngineError> {
        match sources.iter().find(|s| s.kind != InputKind::Text) {
            Some(source) => Ok(self.request_cites(task, request)?.then_some(source)),
            None => Ok(None),
        }
    }

    /// Whether a set-up asked for would send its sources whole with their turns numbered: an
    /// analysis whose prompt (the one chosen, or the task's default) has a cited field.
    pub(crate) fn request_cites(
        &self,
        task: Task,
        request: &SetupRequest,
    ) -> Result<bool, EngineError> {
        if task != Task::Analysis {
            return Ok(false);
        }
        let preset = match request.preset_id.as_deref() {
            Some(id) => self.with_prompts(|p| p.get(id))?,
            None => self.with_prompts(|p| p.default_for(task)),
        };
        Ok(preset
            .schema
            .as_ref()
            .is_some_and(|s| cited::has_cited(&s.fields)))
    }

    /// The sources a cited set-up's model cannot read even in parts, each with its place among
    /// the sources, in the order given: one turn of each alone is too long ([`crate::windows`]).
    /// A text longer than the model reads at once is read in parts, and not refused.
    pub(crate) fn too_long_at(
        &self,
        catalog: &Catalog,
        request: &SetupRequest,
        sources: &[SourceFile],
    ) -> Vec<(usize, TextTooLong)> {
        let Some(model) = catalog.model(&request.provider, &request.model) else {
            return Vec::new();
        };
        let Some(windows) = crate::windows::windows_for(model) else {
            return Vec::new();
        };
        sources
            .iter()
            .enumerate()
            .filter(|(_, s)| s.kind == InputKind::Text)
            .filter_map(|(at, source)| {
                let quotable = self.quotable_text(source).ok()?;
                let turn = cited::windows::plan(&quotable.sizes(), &windows).err()?;
                let long = model.too_long_chars(u64::from(turn.chars))?;
                Some((
                    at,
                    TextTooLong {
                        source: source.id,
                        file: source.file_name.clone(),
                        words: long.words,
                        most_words: long.most_words,
                    },
                ))
            })
            .collect()
    }
}

/// A text a cited analysis would send that its model surely cannot read, even in parts: the
/// source and its file, about how many words its longest passage holds, and about how many the
/// model reads at once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TextTooLong {
    pub source: SourceId,
    pub file: String,
    pub words: u32,
    pub most_words: u32,
}

impl Engine {
    /// Makes one change to a cited field's entries in one piece (an entry's field typed, an
    /// entry confirmed, removed or put back, one of its quotations removed, a passage of the
    /// text added as the researcher's quotation), on the answers as the researcher left them:
    /// the model's stay as they are, the piece's corrected answers hold the change, and the
    /// piece stays reviewed or not as it was.
    #[allow(clippy::too_many_arguments)]
    pub fn edit_cited(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        index: u32,
        key: &str,
        change: &CitedEdit,
    ) -> Result<(), EngineError> {
        let job = self.store.job(job_id)?;
        let schema = job
            .setup(setup_id)
            .and_then(|s| s.prompt.schema.as_ref())
            .ok_or_else(|| EngineError::Cited(CitedError::NotCited(key.to_string())))?;
        let pieces = self.store.source_pieces(job_id, setup_id, source_id)?;
        let piece = pieces
            .iter()
            .find(|p| p.index == index)
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        let corrections = self.store.source_corrections(job_id, setup_id, source_id)?;
        let answers = self
            .store
            .answers(piece, &corrections)?
            .ok_or(EngineError::NothingRead)?;
        let read = job
            .source(source_id)
            .and_then(|s| self.quotable_text(s).ok());
        let fields = cited::edit_in(
            &schema.fields,
            &answers,
            key,
            change,
            read.as_ref().map(Quotable::doc),
        )
        .map_err(EngineError::Cited)?;
        let reviewed = Correction::of(&corrections, piece).is_some_and(|c| c.reviewed);
        let text = Correction::of(&corrections, piece).and_then(|c| c.text.clone());
        self.store.put_correction(&Correction {
            job_id,
            setup_id,
            source_id,
            index,
            text,
            fields: Some(fields),
            reviewed,
            updated_at: Timestamp::now(),
        })?;
        self.write_later(job_id);
        Ok(())
    }

    /// Checks a correction's cited fields before it is kept: every quotation one the model's
    /// answer holds, or one the researcher added that the text holds there, and what was left
    /// out the model's ([`cited::keeps_evidence_in`]).
    /// A correction of anything else is kept as it is.
    pub(crate) fn settle_cited(&self, correction: &mut Correction) -> Result<(), EngineError> {
        let Some(fields) = correction.fields.as_mut() else {
            return Ok(());
        };
        let job = self.store.job(correction.job_id)?;
        let Some(schema) = job
            .setup(correction.setup_id)
            .and_then(|s| s.prompt.schema.as_ref())
            .filter(|s| cited::has_cited(&s.fields))
        else {
            return Ok(());
        };
        let pieces = self.store.source_pieces(
            correction.job_id,
            correction.setup_id,
            correction.source_id,
        )?;
        let model = match pieces.iter().find(|p| p.index == correction.index) {
            Some(piece) => self
                .store
                .finished_result(piece)?
                .map(|r| r.output.fields)
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let text = job
            .source(correction.source_id)
            .and_then(|s| self.quotable_text(s).ok());
        cited::keeps_evidence_in(
            &schema.fields,
            &model,
            fields,
            text.as_ref().map(Quotable::doc),
        )
        .map_err(EngineError::Cited)
    }
}
