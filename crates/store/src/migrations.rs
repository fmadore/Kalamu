//! The database's schema: one migration per release that changed it, applied in order.

use super::{
    accepted_doubts, batches, checks, dictionary, frozen_references, handoffs, jobs, meaning,
    memos, new_files, outdated, passages, preparations, progress, projects, region_readings,
    regions, register_checks, results, reuse_decisions, runs, snapshots, spending, units,
};

/// Schema migrations, applied in order; `PRAGMA user_version` records how many have run.
pub(crate) const MIGRATIONS: &[&str] = &[
    r#"
CREATE TABLE jobs (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    task TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    data TEXT NOT NULL
);
CREATE TABLE pieces (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    idx INTEGER NOT NULL,
    piece TEXT NOT NULL,
    status TEXT NOT NULL,
    cache_key TEXT,
    error TEXT,
    attempts INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (job_id, setup_id, source_id, idx)
);
CREATE TABLE results (
    cache_key TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    output TEXT NOT NULL,
    cost_usd REAL,
    duration_ms INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE TABLE corrections (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    idx INTEGER NOT NULL,
    text TEXT,
    reviewed INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (job_id, setup_id, source_id, idx)
);
"#,
    r#"
CREATE TABLE speaker_names (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    label TEXT NOT NULL,
    name TEXT NOT NULL,
    PRIMARY KEY (job_id, setup_id, source_id, label)
);
"#,
    r#"
ALTER TABLE corrections ADD COLUMN fields TEXT;
"#,
    r#"
CREATE TABLE batches (
    id TEXT PRIMARY KEY,
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    phase TEXT NOT NULL,
    submitted_at INTEGER NOT NULL,
    data TEXT NOT NULL
);
CREATE INDEX batches_by_job ON batches(job_id);
"#,
    r#"
ALTER TABLE results ADD COLUMN request TEXT;
"#,
    r#"
ALTER TABLE results ADD COLUMN truncated INTEGER NOT NULL DEFAULT 0;
"#,
    r#"
CREATE TABLE charges (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    setup_id TEXT NOT NULL,
    source_id TEXT NOT NULL,
    idx INTEGER NOT NULL,
    usage TEXT NOT NULL,
    cost_usd REAL,
    created_at INTEGER NOT NULL
);
CREATE INDEX charges_by_job ON charges(job_id);
"#,
    projects::MIGRATION,
    snapshots::MIGRATION,
    runs::MIGRATION,
    r#"
ALTER TABLE documents ADD COLUMN tags TEXT NOT NULL DEFAULT '[]';
"#,
    dictionary::MIGRATION,
    dictionary::PROPOSALS,
    units::MIGRATION,
    projects::DESCRIPTIONS,
    // Lookups by job (a job deleted, a job's documents) and by document (its collections),
    // which the tables' keys, led by another column, do not serve.
    r#"
CREATE INDEX IF NOT EXISTS document_links_by_job ON document_links(job_id, source_id);
CREATE INDEX IF NOT EXISTS preferred_results_by_job ON preferred_results(job_id);
CREATE INDEX IF NOT EXISTS collection_documents_by_document
    ON collection_documents(document_id);
"#,
    // A result's cost and whether it was cut off, which the job list and a job's cost add up:
    // in the table they come after the answer itself, so reading them walked through every
    // answer's pages. The index holds them alone.
    r#"
CREATE INDEX IF NOT EXISTS results_costs ON results(cache_key, cost_usd, truncated);
"#,
    // A source's files marked out of date when a correction or speakers' names are saved, and
    // written later; the mark outlives a crash, so the next launch writes them.
    outdated::MIGRATION,
    // A job's pieces by file, with their set-up and status: a running job's page counts the
    // files it shows from this index alone.
    progress::MIGRATION,
    // Batches of deleted jobs whose files at the provider are still to delete.
    batches::LEFTOVERS,
    // The review queue's random samples and the items kept aside with a note.
    checks::MIGRATION,
    // The results set aside from the review queue, per scope.
    checks::SET_ASIDE,
    // Passages corrected by a model from the review, each a proposal until accepted.
    passages::MIGRATION,
    // The search by meaning: each project's model, consent and the cost of its questions, and
    // each preparation with what it cost.
    meaning::MIGRATION,
    // Regions the researcher drew over a scan, or whose box they adjusted.
    regions::MIGRATION,
    // Regions of a page read again by a model from the review, each a proposal until accepted.
    region_readings::MIGRATION,
    // Since when a project is kept on this computer (#282).
    projects::KEPT_HERE,
    // The spending ledger, what was spent before it, and what each job may spend (#281).
    spending::MIGRATION,
    // The replacements of a pseudonymised copy, by dictionary entry (#214).
    dictionary::REPLACEMENTS,
    // Photographs' preparations, kept by each page's file and frame for the next job (#53).
    preparations::MIGRATION,
    // Pieces refused in a batch that must be sent on their own with server-side fallback.
    "ALTER TABLE pieces ADD COLUMN alone INTEGER NOT NULL DEFAULT 0;",
    // A file's results that could not all be written, and why, for the job's page.
    progress::UNWRITTEN,
    // What the provider said when a preparation for the search by meaning failed.
    meaning::DETAIL,
    // A comparison's reference: the earlier job's corrected and reviewed pages, frozen (#361).
    frozen_references::MIGRATION,
    // Where each result was read and by what exact model (#372): a server's name and address as
    // they stood, and what its provider said of the model at the run's start. NULL for every
    // result stored before, and for a company's service.
    "ALTER TABLE results ADD COLUMN read_on TEXT;",
    // Newest results of one provider's model, for reading its answer timings (#375).
    "CREATE INDEX IF NOT EXISTS results_by_model ON results(provider, model, created_at DESC);",
    // Why a piece failed, as an id the interface words in its own language, beside the English
    // sentence the exports and the log keep.
    jobs::ERROR_REASON,
    // The names left as written in a document's pseudonymised copy, kept beyond the open copy
    // (#214).
    dictionary::LEFT_AS_WRITTEN,
    // Speaker roles (interviewer, interlocutor, interpreter, other) alongside speaker names.
    results::SPEAKER_ROLE,
    // Researcher analytic memos attached to documents, themes, or quotations.
    memos::MIGRATION,
    // Each document's reference, kept whole from a bibliography file (#217).
    projects::REFERENCE,
    // The translations wanted for a dictionary's entries, for a translation's glossary (#167).
    dictionary::TRANSLATIONS,
    // The folders a project looks in for what is new, and the files left out there (#589).
    new_files::MIGRATION,
    // The reviewed selections handed on to a job, as each was approved (#671).
    handoffs::MIGRATION,
    // What the researcher found right where a translation was to be looked at (#679).
    accepted_doubts::MIGRATION,
    // What the researcher said of the passages a project's documents share (#672).
    reuse_decisions::MIGRATION,
    // Opt-in register check sets attached to a job set-up and finding decisions (#678).
    register_checks::MIGRATION,
];

/// The schema's version just before `migration` runs: what a test winds a database back to,
/// whatever migrations came after it.
#[cfg(test)]
pub(crate) fn before(migration: &str) -> usize {
    MIGRATIONS
        .iter()
        .position(|m| *m == migration)
        .unwrap_or_else(|| panic!("not a migration"))
}
