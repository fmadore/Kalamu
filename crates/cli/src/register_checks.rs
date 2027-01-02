//! `kalamu-cli checks`: pre-export consistency checks on register rows and extracted tables
//! (#678), using the exact same check-set library (`kalamu-shell`) and engine evaluation as the
//! desktop app. Runs locally on corrected literal values: nothing is sent to a model or network.

use std::path::PathBuf;

use clap::{Args, Subcommand};
use kalamu_core::records::checks::{exceptions_json, exceptions_table};
use kalamu_core::{
    CheckPreview, FindingCategory, FindingDecisionKind, FindingStatus, Job, RegisterCheckReport,
    RegisterCheckSet,
};
use kalamu_shell::exports::{Asked, write_table};
use kalamu_shell::register_checks::{self as shared, RegisterChecksError};
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::jobs::{find_job, find_setup};
use crate::output::{Out, short};
use crate::projects::say_written;
use crate::shell::Shell;

#[derive(Args)]
pub struct ChecksArgs {
    #[command(subcommand)]
    pub action: ChecksAction,
}

impl ChecksArgs {
    pub(crate) fn changes_sets(&self) -> bool {
        matches!(
            self.action,
            ChecksAction::Sets {
                action: Some(
                    CheckSetsAction::Save { .. }
                        | CheckSetsAction::Delete { .. }
                        | CheckSetsAction::Import { .. }
                )
            }
        )
    }
}

