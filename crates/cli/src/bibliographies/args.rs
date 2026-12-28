//! What `kalamu-cli references` takes: the job, and what is done with the works it read.

use std::path::PathBuf;

use clap::{Args, Subcommand};

/// What `kalamu-cli references` takes: a job that read bibliographies, and an action, or none
/// to list what it read.
#[derive(Args)]
pub struct ReferencesArgs {
    /// The job that read them, by its id or its first characters as `jobs` lists them.
    pub(super) job: String,
    /// The job's set-up, by label or id, when it ran several.
    #[arg(long, global = true)]
    pub(super) setup: Option<String>,
    /// Only this file of the job, by its name as `status` lists it.
    #[arg(long, global = true, value_name = "FILE")]
    pub(super) source: Option<String>,
    /// List only those to read against their page still, with why.
    #[arg(long, conflicts_with = "left_out")]
    pub(super) to_check: bool,
    /// List only those left out of the files.
    #[arg(long)]
    pub(super) left_out: bool,
    #[command(subcommand)]
    pub(super) action: Option<ReferencesAction>,
}

#[derive(Subcommand)]
pub enum ReferencesAction {
    /// Write them as one file, by the ending it is given: .bib (BibTeX), .ris (RIS), .json (CSL
    /// JSON) or .xlsx. The table that says where each was read, and holds those left out, goes
    /// beside it as .xlsx and .csv.
    Export {
        /// The file to write.
        file: PathBuf,
    },
    /// Type values of a reference anew; what the model read is kept beside.
    Set {
        /// The reference, by its citation key as the list gives it.
        key: String,
        /// A part and what it should say: `title="Le fleuve"`, `authors="Diallo, A.; Koné, S."`,
        /// or `volume=` for none. The parts are printed, kind, authors, editors, translators,
        /// title, container, series, date, volume, issue, pages, edition, publisher, place, doi,
        /// isbn, issn, url, accessed, language and doubt; a column of your own goes by its name.
        #[arg(required = true, value_name = "PART=VALUE")]
        values: Vec<String>,
        /// For `printed`, of a reference read in several pieces: which piece, from 1.
        #[arg(long)]
        piece: Option<u32>,
    },
    /// Take back values typed: the model's again.
    PutBack {
        /// The reference, by its citation key as the list gives it.
        key: String,
        /// The parts, as `set` names them.
        #[arg(required = true, value_name = "PART")]
        parts: Vec<String>,
        /// For `printed`, of a reference read in several pieces: which piece, from 1.
        #[arg(long)]
        piece: Option<u32>,
    },
    /// Leave references out of the files: a note, a running head, no reference at all. They
    /// stay in the list and in the table.
    LeaveOut {
        /// The references, by their citation keys as the list gives them.
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
    },
    /// Put references left out back in the files.
    Include {
        /// The references, by their citation keys as the list gives them.
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
    },
    /// Say that references were read against their page: they are no longer to check.
    Check {
        /// The references, by their citation keys as the list gives them.
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
    },
    /// Say that references are to read against their page still.
    Uncheck {
        /// The references, by their citation keys as the list gives them.
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
    },
    /// Join a reference to the one before it, whose rest it is.
    Join {
        /// The second of the two, by its citation key as the list gives it.
        key: String,
    },
    /// Undo a join: a piece of a reference is one of its own again.
    Separate {
        /// The reference, by its citation key as the list gives it.
        key: String,
        /// Where it was read in more than two pieces: the piece that begins the other
        /// reference, from 2.
        #[arg(long)]
        piece: Option<u32>,
    },
    /// Cut a reference in two that were read as one.
    Split {
        /// The reference, by its citation key as the list gives it.
        key: String,
        /// The words the second begins with, as printed.
        #[arg(long, value_name = "WORDS")]
        at: String,
    },
    /// Add a reference that was missed.
    #[command(group = clap::ArgGroup::new("where").args(["after", "page"]).required(true))]
    Add {
        /// Its words, as printed.
        printed: String,
        /// The reference it comes after, by its citation key as the list gives it.
        #[arg(long, value_name = "KEY")]
        after: Option<String>,
        /// The page it is on, after those read there.
        #[arg(long)]
        page: Option<String>,
    },
    /// Take out a reference you added. One the model read is left out instead (`leave-out`).
    Remove {
        /// The reference, by its citation key as the list gives it.
        key: String,
    },
}
