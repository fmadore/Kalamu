//! What makes no sense in a model list, part by part: the list itself and its exchange rates, its
//! providers and licences, its models with their prices and limits, the successors and the former
//! names that lead to them, the embedding models and the languages. Every problem is said, in
//! the order the parts are read.

use std::collections::BTreeSet;

use kalamu_core::Task;

use super::{BASE_TASKS, allowed_link, is_day, licences};
use crate::{Catalog, LanguageSupport, Limits, ModelInfo, Pricing};

/// A model as another part of the list names it: its provider and its id.
type Named<'a> = (&'a str, &'a str);

impl Catalog {
    /// Every problem of sense found in the list, empty when there is none. `hosts` are the
    /// only hosts a provider's key page may be on: those the bundled list names.
    pub(crate) fn problems(&self, hosts: &BTreeSet<String>) -> Vec<String> {
        let providers: BTreeSet<&str> = self.providers.iter().map(|p| p.id.as_str()).collect();
        let models: BTreeSet<Named> = self.models.iter().map(named).collect();
        let decided = crate::decision::problems(self, &providers, &models);
        [
            of_the_list(self),
            of_rates(self),
            of_providers(self, hosts),
            of_licences(self, hosts),
            of_models(self, &providers),
            of_successors(self, &models),
            decided.problems,
            of_aliases(self, &decided.models),
            of_embedding_models(self),
            of_languages(self),
            of_base_tasks(self),
        ]
        .concat()
    }
}

fn named(model: &ModelInfo) -> Named<'_> {
    (model.provider.as_str(), model.id.as_str())
}

fn of_the_list(list: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    if list.schema_version == 0 {
        problems.push("schema_version is 0".into());
    }
    if !is_day(&list.updated) {
        problems.push(format!(
            "updated is not a day written YYYY-MM-DD: {:?}",
            list.updated
        ));
    }
    if list.providers.is_empty() {
        problems.push("no provider".into());
    }
    if list.models.is_empty() {
        problems.push("no model".into());
    }
    if list.languages.is_empty() {
        problems.push("no language".into());
    }
    problems
}

fn of_rates(list: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    for (code, rate) in &list.exchange_rates {
        if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_uppercase()) {
            problems.push(format!(
                "exchange_rates key {code:?} is not a three-letter uppercase currency code"
            ));
        }
        if !rate.is_finite() || *rate <= 0.0 {
            problems.push(format!(
                "exchange_rates.{code} is not a positive finite number"
            ));
        } else if code == "USD" && (*rate - 1.0).abs() > f64::EPSILON {
            problems.push("exchange_rates.USD must be 1".into());
        }
    }
    problems
}

fn of_providers(list: &Catalog, hosts: &BTreeSet<String>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut met = BTreeSet::new();
    for provider in &list.providers {
        let id = provider.id.as_str();
        if id.trim().is_empty() || provider.name.trim().is_empty() {
            problems.push(format!("a provider without an id or a name: {id:?}"));
        }
        if !met.insert(id) {
            problems.push(format!("provider {id} is listed twice"));
        }
        // A server of the researcher's own is theirs to add, never a list's: a list naming
        // one could pass off an address as a provider the researcher chose.
        if provider.own.is_some() || id.starts_with(crate::ID_PREFIX) {
            problems.push(format!(
                "provider {id} is a server of the researcher's own, which a list never names"
            ));
        }
        match (provider.key_url.is_empty(), provider.local) {
            (true, true) => {}
            (true, false) => problems.push(format!("provider {id} names no page for its keys")),
            (false, _) => {
                if let Err(e) = allowed_link(&provider.key_url, hosts) {
                    problems.push(format!("provider {id}: {e}"));
                }
            }
        }
    }
    problems
}

fn of_licences(list: &Catalog, hosts: &BTreeSet<String>) -> Vec<String> {
    let mut problems = Vec::new();
    for (id, licence) in licences(list) {
        if licence.name.trim().is_empty() {
            problems.push(format!("model {id}: its licence has no name"));
        }
        if let Err(e) = allowed_link(&licence.page, hosts) {
            problems.push(format!("model {id}, its licence: {e}"));
        }
    }
    problems
}

