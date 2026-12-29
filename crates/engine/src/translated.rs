//! Where a job's translations are worth reading against their originals (#679): each page as the
//! researcher left it, beside the text it was made from ([`kalamu_core::translated`]), with what
//! they looked at and found right marked so. Told from what is stored and from the job's files,
//! never by a model, and kept in memory while Kalamu is open: a page is told again once its text,
//! its answer or the pages beside it changed.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex};

use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::glossary::{GLOSSARY, Glossary};
use kalamu_core::speakers::rename_text;
use kalamu_core::translated::{self, PageMeasure, Usual};
use kalamu_core::{
    AcceptedDoubt, Alphabet, Job, JobId, JobReading, PieceState, SetupId, SourceFile, SourceId,
    SpeakerIndex, StoredResult, Task, Timestamp, TranslationDoubt,
};

use crate::before::Before;
use crate::control::lock;
use crate::{Engine, EngineError};

mod report;

pub use report::{
    LookedDoubt, LookedPage, PageToLookAt, TranslationChecks, TranslationCounts, TranslationReport,
};

/// Where a document has too few pages of its own to say how long a translation is, how many of
/// its job's say, and how many documents are read for them.
const PAGES_BESIDE: usize = 40;
const DOCUMENTS_BESIDE: usize = 60;

/// What was told of the translations looked at since Kalamu was opened.
#[derive(Default)]
pub(crate) struct Told {
    /// What each page says of the others of its document, by its answer.
    measures: Mutex<HashMap<String, PageMeasure>>,
    /// What each is worth looking at for, by its answer, the text left of it and what is usual.
    doubts: Mutex<HashMap<String, Arc<[TranslationDoubt]>>>,
}

/// A page's translation, as the researcher left it.
pub(crate) struct Left<'a> {
    pub state: &'a PieceState,
    pub result: &'a StoredResult,
    pub text: &'a str,
}

/// The same, with what it is worth looking at for.
pub(crate) struct Page<'a> {
    pub state: &'a PieceState,
    pub text: String,
    pub doubts: Vec<TranslationDoubt>,
}

/// The pages of one document under one set-up, by the answer of each.
type Measures = HashMap<String, PageMeasure>;

/// What is usual of a translation in a job, by set-up and alphabet.
type UsualOf = HashMap<(SetupId, Option<Alphabet>), Option<Usual>>;

/// One translation job looked at, with what is read once for all of its documents.
pub(crate) struct Looked<'a> {
    engine: &'a Engine,
    job: &'a Job,
    glossaries: HashMap<SetupId, Glossary>,
    speakers: SpeakerIndex,
    /// What the researcher found right, and when.
    accepted: HashMap<(SetupId, SourceId, u32, String), Timestamp>,
    /// What is usual in the job, for a document with too few pages to say.
    in_job: Mutex<UsualOf>,
}

impl Engine {
    /// `job` looked at; none for one that translates nothing.
    pub(crate) fn looked<'a>(&'a self, job: &'a Job) -> Result<Option<Looked<'a>>, EngineError> {
        if job.task != Task::Translation {
            return Ok(None);
        }
        let glossaries = job.setups.iter().filter_map(|setup| {
            let glossary = Glossary::read(setup.options.glossary.as_deref()?)?;
            Some((setup.id, glossary))
        });
        let accepted = self.store.accepted_doubts(job.id)?.into_iter();
        Ok(Some(Looked {
            engine: self,
            job,
            glossaries: glossaries.collect(),
            speakers: self.store.speakers(job.id)?,
            accepted: accepted
                .map(|d| ((d.setup_id, d.source_id, d.index, d.key), d.accepted_at))
                .collect(),
            in_job: Mutex::default(),
        }))
    }

    /// Keeps that the researcher found a page's translation right where it was to be looked at
    /// (`key`, [`TranslationDoubt::key`]), or that they no longer do. Neither the translation nor
    /// its corrections change.
    pub fn accept_translation_doubt(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
        index: u32,
        key: &str,
        accepted: bool,
    ) -> Result<(), EngineError> {
        let doubt = AcceptedDoubt {
            job_id: job,
            setup_id: setup,
            source_id: source,
            index,
            key: key.to_string(),
            accepted_at: Timestamp::now(),
        };
        Ok(self.store.set_doubt_accepted(&doubt, accepted)?)
    }
}

