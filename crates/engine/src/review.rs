//! What the review and comparison views read: each piece's AI output with the user's
//! correction on top.

use std::collections::BTreeMap;

use kalamu_core::list_items::{add_items, holds_item, rename_item, same_item, split_items};
use kalamu_core::speakers::{labels, rename_segments, rename_text, text_as_left};
use kalamu_core::timed::{TimesLost, Wordless, close_ends, lines_left};
use kalamu_core::{
    Correction, CutReason, FailureReason, FieldAnswer, FieldKind, JobId, OtherLetters, PieceRef,
    PieceState, PieceStatus, ResultWarning, RowEdit, Segment, SetupId, SourceId, StoredResult,
    Task, Timestamp, TranslationDoubt,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::translated::Left;
use crate::warnings::{noticed, to_check, unsaid};
use crate::{Engine, EngineError};

/// One piece as the review view shows it: the AI output, the correction on top, and status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PieceView {
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
    pub piece: PieceRef,
    pub status: PieceStatus,
    /// Why it failed, in English; `reason` is the same as an id the interface words.
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<FailureReason>,
    /// What the model returned, never edited, with the researcher's speaker names applied.
    pub ai_text: Option<String>,
    /// The user's corrected text, if any, with speaker names applied.
    pub corrected_text: Option<String>,
    pub reviewed: bool,
    pub model_version: Option<String>,
    pub cost_usd: Option<f64>,
    /// The timed lines of a transcript or of its translation, relative to the start of the piece,
    /// with the researcher's words; as they were made when the correction has lost their times.
    pub segments: Vec<Segment>,
    /// Why the correction's lines have no times any more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub times_lost: Option<TimesLost>,
    /// An analysis's answers from the model, never edited.
    pub ai_fields: Vec<FieldAnswer>,
    /// The researcher's corrected answers, if any.
    pub corrected_fields: Option<Vec<FieldAnswer>>,
    /// The model's speaker labels in this piece, when the set-up asked for them.
    pub speakers: Vec<String>,
    /// The names the researcher gave this set-up's speakers in this recording.
    pub speaker_names: BTreeMap<String, String>,
    /// The roles assigned to this set-up's speakers (interviewer, interlocutor, interpreter, other).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub speaker_roles: BTreeMap<String, kalamu_core::SpeakerRole>,
    /// For a correction or a translation, the text as it was before: the PDF page's text layer
    /// or the text file's page or passage, which the review compares with the correction and
    /// shows beside the translation.
    pub source_text: Option<String>,
    /// The model's answer stopped before its end: the end of the piece may be missing.
    pub truncated: bool,
    /// Why it stopped, when `truncated`: the output limit, a filter, or another reason.
    #[serde(default, skip_serializing_if = "CutReason::is_limit")]
    pub cut_reason: CutReason,
    /// Quality warnings noticed on the model's answer (missing speakers, empty transcript, bad
    /// timestamps; #466; a translation that gives its text back). Empty for most pieces.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ResultWarning>>")]
    pub warnings: Vec<ResultWarning>,
    /// The words of its text, as the researcher left it, in letters of another alphabet (#607).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<OtherLetters>>")]
    pub other_letters: Vec<OtherLetters>,
    /// Where its transcript, as the researcher left it, says nothing for a minute or more, from
    /// the start of the piece (#687); none once it is marked reviewed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<Wordless>>")]
    pub wordless: Vec<Wordless>,
    /// Where its translation, as the researcher left it, is worth reading against `source_text`
    /// (#679); none once it is marked reviewed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<TranslationDoubt>>")]
    pub translation_doubts: Vec<TranslationDoubt>,
    /// For a page of a document of images, the original file it is, where it lies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub original_file: Option<String>,
    /// For a page of a document of images, the label the researcher gave it in New job
    /// (`f. 12v`, #52), shown beside its number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page_label: Option<String>,
}

/// What a correction just saved changes of its piece's [`PieceView`], for the review to put in
/// the view it shows without reading the whole source again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PieceCorrected {
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
    /// [`PieceView::corrected_text`] as it now reads.
    pub corrected_text: Option<String>,
    /// [`PieceView::corrected_fields`] as they now read.
    pub corrected_fields: Option<Vec<FieldAnswer>>,
    pub reviewed: bool,
    /// [`PieceView::other_letters`] as they now are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<OtherLetters>>")]
    pub other_letters: Vec<OtherLetters>,
    /// [`PieceView::translation_doubts`] as they now are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<TranslationDoubt>>")]
    pub translation_doubts: Vec<TranslationDoubt>,
    /// [`PieceView::wordless`] as they now are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<Wordless>>")]
    pub wordless: Vec<Wordless>,
    /// [`PieceView::segments`] as they now are, where a correction changes them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub segments: Option<Vec<Segment>>,
    /// [`PieceView::times_lost`] as it now is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub times_lost: Option<TimesLost>,
}

