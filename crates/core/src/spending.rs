//! What the researcher spends (#281): a ledger in the job database, one line per paid call or
//! batch answer, which outlives the job and the project it was for and keeps the price applied
//! when it was paid; a job's terms (its ceiling, its estimate, whether it may go past it); and
//! the report Settings › Spending shows and exports.
//!
//! Prices are in US dollars, as the catalogue gives them; nothing is converted.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{JobHold, JobId, ProjectId, ProviderId, SourceId, Table, Timestamp, Usage};

/// What a ledger line paid for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SpendingKind {
    /// A job's piece answered at once (a page, a part of a recording, a document analysed, pages
    /// read together, a table of contents combined).
    Piece,
    /// A piece answered by an economy batch, at the batch's price.
    Batch,
    /// An answer the provider billed though nothing could be kept from it.
    Refused,
    /// A passage corrected or a region read again from the review.
    Review,
    /// A preparation of a project's text for the search by meaning.
    Meaning,
    /// A question to the search by meaning.
    Question,
    /// An answer written from a project's passages (#323).
    Answer,
    /// Counted at the update that brought the ledger, from what the job database held of the
    /// jobs and projects still there; each line at the date its answer was stored.
    Earlier,
}

impl SpendingKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Piece => "piece",
            Self::Batch => "batch",
            Self::Refused => "refused",
            Self::Review => "review",
            Self::Meaning => "meaning",
            Self::Question => "question",
            Self::Answer => "answer",
            Self::Earlier => "earlier",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "piece" => Self::Piece,
            "batch" => Self::Batch,
            "refused" => Self::Refused,
            "review" => Self::Review,
            "meaning" => Self::Meaning,
            "question" => Self::Question,
            "answer" => Self::Answer,
            "earlier" => Self::Earlier,
            _ => return None,
        })
    }
}

/// One line of the ledger, as the engine writes it. The store fills the job's and the project's
/// names as they are when it is written, so a line still names them once both are deleted.
#[derive(Debug, Clone, PartialEq)]
pub struct SpendingLine {
    pub at: Timestamp,
    pub kind: SpendingKind,
    pub provider: ProviderId,
    pub model: String,
    pub job: Option<JobId>,
    /// The job's source the call read, for the project it belongs to.
    pub source: Option<SourceId>,
    /// The project, when the call was made for one by name (the search by meaning).
    pub project: Option<ProjectId>,
    pub usage: Usage,
    /// What the call cost at the prices of the catalogue in use when it was paid; `None` for a
    /// model without a price (an engine inside Kalamu, a server of the researcher's own given no
    /// price, a cloud model the list does not price).
    pub cost_usd: Option<f64>,
}

impl SpendingLine {
    /// Whether the line is worth writing: a priced call that reported nothing (the pages after
    /// the first of pages read together, whose call's cost went with the first) is not.
    pub fn counts(&self) -> bool {
        self.cost_usd.is_none() || self.usage.clone().reported().is_some()
    }
}

/// A line of the ledger as it is read back, for the export.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SpendingEntry {
    pub at: Timestamp,
    /// The month in the computer's own time zone, `YYYY-MM`.
    pub month: String,
    pub kind: SpendingKind,
    pub provider: ProviderId,
    pub model: String,
    pub job_id: Option<String>,
    pub job_name: Option<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    #[ts(type = "number")]
    pub input_tokens: u64,
    #[ts(type = "number")]
    pub output_tokens: u64,
    pub audio_seconds: f64,
    pub pages: u32,
    pub batch: bool,
    pub cost_usd: Option<f64>,
}

/// The ledger added up by month, provider, model and project, for Settings › Spending.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SpendingRow {
    /// `YYYY-MM`, in the computer's own time zone.
    pub month: String,
    pub provider: ProviderId,
    pub model: String,
    /// `None` for work no project holds.
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    /// Lines with a price.
    pub priced: u32,
    /// Lines without one, not on this computer (a server of the researcher's own on the
    /// network given no price, a provider no longer known), counted apart and never added in
    /// as nothing.
    pub unpriced: u32,
    #[ts(type = "number")]
    pub input_tokens: u64,
    #[ts(type = "number")]
    pub output_tokens: u64,
    /// What the priced lines cost together.
    pub cost_usd: f64,
    /// Lines without a cost on this computer, nothing to pay (an engine inside Kalamu, a server
    /// of the researcher's own there given no price, #412), counted apart.
    pub here: u32,
}

/// What Settings › Spending shows: the rows of one year, or of every year, and the years the
/// ledger holds, newest first.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SpendingReport {
    pub years: Vec<i32>,
    pub rows: Vec<SpendingRow>,
    /// When the ledger began on this computer: lines before it were counted from what the job
    /// database held then ([`SpendingKind::Earlier`]). `None` before any line.
    pub since: Option<Timestamp>,
    /// Whether some lines were counted at that update from what the job database held.
    pub earlier: bool,
}

