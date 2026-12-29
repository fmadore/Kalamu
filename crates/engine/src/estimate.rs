//! What a job will cost before it starts: each set-up's pages or minutes priced from the
//! catalogue, a records analysis page by page, a table of contents' second step apart, and the
//! totals at each pace, economy mode's discount counted only on the sources the run batches;
//! and, for an analysis, a text too long for its model.
//!
//! What the sources give to read is counted in [`read`], and one set-up priced in [`setup`].

mod read;
mod setup;

use kalamu_catalog::CostEstimate;
use kalamu_core::{Pace, ProviderId, Reach, SourceFile, Task};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::batched::AtOnce;
use crate::{Engine, SetupRequest, TextTooLong};

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct EstimateRequest {
    pub task: Task,
    pub sources: Vec<SourceFile>,
    pub setups: Vec<SetupRequest>,
    pub sample_pages: Option<u32>,
    /// A sample's pages spread through each document rather than its first
    /// ([`kalamu_core::PageSample`]); only the pages listed in the answer depend on it.
    #[serde(default)]
    #[ts(optional, as = "Option<bool>")]
    pub sample_spread: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct EstimateRow {
    pub provider: ProviderId,
    pub model: String,
    pub pages: u32,
    pub estimate: CostEstimate,
    /// A table of contents' second step, which combines the pages.
    pub merge: bool,
    /// An analysis's texts this model cannot read, in the order given: a cited analysis's one
    /// passage of which alone is too long even read in parts, any other's longer than the model
    /// reads at once, being sent whole. A job holding one is refused when created
    /// ([`crate::Engine::check_length`]), so this row prices the other sources only, as a job
    /// that leaves them out would cost; absent when every text can be read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<TextTooLong>>")]
    pub too_long: Vec<TextTooLong>,
    /// For a cited analysis of texts too long for this model to read at once, how many parts
    /// they will be read in, all texts together (this row prices the parts, the row after it,
    /// `merge`, the step that brings them together); absent when every text is read whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub parts: Option<u32>,
    /// Why none of this set-up's work goes in a batch in economy mode although its model has a
    /// batch service, as the run decides it ([`crate::batched`]): its economy price is then
    /// absent, as for a model without one. Absent when some of its work is batched, or its model
    /// has no batch service.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at_once: Option<AtOnce>,
    /// For records read with the page before (#54), what that adds to this row: the tokens each
    /// page sends and writes more, and their price over the job at the usual pace. Absent
    /// otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page_before: Option<PageBeforeCost>,
    /// Nothing to pay: the work stays on this computer and costs nothing, as for an engine
    /// inside Kalamu or a server of the researcher's own there given no price (#412). New job
    /// says so in words rather than as a price of nothing.
    pub nothing_to_pay: bool,
    /// How long a page took this model, from the newest pages it read for this task, where its
    /// answers say (a server of the researcher's own on Ollama, #375): New job says "about N s
    /// a page". Absent before it read any, and for every other provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pace: Option<kalamu_core::PagePace>,
}

/// What reading each page with the page before adds to a records job's price.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct PageBeforeCost {
    /// Tokens each page sends and writes more, about.
    pub tokens_per_page: u32,
    /// Their price over the job's pages, at the usual pace; `None` when the model has none.
    pub usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct Estimate {
    pub rows: Vec<EstimateRow>,
    /// The whole job at once; `None` when a row has no price, or a video's or a recording's
    /// length is not known.
    pub total_usd: Option<f64>,
    /// The whole job in economy mode: a model without a batch service, and the work the run
    /// sends at once whatever the pace ([`crate::batched`]), at the usual price.
    pub total_economy_usd: Option<f64>,
    /// The pages read of the first document, numbered from 1, when they are not all of them (a
    /// sample, or those chosen), for New job's diagram (#215): left out when every page is read,
    /// or the document's pages are not known.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<u32>>")]
    pub sample_page_numbers: Vec<u32>,
    /// How many pieces each recording is sent in with the set-ups chosen, for New job's note
    /// on a long recording and its diagram: the count the file's own note gave when it was
    /// added assumed twenty minutes a piece, before any model was chosen. Left out when there
    /// is no recording, or none whose length is known.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::RecordingPieces>>")]
    pub recording_pieces: Vec<crate::RecordingPieces>,
}

impl Estimate {
    /// The whole job's price at its pace: economy mode's batches cost less than the usual price.
    pub fn at(&self, pace: Pace) -> Option<f64> {
        match pace {
            Pace::Fast => self.total_usd,
            Pace::Economy => self.total_economy_usd.or(self.total_usd),
        }
    }
}

impl EstimateRow {
    /// A row that says its price alone.
    fn of(provider: &ProviderId, model: &str, pages: u32, estimate: CostEstimate) -> Self {
        Self {
            provider: provider.clone(),
            model: model.to_owned(),
            pages,
            estimate,
            merge: false,
            too_long: Vec::new(),
            parts: None,
            at_once: None,
            page_before: None,
            nothing_to_pay: false,
            pace: None,
        }
    }
}

impl Engine {
    pub fn estimate(&self, request: &EstimateRequest) -> Estimate {
        self.estimate_beyond(request, 0)
    }

    /// [`Engine::estimate`] of a job as it would be made.
    pub fn estimate_of(&self, new: &crate::NewJob) -> Estimate {
        self.estimate(&EstimateRequest {
            task: new.task,
            sources: new.sources.clone(),
            setups: new.setups.clone(),
            sample_pages: new.settings.sample_pages,
            sample_spread: new.settings.sample_spread,
        })
    }

    /// [`Engine::estimate`], with `cached` of the pages already read under the same key and
    /// taken from the cache at no cost: the rest of a sample ([`crate::rest`]). A table of
    /// contents still combines every page.
    pub(crate) fn estimate_beyond(&self, request: &EstimateRequest, cached: u32) -> Estimate {
        let catalog = self.current_catalog();
        let job = setup::JobRead::of(self, &catalog, request, cached);
        let of_setup = |setup| self.rows_of(&job, setup);
        let mut rows: Vec<EstimateRow> = request.setups.iter().flat_map(of_setup).collect();
        for row in &mut rows {
            row.nothing_to_pay = row.estimate.usd == Some(0.0)
                && self
                    .provider(&row.provider)
                    .is_ok_and(|p| p.reach() == Reach::ThisComputer);
            // How long a page took this model, where its answers kept their timing (#375).
            if !row.merge && matches!(request.task, Task::TextExtraction | Task::Contents) {
                row.pace = self.page_pace(&row.provider, &row.model, request.task);
            }
        }
        let total = |priced: fn(&CostEstimate) -> Option<f64>| {
            rows.iter()
                .try_fold(0.0, |sum, row| Some(sum + priced(&row.estimate)?))
        };
        Estimate {
            total_usd: total(|e| e.usd),
            total_economy_usd: total(|e| e.economy_usd.or(e.usd)),
            rows,
            sample_page_numbers: read::sampled(request),
            recording_pieces: self.recording_pieces_for(request),
        }
    }
}
