//! Records read with the page before (#54): the pages of one document and set-up sent in order,
//! one call at a time ([`crate::group::Unit::Chain`]), each after the first with the last entry
//! read on the page before ([`kalamu_core::records::context`]). The pages of a bibliography are
//! always read so, and those of a text, or its passages, with them (#664).
//!
//! A page's key is made when it is sent, from what its page before gave: the entry exactly as
//! sent, or why there is none. The page before is the piece before it in the plan, its answer
//! the result stored under that piece's key, so a run that resumes walks the chain again, skips
//! every page finished under the key it would have now, and sends from the first that is not.
//! Nothing answered is sent again; a page before read again with the same last entry leaves the
//! page after it as it was. A text's page with nothing written on it is not sent at all: it has
//! no entries, and is kept so.

use std::sync::{Arc, Mutex};

use kalamu_core::bibliography::is_bibliography;
use kalamu_core::identity::root_of;
use kalamu_core::records::context::{self, Before, PageBefore};
use kalamu_core::{
    AnalysisSchema, CacheKey, FieldAnswer, FieldValue, Job, JobLimits, PieceState, PieceStatus,
    ProcessOutput, PromptSnapshot, RequestSetting, Setup, SourceFile, StopSignal, Task,
};
use kalamu_media::OpenSource;

use crate::check::AnswerCheck;
use crate::in_flight::Reservation;
use crate::piece::{Input, Outcome};
use crate::{Engine, EngineError};

/// Whether a set-up of `task` with this frozen prompt may read each page with the page before:
/// a records analysis, page by page.
pub(crate) fn reads_with_page_before(task: Task, prompt: &PromptSnapshot) -> bool {
    task == Task::Analysis
        && prompt
            .schema
            .as_ref()
            .is_some_and(kalamu_core::records::is_records)
}

/// Whether a set-up reads `source`'s pages one after another, each with the page before: it
/// asked to, and the source has pages (a text file is read whole, but by what reads its
/// bibliography).
pub(crate) fn chained(setup: &Setup, source: &SourceFile) -> bool {
    setup.options.page_before
        && (source.kind != kalamu_core::InputKind::Text
            || crate::references::of_bibliography(&setup.prompt))
}

/// One page's call: the fields asked with the page before, the request that carries it, and the
/// answer read back into the analysis's own rows.
pub(crate) struct ReadWithBefore {
    schema: AnalysisSchema,
    asked: AnalysisSchema,
    before: PageBefore,
    request: String,
}

impl ReadWithBefore {
    fn new(schema: AnalysisSchema, before: PageBefore) -> Self {
        Self {
            asked: context::asked(&schema),
            request: before.request(&schema),
            schema,
            before,
        }
    }
}

impl AnswerCheck for ReadWithBefore {
    fn schema(&self) -> Option<AnalysisSchema> {
        Some(self.asked.clone())
    }

    fn request(&self) -> Option<&str> {
        Some(&self.request)
    }

    fn settings(&self) -> Vec<RequestSetting> {
        vec![RequestSetting::new(
            "page_before",
            self.before.fix(&self.schema),
        )]
    }

    fn check(&self, mut output: ProcessOutput) -> Result<ProcessOutput, String> {
        output.fields = context::settle(&self.schema, &self.before, &output.fields);
        output.text = self.schema.render(&output.fields);
        Ok(output)
    }
}

/// The page just before in a chain, as the chain left it.
struct Previous {
    state: PieceState,
    /// The key it is finished under, when it is.
    key: Option<CacheKey>,
}

impl Engine {
    /// What the page before gives `state`'s page: none for the first, a gap for a page that
    /// does not follow it, its last entry when it was read. The first page read of a
    /// bibliography may be one far into its document, whose first entry can begin on the page
    /// before: it is told so (another records job's first page keeps the key it has always had).
    fn page_before(
        &self,
        schema: &AnalysisSchema,
        state: &PieceState,
        previous: Option<&Previous>,
    ) -> Result<PageBefore, EngineError> {
        let Some(previous) = previous else {
            let begins = context::begins(&state.piece) || !is_bibliography(schema);
            return Ok(PageBefore::missing(if begins {
                Before::First
            } else {
                Before::NotInJob
            }));
        };
        if !context::follows(&previous.state.piece, &state.piece) {
            return Ok(PageBefore::missing(Before::NotInJob));
        }
        let Some(key) = previous.key.as_ref() else {
            return Ok(PageBefore::missing(Before::NotRead));
        };
        Ok(match self.store.cached_result(key)? {
            Some(result) => {
                PageBefore::from_answer(schema, &result.output.fields, result.output.truncated)
            }
            None => PageBefore::missing(Before::NotRead),
        })
    }