#[derive(Subcommand)]
pub enum ChecksAction {
    /// List saved register check sets, or show, save from a file, delete, export or import them.
    Sets {
        #[command(subcommand)]
        action: Option<CheckSetsAction>,
    },
    /// Preview how a check set's columns map onto a job's register schema, whether checks use
    /// original rows or joined logical entries, and how many unread pages and inferred cells
    /// exist.
    Preview {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// A saved check set, by its name (any case) or id.
        #[arg(long, value_name = "SET", conflicts_with = "file")]
        set: Option<String>,
        /// A JSON file holding one check set.
        #[arg(long, value_name = "FILE", conflicts_with = "set")]
        file: Option<PathBuf>,
        /// Which set-up of a comparison job to check (first set-up by default).
        #[arg(long, value_name = "SETUP")]
        setup: Option<String>,
    },
    /// Run register checks locally on a job's corrected literal rows, or show the report for the
    /// check set already attached to the job.
    Run {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// A saved check set, by its name (any case) or id (uses the job's attached set if omitted).
        #[arg(long, value_name = "SET", conflicts_with = "file")]
        set: Option<String>,
        /// A JSON file holding one check set.
        #[arg(long, value_name = "FILE", conflicts_with = "set")]
        file: Option<PathBuf>,
        /// Which set-up of a comparison job to check (first set-up by default).
        #[arg(long, value_name = "SETUP")]
        setup: Option<String>,
        /// Attach this check set to the job so future exports and *To check* include it.
        #[arg(long)]
        attach: bool,
        /// Include acknowledged and deferred findings in the printed list, not only open ones.
        #[arg(long)]
        all: bool,
        /// Write the exceptions report as JSON, Excel workbook (.xlsx) and CSV at this path.
        #[arg(long, value_name = "FILE")]
        export: Option<PathBuf>,
    },
    /// Detach the check set attached to a job set-up (recorded decisions stay stored).
    Detach {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// Which set-up of a comparison job (first set-up by default).
        #[arg(long, value_name = "SETUP")]
        setup: Option<String>,
    },
    /// Acknowledge a finding as written in the historical source, with a required note.
    Acknowledge {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The finding key (or its unique prefix) shown by `checks run`.
        key: String,
        /// Short note explaining why the value stands as written.
        #[arg(long, value_name = "TEXT")]
        note: String,
        /// Which set-up of a comparison job (first set-up by default).
        #[arg(long, value_name = "SETUP")]
        setup: Option<String>,
    },
    /// Defer a finding for later review, with an optional note.
    Defer {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The finding key (or its unique prefix) shown by `checks run`.
        key: String,
        /// Optional note explaining what remains to verify.
        #[arg(long, value_name = "TEXT", default_value = "")]
        note: String,
        /// Which set-up of a comparison job (first set-up by default).
        #[arg(long, value_name = "SETUP")]
        setup: Option<String>,
    },
    /// Reopen an acknowledged or deferred finding.
    Reopen {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The finding key (or its unique prefix) shown by `checks run --all`.
        key: String,
        /// Which set-up of a comparison job (first set-up by default).
        #[arg(long, value_name = "SETUP")]
        setup: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum CheckSetsAction {
    /// List every saved register check set.
    List,
    /// Print one saved check set as JSON.
    Show {
        /// The check set's name (any case) or id.
        set: String,
    },
    /// Save a check set from a JSON file (bumping its version if its rules changed).
    Save {
        /// JSON file holding a check set definition.
        #[arg(long, value_name = "FILE")]
        file: PathBuf,
    },
    /// Delete a saved check set.
    Delete {
        /// The check set's name (any case) or id.
        set: String,
    },
    /// Export one or more saved check sets to a shared JSON file.
    Export {
        /// Output JSON file path.
        #[arg(long, value_name = "FILE")]
        to: PathBuf,
        /// Check sets to export (by name or id).
        #[arg(required = true)]
        sets: Vec<String>,
        /// Overwrite an existing file.
        #[arg(long)]
        replace: bool,
    },
    /// Import check sets from a shared JSON file.
    Import {
        /// Shared JSON file to import.
        file: PathBuf,
    },
}

pub fn dispatch(shell: &Shell, asked: ChecksArgs, out: Out) -> Result<Code, CliError> {
    match asked.action {
        ChecksAction::Sets { action } => dispatch_sets(shell, action, out),
        ChecksAction::Preview {
            job,
            set,
            file,
            setup,
        } => {
            let job = shell.engine.job(find_job(&shell.engine, &job)?)?;
            let setup_id = setup_of(&job, setup.as_deref())?;
            let check_set = resolve_set(shell, set.as_deref(), file.as_deref(), None)?;
            let preview =
                shell
                    .engine
                    .preview_register_checks(job.id, Some(setup_id), &check_set)?;
            say_preview(&job, &preview, out);
            Ok(Code::Done)
        }
        ChecksAction::Run {
            job,
            set,
            file,
            setup,
            attach,
            all,
            export,
        } => {
            let job = shell.engine.job(find_job(&shell.engine, &job)?)?;
            let setup_id = setup_of(&job, setup.as_deref())?;
            let report = if set.is_some() || file.is_some() {
                let check_set = resolve_set(shell, set.as_deref(), file.as_deref(), None)?;
                if attach {
                    shell
                        .engine
                        .attach_register_checks(job.id, Some(setup_id), check_set)?
                } else {
                    shell
                        .engine
                        .run_register_checks(job.id, Some(setup_id), &check_set)?
                }
            } else {
                shell
                    .engine
                    .register_check_report(job.id, Some(setup_id))?
                    .ok_or_else(|| {
                        CliError::Usage(format!(
                            "job {} has no attached register check set: pass --set <NAME> or \
                             --file <JSON> (with --attach to keep it on the job)",
                            short(job.id)
                        ))
                    })?
            };
            if let Some(export_path) = export {
                let file = crate::session::resolve(&export_path);
                let json = exceptions_json(&report).map_err(|e| CliError::Other(e.to_string()))?;
                let written = write_table(
                    &file,
                    Asked::Json(json),
                    &exceptions_table(&report),
                    &shell.exports,
                );
                say_written(&file, written, out)?;
                return Ok(Code::Done);
            }
            say_report(&job, &report, all, out);
            Ok(Code::Done)
        }
        ChecksAction::Detach { job, setup } => {
            let job = shell.engine.job(find_job(&shell.engine, &job)?)?;
            let setup_id = setup_of(&job, setup.as_deref())?;
            shell
                .engine
                .detach_register_checks(job.id, Some(setup_id))?;
            out.say(
                format!("Detached register check set from job {}", short(job.id)),
                json!({ "event": "check_set_detached", "job_id": job.id, "setup_id": setup_id }),
            );
            Ok(Code::Done)
        }
        ChecksAction::Acknowledge {
            job,
            key,
            note,
            setup,
        } => decide(
            shell,
            &job,
            setup.as_deref(),
            &key,
            FindingDecisionKind::Acknowledged,
            &note,
            out,
        ),
        ChecksAction::Defer {
            job,
            key,
            note,
            setup,
        } => decide(
            shell,
            &job,
            setup.as_deref(),
            &key,
            FindingDecisionKind::Deferred,
            &note,
            out,
        ),
        ChecksAction::Reopen { job, key, setup } => {
            let job = shell.engine.job(find_job(&shell.engine, &job)?)?;
            let setup_id = setup_of(&job, setup.as_deref())?;
            let report = shell
                .engine
                .register_check_report(job.id, Some(setup_id))?
                .ok_or_else(|| {
                    CliError::NotFound(format!(
                        "job {} has no attached register check set",
                        short(job.id)
                    ))
                })?;
            let full_key = find_finding_key(&report, &key)?;
            shell
                .engine
                .reopen_register_finding(job.id, setup_id, &full_key)?;
            out.say(
                format!("Reopened finding {}", &full_key[..full_key.len().min(10)]),
                json!({ "event": "check_finding_reopened", "job_id": job.id, "setup_id": setup_id, "key": full_key }),
            );
            Ok(Code::Done)
        }
    }
}

fn dispatch_sets(
    shell: &Shell,
    action: Option<CheckSetsAction>,
    out: Out,
) -> Result<Code, CliError> {
    let mut library = shared::open(&shell.data).map_err(lib_err)?;
    match action.unwrap_or(CheckSetsAction::List) {
        CheckSetsAction::List => {
            let sets = library.list();
            if sets.is_empty() {
                out.note("No saved register check sets.");
            }
            for set in sets {
                out.say(
                    format!(
                        "{} (v{}, {}, {} rules) [{}]",
                        set.name,
                        set.version,
                        view_label(set.source_view),
                        set.rules.len(),
                        set.id
                    ),
                    json!({ "event": "check_set", "check_set": set }),
                );
            }
            Ok(Code::Done)
        }
        CheckSetsAction::Show { set } => {
            let found = shared::find(&library, &set).map_err(checks_err)?;
            let pretty =
                serde_json::to_string_pretty(&found).map_err(|e| CliError::Other(e.to_string()))?;
            out.say(pretty, json!({ "event": "check_set", "check_set": found }));
            Ok(Code::Done)
        }
        CheckSetsAction::Save { file } => {
            let path = crate::session::resolve(&file);
            let parsed = shared::check_set_in(&path).map_err(checks_err)?;
            let saved = library.save(parsed).map_err(lib_err)?;
            out.say(
                format!("Saved “{}” (v{}, {})", saved.name, saved.version, saved.id),
                json!({ "event": "check_set_saved", "check_set": saved }),
            );
            Ok(Code::Done)
        }
        CheckSetsAction::Delete { set } => {
            let found = shared::find(&library, &set).map_err(checks_err)?;
            library.delete(&found.id).map_err(lib_err)?;
            out.say(
                format!("Deleted “{}”", found.name),
                json!({ "event": "check_set_deleted", "id": found.id, "name": found.name }),
            );
            Ok(Code::Done)
        }
        CheckSetsAction::Export { to, sets, replace } => {
            let path = crate::session::resolve(&to);
            crate::not_over(&path, replace)?;
            let ids: Vec<String> = sets
                .iter()
                .map(|s| shared::find(&library, s).map(|found| found.id))
                .collect::<Result<_, _>>()
                .map_err(checks_err)?;
            shared::export(&library, &ids, &path).map_err(checks_err)?;
            out.say(
                format!("Exported {} check set(s) to {}", ids.len(), path.display()),
                json!({ "event": "check_sets_exported", "path": path, "count": ids.len() }),
            );
            Ok(Code::Done)
        }
        CheckSetsAction::Import { file } => {
            let path = crate::session::resolve(&file);
            let added = shared::import(&mut library, &path).map_err(checks_err)?;
            for set in added {
                out.say(
                    format!("Imported “{}” (v{}, {})", set.name, set.version, set.id),
                    json!({ "event": "check_set_imported", "check_set": set }),
                );
            }
            Ok(Code::Done)
        }
    }
}

fn decide(
    shell: &Shell,
    job_asked: &str,
    setup_asked: Option<&str>,
    key_asked: &str,
    decision: FindingDecisionKind,
    note: &str,
    out: Out,
) -> Result<Code, CliError> {
    let job = shell.engine.job(find_job(&shell.engine, job_asked)?)?;
    let setup_id = setup_of(&job, setup_asked)?;
    let report = shell
        .engine
        .register_check_report(job.id, Some(setup_id))?
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "job {} has no attached register check set",
                short(job.id)
            ))
        })?;
    let full_key = find_finding_key(&report, key_asked)?;
    shell
        .engine
        .decide_register_finding(job.id, setup_id, &full_key, decision, note)?;
    let label = match decision {
        FindingDecisionKind::Acknowledged => "acknowledged",
        FindingDecisionKind::Deferred => "deferred",
    };
    out.say(
        format!(
            "Marked finding {} as {label}",
            &full_key[..full_key.len().min(10)]
        ),
        json!({
            "event": "check_finding_decided",
            "job_id": job.id,
            "setup_id": setup_id,
            "key": full_key,
            "decision": label,
            "note": note.trim(),
        }),
    );
    Ok(Code::Done)
}

