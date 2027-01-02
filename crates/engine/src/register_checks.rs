//! Local pre-export register checks (#678) in the engine: previews, attaches, evaluates and
//! records decisions over a records job's corrected literal dataset without ever calling a model
//! or network service.

use std::collections::{BTreeSet, HashMap, HashSet};

use kalamu_core::records::checks::{evaluate, preview};
use kalamu_core::{
    AnalysisSchema, AttachedCheckSet, CheckCounts, CheckPageInput, CheckPreview, CheckSetError,
    CheckSourceInput, FindingCategory, FindingDecision, FindingDecisionKind, FindingStatus, Job,
    JobId, JobReading, PieceState, PieceStatus, RegisterCheckReport, RegisterCheckSet, RowError,
    Setup, SetupId, Signal, SourceId, StoreError, StoredResult, Task, Timestamp, records,
};

use crate::{Engine, EngineError};

impl Engine {
    /// Previews how `check_set` maps onto the schema of `job_id`'s records set-up, and how many
    /// original rows, joined entries, unread pages and inferred cells exist in the selection.
    pub fn preview_register_checks(
        &self,
        job_id: JobId,
        setup_id: Option<SetupId>,
        check_set: &RegisterCheckSet,
    ) -> Result<CheckPreview, EngineError> {
        let job = self.store.job(job_id)?;
        let (setup, schema) = records_setup(&job, setup_id)?;
        let reading = JobReading::read(self.store.as_ref(), job.id)?;
        let sources = self.check_sources(&job, setup, &reading, None)?;
        Ok(preview(check_set, schema, &sources))
    }

    /// Evaluates `check_set` locally over the full selection of `job_id` under `setup_id` (first
    /// set-up by default), reconciling with any recorded decisions. Never calls a model or
    /// network service.
    pub fn run_register_checks(
        &self,
        job_id: JobId,
        setup_id: Option<SetupId>,
        check_set: &RegisterCheckSet,
    ) -> Result<RegisterCheckReport, EngineError> {
        let mut checked = check_set.clone();
        checked.tidy();
        checked.assign_ids();
        checked.validate()?;
        let job = self.store.job(job_id)?;
        let (setup, schema) = records_setup(&job, setup_id)?;
        let reading = JobReading::read(self.store.as_ref(), job.id)?;
        let sources = self.check_sources(&job, setup, &reading, None)?;
        let decisions = self
            .store
            .register_check_decisions(job.id, Some(setup.id))?;
        Ok(evaluate(
            job.id,
            setup.id,
            setup.label.clone(),
            &checked,
            schema,
            &sources,
            &decisions,
        ))
    }

    /// Attaches (opt-in) a validated check set to one set-up of `job_id` and returns its initial
    /// evaluation report.
    pub fn attach_register_checks(
        &self,
        job_id: JobId,
        setup_id: Option<SetupId>,
        mut check_set: RegisterCheckSet,
    ) -> Result<RegisterCheckReport, EngineError> {
        check_set.tidy();
        check_set.assign_ids();
        check_set.validate()?;
        let job = self.store.job(job_id)?;
        let (setup, schema) = records_setup(&job, setup_id)?;
        let attached = AttachedCheckSet {
            job_id: job.id,
            setup_id: setup.id,
            check_set: check_set.clone(),
            attached_at: Timestamp::now(),
        };
        self.store.put_attached_check_set(&attached)?;
        let reading = JobReading::read(self.store.as_ref(), job.id)?;
        let sources = self.check_sources(&job, setup, &reading, None)?;
        let decisions = self
            .store
            .register_check_decisions(job.id, Some(setup.id))?;
        Ok(evaluate(
            job.id,
            setup.id,
            setup.label.clone(),
            &check_set,
            schema,
            &sources,
            &decisions,
        ))
    }

