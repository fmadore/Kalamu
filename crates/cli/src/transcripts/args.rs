//! What `kalamu-cli transcripts` takes: subtitle files to look at or import, or a job that
//! imported some and the recording one was made of.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use crate::listed::FilesFrom;

/// What `kalamu-cli transcripts` takes.
#[derive(Args)]
pub struct TranscriptsArgs {
    #[command(subcommand)]
    pub(super) action: TranscriptsAction,
}

impl TranscriptsArgs {
    /// Whether it makes a job or changes what one holds.
    pub fn changes_jobs(&self) -> bool {
        !matches!(self.action, TranscriptsAction::Check { .. })
    }
}

#[derive(Subcommand)]
pub(super) enum TranscriptsAction {
    /// Say what subtitle files hold before they are imported: how many subtitles, the first and
    /// the last, who speaks, what would not be kept, the recording beside each; or where a file
    /// cannot be read. Nothing is kept.
    Check {
        /// The .srt and .vtt files.
        #[arg(required_unless_present = "files_from", value_name = "FILE")]
        files: Vec<PathBuf>,
        #[command(flatten)]
        listed: FilesFrom,
    },
    /// Import subtitle files as one job, finished as it is made, each subtitle at the times the
    /// file gives it: all of the files, or none when one cannot be read.
    Import(ImportArgs),
    /// Pair a transcript with the recording it was made of, to listen to it in the app's review;
    /// its words and their times stay as they are.
    Pair {
        /// The job, by its id or its first characters as `jobs` lists them.
        job: String,
        /// The audio or video file: it stays where it is, and is not sent.
        #[arg(required_unless_present = "none")]
        recording: Option<PathBuf>,
        /// The subtitle file it goes with, by its name as `status` lists it, when the job
        /// imported several.
        #[arg(long, value_name = "FILE")]
        source: Option<String>,
        /// Take away the recording paired before.
        #[arg(long, conflicts_with = "recording")]
        none: bool,
    },
}

/// What `kalamu-cli transcripts import` takes.
#[derive(Args)]
pub(super) struct ImportArgs {
    /// The .srt and .vtt files.
    #[arg(required_unless_present = "files_from", value_name = "FILE")]
    pub files: Vec<PathBuf>,
    #[command(flatten)]
    pub listed: FilesFrom,
    /// The job's name; the first file's by default.
    #[arg(long)]
    pub name: Option<String>,
    /// The audio or video file the subtitles are of, for one subtitle file: it stays where it
    /// is, and is not sent.
    #[arg(long, value_name = "RECORDING", conflicts_with = "recordings_beside")]
    pub recording: Option<PathBuf>,
    /// Pair each file with the recording that lies beside it under its name, as `check` names it.
    #[arg(long)]
    pub recordings_beside: bool,
    /// A name written among the words that is a speaker's (`Fatou: Bonjour`), repeated for
    /// several; by default, those `check` lists.
    #[arg(long = "speaker", value_name = "NAME", conflicts_with = "no_speakers")]
    pub speakers: Vec<String>,
    /// Leave every name among the words, and read none as a speaker's.
    #[arg(long)]
    pub no_speakers: bool,
    /// The languages spoken (fr, ar…), repeated or separated by commas; by default, what a
    /// WebVTT file says.
    #[arg(long = "language", value_name = "CODE", value_delimiter = ',')]
    pub languages: Vec<String>,
    /// Put the transcripts in this project, by name (any case) or the first characters of its id.
    #[arg(long)]
    pub project: Option<String>,
    /// And in this collection of it, by its name or id.
    #[arg(long, requires = "project")]
    pub collection: Option<String>,
}