fn setup_of(job: &Job, asked: Option<&str>) -> Result<kalamu_core::SetupId, CliError> {
    Ok(find_setup(job, asked)?.id)
}

fn resolve_set(
    shell: &Shell,
    set: Option<&str>,
    file: Option<&std::path::Path>,
    fallback: Option<RegisterCheckSet>,
) -> Result<RegisterCheckSet, CliError> {
    if let Some(name) = set {
        let library = shared::open(&shell.data).map_err(lib_err)?;
        return shared::find(&library, name).map_err(checks_err);
    }
    if let Some(path) = file {
        let resolved = crate::session::resolve(path);
        return shared::check_set_in(&resolved).map_err(checks_err);
    }
    fallback.ok_or_else(|| {
        CliError::Usage("pass --set <NAME> or --file <JSON> to choose a check set".into())
    })
}

fn find_finding_key(report: &RegisterCheckReport, asked: &str) -> Result<String, CliError> {
    let typed = asked.trim().to_lowercase();
    let mut matches: Vec<&str> = report
        .findings
        .iter()
        .filter(|f| !typed.is_empty() && f.key.starts_with(&typed))
        .map(|f| f.key.as_str())
        .collect();
    matches.sort_unstable();
    matches.dedup();
    match matches.as_slice() {
        [key] => Ok((*key).to_string()),
        [] => Err(CliError::NotFound(format!(
            "no finding “{asked}”: `kalamu-cli checks run {} --all` lists them by key",
            short(report.job_id)
        ))),
        _ => Err(CliError::Usage(format!(
            "several findings start with “{asked}”: give more of the key"
        ))),
    }
}

