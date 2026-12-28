//! A source of a running job: opened and planned ([`Engine::prepare`]), its units sent from
//! the job's one pool of calls ([`Engine::send_unit`]), and finished once none of them is left
//! running ([`Engine::finish_source`]): pages combined, parts brought together, files written.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use kalamu_core::{
    Job, JobLimits, ProgressEvent, Setup, SetupId, SourceFile, SourceId, StopSignal, Task,
};
use kalamu_media::OpenSource;

use super::{stop_for, stop_requested};
use crate::aligned::Lines;
use crate::batch::{BatchOutcome, Gathered, ToGather};
use crate::cited::Quotable;
use crate::failure::Failure;
use crate::group::Unit;
use crate::held::Awake;
use crate::in_flight::{Costs, Reservation};
use crate::output::{Found, OutputNames};
use crate::piece::{Input, Outcome};
use crate::placed::{NumberedPage, PlacedPages, WithPageCheck};
use crate::plan::Existing;
use crate::{Control, Engine, EngineError};

/// What every source of a run reads.
pub(super) struct Shared<'j> {
    /// Counted, never copied, by each call sent and each write of a source's files.
    pub(super) job: &'j Arc<Job>,
    /// The job's set-ups, one copy for the run ([`crate::plan::shared_setups`]).
    pub(super) setups: &'j [Arc<Setup>],
    pub(super) control: &'j Mutex<Control>,
    pub(super) stop: &'j StopSignal,
    pub(super) existing: &'j Existing,
    /// Set-ups sent as batches.
    pub(super) batched: &'j HashSet<SetupId>,
    pub(super) spent: &'j Arc<Mutex<f64>>,
    pub(super) names: &'j Arc<OutputNames>,
    /// The job as the run found it: whose files it leaves as they are.
    pub(super) found: &'j Arc<Found>,
    /// What the job may spend, checked between the pages of a chain as before every call.
    pub(super) limits: &'j JobLimits,
    /// The set-ups this pass over the sources sends ([`super::passes`]): every one but where
    /// changing model is costly.
    pub(super) sending: &'j HashSet<SetupId>,
    /// Of these, the tables of contents combined after the pass rather than source by source.
    pub(super) merge_later: &'j HashSet<SetupId>,
}

/// What the sources of a run add up to.
#[derive(Default)]
pub(super) struct Tally {
    pub(super) failed: bool,
    /// A piece stopped part-way is pending again; the job must not read as finished.
    pub(super) interrupted: bool,
    /// Sources that could not be opened or planned in this run: nothing of theirs to combine.
    pub(super) unread: HashSet<SourceId>,
    pub(super) gathered: HashMap<SetupId, Gathered>,
    pub(super) batch: BatchOutcome,
    /// The computer kept awake while the run works, not while it waits for a batch.
    pub(super) awake: Option<Awake>,
}

/// A source opened and planned, whose units are being sent.
pub(super) struct Opened<'j> {
    pub(super) source: &'j SourceFile,
    /// Its place in the job's sources, which tells the answers of two sources apart.
    pub(super) index: usize,
    opened: Arc<OpenSource>,
    lines: Option<Arc<Lines>>,
    quotable: Option<Arc<Quotable>>,
    placed: Option<Arc<PlacedPages>>,
    glossed: Option<Arc<crate::glossary::Glossed>>,
    page_images: Option<Arc<OpenSource>>,
    /// When the original scan/PDF for *with the page* could not be opened while another set-up
    /// in the same comparison does not need images, fail only the `with_page` set-ups.
    page_images_error: Option<Box<Failure>>,
    queue: std::vec::IntoIter<Unit>,
    /// Its units sent and not yet back.
    pub(super) running: usize,
    /// What its calls are estimated to cost, counted while they are in flight.
    costs: Costs,
}

impl Opened<'_> {
    pub(super) fn has_next(&self) -> bool {
        !self.queue.as_slice().is_empty()
    }

    /// What its next unit is estimated to cost.
    pub(super) fn next_cost(&self) -> Option<f64> {
        self.queue
            .as_slice()
            .first()
            .and_then(|u| self.costs.unit(u))
    }

    /// Nothing of it is running, and nothing is left to send or nothing more will be.
    pub(super) fn settled(&self, stopped: bool) -> bool {
        self.running == 0 && (stopped || !self.has_next())
    }
}

