//! The formats that need to know where the text sits on the page (a searchable PDF, ALTO and
//! PAGE XML), and what a job of several set-ups or files has none of them for. They are chosen
//! for the set-ups whose model reports it, and written for those alone: this says for whom they
//! are not, rather than leaving the researcher to look for the files (#607).

use std::path::Path;

use kalamu_core::{ExportFormat, InputKind, Job, SetupId, SourceFile, SourceId, Task};
use serde::Serialize;
use ts_rs::TS;

use crate::Engine;

/// Formats chosen that a job does not write, for want of the text's place on the page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Unplaced {
    /// The formats, in the job's order.
    pub formats: Vec<ExportFormat>,
    /// The set-ups whose model does not report where its text sits. None for a correction, whose
    /// text's place comes with each file.
    pub setups: Vec<SetupId>,
    /// For a correction, the files whose text came without its place on the page.
    pub files: Vec<SourceId>,
}

impl Engine {
    /// Which of the job's formats are left out for want of the text's place, and for whom;
    /// `None` when every one is written.
    pub fn unplaced(&self, job: &Job) -> Option<Unplaced> {
        self.unplaced_in(job, &job.output.formats)
    }

    /// [`Engine::unplaced`] for the formats given rather than the job's own.
    pub(super) fn unplaced_in(&self, job: &Job, formats: &[ExportFormat]) -> Option<Unplaced> {
        let (source, setup) = (job.sources.first()?, job.setups.first()?);
        // Told by each file for a correction, and by each set-up's model for anything else.
        let (setups, without): (Vec<SetupId>, Vec<&SourceFile>) =
            if job.task == Task::TextCorrection {
                let without = |s: &&SourceFile| !self.has_layout(job, setup.id, s);
                (Vec::new(), job.sources.iter().filter(without).collect())
            } else {
                let without = job
                    .setups
                    .iter()
                    .filter(|x| !self.has_layout(job, x.id, source));
                (
                    without.map(|x| x.id).collect(),
                    job.sources.iter().collect(),
                )
            };
        // A searchable PDF is the PDF read with its text laid over it: files that are no PDF
        // have none for that reason, which New job gives.
        let pdf = without
            .iter()
            .any(|s| InputKind::from_path(Path::new(s.original_path())) == Some(InputKind::Pdf));
        let formats: Vec<ExportFormat> = formats
            .iter()
            .copied()
            .filter(|f| {
                f.needs_layout() && job.task.formats().contains(f) && (pdf || !f.needs_pdf_source())
            })
            .collect();
        let files: Vec<SourceId> = if job.task == Task::TextCorrection {
            without.iter().map(|s| s.id).collect()
        } else {
            Vec::new()
        };
        (!formats.is_empty() && !(setups.is_empty() && files.is_empty())).then_some(Unplaced {
            formats,
            setups,
            files,
        })
    }
}