/// What a job may spend, kept in the job database so that a job resumed after a restart never
/// runs past its ceiling.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JobLimits {
    pub job: JobId,
    /// Stop at this many US dollars, over all the job's runs; `None` for no ceiling.
    pub ceiling_usd: Option<f64>,
    /// What the job was estimated to cost when it was first started; `None` when it could not
    /// be priced.
    pub estimate_usd: Option<f64>,
    /// Whether the estimate was worked out (`estimate_usd` may still be `None`).
    pub estimated: bool,
    /// The researcher let the job go on past its estimate: it is not paused for it again.
    pub past_estimate: bool,
    /// Why Kalamu paused the job, for a hold that outlives the app (a ceiling, the estimate).
    pub hold: Option<JobHold>,
}

/// How far past its estimate a job's cost may run before the job pauses: half as much again,
/// and at least [`PAST_ESTIMATE_LEAST_USD`] more. The test passes measured the costs of the
/// models they tried at 0.9 to 1.25 times their estimates once thinking and dense pages were
/// counted; at 1.5 times, an estimate as wrong as those before the fixes (twice to 3.4 times)
/// is caught, and an ordinary job is not.
pub const PAST_ESTIMATE_FACTOR: f64 = 1.5;

/// The least a job's cost must pass its estimate by before it pauses, so that a job estimated at
/// a cent is not paused at two.
pub const PAST_ESTIMATE_LEAST_USD: f64 = 0.10;

/// Whether `spent` has passed `estimate` by the margin that pauses a job.
pub fn past_estimate(spent: f64, estimate: f64) -> bool {
    spent > past_estimate_limit(estimate)
}

fn past_estimate_limit(estimate: f64) -> f64 {
    (estimate * PAST_ESTIMATE_FACTOR).max(estimate + PAST_ESTIMATE_LEAST_USD)
}

/// What a job may spend, as the engine checks it: its terms and the researcher's choice to pause
/// a job past its estimate. The hold that would pause it, when it should.
pub fn hold_for(limits: &JobLimits, spent: f64, pause_past_estimate: bool) -> Option<JobHold> {
    if let Some(limit) = limits.ceiling_usd
        && spent >= limit
    {
        return Some(JobHold::Ceiling {
            limit_usd: limit,
            spent_usd: spent,
        });
    }
    if pause_past_estimate
        && !limits.past_estimate
        && let Some(estimate) = limits.estimate_usd
        && past_estimate(spent, estimate)
    {
        return Some(JobHold::PastEstimate {
            estimate_usd: estimate,
            spent_usd: spent,
        });
    }
    None
}

/// The hold that pauses every job once what was spent this month, `month_spent` (the ledger's
/// priced lines since the month began, every job's and the search by meaning's), reaches the
/// monthly ceiling `limit`; none without a ceiling or below it. What the other jobs' batches
/// still with the providers are estimated to cost, `batches_usd`, counts as spent: they will be
/// paid when they come back, whatever is sent meanwhile.
pub fn month_hold(limit: Option<f64>, month_spent: f64, batches_usd: f64) -> Option<JobHold> {
    let limit = limit.filter(|l| l.is_finite() && *l > 0.0)?;
    (month_spent + batches_usd >= limit).then_some(JobHold::Month {
        limit_usd: limit,
        spent_usd: month_spent,
        batches_usd: (month_spent < limit).then_some(batches_usd),
    })
}

/// Calls sent and not yet back, with what they were estimated to cost (#383): counted against a
/// ceiling before another call is sent, so calls sent together cannot pass it together.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InFlight {
    pub calls: u32,
    /// What the calls with an estimate are estimated to cost together.
    pub usd: f64,
    /// Of the calls, those whose cost could not be estimated (a recording whose length could
    /// not be read): no other call is sent beside one near a ceiling.
    pub unknown: u32,
}

impl InFlight {
    /// Counts a call estimated at `usd`, `None` when it could not be estimated.
    pub fn add(&mut self, usd: Option<f64>) {
        self.calls += 1;
        match usd {
            Some(usd) => self.usd += usd,
            None => self.unknown += 1,
        }
    }

    /// Takes away a call [`InFlight::add`] counted, once it is back.
    pub fn remove(&mut self, usd: Option<f64>) {
        self.calls = self.calls.saturating_sub(1);
        match usd {
            Some(usd) => self.usd -= usd,
            None => self.unknown = self.unknown.saturating_sub(1),
        }
        if self.calls == 0 {
            // No sum left to drift.
            self.usd = 0.0;
            self.unknown = 0;
        }
    }

    /// Both together.
    pub fn and(self, other: InFlight) -> InFlight {
        InFlight {
            calls: self.calls + other.calls,
            usd: self.usd + other.usd,
            unknown: self.unknown + other.unknown,
        }
    }
}

