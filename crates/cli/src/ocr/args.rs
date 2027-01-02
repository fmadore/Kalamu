//! Arguments for `kalamu-cli ocr`: check, import, or pair scans with PAGE/ALTO XML files (#699).

use std::path::PathBuf;

use clap::{Args, Subcommand};

use crate::listed::FilesFrom;

/// What `kalamu-cli ocr` takes.
#[derive(Args)]
pub struct OcrArgs {
    #[command(subcommand)]
    pub(super) action: OcrAction,
}

impl OcrArgs {
    /// Whether this command creates a job or changes an existing job's pairing.
    pub fn changes_jobs(&self) -> bool {
        !matches!(self.action, OcrAction::Check { .. })
    }
}

#[derive(Subcommand)]
pub(super) enum OcrAction {
    /// Inspect PAGE XML or ALTO XML files offline before importing: page/region/line counts,
    /// first and last lines, detected script and reading order, warnings, and any scan/PDF
    /// matched beside each file; or where malformed XML failed. Nothing is stored.
    Check {
        /// The PAGE XML or ALTO XML files.
        #[arg(required_unless_present = "files_from", value_name = "FILE")]
        files: Vec<PathBuf>,
        #[command(flatten)]
        listed: FilesFrom,
    },
    /// Import PAGE XML or ALTO XML files as a finished placed-extraction job (offline, no model
    /// calls). Multiple single-page XML files combine into one ordered document by default unless
    /// `--separate` is passed.
    Import(ImportArgs),
    /// Pair a scan, PDF, or ordered images with an imported PAGE/ALTO XML document (or pass
    /// `--none` to remove the pairing).
    Pair {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The PDF or scan image file(s) to pair: kept local and never sent during pairing.
        #[arg(required_unless_present = "none", value_name = "SCAN")]
        scans: Vec<PathBuf>,
        /// The imported XML source to pair with, by its name, when the job holds several.
        #[arg(long, value_name = "FILE")]
        source: Option<String>,
        /// Remove the scan currently paired with this source.
        #[arg(long, conflicts_with = "scans")]
        none: bool,
    },
}

/// What `kalamu-cli ocr import` takes.
#[derive(Args)]
pub(super) struct ImportArgs {
    /// The PAGE XML or ALTO XML files.
    #[arg(required_unless_present = "files_from", value_name = "FILE")]
    pub files: Vec<PathBuf>,
    #[command(flatten)]
    pub listed: FilesFrom,
    /// Name for the job (and combined document); defaults to the first file's stem.
    #[arg(long)]
    pub name: Option<String>,
    /// Combine all given XML files into one multi-page document in order.
    #[arg(long, conflicts_with = "separate")]
    pub as_one: bool,
    /// Import each XML file as its own document rather than combining single-page files.
    #[arg(long)]
    pub separate: bool,
    /// Scan image(s) or PDF to pair with the imported document (repeat for multiple page images).
    #[arg(long = "scan", value_name = "SCAN", conflicts_with = "scans_beside")]
    pub scans: Vec<PathBuf>,
    /// Pair each document with scans or a PDF found beside the XML files (`imageFilename` / stem).
    #[arg(long)]
    pub scans_beside: bool,
    /// Languages of the text (fr, ar, de…), repeated or separated by commas; defaults to XML
    /// language tags when present.
    #[arg(long = "language", value_name = "CODE", value_delimiter = ',')]
    pub languages: Vec<String>,
    /// Add the imported extraction to this project, by name (any case) or id prefix.
    #[arg(long)]
    pub project: Option<String>,
    /// And place it in this collection of the project.
    #[arg(long, requires = "project")]
    pub collection: Option<String>,
}