/// The start of one piece's text as the researcher left it, for the job page's *Latest result*
/// (#386): the correction over the model's text, speakers renamed, as the review and the
/// exports read it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PieceAsLeft {
    pub text: String,
    /// The researcher corrected the piece: the text is theirs, not the model's.
    pub corrected: bool,
}

/// What adding items to a list answer did: the set-ups' corrections as they stood, to put back
/// with [`Engine::save_corrections`], and what became of each item asked for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ListedAdded {
    pub before: Vec<Correction>,
    /// Items added to at least one set-up's answer, as written.
    pub added: Vec<String>,
    /// Items every set-up's answer already held: nothing to add.
    pub already: Vec<String>,
    /// Items a field of choices does not offer: not added.
    pub refused: Vec<String>,
}

/// A piece's timed lines, and what a correction lost of their times.
type Timed = (Vec<Segment>, Option<TimesLost>);

/// What a correction just saved leaves of a transcript's timed lines, for the review to show.
#[derive(Default)]
struct LinesLeft {
    segments: Option<Vec<Segment>>,
    times_lost: Option<TimesLost>,
    wordless: Vec<Wordless>,
}

/// A piece's timed lines as the review plays them, their speakers named as in `names`: with the
/// researcher's words, or, where the correction has lost their times, as they were made, which
/// is still where to listen.
pub(crate) fn timed(
    task: Task,
    result: &StoredResult,
    corrected: Option<&str>,
    names: &BTreeMap<String, String>,
) -> Timed {
    let lines = rename_segments(&result.output.segments, names);
    let text = text_as_left(corrected, &result.output.text, names);
    match lines_left(task, &lines, &text, corrected.is_some()) {
        Ok(mut left) => {
            close_ends(&mut left);
            (left, None)
        }
        Err(lost) => (lines, Some(lost)),
    }
}

