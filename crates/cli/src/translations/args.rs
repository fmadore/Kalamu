//! What `kalamu-cli translation` takes: the job, and what is done with what there is to read again.

use std::path::PathBuf;

use clap::{Args, Subcommand};

/// What `kalamu-cli translation` takes: a job that translated texts, and an action, or none to
/// list what is worth reading against its original.
#[derive(Args)]
pub struct TranslationArgs {
    /// The job that translated them, by its id or its first characters as `jobs` lists them.
    pub(super) job: String,
    /// Only this set-up of the job, by label or id, when it ran several.
    #[arg(long, global = true)]
    pub(super) setup: Option<String>,
    /// Only this file of the job, by its name as `status` lists it.
    #[arg(long, global = true, value_name = "FILE")]
    pub(super) source: Option<String>,
    /// List the other pages too, and what you found right or is on a page you marked reviewed.
    #[arg(long)]
    pub(super) all: bool,
    #[command(subcommand)]
    pub(super) action: Option<TranslationAction>,
}

#[derive(Subcommand)]
pub enum TranslationAction {
    /// Say that you read passages against their original and found them right: they are no
    /// longer to look at, until the passage or its translation changes. The translation itself
    /// is left as it is.
    Check {
        /// The passages, by their keys as the list gives them, or their first characters.
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
    },
    /// Say that passages are to look at still.
    Uncheck {
        /// The passages, by their keys as the list gives them (`--all` lists those you found
        /// right), or their first characters.
        #[arg(required = true, value_name = "KEY")]
        keys: Vec<String>,
    },
    /// Write the report: every page that was looked at, what there is to read again with both
    /// passages, and what you found right. A workbook and a CSV of the passages go beside it.
    Export {
        /// The file to write (.json).
        file: PathBuf,
    },
}
