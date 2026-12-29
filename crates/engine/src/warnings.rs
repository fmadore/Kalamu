//! What a finished piece is warned of: what was noticed on the model's answer as it came (#466),
//! a translation that gives back the text it was made from, the words of its text in letters of
//! another alphabet (#607), and where a translation is worth reading against its original (#679).
//! The review shows them above the text, and `kalamu-cli` prints them.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use kalamu_core::alphabets::other_letters;
use kalamu_core::speakers::rename_text;
use kalamu_core::{
    Correction, Job, JobId, JobReading, OtherLetters, PieceRef, ResultWarning, SetupId, SourceId,
    StoredResult, Task, TranslationDoubt, aligned, correction,
};

use crate::translated::Left;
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
    /// Where a translation, as the researcher left it, is worth reading against its original:
    /// what they did not find right.
    Translation(Vec<TranslationDoubt>),
}

/// What the text of a piece is still to be looked at for, as a correction leaves it.
#[derive(Default)]
pub(crate) struct ToLookAt {
    pub letters: Vec<OtherLetters>,
    pub doubts: Vec<TranslationDoubt>,
}

impl Engine {
    /// The warnings about a job's finished pieces, in the order of its files, then of their
    /// pieces and of its set-ups; reads the job database, and for a translation the texts it was
    /// made from.
    pub fn job_warnings(&self, job_id: JobId) -> Result<Vec<PieceWarning>, EngineError> {
        let job = self.store.job(job_id)?;
        let looked = self.looked(&job)?;
        let reading = JobReading::read(self.store.as_ref(), job_id)?;
        let mut out = Vec::new();
        // The pieces of a source follow one another.
        for of_source in reading.pieces().chunk_by(|a, b| a.source_id == b.source_id) {
            let source = job.sources.iter().find(|s| s.id == of_source[0].source_id);
            let mut results: HashMap<String, StoredResult> = HashMap::new();
            for state in of_source {
                if let Some(result) = self.store.finished_result(state)? {
                    results.insert(result.cache_key.clone(), result);
                }
            }
            // Only a translation is compared with the text it was made from.
            let before = self.text_before(&job, source.filter(|_| looked.is_some()));
            before.read_all(of_source.iter().map(|state| &state.piece));
            let mut doubts: HashMap<(SetupId, u32), Vec<TranslationDoubt>> = HashMap::new();
            if let (Some(looked), Some(source)) = (&looked, source) {
                for page in looked.document(source, &before, &reading, &results)? {
                    let reviewed = reading.correction(page.state).is_some_and(|c| c.reviewed);
                    let mut left = page.doubts;
                    left.retain(|doubt| !doubt.accepted && !reviewed);
                    if !left.is_empty() {
                        doubts.insert((page.state.setup_id, page.state.index), left);
                    }
                }
            }
            for state in of_source.iter().filter(|state| state.status.is_finished()) {
                let result = state.cache_key.as_ref().and_then(|key| results.get(key));
                let Some(result) = result else {
                    continue;
                };
                let correction = reading.correction(state);
                let answer = noticed(&job, result, before.of(&state.piece).as_deref());
                let mut warned: Vec<Warned> = answer.into_iter().map(Warned::Answer).collect();
                let letters = to_check(&job, correction, Some(&result.output.text));
                warned.extend((!letters.is_empty()).then_some(Warned::OtherLetters(letters)));
                let doubts = doubts.remove(&(state.setup_id, state.index));
                warned.extend(doubts.map(Warned::Translation));
                out.extend(warned.into_iter().map(|warning| PieceWarning {
                    setup_id: state.setup_id,
                    source_id: state.source_id,
                    index: state.index,
                    piece: state.piece.clone(),
                    warning,
                }));
            }
        }
        let files: HashMap<SourceId, usize> = (0..)
            .zip(&job.sources)
            .map(|(place, source)| (source.id, place))
            .collect();
        let setup = |id: SetupId| job.setups.iter().position(|s| s.id == id);
        out.sort_by_key(|w| (files.get(&w.source_id).copied(), w.index, setup(w.setup_id)));
        Ok(out)
    }

    /// What a piece is still to be looked at for as the correction just `kept` leaves it, its
    /// speakers named as in `names`. Nothing once it is marked reviewed. The model's text is read
    /// again only when the correction puts none in its place, or for a translation.
    pub(crate) fn left_to_check(
        &self,
        kept: &Correction,
        names: &BTreeMap<String, String>,
    ) -> Result<ToLookAt, EngineError> {
        if kept.reviewed {
            return Ok(ToLookAt::default());
        }
        let job = self.store.job(kept.job_id)?;
        let looked = self.looked(&job)?;
        let pieces = match (&kept.text, &looked) {
            (Some(_), None) => Vec::new(),
            _ => self
                .store
                .source_pieces(kept.job_id, kept.setup_id, kept.source_id)?,
        };
        let piece = pieces.iter().find(|piece| piece.index == kept.index);
        let result = match piece {
            Some(piece) => self.store.finished_result(piece)?,
            None => None,
        };
        let model = result.as_ref().map(|result| result.output.text.as_str());
        let mut doubts = Vec::new();
        let source = job.sources.iter().find(|s| s.id == kept.source_id);
        if let (Some(looked), Some(source), Some(state), Some(result)) =
            (&looked, source, piece, &result)
        {
            let text = kept.text.as_deref().unwrap_or(&result.output.text);
            let page = Left {
                state,
                result,
                text: &rename_text(text, names),
            };
            let before = self.text_before(&job, Some(source));
            if before.as_added() {
                doubts = looked.told(source, &before, &[page])?.remove(0);
            }
        }
        Ok(ToLookAt {
            letters: to_check(&job, Some(kept), model),
            doubts,
        })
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