    /// Detaches any check set from `setup_id` on `job_id`. Previously recorded decisions remain
    /// stored in case the check set is reattached.
    pub fn detach_register_checks(
        &self,
        job_id: JobId,
        setup_id: Option<SetupId>,
    ) -> Result<(), EngineError> {
        let job = self.store.job(job_id)?;
        let (setup, _) = records_setup(&job, setup_id)?;
        self.store.remove_attached_check_set(job.id, setup.id)?;
        Ok(())
    }

    /// Returns the attached check set on `job_id` / `setup_id`, if any.
    pub fn attached_register_checks(
        &self,
        job_id: JobId,
        setup_id: Option<SetupId>,
    ) -> Result<Option<AttachedCheckSet>, EngineError> {
        let job = self.store.job(job_id)?;
        let Ok((setup, _)) = records_setup(&job, setup_id) else {
            return Ok(None);
        };
        Ok(self.store.attached_check_set(job.id, setup.id)?)
    }

    /// Evaluates the currently attached check set for `job_id` / `setup_id`, returning `None`
    /// when no check set is attached or the job is not a records analysis.
    pub fn register_check_report(
        &self,
        job_id: JobId,
        setup_id: Option<SetupId>,
    ) -> Result<Option<RegisterCheckReport>, EngineError> {
        let job = self.store.job(job_id)?;
        let Ok((setup, schema)) = records_setup(&job, setup_id) else {
            return Ok(None);
        };
        let Some(attached) = self.store.attached_check_set(job.id, setup.id)? else {
            return Ok(None);
        };
        let reading = JobReading::read(self.store.as_ref(), job.id)?;
        let sources = self.check_sources(&job, setup, &reading, None)?;
        let decisions = self
            .store
            .register_check_decisions(job.id, Some(setup.id))?;
        Ok(Some(evaluate(
            job.id,
            setup.id,
            setup.label.clone(),
            &attached.check_set,
            schema,
            &sources,
            &decisions,
        )))
    }

    /// Records the researcher's decision (`Acknowledged` with a required note, or `Deferred`) on
    /// one finding of an attached check set and returns the refreshed report. Never alters the
    /// underlying extracted data.
    pub fn decide_register_finding(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        finding_key: &str,
        decision: FindingDecisionKind,
        note: &str,
    ) -> Result<RegisterCheckReport, EngineError> {
        let trimmed_note = note.trim();
        if decision == FindingDecisionKind::Acknowledged && trimmed_note.is_empty() {
            return Err(CheckSetError::NoteRequired.into());
        }
        let report = self
            .register_check_report(job_id, Some(setup_id))?
            .ok_or(EngineError::Store(StoreError::NotFound))?;
        let finding = report
            .findings
            .iter()
            .find(|f| f.key == finding_key)
            .ok_or(EngineError::Store(StoreError::NotFound))?;
        let row_ids: Vec<String> = finding
            .primary_rows
            .iter()
            .chain(finding.related_rows.iter())
            .map(|r| r.row_id.clone())
            .collect();
        let record = FindingDecision {
            job_id,
            setup_id,
            finding_key: finding.key.clone(),
            check_set_id: report.check_set.id.clone(),
            rule_id: finding.rule_id.clone(),
            rule_version: finding.rule_version,
            row_ids,
            reading_version: finding.reading_version.clone(),
            decision,
            note: trimmed_note.to_string(),
            decided_at: Timestamp::now(),
        };
        self.store.put_register_check_decision(&record)?;
        self.register_check_report(job_id, Some(setup_id))?
            .ok_or(EngineError::Store(StoreError::NotFound))
    }

    /// Clears any recorded decision on `finding_key`, reopening the finding, and returns the
    /// refreshed report.
    pub fn reopen_register_finding(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        finding_key: &str,
    ) -> Result<RegisterCheckReport, EngineError> {
        self.store
            .delete_register_check_decision(job_id, setup_id, finding_key)?;
        self.register_check_report(job_id, Some(setup_id))?
            .ok_or(EngineError::Store(StoreError::NotFound))
    }