/// What preparing a source came to.
pub(super) enum Prepared<'j> {
    Ready(Box<Opened<'j>>),
    /// It could not be opened or planned: reported, and the job goes on without it.
    Unread,
    /// Paused or cancelled while it was planned: the job ends as asked.
    Stopped,
}

impl Engine {
    /// Opens and plans a source, records its pieces, and gathers those sent as batches.
    pub(super) async fn prepare<'j>(
        &self,
        run: &Shared<'_>,
        tally: &mut Tally,
        index: usize,
        source: &'j SourceFile,
    ) -> Result<Prepared<'j>, EngineError> {
        let (job, existing): (&Job, _) = (run.job, run.existing);
        // A file changed since it was added is refused: its pieces would be cached under the
        // fingerprint of what it held then.
        // Opened with the job's stop signal, so a pause ends FFmpeg's work on a recording.
        let open = || {
            let (job, stop) = (run.job.clone(), run.stop.clone());
            let ffmpeg = self.config.ffmpeg.clone();
            tokio::task::spawn_blocking(move || {
                let source = &job.sources[index];
                kalamu_media::check_unchanged(source)?;
                OpenSource::open_for_task(job.task, source, ffmpeg.as_ref(), &stop)
            })
        };
        let mut opened = open()
            .await
            .map_err(|e| EngineError::Output(e.to_string()))?;
        // A frozen text whose file was lost or cut short is written again from the store when
        // the result it was frozen from still gives the same text, then opened again.
        // A text that cannot be written again is reported as unread, as before.
        if opened.is_err() && matches!(self.rewrite_frozen(source), Ok(true)) {
            opened = open()
                .await
                .map_err(|e| EngineError::Output(e.to_string()))?;
        }
        let unread = |tally: &mut Tally, failure: &Failure| {
            tally.failed = true;
            tally.unread.insert(source.id);
            self.source_failed(job, source, existing, failure)
                .map(|()| Prepared::Unread)
        };
        let opened = match opened {
            Ok(o) => Arc::new(o),
            Err(e) => return unread(tally, &Failure::media(&e, source)),
        };
        // A translation of a transcript that kept its times reads its lines.
        let lines = match self.timed_lines(job, source) {
            Ok(lines) => lines,
            Err(error) => return unread(tally, &error),
        };
        // An analysis whose fields cite the text reads its turns.
        let quotable = match self.quotable(job, source) {
            Ok(quotable) => quotable,
            Err(error) => return unread(tally, &error),
        };
        // A correction of a frozen extraction reads its pages one by one (#262).
        let placed = match self.placed_pages(job, source) {
            Ok(placed) => placed,
            Err(error) => return unread(tally, &error),
        };
        // If any correction set-up being sent asks for each page's image (*with the page*), open
        // the original scan or PDF once for this source after checking it has not changed.
        let sending_setups: Vec<&Setup> = job
            .setups
            .iter()
            .filter(|s| run.sending.contains(&s.id))
            .collect();
        let wants_page_images =
            job.task == Task::TextCorrection && sending_setups.iter().any(|s| s.options.with_page);
        let all_want_page_images =
            !sending_setups.is_empty() && sending_setups.iter().all(|s| s.options.with_page);
        let mut page_images_error = None;
        let page_images = if wants_page_images {
            if let Some(orig) = placed.as_ref().and_then(|p| p.original_source.as_ref()) {
                let (orig_clone, stop) = (orig.clone(), run.stop.clone());
                let ffmpeg = self.config.ffmpeg.clone();
                let opened_orig = tokio::task::spawn_blocking(move || {
                    kalamu_media::check_unchanged(&orig_clone)?;
                    OpenSource::open_with_stop(&orig_clone, ffmpeg.as_ref(), &stop)
                })
                .await
                .map_err(|e| EngineError::Output(e.to_string()))?;
                match opened_orig {
                    Ok(o) => Some(Arc::new(o)),
                    Err(e) if all_want_page_images => {
                        return unread(tally, &Failure::media(&e, orig));
                    }
                    Err(e) => {
                        page_images_error = Some(Box::new(Failure::media(&e, orig)));
                        None
                    }
                }
            } else if source.kind == kalamu_core::InputKind::Pdf {
                Some(opened.clone())
            } else {
                None
            }
        } else {
            None
        };
        let plan = match self
            .plan(
                job,
                source,
                &opened,
                existing,
                lines.as_deref(),
                placed.as_deref(),
            )
            .await?
        {
            Ok(plan) => plan,
            // Paused or cancelled while a recording's pauses were found: nothing is
            // planned, and the job ends as asked.
            Err(_) if stop_requested(run.control).is_some() => return Ok(Prepared::Stopped),
            Err(error) => return unread(tally, &error),
        };
        self.emit(ProgressEvent::SourcePrepared {
            job_id: job.id,
            source_id: source.id,
            pieces: plan.piece_count() as u32,
        });

        // A translation's glossary is sent page by page, each with the terms it holds.
        let pieces = |setup| plan.for_setup(setup).to_vec();
        let glossed = self.glossed(job, &opened, pieces, lines.clone()).await?;
        let mut work = self.record_pieces_quoting(
            job,
            run.setups,
            source,
            &plan,
            existing,
            lines.as_deref(),
            quotable.as_deref(),
            placed.as_deref(),
            glossed.as_deref(),
        )?;
        // Every set-up's pieces are recorded; only this pass's are sent ([`super::passes`]).
        work.retain(|(setup, _, _)| run.sending.contains(&setup.id));

        // Timed lines are read back against the lines each passage sent, and quotations
        // looked for in the text, which a batch's collection does not do: they are sent at
        // once, in economy mode too: the rule the estimate prices by ([`crate::batched`]).
        let (to_batch, work): (Vec<_>, Vec<_>) = work.into_iter().partition(|(setup, state, _)| {
            !state.alone
                && crate::batched::in_batch(
                    run.batched.contains(&setup.id),
                    job.task,
                    source,
                    crate::batched::Reads {
                        cites: crate::cited::cites(setup),
                        page_before: setup.options.page_before,
                        keep_layout: crate::placed::is_keep_layout(setup),
                        with_page: setup.options.with_page,
                    },
                )
        });
        let costs = self.source_costs(job, source, &plan);
        for (setup, state, key) in to_batch {
            if stop_requested(run.control).is_some() {
                break;
            }
            let state = match self.to_gather(job, &setup, state, &key)? {
                ToGather::Send(state) => state,
                ToGather::Settled(outcome) => {
                    tally.batch.merge(outcome);
                    continue;
                }
            };
            // Counted from now until its batch is back, so a batch holds only what the
            // ceilings leave room for ([`super::room`]).
            let Some(reserved) = self
                .wait_for_room(run, tally, costs.batched(setup.id), true)
                .await?
            else {
                break;
            };
            let terms = glossed
                .as_ref()
                .and_then(|g| g.found(setup.id, &state.piece));
            let outcome = self
                .gather(
                    job,
                    source,
                    &setup,
                    state,
                    &opened,
                    terms,
                    reserved,
                    &mut tally.gathered,
                    run.stop,
                )
                .await?;
            if let Some(message) = &outcome.fatal {
                stop_for(run.control, job.id, message);
            }
            tally.batch.merge(outcome);
        }

        let queue = self.units(job, source, work).into_iter();
        Ok(Prepared::Ready(Box::new(Opened {
            source,
            index,
            opened,
            lines,
            quotable,
            placed,
            glossed,
            page_images,
            page_images_error,
            queue,
            running: 0,
            costs,
        })))
    }

    /// Takes the next unit of `from` and returns its call, to run on its own task.
    /// `reserved` is its estimate, counted while it is in flight and given back when it ends.
    pub(super) fn send_unit(
        self: &Arc<Self>,
        run: &Shared<'_>,
        from: &mut Opened<'_>,
        reserved: Reservation,
    ) -> Option<impl Future<Output = Result<Outcome, EngineError>> + Send + 'static> {
        let unit = from.queue.next()?;
        from.running += 1;
        let engine = self.clone();
        // The job is counted and its source reached by its place: a call copies neither.
        let (
            job,
            index,
            opened,
            spent,
            stop,
            lines,
            quotable,
            placed,
            glossed,
            page_images,
            page_images_error,
        ) = (
            run.job.clone(),
            from.index,
            from.opened.clone(),
            run.spent.clone(),
            run.stop.clone(),
            from.lines.clone(),
            from.quotable.clone(),
            from.placed.clone(),
            from.glossed.clone(),
            from.page_images.clone(),
            from.page_images_error.clone(),
        );
        let limits = run.limits.clone();
        Some(async move {
            let (job, source): (&Job, _) = (&job, &job.sources[index]);
            match unit {
                Unit::One(work) => {
                    let (setup, state, key) = *work;
                    let _reserved = reserved;
                    let stem = crate::source_stem(&source.file_name, "page");
                    let passage = lines.as_ref().and_then(|l| l.passage(&state.piece, &stem));
                    let cite = quotable
                        .as_ref()
                        .and_then(|q| q.call(&setup, &state.piece, &stem));
                    let input = if let Some(passage) = passage {
                        Input::Lines(passage)
                    } else if let Some(cite) = cite {
                        Input::Cited(cite)
                    } else if job.task == Task::TextCorrection {
                        if setup.options.with_page
                            && let Some(failure) = page_images_error
                        {
                            let mut failed = state;
                            failure.mark(&mut failed);
                            engine.save(&mut failed, None)?;
                            return Ok(Outcome::Failed);
                        }
                        let keep_layout = crate::placed::is_keep_layout(&setup);
                        let want_image = setup.options.with_page && page_images.is_some();
                        let frozen = placed.as_ref().and_then(|p| p.page(&state.piece));
                        let page_text = if let Some(page) = frozen {
                            Some(page.text.clone())
                        } else if want_image || keep_layout {
                            let (o, p) = (opened.clone(), state.piece.clone());
                            tokio::task::spawn_blocking(move || o.text_of(&p).ok())
                                .await
                                .ok()
                                .flatten()
                        } else {
                            None
                        };
                        let regions = frozen.map_or(&[][..], |p| p.regions.as_slice());
                        match (want_image, keep_layout, page_images, page_text) {
                            (true, true, Some(img_src), Some(text)) => {
                                match NumberedPage::with_page(regions, &text) {
                                    Some(check) => Input::WithPage {
                                        opened: img_src,
                                        check: Box::new(check),
                                    },
                                    None => Input::WithPage {
                                        opened: img_src,
                                        check: Box::new(WithPageCheck::new(&text)),
                                    },
                                }
                            }
                            (true, false, Some(img_src), Some(text)) => Input::WithPage {
                                opened: img_src,
                                check: Box::new(WithPageCheck::new(&text)),
                            },
                            (false, true, _, Some(text)) => {
                                match NumberedPage::text_only(&state.piece, &stem, regions, &text) {
                                    Some((input, check)) => Input::Checked {
                                        input,
                                        check: Box::new(check),
                                    },
                                    None => Input::Ready(kalamu_core::PreparedInput {
                                        piece: state.piece.clone(),
                                        mime: "text/plain".into(),
                                        bytes: text.into_bytes().into(),
                                        file_name: format!(
                                            "{stem}-{}.txt",
                                            state.piece.descriptor().replace(':', "-")
                                        ),
                                    }),
                                }
                            }
                            (_, _, _, Some(text)) if frozen.is_some() => {
                                Input::Ready(kalamu_core::PreparedInput {
                                    piece: state.piece.clone(),
                                    mime: "text/plain".into(),
                                    bytes: text.into_bytes().into(),
                                    file_name: format!(
                                        "{stem}-{}.txt",
                                        state.piece.descriptor().replace(':', "-")
                                    ),
                                })
                            }
                            _ => Input::Open(opened),
                        }
                    } else {
                        Input::Open(opened)
                    };
                    let input = match glossed
                        .as_ref()
                        .and_then(|g| g.found(setup.id, &state.piece))
                    {
                        Some(terms) => crate::glossary::with_terms(input, terms),
                        None => input,
                    };
                    engine
                        .process_piece(job, source, setup.step(), state, key, input, spent, &stop)
                        .await
                }
                Unit::Group(setup, items) => {
                    let _reserved = reserved;
                    engine
                        .process_group(job, source, &setup, items, opened, spent, &stop, &limits)
                        .await
                }
                Unit::Chain(setup, pages) => {
                    engine
                        .process_chain(
                            job, source, &setup, pages, opened, spent, &stop, &limits, reserved,
                        )
                        .await
                }
            }
        })
    }

    /// Finishes a source none of whose units is running: combines its pages and brings its
    /// parts together unless the job `stopped`. Returns the set-ups of the pass, whose outputs
    /// the caller then writes where all their pieces of the source are done
    /// ([`Engine::export_finished_apart`]).
    pub(super) async fn finish_source(
        &self,
        run: &Shared<'_>,
        tally: &mut Tally,
        done: &Opened<'_>,
        stopped: bool,
    ) -> Result<Vec<SetupId>, EngineError> {
        let (job, source): (&Job, _) = (run.job, done.source);
        let settle = |outcome: Outcome, tally: &mut Tally| match outcome {
            Outcome::Finished => {}
            Outcome::Interrupted => tally.interrupted = true,
            Outcome::Failed => tally.failed = true,
            Outcome::Fatal(message) => {
                stop_for(run.control, job.id, &message);
                tally.failed = true;
            }
        };
        // The combining call and the second step are paid like the pages: at the job's ceiling,
        // past its estimate or at the month's ceiling, the job pauses before them, and they are
        // made when it is resumed, as after any pause.
        // This pass's set-ups, but those whose combining step waits for the pass's end.
        let mine: Vec<&Setup> = job
            .setups
            .iter()
            .filter(|s| run.sending.contains(&s.id))
            .collect();
        let merging = || {
            mine.iter()
                .copied()
                .filter(|s| !run.batched.contains(&s.id) && !run.merge_later.contains(&s.id))
        };
        let contents = job.task == Task::Contents && merging().next().is_some();
        let parts = done
            .quotable
            .as_ref()
            .is_some_and(|text| mine.iter().any(|s| text.parts(s).is_some()));
        // Counted with the calls of other sources still in flight, as a unit is.
        let reserved = if !stopped && (contents || parts) {
            self.wait_for_room(run, tally, done.costs.second(), false)
                .await?
        } else {
            None
        };
        let stopped = stopped || ((contents || parts) && reserved.is_none());

        // A table of contents: combine the pages of each set-up that read them all.
        if job.task == Task::Contents && !stopped {
            let mut first = true;
            for setup in merging() {
                if !std::mem::take(&mut first)
                    && (stop_requested(run.control).is_some()
                        || self.hold_if_over(job.id, run.limits, run.spent, run.stop))
                {
                    tally.interrupted = true;
                    break;
                }
                let outcome = self
                    .merge_pages(job, source, setup, run.spent, run.stop)
                    .await?;
                let fatal = matches!(outcome, Outcome::Fatal(_));
                settle(outcome, tally);
                if fatal {
                    break;
                }
            }
        }

        // A long text read in parts: bring the parts of each set-up together.
        if let Some(text) = done.quotable.as_ref().filter(|_| !stopped) {
            let mut first = true;
            for setup in mine.iter().copied().filter(|s| text.parts(s).is_some()) {
                if !std::mem::take(&mut first)
                    && (stop_requested(run.control).is_some()
                        || self.hold_if_over(job.id, run.limits, run.spent, run.stop))
                {
                    tally.interrupted = true;
                    break;
                }
                let how = crate::windows::BringTogether { source, setup };
                let outcome = self
                    .second_step(job, source, setup, run.spent, run.stop, &how)
                    .await?;
                let fatal = matches!(outcome, Outcome::Fatal(_));
                settle(outcome, tally);
                if fatal {
                    break;
                }
            }
        }
        drop(reserved);

        Ok(mine.iter().map(|s| s.id).collect())
    }
}