    /// A page with nothing written on it, kept as one that has no entries: nothing is sent, and
    /// it costs nothing.
    fn keep_blank(
        &self,
        setup: &Setup,
        schema: &AnalysisSchema,
        before: PageBefore,
        key: &CacheKey,
        state: &mut PieceState,
    ) -> Result<(), EngineError> {
        let none = kalamu_core::records::group(schema)
            .map(|group| FieldAnswer::new(&group.key, FieldValue::Entries(Vec::new())));
        let check = ReadWithBefore::new(schema.clone(), before);
        let mut settings = check.settings();
        settings.push(RequestSetting::new("page", "blank, not sent"));
        let output = ProcessOutput {
            fields: none.into_iter().collect(),
            ..ProcessOutput::default()
        };
        let output = check.check(output).map_err(EngineError::Output)?;
        let by = (&setup.provider, setup.model.as_str());
        self.keep_answer(&key.0, by, output, settings, 0, None)?;
        state.status = PieceStatus::Done;
        state.clear_error();
        self.save(state, Some(String::new()))
    }

    /// Reads a document's pages for one set-up in order, each with the page before: a page
    /// finished under the key it has now is passed over, any other is sent (or found in the
    /// cache) before the next is looked at. A page that fails leaves the next one read with its
    /// page before marked as not read; a pause, a cancel, or the job's spending limit stops the
    /// chain, the pages after it left as they were. `reserved` is the first page's estimate,
    /// counted while it is in flight; each page after waits for its own, as a unit of the
    /// run's pool does ([`crate::in_flight`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn process_chain(
        &self,
        job: &Job,
        source: &SourceFile,
        setup: &Setup,
        items: Vec<PieceState>,
        opened: Arc<OpenSource>,
        spent: Arc<Mutex<f64>>,
        stop: &StopSignal,
        limits: &JobLimits,
        reserved: Reservation,
    ) -> Result<Outcome, EngineError> {
        let usd = reserved.usd();
        let mut reserved = Some(reserved);
        let Some(schema) = setup.prompt.schema.clone() else {
            return Ok(Outcome::Failed);
        };
        let mut fixes = crate::output::preprocessing(source, self.sends_text(job, setup));
        if let Some(side) = self.image_max_side(&setup.provider, &setup.model) {
            fixes.push(format!("image_max_side:{side}"));
        }
        let text = opened.clone();
        let blank = tokio::task::spawn_blocking(move || text.blank_pieces())
            .await
            .map_err(|e| EngineError::Output(e.to_string()))??;
        let mut failed = false;
        let mut previous: Option<Previous> = None;
        for mut state in items {
            if stop.is_stopped() {
                return Ok(Outcome::Interrupted);
            }
            let before = self.page_before(&schema, &state, previous.as_ref())?;
            let mut page_fixes = crate::plan::piece_fixes(&fixes, source, &state.piece);
            page_fixes.push(before.fix(&schema));
            let (content, place) = source.cache_identity(&state.piece);
            let key = CacheKey::compute(
                job.task,
                content,
                &place,
                setup,
                &job.settings.languages,
                &page_fixes,
            );
            // Finished under this key, or under the key of its answer read again longer.
            if state.status.is_finished()
                && state.cache_key.as_deref().map(root_of) == Some(key.as_str())
            {
                previous = Some(Previous {
                    key: state.cache_key.clone().map(CacheKey),
                    state,
                });
                continue;
            }
            // The answer to this very request that came in a project file ([`crate::brought`]).
            let key = self.key_held(job.id, setup.id, state.cache_key.as_deref(), key);
            // The key its answer is kept under, when a cut-off answer is read again
            // ([`crate::served`]): the next page reads its page before there.
            let (key, _) = self.served(
                job.task,
                &setup.provider,
                &setup.model,
                setup.options.reasoning.as_deref(),
                &key,
                self.digest_of(job.id, &setup.provider, &setup.model)
                    .as_deref(),
            )?;
            if blank.contains(&state.piece) {
                state.cache_key = Some(key.0.clone());
                self.keep_blank(setup, &schema, before, &key, &mut state)?;
                previous = Some(Previous {
                    state,
                    key: Some(key),
                });
                continue;
            }
            // Past the job's ceiling or its estimate: the pages after wait for the job to
            // resume. The run checked before the chain's first call sent.
            let flying = match reserved.take() {
                Some(first) => first,
                None => match self.wait_to_send(job.id, limits, &spent, stop, usd).await {
                    Some(next) => next,
                    None => return Ok(Outcome::Interrupted),
                },
            };
            state.status = PieceStatus::Pending;
            state.cache_key = Some(key.0.clone());
            state.clear_error();
            let check = ReadWithBefore::new(schema.clone(), before);
            let input = Input::OpenChecked {
                opened: opened.clone(),
                check: Box::new(check),
            };
            let kept = state.clone();
            let outcome = self
                .process_piece(
                    job,
                    source,
                    setup.step(),
                    state,
                    key.clone(),
                    input,
                    spent.clone(),
                    stop,
                )
                .await?;
            drop(flying);
            let read = match outcome {
                Outcome::Finished => true,
                Outcome::Failed => {
                    failed = true;
                    false
                }
                Outcome::Interrupted | Outcome::Fatal(_) => return Ok(outcome),
            };
            previous = Some(Previous {
                state: kept,
                key: read.then_some(key),
            });
        }
        Ok(if failed {
            Outcome::Failed
        } else {
            Outcome::Finished
        })
    }
}