    /// Scoped check report for one exported document (`ExportDocument.register_checks`), computed
    /// over the full job selection so cross-page and cross-document checks stay accurate, then
    /// filtered to findings touching `source_id`.
    pub(crate) fn document_register_checks(
        &self,
        job: &Job,
        setup: &Setup,
        source_id: SourceId,
    ) -> Result<Option<RegisterCheckReport>, EngineError> {
        if job.task != Task::Analysis {
            return Ok(None);
        }
        let Some(schema) = setup
            .prompt
            .schema
            .as_ref()
            .filter(|s| records::is_records(s))
        else {
            return Ok(None);
        };
        let Some(attached) = self.store.attached_check_set(job.id, setup.id)? else {
            return Ok(None);
        };
        let reading = JobReading::read(self.store.as_ref(), job.id)?;
        let sources = self.check_sources(job, setup, &reading, None)?;
        let decisions = self
            .store
            .register_check_decisions(job.id, Some(setup.id))?;
        let mut report = evaluate(
            job.id,
            setup.id,
            setup.label.clone(),
            &attached.check_set,
            schema,
            &sources,
            &decisions,
        );
        report.findings.retain(|f| {
            f.primary_rows.is_empty()
                || f.primary_rows.iter().any(|r| r.source_id == source_id)
                || f.related_rows.iter().any(|r| r.source_id == source_id)
        });
        report.counts = recount(&report.findings);
        Ok(Some(report))
    }

    /// Open register-check queue signals per `(setup_id, source_id, piece_index)` for *To check*.
    pub(crate) fn register_check_signals(
        &self,
        job: &Job,
        sources: &HashSet<SourceId>,
        reading: &JobReading,
        results: &HashMap<String, StoredResult>,
    ) -> Result<HashMap<(SetupId, SourceId, u32), Signal>, EngineError> {
        if job.task != Task::Analysis {
            return Ok(HashMap::new());
        }
        let attached_list = self.store.attached_check_sets(job.id)?;
        if attached_list.is_empty() {
            return Ok(HashMap::new());
        }
        let mut per_page: HashMap<(SetupId, SourceId, u32), (u32, u32)> = HashMap::new();
        for attached in attached_list {
            let Some(setup) = job.setup(attached.setup_id) else {
                continue;
            };
            let Some(schema) = setup
                .prompt
                .schema
                .as_ref()
                .filter(|s| records::is_records(s))
            else {
                continue;
            };
            let check_sources = self.check_sources(job, setup, reading, Some(results))?;
            let decisions = self
                .store
                .register_check_decisions(job.id, Some(setup.id))?;
            let report = evaluate(
                job.id,
                setup.id,
                setup.label.clone(),
                &attached.check_set,
                schema,
                &check_sources,
                &decisions,
            );
            for finding in &report.findings {
                if finding.status != FindingStatus::Open {
                    continue;
                }
                // Flag every original page touched by the finding's primary fragments once.
                let pages: BTreeSet<(SourceId, u32)> = finding
                    .primary_rows
                    .iter()
                    .filter(|r| sources.contains(&r.source_id))
                    .map(|r| (r.source_id, r.piece_index))
                    .collect();
                for (source_id, piece_index) in pages {
                    let entry = per_page
                        .entry((setup.id, source_id, piece_index))
                        .or_default();
                    match finding.category {
                        FindingCategory::RuleBroken => entry.0 += 1,
                        FindingCategory::IncompleteInput => entry.1 += 1,
                    }
                }
            }
        }
        Ok(per_page
            .into_iter()
            .filter(|(_, (broken, incomplete))| broken + incomplete > 0)
            .map(|(k, (broken, incomplete))| (k, Signal::RegisterChecks { broken, incomplete }))
            .collect())
    }

