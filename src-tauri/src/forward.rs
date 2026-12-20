//! The engine's progress on its way to the interface: a burst of events about the same piece,
//! or of a job's cost, sent as the last of each, so a job reading hundreds of pieces a second
//! does not have the window handle each one.
//!
//! Only what the next event of its kind replaces is gathered ([`Gathered`]): a piece's state by
//! its newer state, a job's cost by its newer cost. A piece that failed is never replaced (the
//! interface lists every failure), and every other event (a job started or finished, a run
//! changed, a source's files written) is sent at once, after what was gathered before it, so
//! the order the engine gave is kept.
//!
//! The search by meaning's progress goes as it comes ([`meaning`]): a preparation says little.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use kalamu_core::{JobId, PieceStatus, ProgressEvent, SetupId, SourceId};
use kalamu_engine::Engine;
use kalamu_projects::Projects;
use kalamu_store::SqliteStore;
use tauri::Emitter;
use tokio::sync::broadcast::error::RecvError;

use crate::{PROGRESS_EVENT, PROGRESS_RESYNC_EVENT};

/// How long a burst is gathered before it is sent: the interface hears of a piece ten times a
/// second at most.
const GATHERED_FOR: Duration = Duration::from_millis(100);

/// What an event replaces when a newer one of its kind arrives before it was sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Piece(JobId, SetupId, SourceId, u32),
    Cost(JobId),
}

/// The events waiting to be sent, in the order the first of each kind arrived.
#[derive(Default)]
pub(crate) struct Gathered {
    waiting: Vec<ProgressEvent>,
    places: HashMap<Slot, usize>,
}

impl Gathered {
    /// Takes one event from the engine. What must be sent now is returned, in order: nothing
    /// when the event waits with the burst, else everything gathered and then the event.
    pub(crate) fn take(&mut self, event: ProgressEvent) -> Vec<ProgressEvent> {
        let slot = match &event {
            ProgressEvent::PieceUpdated {
                job_id,
                setup_id,
                source_id,
                index,
                ..
            } => Slot::Piece(*job_id, *setup_id, *source_id, *index),
            ProgressEvent::CostUpdated { job_id, .. } => Slot::Cost(*job_id),
            _ => {
                let mut now = self.drain();
                now.push(event);
                return now;
            }
        };
        match self.places.get(&slot) {
            // A failure is told whatever follows it: the newer state waits after it.
            Some(&at) if !failed(&self.waiting[at]) => {
                self.waiting[at] = carried(&self.waiting[at], event)
            }
            _ => {
                self.places.insert(slot, self.waiting.len());
                self.waiting.push(event);
            }
        }
        Vec::new()
    }