impl Engine {
    /// Every piece of one source, for the review and comparison views.
    pub fn source_pieces(
        &self,
        job_id: JobId,
        source_id: SourceId,
    ) -> Result<Vec<PieceView>, EngineError> {
        let job = self.store.job(job_id)?;
        let speakers = self.store.speakers(job_id)?;
        let source = job.sources.iter().find(|s| s.id == source_id);
        let before = self.text_before(&job, source);
        let mut corrections = Vec::new();
        let mut read: Vec<(PieceState, Option<StoredResult>)> = Vec::new();
        for setup in &job.setups {
            corrections.extend(self.store.source_corrections(job_id, setup.id, source_id)?);
            for state in self.store.source_pieces(job_id, setup.id, source_id)? {
                let result = self.store.finished_result(&state)?;
                read.push((state, result));
            }
        }
        read.sort_by_key(|(state, _)| (state.index, state.setup_id));
        before.read_all(read.iter().map(|(state, _)| &state.piece));
        let corrections = kalamu_core::CorrectionIndex::new(corrections);
        let mut out = Vec::with_capacity(read.len());
        for (state, result) in &read {
            let result = result.as_ref();
            let correction = corrections.of(state);
            let diarized = job
                .setups
                .iter()
                .any(|s| s.id == state.setup_id && s.options.diarize);
            let speaker_names = speakers.of(state.setup_id, source_id).clone();
            let speaker_roles = speakers.roles_of(state.setup_id, source_id).clone();
            let speakers = match result {
                Some(r) if diarized => labels(&r.output.text, &r.output.segments),
                _ => Vec::new(),
            };
            let model = result.map(|r| r.output.text.as_str());
            let other_letters = to_check(&job, correction, model);
            let truncated = result.is_some_and(|r| r.output.truncated);
            let cut_reason = result.map(|r| r.output.cut_reason).unwrap_or_default();
            let source_text = before.of(&state.piece);
            let warnings = result
                .map(|r| noticed(&job, r, source_text.as_deref()))
                .unwrap_or_default();
            let corrected_text = correction
                .and_then(|c| c.text.as_deref())
                .map(|t| rename_text(t, &speaker_names));
            let (segments, times_lost) = result
                .map(|r| timed(job.task, r, corrected_text.as_deref(), &speaker_names))
                .unwrap_or_default();
            let judged = times_lost.is_none() && !correction.is_some_and(|c| c.reviewed);
            let wordless = result
                .filter(|_| judged)
                .map(|r| unsaid(&job, source, &state.piece, r, &segments))
                .unwrap_or_default();
            out.push(PieceView {
                setup_id: state.setup_id,
                source_id,
                index: state.index,
                piece: state.piece.clone(),
                status: state.status,
                error: state.error.clone(),
                reason: state.reason.clone(),
                ai_text: model.map(|text| rename_text(text, &speaker_names)),
                corrected_text,
                reviewed: correction.is_some_and(|c| c.reviewed),
                model_version: result.and_then(|r| r.output.model_version.clone()),
                cost_usd: result.and_then(|r| r.cost_usd),
                ai_fields: result.map(|r| r.output.fields.clone()).unwrap_or_default(),
                corrected_fields: correction.and_then(|c| c.fields.clone()),
                segments,
                times_lost,
                speakers,
                speaker_names,
                speaker_roles,
                source_text,
                truncated,
                cut_reason,
                warnings,
                other_letters,
                wordless,
                translation_doubts: Vec::new(),
                original_file: match (&state.piece, source) {
                    (PieceRef::Page { number, .. }, Some(source)) => {
                        source.page_file(*number).map(|(page, _)| page.path.clone())
                    }
                    _ => None,
                },
                // The file's label, without the half, which the review names itself.
                page_label: match (&state.piece, source) {
                    (PieceRef::Page { number, .. }, Some(source)) => {
                        source.page_label(&PieceRef::Page {
                            number: *number,
                            half: None,
                        })
                    }
                    _ => None,
                },
            });
        }
        // Not beside a text that is no longer the one translated: nothing would stand where it
        // is said to.
        let looked = self.looked(&job)?.filter(|_| before.as_added());
        if let (Some(looked), Some(source)) = (looked, source) {
            let shown = out.iter().zip(&read).enumerate();
            let (at, pages): (Vec<usize>, Vec<Left>) = shown
                .filter(|(_, (view, _))| !view.reviewed)
                .filter_map(|(at, (view, (state, result)))| {
                    let text = view.corrected_text.as_deref().or(view.ai_text.as_deref())?;
                    let result = result.as_ref()?;
                    let page = Left {
                        state,
                        result,
                        text,
                    };
                    Some((at, page))
                })
                .unzip();
            let told = looked.told(source, &before, &pages)?;
            for (at, doubts) in at.into_iter().zip(told) {
                out[at].translation_doubts = doubts;
            }
        }
        Ok(out)
    }

    /// Saves a correction as [`Engine::save_correction`] does and says what it changed of the
    /// piece as [`Engine::source_pieces`] shows it: the same values, read the same way, so the
    /// review need not read every piece of the source again after each one.
    pub fn save_correction_shown(
        &self,
        correction: Correction,
    ) -> Result<PieceCorrected, EngineError> {
        let kept = self.keep_correction(correction)?;
        let speakers = self.store.speakers(kept.job_id)?;
        let names = speakers.of(kept.setup_id, kept.source_id);
        let still = self.left_to_check(&kept, names)?;
        let corrected_text = kept.text.as_deref().map(|t| rename_text(t, names));
        let left = self.timed_as_left(&kept, corrected_text.as_deref(), names)?;
        Ok(PieceCorrected {
            setup_id: kept.setup_id,
            source_id: kept.source_id,
            index: kept.index,
            corrected_text,
            corrected_fields: kept.fields,
            reviewed: kept.reviewed,
            other_letters: still.letters,
            translation_doubts: still.doubts,
            wordless: left.wordless,
            segments: left.segments,
            times_lost: left.times_lost,
        })
    }

    /// The timed lines of a transcript, or of its translation, as the correction just `kept`
    /// leaves them; none for any other task, which has no lines.
    fn timed_as_left(
        &self,
        kept: &Correction,
        corrected: Option<&str>,
        names: &BTreeMap<String, String>,
    ) -> Result<LinesLeft, EngineError> {
        let job = self.store.job(kept.job_id)?;
        if !matches!(job.task, Task::AudioTranscription | Task::Translation) {
            return Ok(LinesLeft::default());
        }
        let pieces = self
            .store
            .source_pieces(kept.job_id, kept.setup_id, kept.source_id)?;
        let Some(piece) = pieces.iter().find(|p| p.index == kept.index) else {
            return Ok(LinesLeft::default());
        };
        let Some(result) = self.store.finished_result(piece)? else {
            return Ok(LinesLeft::default());
        };
        let (lines, times_lost) = timed(job.task, &result, corrected, names);
        let source = job.sources.iter().find(|s| s.id == kept.source_id);
        let wordless = match times_lost.is_none() && !kept.reviewed {
            true => unsaid(&job, source, &piece.piece, &result, &lines),
            false => Vec::new(),
        };
        Ok(LinesLeft {
            segments: Some(lines),
            times_lost,
            wordless,
        })
    }

