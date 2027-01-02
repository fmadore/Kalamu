//! The commands that make and run work, each at the engine's level and through it alone: what
//! the app's New job, Start and *Retry* do, with the same refusals, which live in the engine (a
//! project kept on this computer, a spending ceiling, a missing key) or are asked of it (consent
//! to send).

mod again;
mod chosen_pages;
mod consent;
mod decided;
mod estimate;
mod follow;
mod given;
mod models;
mod pages;
mod run;
mod sources;

pub use again::{ResumeArgs, ResumeAsked, resume, retry};
pub use chosen_pages::{BibliographyPages, ChosenPages};
pub(crate) use consent::{agree, beside_agreed, confirmed, may_delete, provider_names};
#[cfg(test)]
pub(crate) use decided::lines as decision_lines;
pub(crate) use decided::lines_of as decision_lines_of;
pub(crate) use decided::say as say_decisions;
pub(crate) use estimate::{estimate_only, estimate_usd};
pub(crate) use follow::{Begin, Unreachable, batch_words, follow};
pub(crate) use given::own_result;
pub use models::models;
pub use pages::Pages;
pub(crate) use pages::Prepared;
pub use run::{RunArgs, TextOf, UnitsOf, run};
#[cfg(test)]
pub use run::{RunAsked, run_with};
pub(crate) use sources::{
    all_there, frozen, frozen_units, inspect, inspect_new, lost_its_name, say_not_read,
    say_ocr_xml, say_subtitles, say_warning,
};