/// Amounts added up are off by far less than this, and nothing Kalamu pays costs as little.
const ROUNDING_USD: f64 = 1e-9;

/// Whether a call estimated at `next_usd` (`None` when it cannot be estimated) may be sent now
/// against `limit`, with `spent` paid and `in_flight` sent and not yet back: when what they are
/// all estimated to cost stays within it, or when nothing else is in flight, so that a call
/// always goes alone below a ceiling, as one call always could. Otherwise it waits for the
/// calls in flight to come back. Whether `spent` has reached the limit is the hold's to say
/// ([`hold_for`], [`month_hold`]), asked first.
pub fn may_send(
    limit: Option<f64>,
    spent: f64,
    in_flight: InFlight,
    next_usd: Option<f64>,
) -> bool {
    let Some(limit) = limit.filter(|l| l.is_finite() && *l > 0.0) else {
        return true;
    };
    if in_flight.calls == 0 {
        return true;
    }
    match next_usd {
        Some(next) if in_flight.unknown == 0 => {
            spent + in_flight.usd + next <= limit + ROUNDING_USD
        }
        _ => false,
    }
}

/// The most a job may have cost before it is paused past its estimate, as [`past_estimate`]
/// measures it; `None` when it is never paused for it.
pub fn estimate_limit(limits: &JobLimits, pause_past_estimate: bool) -> Option<f64> {
    if !pause_past_estimate || limits.past_estimate {
        return None;
    }
    limits.estimate_usd.map(past_estimate_limit)
}

