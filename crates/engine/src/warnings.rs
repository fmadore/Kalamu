//! What a finished piece is warned of: what was noticed on the model's answer as it came (#466),
//! a translation that gives back the text it was made from, and the words of its text in letters of
//! another alphabet (#607). The review shows them above the text, and `kalamu-cli` prints them.

use std::borrow::Cow;

use kalamu_core::alphabets::other_letters;
use kalamu_core::{
    Correction, CorrectionIndex, Job, JobId, OtherLetters, PieceRef, ResultWarning, SetupId,
    SourceId, StoredResult, Task, aligned, correction,
};

use crate::before::Before;
use crate::{Engine, EngineError};

/// One warning about a finished piece of a job, for `kalamu-cli`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceWarning {
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
    pub piece: PieceRef,
    pub warning: Warned,
}

/// What it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warned {
    /// Noticed on the model's answer.
    Answer(ResultWarning),
    /// Read in the text as the researcher left it.
    OtherLetters(Vec<OtherLetters>),
}

impl Engine {
    /// The warnings about a job's finished pieces, ordered by source, piece and set-up; reads
    /// the job database, and for a translation the texts it was made from.
    pub fn job_warnings(&self, job_id: JobId) -> Result<Vec<PieceWarning>, EngineError> {
        let job = self.store.job(job_id)?;
        let corrections = CorrectionIndex::new(self.store.corrections(job_id)?);
        let mut out = Vec::new();
        // The text before of the source read last, as a source's pieces follow one another.
        let mut read: Option<(SourceId, Before)> = None;
        for state in self.store.pieces(job_id)? {
            let Some(result) = self.store.finished_result(&state)? else {
                continue;
            };
            let before = (job.task == Task::Translation).then(|| {
                if read.as_ref().is_none_or(|(id, _)| *id != state.source_id) {
                    let source = job.sources.iter().find(|s| s.id == state.source_id);
                    read = Some((state.source_id, self.text_before(&job, source)));
                }
                read.as_ref().and_then(|(_, text)| text.of(&state.piece))
            });
            let answer = noticed(&job, &result, before.flatten().as_deref());
            let answer = answer.into_iter().map(Warned::Answer);
            let letters = to_check(&job, corrections.of(&state), Some(&result.output.text));
            let letters = (!letters.is_empty()).then_some(Warned::OtherLetters(letters));
            out.extend(answer.chain(letters).map(|warning| PieceWarning {
                setup_id: state.setup_id,
                source_id: state.source_id,
                index: state.index,
                piece: state.piece.clone(),
                warning,
            }));
        }
        out.sort_by_key(|w| (w.source_id, w.index, w.setup_id));
        Ok(out)
    }

    /// The words to check in a piece as the correction just `kept` leaves it. The model's text is
    /// read again only when the correction puts none in its place.
    pub(crate) fn left_to_check(
        &self,
        kept: &Correction,
    ) -> Result<Vec<OtherLetters>, EngineError> {
        if kept.reviewed {
            return Ok(Vec::new());
        }
        let job = self.store.job(kept.job_id)?;
        let model = match kept.text {
            Some(_) => None,
            None => {
                let pieces =
                    self.store
                        .source_pieces(kept.job_id, kept.setup_id, kept.source_id)?;
                match pieces.iter().find(|piece| piece.index == kept.index) {
                    Some(piece) => self.store.finished_result(piece)?,
                    None => None,
                }
            }
        };
        let model = model.as_ref().map(|result| result.output.text.as_str());
        Ok(to_check(&job, Some(kept), model))
    }
}

/// What was noticed on a piece's answer: as it came, then, for a translation, that it gives back
/// the text it was made from, `before` as the review shows it: the lines of a transcript there
/// have their times and speakers, and so do those that translate them.
pub(crate) fn noticed(
    job: &Job,
    result: &StoredResult,
    before: Option<&str>,
) -> Vec<ResultWarning> {
    let mut noticed = result.output.warnings.clone();
    if let (Task::Translation, Some(before)) = (job.task, before) {
        let translation = match result.output.segments.as_slice() {
            [] => Cow::Borrowed(&result.output.text),
            lines => Cow::Owned(aligned::source_text(lines, 0..lines.len())),
        };
        if correction::given_back(&translation, before) {
            noticed.push(ResultWarning::Untranslated);
        }
    }
    noticed
}

/// The words of a piece in letters of an alphabet that the job's languages do not use
/// ([`other_letters`]), in the researcher's correction when there is one, in the `model`'s text
/// otherwise. Told of a text that is the source's own: a translation or an analysis may explain a
/// word in another alphabet. None once the piece is marked reviewed, as the researcher has read it.
pub(crate) fn to_check(
    job: &Job,
    correction: Option<&Correction>,
    model: Option<&str>,
) -> Vec<OtherLetters> {
    let its_own = job.task.yields_text() && !job.task.answers_in_language();
    if !its_own || correction.is_some_and(|c| c.reviewed) {
        return Vec::new();
    }
    let corrected = correction.and_then(|c| c.text.as_deref());
    match corrected.or(model) {
        Some(text) => other_letters(text, job.settings.languages.codes()),
        None => Vec::new(),
    }
}