    /// The start of one piece's text as the researcher left it ([`PieceAsLeft`]): what the job
    /// page shows as its latest result, read again each time the page opens, so a correction
    /// saved in the review shows there. None for a piece with neither an answer nor a
    /// correction.
    pub fn piece_as_left(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        index: u32,
    ) -> Result<Option<PieceAsLeft>, EngineError> {
        let job = self.store.job(job_id)?;
        let setup = job
            .setups
            .iter()
            .find(|s| s.id == setup_id)
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        let pieces = self.store.source_pieces(job_id, setup_id, source_id)?;
        let Some(piece) = pieces.iter().find(|p| p.index == index) else {
            return Ok(None);
        };
        let corrections = self.store.source_corrections(job_id, setup_id, source_id)?;
        let corrected = Correction::of(&corrections, piece)
            .and_then(|c| c.text_left(setup.prompt.schema.as_ref()));
        // The model's answer is read only when no correction replaces it.
        let model = match corrected {
            Some(_) => None,
            None => match self.store.finished_result(piece)? {
                Some(result) => Some(result.output.text),
                None => return Ok(None),
            },
        };
        let speakers = kalamu_core::SpeakerIndex::new(
            self.store
                .source_speaker_names(job_id, setup_id, source_id)?,
        );
        let text = text_as_left(
            corrected.as_deref(),
            model.as_deref().unwrap_or_default(),
            speakers.of(setup_id, source_id),
        );
        Ok(Some(PieceAsLeft {
            text: crate::piece::preview(&text),
            corrected: corrected.is_some(),
        }))
    }

    /// Renames a name an analysis listed in field `key`, or takes it out when `to` is none or
    /// blank, in the answers of every set-up that found it in one piece, each kept reviewed or
    /// not as it was. All the set-ups change or none does. Gives back their corrections as they
    /// stood before (a set-up never corrected as an empty one), for
    /// [`Engine::save_corrections`] to put back; none when no set-up held the name.
    pub fn rename_listed(
        &self,
        job_id: JobId,
        source_id: SourceId,
        index: u32,
        key: &str,
        from: &str,
        to: Option<&str>,
    ) -> Result<Vec<Correction>, EngineError> {
        let job = self.store.job(job_id)?;
        let corrections = self.store.corrections(job_id)?;
        let now = Timestamp::now();
        let (mut before, mut after) = (Vec::new(), Vec::new());
        for setup in &job.setups {
            let pieces = self.store.source_pieces(job_id, setup.id, source_id)?;
            let Some(piece) = crate::windows::answered(&pieces, index) else {
                continue;
            };
            if piece.status == PieceStatus::Failed {
                continue;
            }
            let Some(answers) = self.store.answers(piece, &corrections)? else {
                continue;
            };
            if !holds_item(&answers, key, from) {
                continue;
            }
            // On the piece whose answers these are: of a text read in parts, the step after them.
            let was = Correction::as_it_stands(&corrections, piece, now);
            after.push(Correction {
                fields: Some(rename_item(&answers, key, from, to)),
                updated_at: now,
                ..was.clone()
            });
            before.push(was);
        }
        if !after.is_empty() {
            self.store.put_corrections(&after)?;
            self.write_later(job_id);
        }
        Ok(before)
    }