fn say_preview(job: &Job, preview: &CheckPreview, out: Out) {
    let line = format!(
        "Preview “{}” (v{}) on {} — view: {}; {} original rows, {} joined entries ({} continued), {} unread pages, {} inferred cells (literal corrected values only){}",
        preview.check_set_name,
        preview.check_set_version,
        short(job.id),
        view_label(preview.source_view),
        preview.original_rows,
        preview.joined_entries,
        preview.continued_entries,
        preview.unread_pages,
        preview.inferred_cells,
        if preview.unmatched_columns.is_empty() {
            String::new()
        } else {
            format!(
                "; unmatched columns: {}",
                preview.unmatched_columns.join(", ")
            )
        }
    );
    out.say(
        line,
        json!({ "event": "check_preview", "job_id": job.id, "preview": preview }),
    );
}

fn say_report(job: &Job, report: &RegisterCheckReport, all: bool, out: Out) {
    let c = &report.counts;
    let summary = format!(
        "Register checks “{}” (v{}, {}) on {}: {} open ({} rule broken, {} incomplete input), {} acknowledged, {} deferred",
        report.check_set.name,
        report.check_set.version,
        view_label(report.check_set.source_view),
        short(job.id),
        c.open,
        c.open_broken,
        c.open_incomplete,
        c.acknowledged,
        c.deferred
    );
    out.say(
        summary,
        json!({
            "event": "check_report",
            "job_id": report.job_id,
            "setup_id": report.setup_id,
            "check_set": report.check_set,
            "preview": report.preview,
            "counts": report.counts,
        }),
    );
    for finding in &report.findings {
        if !all && finding.status != FindingStatus::Open {
            continue;
        }
        let cat = match finding.category {
            FindingCategory::RuleBroken => "rule_broken",
            FindingCategory::IncompleteInput => "incomplete_input",
        };
        let pages: Vec<String> = finding
            .primary_rows
            .iter()
            .map(|r| match r.row_index {
                Some(row) => format!("{} p.{} row {}", r.file_name, r.piece.label(), row + 1),
                None => format!("{} p.{}", r.file_name, r.piece.label()),
            })
            .collect();
        let line = format!(
            "  {} [{}] {} — {} (observed: “{}”{}) @ {}",
            &finding.key[..finding.key.len().min(10)],
            cat,
            finding.rule_label,
            status_label(finding.status),
            finding.observed,
            finding
                .expected
                .as_deref()
                .map(|e| format!(", expected: {e}"))
                .unwrap_or_default(),
            pages.join(" + ")
        );
        out.say(
            line,
            json!({ "event": "check_finding", "finding": finding }),
        );
    }
}

fn view_label(view: kalamu_core::CheckView) -> &'static str {
    match view {
        kalamu_core::CheckView::OriginalRows => "original rows",
        kalamu_core::CheckView::JoinedEntries => "joined entries",
    }
}

fn status_label(status: FindingStatus) -> &'static str {
    match status {
        FindingStatus::Open => "open",
        FindingStatus::Acknowledged => "acknowledged",
        FindingStatus::Deferred => "deferred",
    }
}

fn lib_err(e: kalamu_prompts::PromptError) -> CliError {
    CliError::Usage(e.to_string())
}

fn checks_err(e: RegisterChecksError) -> CliError {
    match e {
        RegisterChecksError::NotFound(m) => CliError::NotFound(m),
        RegisterChecksError::Library(e) => CliError::Usage(e.to_string()),
        RegisterChecksError::File(_, e) => CliError::Other(e.to_string()),
    }
}