impl Looked<'_> {
    /// The pages of a document that were translated, whose answers are among `results`, each as
    /// the researcher left it with what it is worth looking at for.
    pub(crate) fn document<'p>(
        &self,
        source: &SourceFile,
        before: &Before<'_>,
        reading: &'p JobReading,
        results: &HashMap<String, StoredResult>,
    ) -> Result<Vec<Page<'p>>, EngineError> {
        let mut left = Vec::new();
        for setup in &self.job.setups {
            let names = self.speakers.of(setup.id, source.id);
            for state in reading.of(setup.id, source.id) {
                let answer = state
                    .cache_key
                    .as_ref()
                    .filter(|_| state.status.is_finished());
                let Some(result) = answer.and_then(|key| results.get(key)) else {
                    continue;
                };
                let text = reading.correction(state).and_then(|c| c.text.as_deref());
                let text = rename_text(text.unwrap_or(&result.output.text), names);
                left.push((state, result, text));
            }
        }
        let pages = left.iter().map(|(state, result, text)| Left {
            state,
            result,
            text,
        });
        let told = self.told(source, before, &pages.collect::<Vec<_>>())?;
        let pages = left.into_iter().zip(told);
        let pages = pages.map(|((state, _, text), doubts)| Page {
            state,
            text,
            doubts,
        });
        Ok(pages.collect())
    }

    /// What each of these pages of a document is worth looking at for, in their order. Nothing is
    /// told of one whose original cannot be read any more, or has changed since: `before` gives
    /// it, and it is asked for only for the pages not told yet.
    pub(crate) fn told(
        &self,
        source: &SourceFile,
        before: &Before<'_>,
        pages: &[Left<'_>],
    ) -> Result<Vec<Vec<TranslationDoubt>>, EngineError> {
        let mut measures: HashMap<SetupId, Measures> = HashMap::new();
        let mut usual_of: UsualOf = HashMap::new();
        // Each page's mark, with what was told of it already.
        let mut known = Vec::with_capacity(pages.len());
        for page in pages {
            let setup = page.state.setup_id;
            let own = match measures.entry(setup) {
                Entry::Occupied(known) => known.into_mut(),
                Entry::Vacant(new) => new.insert(self.measures(setup, source, before, pages)?),
            };
            let answer = &page.result.cache_key;
            let usual = match own.get(answer).map(|page| (setup, page.alphabet)) {
                None => None,
                Some(of) => match usual_of.get(&of) {
                    Some(usual) => *usual,
                    None => {
                        let usual = match Usual::of(of.1, own.values()) {
                            Some(usual) => Some(usual),
                            None => self.usual_in_job(of)?,
                        };
                        *usual_of.entry(of).or_insert(usual)
                    }
                },
            };
            let says = usual.map(|u| u.mark()).unwrap_or_default();
            let mark = sha256_hex(format!("{answer}\0{says}\0{}", page.text).as_bytes());
            let told = lock(&self.engine.told.doubts).get(&mark).cloned();
            known.push((mark, usual, told));
        }
        let untold = pages.iter().zip(&known);
        let untold = untold.filter(|(_, (_, _, told))| told.is_none());
        let untold: Vec<_> = untold.map(|(page, _)| &page.state.piece).collect();
        let readable = !untold.is_empty() && before.as_added();
        if readable {
            before.read_all(untold);
        }
        let mut out = Vec::with_capacity(pages.len());
        for (page, (mark, usual, told)) in pages.iter().zip(known) {
            let original = || readable.then(|| before.of(&page.state.piece)).flatten();
            let doubts = match told {
                Some(told) => told,
                None => match original() {
                    None => Arc::default(),
                    Some(original) => {
                        let told: Arc<[_]> = self.look(page, &original, usual).into();
                        lock(&self.engine.told.doubts).insert(mark, told.clone());
                        told
                    }
                },
            };
            out.push(self.marked(page.state, &doubts));
        }
        Ok(out)
    }

    fn look(&self, page: &Left<'_>, original: &str, usual: Option<Usual>) -> Vec<TranslationDoubt> {
        // Only the terms sent with the page: an answer kept from another job may have had none.
        let sent = page.result.request.iter().any(|s| s.name == GLOSSARY);
        let glossary = self.glossaries.get(&page.state.setup_id);
        let found = glossary.filter(|_| sent).and_then(|g| g.found(original));
        let terms = found.map(|found| found.terms()).unwrap_or_default();
        translated::doubts(original, page.text, &terms, usual)
    }

    /// `doubts` of a page, those the researcher found right marked so.
    fn marked(&self, page: &PieceState, doubts: &[TranslationDoubt]) -> Vec<TranslationDoubt> {
        let (setup, source, index) = (page.setup_id, page.source_id, page.index);
        let mut doubts = doubts.to_vec();
        for doubt in &mut doubts {
            let known = (setup, source, index, doubt.key.clone());
            doubt.accepted = self.accepted.contains_key(&known);
        }
        doubts
    }

    /// What is usual in the job for a page of this set-up and alphabet, by the first pages of its
    /// other documents.
    fn usual_in_job(&self, of: (SetupId, Option<Alphabet>)) -> Result<Option<Usual>, EngineError> {
        if self.job.sources.len() < 2 {
            return Ok(None);
        }
        // Held while they are read: the documents looked at beside this one wait for it rather
        // than read the same pages again.
        let mut in_job = lock(&self.in_job);
        if let Some(usual) = in_job.get(&of) {
            return Ok(*usual);
        }
        let (setup, alphabet) = of;
        let mut pages: Vec<PageMeasure> = Vec::new();
        for source in self.job.sources.iter().take(DOCUMENTS_BESIDE) {
            let before = self.engine.text_before(self.job, Some(source));
            let measures = self.measures(setup, source, &before, &[])?;
            pages.extend(measures.values().filter(|page| page.tells_of(alphabet)));
            if pages.len() >= PAGES_BESIDE {
                break;
            }
        }
        let usual = Usual::of(alphabet, &pages);
        in_job.insert(of, usual);
        Ok(usual)
    }

    /// What each page of a document says of the others under one set-up, those of `at_hand` told
    /// without asking the store for their answers again.
    fn measures(
        &self,
        setup: SetupId,
        source: &SourceFile,
        before: &Before<'_>,
        at_hand: &[Left<'_>],
    ) -> Result<Measures, EngineError> {
        let engine = self.engine;
        let pieces = engine.store.source_pieces(self.job.id, setup, source.id)?;
        let answered = pieces.iter().filter(|p| p.status.is_finished());
        let answered = answered.filter_map(|p| Some((p, p.cache_key.as_deref()?)));
        let mut out = Measures::new();
        let mut unknown = Vec::new();
        {
            let known = lock(&engine.told.measures);
            for (piece, answer) in answered {
                match known.get(answer) {
                    Some(measure) => _ = out.insert(answer.to_string(), *measure),
                    None => unknown.push((piece, answer)),
                }
            }
        }
        if unknown.is_empty() || !before.as_added() {
            return Ok(out);
        }
        before.read_all(unknown.iter().map(|(piece, _)| &piece.piece));
        let at_hand: HashMap<&str, &StoredResult> = at_hand
            .iter()
            .map(|page| (page.result.cache_key.as_str(), page.result))
            .collect();
        let mut new = Measures::new();
        for (piece, answer) in unknown {
            let Some(original) = before.of(&piece.piece) else {
                continue;
            };
            let measure = match at_hand.get(answer) {
                Some(result) => PageMeasure::of(&original, &result.output.text),
                None => match engine.store.finished_result(piece)? {
                    Some(result) => PageMeasure::of(&original, &result.output.text),
                    None => continue,
                },
            };
            new.insert(answer.to_string(), measure);
        }
        lock(&engine.told.measures).extend(new.clone());
        out.extend(new);
        Ok(out)
    }
}