    /// Adds the items the researcher typed (one per line or between semicolons) to list field
    /// `key` in one piece, in the corrected answers of every set-up that read it and asks for
    /// that field, each kept reviewed or not as it was: the document names them, whichever model
    /// missed them. An item a set-up's answer already holds is not added to it twice; a field of
    /// choices takes only the choices it offers, as the schema spells them. All the set-ups
    /// change or none does. Text, single-choice and entries fields take no items.
    pub fn add_listed(
        &self,
        job_id: JobId,
        source_id: SourceId,
        index: u32,
        key: &str,
        items: &[String],
    ) -> Result<ListedAdded, EngineError> {
        let wanted: Vec<String> = split_items(&items.join(
            "
",
        ));
        let job = self.store.job(job_id)?;
        let corrections = self.store.corrections(job_id)?;
        let now = Timestamp::now();
        let (mut before, mut after) = (Vec::new(), Vec::new());
        let (mut added, mut offered, mut refused) = (
            Vec::<String>::new(),
            Vec::<String>::new(),
            Vec::<String>::new(),
        );
        let note = |list: &mut Vec<String>, item: &str| {
            if !list.iter().any(|i| same_item(i, item)) {
                list.push(item.to_string());
            }
        };
        for setup in &job.setups {
            let Some(field) = setup
                .prompt
                .schema
                .as_ref()
                .and_then(|s| s.fields.iter().find(|f| f.key == key))
            else {
                continue;
            };
            // A field of choices takes the choices it offers, spelled as offered.
            let accepted: Vec<String> = match &field.kind {
                FieldKind::List { .. } => wanted.clone(),
                FieldKind::Choices { values } => wanted
                    .iter()
                    .filter_map(|item| {
                        let choice = values.iter().find(|v| same_item(v, item));
                        if choice.is_none() {
                            note(&mut refused, item);
                        }
                        choice.cloned()
                    })
                    .collect(),
                _ => continue,
            };
            let pieces = self.store.source_pieces(job_id, setup.id, source_id)?;
            let Some(piece) = crate::windows::answered(&pieces, index) else {
                continue;
            };
            if piece.status == PieceStatus::Failed {
                continue;
            }
            let Some(answers) = self.store.answers(piece, &corrections)? else {
                continue;
            };
            for item in &accepted {
                note(&mut offered, item);
            }
            let (next, here) = add_items(&answers, key, &accepted);
            if here.is_empty() {
                continue;
            }
            for item in &here {
                note(&mut added, item);
            }
            let was = Correction::as_it_stands(&corrections, piece, now);
            after.push(Correction {
                fields: Some(next),
                updated_at: now,
                ..was.clone()
            });
            before.push(was);
        }
        if !after.is_empty() {
            self.store.put_corrections(&after)?;
            self.write_later(job_id);
        }
        // Each said in the order asked for, whichever set-up took it first.
        let (added, already) = offered
            .into_iter()
            .partition(|o| added.iter().any(|a| same_item(a, o)));
        Ok(ListedAdded {
            before,
            added,
            already,
            refused,
        })
    }

    /// Makes one change to a page's rows in a records analysis (a cell typed, a row added or
    /// removed), on the page's answers as the researcher left them: the model's stay as they
    /// are, the page's corrected answers hold the change, and the page stays reviewed or not as
    /// it was. A page not read has no rows to change, and those of a bibliography are changed as
    /// references ([`Engine::edit_reference`]).
    pub fn edit_rows(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        index: u32,
        change: &RowEdit,
    ) -> Result<(), EngineError> {
        let job = self.store.job(job_id)?;
        let schema = job
            .setups
            .iter()
            .find(|s| s.id == setup_id)
            .and_then(|s| s.prompt.schema.as_ref())
            .filter(|schema| !kalamu_core::bibliography::is_bibliography(schema))
            .ok_or(EngineError::Rows(kalamu_core::RowError::NotRecords))?;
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
        let fields = kalamu_core::records::edit(schema, &answers, change)?;
        let reviewed = Correction::of(&corrections, piece).is_some_and(|c| c.reviewed);
        self.store.put_correction(&Correction {
            job_id,
            setup_id,
            source_id,
            index,
            text: None,
            fields: Some(fields),
            reviewed,
            updated_at: Timestamp::now(),
        })?;
        self.write_later(job_id);
        Ok(())
    }

    /// Saves several corrections or review marks at once, all or none, as
    /// [`Engine::save_correction`] saves one: what [`Engine::rename_listed`] changed, put back.
    pub fn save_corrections(&self, corrections: Vec<Correction>) -> Result<(), EngineError> {
        let now = Timestamp::now();
        let mut settled = Vec::with_capacity(corrections.len());
        for mut correction in corrections {
            // A cited field's quotations are only ever some of those the model's answer holds.
            self.settle_cited(&mut correction)?;
            correction.updated_at = now;
            settled.push(correction);
        }
        let corrections = settled;
        self.store.put_corrections(&corrections)?;
        let mut jobs: Vec<JobId> = corrections.iter().map(|c| c.job_id).collect();
        jobs.sort_unstable();
        jobs.dedup();
        for job in jobs {
            self.write_later(job);
        }
        Ok(())
    }
}