    fn check_sources(
        &self,
        job: &Job,
        setup: &Setup,
        reading: &JobReading,
        preloaded: Option<&HashMap<String, StoredResult>>,
    ) -> Result<Vec<CheckSourceInput>, EngineError> {
        let mut out = Vec::with_capacity(job.sources.len());
        for source in &job.sources {
            let pieces: Vec<&PieceState> = reading.of(setup.id, source.id).collect();
            let mut pages = Vec::with_capacity(pieces.len());
            for piece in pieces {
                let page_label = source.page_label(&piece.piece);
                if piece.status == PieceStatus::Failed {
                    pages.push(CheckPageInput {
                        piece_index: piece.index,
                        piece: piece.piece.clone(),
                        page_label,
                        failed: Some(
                            piece
                                .error
                                .clone()
                                .unwrap_or_else(|| "Page failed".to_string()),
                        ),
                        reading_version: "failed".into(),
                        fields: Vec::new(),
                    });
                    continue;
                }
                if !piece.status.is_finished() {
                    pages.push(CheckPageInput {
                        piece_index: piece.index,
                        piece: piece.piece.clone(),
                        page_label,
                        failed: Some("Page not read yet".into()),
                        reading_version: "pending".into(),
                        fields: Vec::new(),
                    });
                    continue;
                }
                let correction = reading.correction(piece);
                let fields = if let Some(fields) = correction.and_then(|c| c.fields.clone()) {
                    fields
                } else if let Some(map) = preloaded {
                    piece
                        .cache_key
                        .as_deref()
                        .and_then(|k| map.get(k))
                        .map(|r| r.output.fields.clone())
                        .unwrap_or_default()
                } else {
                    self.store
                        .finished_result(piece)?
                        .map(|r| r.output.fields)
                        .unwrap_or_default()
                };
                let key_part = piece
                    .cache_key
                    .as_deref()
                    .map(|k| &k[..k.len().min(12)])
                    .unwrap_or("none");
                let corr_part = correction.map_or(0, |c| c.updated_at.0);
                let reading_version = format!("{key_part}:{corr_part}");
                pages.push(CheckPageInput {
                    piece_index: piece.index,
                    piece: piece.piece.clone(),
                    page_label,
                    failed: None,
                    reading_version,
                    fields,
                });
            }
            out.push(CheckSourceInput {
                source_id: source.id,
                file_name: source.file_name.clone(),
                page_before: setup.options.page_before,
                pages,
            });
        }
        Ok(out)
    }
}

fn records_setup(
    job: &Job,
    setup_id: Option<SetupId>,
) -> Result<(&Setup, &AnalysisSchema), EngineError> {
    if job.task != Task::Analysis {
        return Err(RowError::NotRecords.into());
    }
    let setup = match setup_id {
        Some(id) => job
            .setup(id)
            .ok_or(EngineError::Store(StoreError::NotFound))?,
        None => job
            .setups
            .first()
            .ok_or(EngineError::Store(StoreError::NotFound))?,
    };
    let schema = setup
        .prompt
        .schema
        .as_ref()
        .filter(|s| records::is_records(s))
        .ok_or(RowError::NotRecords)?;
    Ok((setup, schema))
}

fn recount(findings: &[kalamu_core::CheckFinding]) -> CheckCounts {
    let mut counts = CheckCounts {
        total: findings.len() as u32,
        ..CheckCounts::default()
    };
    let mut pages = BTreeSet::new();
    for f in findings {
        match f.status {
            FindingStatus::Open => {
                counts.open += 1;
                match f.category {
                    FindingCategory::RuleBroken => counts.open_broken += 1,
                    FindingCategory::IncompleteInput => counts.open_incomplete += 1,
                }
                for r in f.primary_rows.iter().chain(f.related_rows.iter()) {
                    pages.insert((r.source_id, r.piece_index));
                }
            }
            FindingStatus::Acknowledged => counts.acknowledged += 1,
            FindingStatus::Deferred => counts.deferred += 1,
        }
    }
    counts.pages_flagged = pages.len() as u32;
    counts
}
