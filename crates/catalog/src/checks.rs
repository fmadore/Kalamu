//! What a model list must hold before it is used, the bundled one and a downloaded one alike
//! ([decision](../../../docs/decisions/2026-11-25-model-list-checked.md)).
//!
//! Reading is lenient where that is safe: a model whose status, tier or way of taking languages
//! this build does not know is hidden, and a task it does not know is left out of a model's
//! tasks, so that a list written for a newer build still reads here. Everything else that is
//! wrong refuses the whole list, and the list in use stays.

use std::collections::BTreeSet;

use kalamu_core::Task;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{Catalog, LanguageHints, ModelLicence, ModelStatus, Tier};

mod sense;

/// The largest model list read, in bytes: a download that grows past it is stopped. The list
/// held about 65 KB when the limit was set; sixteen times that leaves room for years of models.
pub const MAX_BYTES: usize = 1024 * 1024;

/// The tasks every list must offer a model for: the three kinds of call providers know. The
/// other tasks are made of these.
const BASE_TASKS: [Task; 3] = [
    Task::TextExtraction,
    Task::AudioTranscription,
    Task::Analysis,
];

/// A model a list names but this build hides, by provider and id.
pub(crate) type Hidden = BTreeSet<(String, String)>;

/// Hides the models whose status, tier or way of taking languages this build does not know,
/// and leaves out of each model's task lists the tasks it does not know; a model left with no
/// task, or kept for none but those, is hidden. Only names (strings) are read leniently: a value
/// of the wrong kind is left for the typed reading to refuse.
pub(crate) fn hide_unknown(list: &mut Value) -> Hidden {
    let mut hidden = Hidden::new();
    // A decision model has no task to leave out: one whose status or tier this build does not
    // know is hidden alike.
    if let Some(models) = list
        .get_mut("decision_models")
        .and_then(Value::as_array_mut)
    {
        models.retain(|model| {
            let known =
                known_name::<ModelStatus>(model, "status") && known_name::<Tier>(model, "tier");
            if !known {
                let name = |field: &str| model[field].as_str().unwrap_or_default().to_string();
                hidden.insert((name("provider"), name("id")));
            }
            known
        });
    }
    let Some(models) = list.get_mut("models").and_then(Value::as_array_mut) else {
        return hidden;
    };
    models.retain_mut(|model| {
        let known = known_name::<ModelStatus>(model, "status")
            && known_name::<Tier>(model, "tier")
            && known_name::<LanguageHints>(model, "language_hints")
            && keep_known_tasks(model);
        if !known {
            let name = |field: &str| model[field].as_str().unwrap_or_default().to_string();
            hidden.insert((name("provider"), name("id")));
        }
        known
    });
    hidden
}

/// Whether the field is absent, not a name, or a name this build knows.
fn known_name<T: DeserializeOwned>(model: &Value, field: &str) -> bool {
    match model.get(field) {
        Some(Value::String(name)) => {
            serde_json::from_value::<T>(Value::String(name.clone())).is_ok()
        }
        _ => true,
    }
}

/// Leaves out the tasks this build does not know; false when a model that listed tasks is left
/// with none it can do.
fn keep_known_tasks(model: &mut Value) -> bool {
    let known = |task: &Value| match task {
        Value::String(name) => serde_json::from_value::<Task>(Value::String(name.clone())).is_ok(),
        _ => true,
    };
    let mut left_some = true;
    for field in [
        "tasks",
        "only_for",
        "recommended_for",
        "provider_default_for",
    ] {
        if let Some(tasks) = model.get_mut(field).and_then(Value::as_array_mut) {
            let listed = !tasks.is_empty();
            tasks.retain(known);
            // Emptied, `only_for` would offer the model for everything it was kept from.
            if matches!(field, "tasks" | "only_for") && listed && tasks.is_empty() {
                left_some = false;
            }
        }
    }
    left_some
}

impl Catalog {
    /// Forgets what pointed at a hidden model: a successor this build cannot offer leaves the
    /// older model offered, as it was before its successor existed, and an alias for a hidden
    /// model is dropped.
    pub(crate) fn forget_hidden(&mut self, hidden: &Hidden) {
        let is_hidden =
            |provider: &str, id: &str| hidden.contains(&(provider.to_string(), id.to_string()));
        for model in self
            .models
            .iter_mut()
            .chain(self.decision_models.iter_mut().map(|d| &mut d.0))
        {
            if model
                .successor
                .as_deref()
                .is_some_and(|s| is_hidden(model.provider.as_str(), s))
            {
                model.successor = None;
            }
        }
        self.aliases
            .retain(|a| !is_hidden(a.provider.as_str(), &a.model));
    }

    /// Whether following a model's successors reaches a model without one.
    pub(crate) fn line_ends(&self, model: &crate::ModelInfo) -> bool {
        let mut current = model;
        for _ in 0..=self.models.len() + self.decision_models.len() {
            let Some(next) = current.successor.as_deref() else {
                return true;
            };
            match self
                .all_models()
                .find(|m| m.provider == current.provider && m.id == next)
            {
                Some(m) => current = m,
                None => return true,
            }
        }
        false
    }
}

/// The hosts of the pages a list names, a provider's for its keys and a model's for its licence:
/// for the bundled list, the only hosts a downloaded list's links may be on.
pub(crate) fn hosts(catalog: &Catalog) -> BTreeSet<String> {
    let keys = catalog.providers.iter().map(|p| p.key_url.as_str());
    keys.chain(licences(catalog).map(|(_, licence)| licence.page.as_str()))
        .filter_map(https_host)
        .map(str::to_ascii_lowercase)
        .collect()
}

/// The licences a list names, each with its model's id.
fn licences(catalog: &Catalog) -> impl Iterator<Item = (&str, &ModelLicence)> {
    let decision = catalog.decision_models.iter().map(|d| &d.0);
    let models = catalog.models.iter().chain(decision);
    models.filter_map(|m| Some((m.id.as_str(), m.licence.as_ref()?)))
}

/// A link a list may carry: an `https://` address on one of `hosts`, written plainly.
fn allowed_link(url: &str, hosts: &BTreeSet<String>) -> Result<(), String> {
    let host = https_host(url).ok_or_else(|| format!("{url:?} is not a plain https:// address"))?;
    if hosts.contains(&host.to_ascii_lowercase()) {
        Ok(())
    } else {
        Err(format!(
            "{url:?} is on {host}, which the bundled list does not name"
        ))
    }
}

/// The host of an `https://` address with no user, port, space or control character in it.
fn https_host(url: &str) -> Option<&str> {
    if url
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return None;
    }
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    let plain = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    plain.then_some(host)
}

/// `YYYY-MM-DD`, with a month and a day that can be.
pub(crate) fn is_day(text: &str) -> bool {
    let b = text.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    if !(digits(0..4) && digits(5..7) && digits(8..10)) {
        return false;
    }
    let number = |r: std::ops::Range<usize>| text[r].parse::<u32>().unwrap_or(0);
    (1..=12).contains(&number(5..7)) && (1..=31).contains(&number(8..10))
}

#[cfg(test)]
mod tests;