/// The ledger's lines as a table, one row per line, for the `.xlsx` and `.csv` export.
pub fn spending_table(entries: &[SpendingEntry]) -> Table {
    const COLUMNS: [&str; 16] = [
        "date",
        "month",
        "kind",
        "provider",
        "model",
        "project_id",
        "project",
        "job_id",
        "job",
        "input_tokens",
        "output_tokens",
        "audio_seconds",
        "pages",
        "batch",
        "priced",
        "cost_usd",
    ];
    let rows = entries
        .iter()
        .map(|e| {
            vec![
                e.at.utc_date_time(),
                e.month.clone(),
                e.kind.as_str().into(),
                e.provider.to_string(),
                e.model.clone(),
                e.project_id.clone().unwrap_or_default(),
                e.project_name.clone().unwrap_or_default(),
                e.job_id.clone().unwrap_or_default(),
                e.job_name.clone().unwrap_or_default(),
                e.input_tokens.to_string(),
                e.output_tokens.to_string(),
                if e.audio_seconds > 0.0 {
                    format!("{:.1}", e.audio_seconds)
                } else {
                    String::new()
                },
                if e.pages > 0 {
                    e.pages.to_string()
                } else {
                    String::new()
                },
                if e.batch { "yes" } else { "no" }.into(),
                if e.cost_usd.is_some() { "yes" } else { "no" }.into(),
                e.cost_usd.map(|c| format!("{c:.6}")).unwrap_or_default(),
            ]
        })
        .collect();
    Table {
        headings: COLUMNS.iter().map(|c| (*c).to_string()).collect(),
        rows,
        cells: Default::default(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn limits(ceiling: Option<f64>, estimate: Option<f64>) -> JobLimits {
        JobLimits {
            ceiling_usd: ceiling,
            estimate_usd: estimate,
            estimated: true,
            ..JobLimits::default()
        }
    }

    #[test]
    fn a_monthly_ceiling_holds_once_the_month_reaches_it() {
        assert_eq!(month_hold(None, 1e9, 0.0), None);
        assert_eq!(
            month_hold(Some(0.0), 1.0, 0.0),
            None,
            "a ceiling of nothing is none"
        );
        assert_eq!(month_hold(Some(f64::NAN), 1.0, 0.0), None);
        assert_eq!(month_hold(Some(20.0), 19.99, 0.0), None);
        let held = |spent_usd, batches_usd| {
            Some(JobHold::Month {
                limit_usd: 20.0,
                spent_usd,
                batches_usd,
            })
        };
        assert_eq!(month_hold(Some(20.0), 20.0, 0.0), held(20.0, None));
        // Other jobs' batches count as spent, and are said when the ceiling is reached with them.
        assert_eq!(month_hold(Some(20.0), 12.0, 7.0), None);
        assert_eq!(month_hold(Some(20.0), 12.0, 8.0), held(12.0, Some(8.0)));
        assert_eq!(month_hold(Some(20.0), 21.0, 8.0), held(21.0, None));
        let held = JobHold::Month {
            limit_usd: 20.0,
            spent_usd: 21.0,
            batches_usd: None,
        };
        assert!(held.is_kept() && !held.resumes_itself());
    }

    #[test]
    fn a_ceiling_holds_once_reached() {
        let terms = limits(Some(1.0), None);
        assert_eq!(hold_for(&terms, 0.99, true), None);
        assert_eq!(
            hold_for(&terms, 1.0, true),
            Some(JobHold::Ceiling {
                limit_usd: 1.0,
                spent_usd: 1.0
            })
        );
    }

    #[test]
    fn the_estimate_holds_past_half_as_much_again_and_ten_cents() {
        // A dollar's job: past $1.50.
        assert!(!past_estimate(1.5, 1.0));
        assert!(past_estimate(1.51, 1.0));
        // A cent's job: past 11 cents, not at two.
        assert!(!past_estimate(0.02, 0.01));
        assert!(past_estimate(0.111, 0.01));
        let terms = limits(None, Some(1.0));
        assert!(matches!(
            hold_for(&terms, 2.0, true),
            Some(JobHold::PastEstimate { .. })
        ));
        // Off in Settings, or let go on by the researcher.
        assert_eq!(hold_for(&terms, 2.0, false), None);
        let waived = JobLimits {
            past_estimate: true,
            ..terms
        };
        assert_eq!(hold_for(&waived, 2.0, true), None);
    }

    /// Three calls of ten cents fit a ceiling of thirty, though a computer adding them finds a
    /// little more.
    #[test]
    fn calls_that_make_up_the_ceiling_exactly_all_go() {
        let mut flying = InFlight::default();
        for _ in 0..3 {
            assert!(may_send(Some(0.3), 0.0, flying, Some(0.1)));
            flying.add(Some(0.1));
        }
        assert!(!may_send(Some(0.3), 0.0, flying, Some(0.1)));
    }

    /// #383: two pages of $0.025 sent together against a ceiling of $0.02 passed it together.
    #[test]
    fn a_call_waits_while_those_in_flight_would_pass_the_ceiling_with_it() {
        let mut flying = InFlight::default();
        // Nothing in flight: a call goes alone, whatever it costs.
        assert!(may_send(Some(0.02), 0.0, flying, Some(0.025)));
        assert!(may_send(Some(0.02), 0.0, flying, None));
        flying.add(Some(0.025));
        assert!(!may_send(Some(0.02), 0.0, flying, Some(0.025)));
        assert!(may_send(None, 0.0, flying, Some(0.025)), "no ceiling");
        // Within the ceiling together, they go together.
        assert!(may_send(Some(0.06), 0.0, flying, Some(0.025)));
        assert!(!may_send(Some(0.06), 0.02, flying, Some(0.025)));
        // A call that cannot be estimated never goes beside another, nor another beside it.
        assert!(!may_send(Some(1.0), 0.0, flying, None));
        flying.add(None);
        flying.remove(Some(0.025));
        assert!(!may_send(Some(1.0), 0.0, flying, Some(0.001)));
        flying.remove(None);
        assert_eq!(flying, InFlight::default(), "everything back");
        assert!(may_send(Some(1.0), 0.0, flying, Some(0.001)));
    }

    #[test]
    fn the_estimates_limit_is_where_the_job_would_pause() {
        let terms = limits(None, Some(1.0));
        assert_eq!(estimate_limit(&terms, true), Some(1.5));
        assert_eq!(estimate_limit(&terms, false), None);
        assert_eq!(estimate_limit(&limits(None, Some(0.01)), true), Some(0.11));
        assert_eq!(estimate_limit(&limits(None, None), true), None);
        let waived = JobLimits {
            past_estimate: true,
            ..terms
        };
        assert_eq!(estimate_limit(&waived, true), None);
    }

    #[test]
    fn a_priced_call_that_reported_nothing_is_not_a_line() {
        let mut line = SpendingLine {
            at: Timestamp(0),
            kind: SpendingKind::Piece,
            provider: ProviderId::new("openai"),
            model: "m".into(),
            job: None,
            source: None,
            project: None,
            usage: Usage::default(),
            cost_usd: Some(0.0),
        };
        assert!(!line.counts());
        line.cost_usd = None;
        assert!(line.counts(), "an engine inside Kalamu is counted apart");
        for kind in [
            SpendingKind::Piece,
            SpendingKind::Batch,
            SpendingKind::Refused,
            SpendingKind::Review,
            SpendingKind::Meaning,
            SpendingKind::Question,
            SpendingKind::Answer,
            SpendingKind::Earlier,
        ] {
            assert_eq!(SpendingKind::parse(kind.as_str()), Some(kind));
        }
    }

    #[test]
    fn non_positive_ceiling_does_not_serialise_calls() {
        let mut flying = InFlight::default();
        flying.add(Some(0.05));
        assert!(may_send(Some(0.0), 0.0, flying, Some(0.05)));
        assert!(may_send(Some(-1.0), 0.0, flying, Some(0.05)));
    }
}