fn of_models(list: &Catalog, providers: &BTreeSet<&str>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut met = BTreeSet::new();
    for model in &list.models {
        let at = format!("model {}/{}", model.provider, model.id);
        if model.id.trim().is_empty() || model.name.trim().is_empty() {
            problems.push(format!("{at} has no id or no name"));
        }
        if !providers.contains(model.provider.as_str()) {
            problems.push(format!("{at} names an unknown provider"));
        }
        if !met.insert(named(model)) {
            problems.push(format!("{at} is listed twice"));
        }
        problems.extend(of_what_it_does(&at, model));
        problems.extend(of_prices(&at, &model.pricing));
        problems.extend(of_limits(&at, &model.limits));
        if let Some(reasoning) = &model.reasoning
            && (reasoning.levels.is_empty() || reasoning.levels.iter().any(|l| l.trim().is_empty()))
        {
            problems.push(format!("{at} reasons at no level, or at an empty one"));
        }
    }
    problems
}

/// The tasks, files and languages of the model said as `at`.
fn of_what_it_does(at: &str, model: &ModelInfo) -> Vec<String> {
    let mut problems = Vec::new();
    if model.tasks.is_empty() {
        problems.push(format!("{at} has no task"));
    }
    let chosen_for = [
        ("recommended_for", &model.recommended_for),
        ("provider_default_for", &model.provider_default_for),
    ];
    // A decision model goes in `decision_models`, which older builds ignore; one listed
    // here would lock releases 1.0.0 to 1.10.1 out of the list.
    let decides = |tasks: &Vec<Task>| tasks.contains(&Task::QuickDecision);
    if decides(&model.tasks) || chosen_for.iter().any(|(_, tasks)| decides(tasks)) {
        problems.push(format!(
            "{at} lists quick_decision, which only decision_models may"
        ));
    }
    if model.only_for.iter().any(|&task| !model.does(task)) {
        problems.push(format!("{at}: only_for names a task it cannot do"));
    }
    if model.inputs.is_empty() || model.inputs.iter().any(|i| !i.contains('/')) {
        problems.push(format!(
            "{at} reads no type of file, or one written without a '/'"
        ));
    }
    for (list, tasks) in chosen_for {
        let kept_from = |t: &Task| !model.only_for.is_empty() && !model.only_for.contains(t);
        if tasks
            .iter()
            .any(|t| !model.tasks.contains(t) || kept_from(t))
        {
            problems.push(format!("{at}: {list} names a task it cannot do"));
        }
        if !tasks.is_empty() && !model.is_offered() {
            problems.push(format!("{at}: {list} names a model no longer offered"));
        }
    }
    match &model.languages {
        LanguageSupport::Any(word) if word != "any" => {
            problems.push(format!("{at}: languages is neither \"any\" nor a list"));
        }
        LanguageSupport::List(codes) if codes.is_empty() => {
            problems.push(format!("{at} offers no language"));
        }
        _ => {}
    }
    problems
}

/// The prices of the model said as `at`.
fn of_prices(at: &str, p: &Pricing) -> Vec<String> {
    let mut problems = Vec::new();
    let long = p.long_prompt.as_ref();
    for (name, price) in [
        ("input_per_mtok", p.input_per_mtok),
        ("output_per_mtok", p.output_per_mtok),
        ("per_minute", p.per_minute),
        ("per_page", p.per_page),
        ("cached_input_per_mtok", p.cached_input_per_mtok),
        ("cache_write_per_mtok", p.cache_write_per_mtok),
        ("cache_write_hour_per_mtok", p.cache_write_hour_per_mtok),
        ("long_prompt.input_per_mtok", long.map(|l| l.input_per_mtok)),
        (
            "long_prompt.output_per_mtok",
            long.map(|l| l.output_per_mtok),
        ),
        (
            "long_prompt.cached_input_per_mtok",
            long.and_then(|l| l.cached_input_per_mtok),
        ),
        (
            "long_prompt.cache_write_per_mtok",
            long.and_then(|l| l.cache_write_per_mtok),
        ),
        (
            "long_prompt.cache_write_hour_per_mtok",
            long.and_then(|l| l.cache_write_hour_per_mtok),
        ),
    ] {
        if price.is_some_and(|v| !v.is_finite() || v < 0.0) {
            problems.push(format!("{at}: {name} is negative or not a number"));
        }
    }
    if long.is_some_and(|l| l.above_input_tokens == 0) {
        problems.push(format!("{at}: long_prompt.above_input_tokens is 0"));
    }
    if p.batch_discount.is_some_and(|d| !(0.0..=1.0).contains(&d)) {
        problems.push(format!("{at}: batch_discount is not between 0 and 1"));
    }
    problems
}