    /// Everything gathered, to send now.
    pub(crate) fn drain(&mut self) -> Vec<ProgressEvent> {
        self.places.clear();
        std::mem::take(&mut self.waiting)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

fn failed(event: &ProgressEvent) -> bool {
    matches!(
        event,
        ProgressEvent::PieceUpdated {
            status: PieceStatus::Failed,
            ..
        }
    )
}

/// `newer` in the place of `older`, with the start of the text `older` carried when `newer`
/// has none: the interface's latest result is the last text any event showed.
fn carried(older: &ProgressEvent, newer: ProgressEvent) -> ProgressEvent {
    match (older, newer) {
        (
            ProgressEvent::PieceUpdated {
                preview: Some(before),
                ..
            },
            ProgressEvent::PieceUpdated {
                job_id,
                setup_id,
                source_id,
                index,
                piece,
                status,
                error,
                preview: None,
            },
        ) => ProgressEvent::PieceUpdated {
            job_id,
            setup_id,
            source_id,
            index,
            piece,
            status,
            error,
            preview: Some(before.clone()),
        },
        (_, newer) => newer,
    }
}

/// Progress to the interface. A workflow step started from a project is tied to its documents as
/// a job started from the project is, before the interface hears of the step. Events the
/// follower missed (it fell behind a burst larger than the engine keeps) cannot be sent: the
/// interface is told to read everything again instead ([`PROGRESS_RESYNC_EVENT`]).
pub(crate) fn progress(app: &tauri::App, engine: &Arc<Engine>, store: &Arc<SqliteStore>) {
    let mut events = engine.subscribe();
    let handle = app.handle().clone();
    let linker = Arc::new(Projects::new(store.clone(), store.clone()));
    let runs = engine.clone();
    tauri::async_runtime::spawn(async move {
        let mut gathered = Gathered::default();
        let mut due: Option<tokio::time::Instant> = None;
        let send = |events: Vec<ProgressEvent>| {
            for event in events {
                let _ = handle.emit(PROGRESS_EVENT, &event);
            }
        };
        loop {
            let received = match due {
                Some(at) => tokio::select! {
                    received = events.recv() => Some(received),
                    () = tokio::time::sleep_until(at) => None,
                },
                None => Some(events.recv().await),
            };
            match received {
                None => send(gathered.drain()),
                Some(Ok(event)) => {
                    if let ProgressEvent::StepStarted { run_id, job_id, .. } = &event {
                        // The tie is written in the job database: off the events' thread.
                        let (runs, linker, run, job) =
                            (runs.clone(), linker.clone(), *run_id, *job_id);
                        if let Err(e) = tauri::async_runtime::spawn_blocking(move || {
                            kalamu_shell::starts::link_step(&runs, &linker, run, job);
                        })
                        .await
                        {
                            tracing::warn!(error = %e, "workflow step not tied to its project");
                        }
                    }
                    send(gathered.take(event));
                }
                Some(Err(RecvError::Lagged(n))) => {
                    tracing::warn!(n, "progress events dropped, the interface reads again");
                    send(gathered.drain());
                    let _ = handle.emit(PROGRESS_RESYNC_EVENT, ());
                }
                Some(Err(RecvError::Closed)) => {
                    send(gathered.drain());
                    break;
                }
            }
            due = match (gathered.is_empty(), due) {
                (true, _) => None,
                (false, Some(at)) => Some(at),
                (false, None) => Some(tokio::time::Instant::now() + GATHERED_FOR),
            };
        }
    });
}

/// The search by meaning's progress to the interface.
pub(crate) fn meaning(app: &tauri::App, meaning: &Arc<kalamu_engine::Meaning>) {
    let mut events = meaning.subscribe();
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        loop {
            match events.recv().await {
                Ok(progress) => {
                    let _ = handle.emit(crate::MEANING_PROGRESS_EVENT, &progress);
                }
                // What was dropped cannot be sent: the interface reads the preparation again.
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    let _ = handle.emit(crate::MEANING_RESYNC_EVENT, ());
                }
                Err(_) => break,
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use kalamu_core::{JobStatus, PieceRef, RunId};

    use super::*;

    fn piece(
        job: JobId,
        setup: SetupId,
        source: SourceId,
        index: u32,
        status: PieceStatus,
        preview: Option<&str>,
    ) -> ProgressEvent {
        ProgressEvent::PieceUpdated {
            job_id: job,
            setup_id: setup,
            source_id: source,
            index,
            piece: PieceRef::Whole,
            status,
            error: (status == PieceStatus::Failed).then(|| "refused".to_string()),
            preview: preview.map(str::to_string),
        }
    }

    #[test]
    fn a_burst_about_one_piece_is_sent_as_its_last_state() {
        let (job, setup, source) = (JobId::new(), SetupId::new(), SourceId::new());
        let mut gathered = Gathered::default();
        for status in [PieceStatus::Pending, PieceStatus::Running] {
            assert!(
                gathered
                    .take(piece(job, setup, source, 0, status, None))
                    .is_empty()
            );
        }
        assert!(
            gathered
                .take(piece(job, setup, source, 1, PieceStatus::Running, None))
                .is_empty()
        );
        assert!(
            gathered
                .take(piece(
                    job,
                    setup,
                    source,
                    0,
                    PieceStatus::Done,
                    Some("Dear")
                ))
                .is_empty()
        );
        for spent in [1, 2, 3] {
            assert!(
                gathered
                    .take(ProgressEvent::CostUpdated {
                        job_id: job,
                        spent_usd: f64::from(spent),
                    })
                    .is_empty()
            );
        }
        assert_eq!(
            gathered.drain(),
            vec![
                piece(job, setup, source, 0, PieceStatus::Done, Some("Dear")),
                piece(job, setup, source, 1, PieceStatus::Running, None),
                ProgressEvent::CostUpdated {
                    job_id: job,
                    spent_usd: 3.0,
                },
            ]
        );
        assert!(gathered.is_empty());
        assert!(gathered.drain().is_empty());
    }

    #[test]
    fn another_jobs_or_another_set_ups_piece_is_another_piece() {
        let (job, setup, source) = (JobId::new(), SetupId::new(), SourceId::new());
        let mut gathered = Gathered::default();
        let events = vec![
            piece(job, setup, source, 0, PieceStatus::Running, None),
            piece(JobId::new(), setup, source, 0, PieceStatus::Running, None),
            piece(job, SetupId::new(), source, 0, PieceStatus::Running, None),
            piece(job, setup, SourceId::new(), 0, PieceStatus::Running, None),
        ];
        for event in &events {
            assert!(gathered.take(event.clone()).is_empty());
        }
        assert_eq!(gathered.drain(), events);
    }

    #[test]
    fn a_failure_is_sent_whatever_follows_it_and_a_text_shown_is_kept() {
        let (job, setup, source) = (JobId::new(), SetupId::new(), SourceId::new());
        let mut gathered = Gathered::default();
        let failed = piece(job, setup, source, 0, PieceStatus::Failed, None);
        let again = piece(job, setup, source, 0, PieceStatus::Running, None);
        gathered.take(failed.clone());
        gathered.take(again.clone());
        // The state after the failure is itself replaced by a newer one.
        let done = piece(job, setup, source, 0, PieceStatus::Done, None);
        gathered.take(done.clone());
        assert_eq!(gathered.drain(), vec![failed, done]);

        // The start of the text one event showed is in the state that replaces it.
        gathered.take(piece(
            job,
            setup,
            source,
            2,
            PieceStatus::Running,
            Some("Dear"),
        ));
        gathered.take(piece(job, setup, source, 2, PieceStatus::Done, None));
        assert_eq!(
            gathered.drain(),
            vec![piece(
                job,
                setup,
                source,
                2,
                PieceStatus::Done,
                Some("Dear")
            )]
        );
    }

    #[test]
    fn a_job_started_or_finished_and_a_run_changed_are_sent_at_once_after_what_waited() {
        let (job, setup, source) = (JobId::new(), SetupId::new(), SourceId::new());
        let mut gathered = Gathered::default();
        let run = RunId::new();
        for event in [
            ProgressEvent::JobStarted {
                job_id: job,
                pieces_total: 2,
                pieces_finished: 0,
            },
            ProgressEvent::RunChanged { run_id: run },
            ProgressEvent::StepStarted {
                run_id: run,
                step: 0,
                job_id: job,
            },
            ProgressEvent::JobPausing { job_id: job },
        ] {
            assert_eq!(gathered.take(event.clone()), vec![event]);
        }
        let last = piece(job, setup, source, 1, PieceStatus::Done, None);
        gathered.take(piece(job, setup, source, 1, PieceStatus::Running, None));
        gathered.take(last.clone());
        let cost = ProgressEvent::CostUpdated {
            job_id: job,
            spent_usd: 0.5,
        };
        gathered.take(cost.clone());
        let finished = ProgressEvent::JobFinished {
            job_id: job,
            status: JobStatus::Completed,
        };
        // The piece's last state and the cost first, then the end of the job: none is lost.
        assert_eq!(gathered.take(finished.clone()), vec![last, cost, finished]);
        assert!(gathered.is_empty());
    }
}