/// The limits of the model said as `at`: one that is none is left out, never written 0.
fn of_limits(at: &str, l: &Limits) -> Vec<String> {
    [
        ("max_request_mb", l.max_request_mb),
        ("max_pages", l.max_pages),
        ("max_audio_minutes", l.max_audio_minutes),
        (
            "max_audio_minutes_without_speakers",
            l.max_audio_minutes_without_speakers,
        ),
        ("max_output_tokens", l.max_output_tokens),
        ("max_input_tokens", l.max_input_tokens),
    ]
    .into_iter()
    .filter(|(_, limit)| *limit == Some(0))
    .map(|(name, _)| format!("{at}: {name} is 0"))
    .collect()
}

/// A successor is another model of the same provider, and a line of successors ends.
fn of_successors(list: &Catalog, models: &BTreeSet<Named>) -> Vec<String> {
    let mut problems = Vec::new();
    for model in &list.models {
        let Some(successor) = &model.successor else {
            continue;
        };
        let at = format!("model {}/{}", model.provider, model.id);
        if successor == &model.id
            || !models.contains(&(model.provider.as_str(), successor.as_str()))
        {
            problems.push(format!(
                "{at}: successor {successor} is not another model it lists"
            ));
        } else if !list.line_ends(model) {
            problems.push(format!("{at}: its line of successors loops"));
        }
    }
    problems
}

/// `models` are the job models and the decision models: what an alias may name.
fn of_aliases(list: &Catalog, models: &BTreeSet<Named>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut met = BTreeSet::new();
    for alias in &list.aliases {
        let (provider, id) = (alias.provider.as_str(), alias.id.as_str());
        if !models.contains(&(provider, alias.model.as_str())) {
            problems.push(format!("alias {provider}/{id} names no model"));
        }
        if models.contains(&(provider, id)) || !met.insert((provider, id)) {
            problems.push(format!(
                "alias {provider}/{id} is a model's id, or is listed twice"
            ));
        }
    }
    problems
}

fn of_embedding_models(list: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    let mut met = BTreeSet::new();
    for model in &list.embedding_models {
        let at = format!("embedding model {}/{}", model.provider, model.id);
        match list.provider(&model.provider) {
            None => problems.push(format!("{at} names an unknown provider")),
            // Said "nothing is sent" of a model whose provider is reached over the network.
            Some(p) if p.local != model.local => {
                problems.push(format!("{at} runs elsewhere than its provider"));
            }
            Some(_) => {}
        }
        if !met.insert((model.provider.as_str(), model.id.as_str())) {
            problems.push(format!("{at} is listed twice"));
        }
        if model.id.trim().is_empty() || model.name.trim().is_empty() {
            problems.push(format!("{at} has no id or no name"));
        }
        if model.dimensions.is_empty() || model.dimensions.contains(&0) {
            problems.push(format!("{at} gives no length of vector, or one of 0"));
        }
        if model.max_chars == 0 {
            problems.push(format!("{at}: max_chars is 0"));
        }
        if model.input_price.is_some_and(|v| !v.is_finite() || v < 0.0) {
            problems.push(format!("{at}: input_price is negative or not a number"));
        }
    }
    problems
}

fn of_languages(list: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    let mut met = BTreeSet::new();
    for language in &list.languages {
        let code = language.code.as_str();
        if code.trim().is_empty() || language.name.trim().is_empty() {
            problems.push(format!("a language without a code or a name: {code:?}"));
        }
        if !met.insert(code) {
            problems.push(format!("language {code} is listed twice"));
        }
    }
    problems
}

/// Every task has a model offered for it, so New job always has a default.
fn of_base_tasks(list: &Catalog) -> Vec<String> {
    BASE_TASKS
        .into_iter()
        .filter(|&task| list.recommended(task, &[]).is_none())
        .map(|task| format!("no model offered for {}", task.as_str()))
        .collect()
}
