//! Cross-interview anthropological synthesis (#ethno):
//! - `estimate_theme_synthesis` / `synthesise_theme`: synthesises how speakers across multiple
//!   interviews address a reconciled theme, checking every citation word for word against the
//!   supplied interview quotations ([`kalamu_core::project_answer`]).
//! - `estimate_next_interview` / `next_interview_brief`: compares what is already covered across
//!   the corpus against the interview guide, absent guide themes and unexplored leads to prepare
//!   the next interview.
//!
//! Both go through `Engine` so kept-project locks, API keys, rate pacing, retries, caching,
//! spending ceilings and ledger entries apply identically to every other model call.

use std::sync::Arc;
use std::time::Instant;

use kalamu_core::project_answer::{self as asked, AnswerOutcome, CheckedSentence, Passages};
use kalamu_core::{
    AnalysisSchema, ApiKey, CacheKey, Field, FieldAnswer, FieldKind, FieldValue, LanguageChoice,
    LanguageCode, PieceRef, PreparedInput, ProcessOutput, ProcessRequest, ProjectId,
    PromptSnapshot, Provider, ProviderError, ProviderId, Reach, Setup, SetupId, SetupOptions,
    SpendingKind, StopSignal, StoredResult, Task, Timestamp, Usage,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::gate::Told;
use crate::retry::{Retry, wait_unless_stopped};
use crate::{Engine, EngineError};

const SYNTHESIS_OUTPUT_TOKENS: f64 = 900.0;

/// One interview quotation handed to [`Engine::synthesise_theme`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CrossPassage {
    pub document_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub speaker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub turn: Option<u32>,
    pub quote: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub description: Option<String>,
}

/// Request to synthesise one reconciled theme across multiple interviews.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThemeSynthesisRequest {
    pub project_id: ProjectId,
    pub theme: String,
    pub passages: Vec<CrossPassage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub language: Option<String>,
    pub provider: ProviderId,
    pub model: String,
    #[serde(default)]
    pub counter_reading: bool,
}

/// Request to prepare an interview guide brief for the next fieldwork interview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NextInterviewRequest {
    pub project_id: ProjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub research_question: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub guide: Option<String>,
    /// Reconciled themes and how many documents cover each: `(theme_name, document_count)`.
    pub covered_themes: Vec<(String, u32)>,
    pub absent_guide_themes: Vec<String>,
    pub unexplored_leads: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub language: Option<String>,
    pub provider: ProviderId,
    pub model: String,
}

/// What a cross-interview request would send and cost before it is sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CrossInterviewEstimate {
    pub items: u32,
    pub chars: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub usd: Option<f64>,
    pub offline: bool,
    pub cached: bool,
}

/// Verified synthesis across interviews for a single theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ThemeSynthesisResult {
    pub theme: String,
    pub passages: Vec<CrossPassage>,
    pub outcome: AnswerOutcome,
    pub answered: bool,
    pub sentences: Vec<CheckedSentence>,
    pub unchecked: Vec<String>,
    pub left_out: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cost_usd: Option<f64>,
    pub cached: bool,
}

/// Structured fieldwork preparation brief before the next interview.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NextInterviewBrief {
    pub summary: String,
    pub well_covered: Vec<String>,
    pub under_explored: Vec<String>,
    pub follow_up_probes: Vec<String>,
    pub emergent_leads: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cost_usd: Option<f64>,
    pub cached: bool,
}

struct PlannedCall {
    provider: Arc<dyn Provider>,
    setup: Setup,
    schema: AnalysisSchema,
    input: PreparedInput,
    languages: LanguageChoice,
    key: CacheKey,
    passages: Option<Passages>,
    items: u32,
    chars: u32,
}

enum CallOutcome {
    Answer(ProcessOutput),
    Stopped,
    Failed(ProviderError),
    Ceiling,
}

impl Engine {
    /// Estimates what synthesising one theme across interviews will send and cost.
    pub fn estimate_theme_synthesis(
        &self,
        req: &ThemeSynthesisRequest,
    ) -> Result<CrossInterviewEstimate, EngineError> {
        let plan = self.plan_theme_synthesis(req)?;
        self.estimate_cross_plan(&plan)
    }

    /// Synthesises how multiple interviews address `req.theme`, verifying every citation word for
    /// word against `req.passages` and enforcing kept-project locks, spending ceilings and cache.
    pub async fn synthesise_theme(
        &self,
        req: ThemeSynthesisRequest,
    ) -> Result<ThemeSynthesisResult, EngineError> {
        let plan = self.plan_theme_synthesis(&req)?;
        let (stored, cost_usd, cached) = self.execute_cross_plan(req.project_id, &plan).await?;
        let mut fields = stored.output.fields;
        let passages = plan.passages.as_ref().ok_or(EngineError::NothingRead)?;
        asked::place_all(&mut fields, passages);
        let checked = asked::read(&fields, passages);
        Ok(ThemeSynthesisResult {
            theme: req.theme,
            passages: req.passages,
            outcome: checked.outcome,
            answered: checked.answered,
            sentences: checked.sentences,
            unchecked: checked.unchecked,
            left_out: checked.left_out,
            cost_usd,
            cached,
        })
    }

    /// Estimates what building the next-interview fieldwork brief will send and cost.
    pub fn estimate_next_interview(
        &self,
        req: &NextInterviewRequest,
    ) -> Result<CrossInterviewEstimate, EngineError> {
        let plan = self.plan_next_interview(req)?;
        self.estimate_cross_plan(&plan)
    }

    /// Compares covered themes, absent guide themes and unexplored leads to prepare focused
    /// probes for the next fieldwork interview.
    pub async fn next_interview_brief(
        &self,
        req: NextInterviewRequest,
    ) -> Result<NextInterviewBrief, EngineError> {
        let plan = self.plan_next_interview(&req)?;
        let (stored, cost_usd, cached) = self.execute_cross_plan(req.project_id, &plan).await?;
        let fields = &stored.output.fields;
        Ok(NextInterviewBrief {
            summary: field_text(fields, "summary"),
            well_covered: field_list(fields, "well_covered"),
            under_explored: field_list(fields, "under_explored"),
            follow_up_probes: field_list(fields, "follow_up_probes"),
            emergent_leads: field_list(fields, "emergent_leads"),
            cost_usd,
            cached,
        })
    }

    fn analysis_model(
        &self,
        provider: &Arc<dyn kalamu_core::Provider>,
        provider_id: &ProviderId,
        model_id: &str,
    ) -> Result<kalamu_catalog::ModelInfo, EngineError> {
        let catalog = self.current_catalog();
        let model = catalog
            .model(provider_id, model_id)
            .ok_or_else(|| EngineError::UnsupportedModel(model_id.to_string()))?;
        if model.retired
            || !model.does(Task::Analysis)
            || !crate::piece::accepted_inputs(provider.as_ref(), Some(model), Task::Analysis)
                .contains(&"text/plain")
        {
            return Err(EngineError::UnsupportedModel(model_id.to_string()));
        }
        Ok(model.clone())
    }

    fn plan_theme_synthesis(
        &self,
        req: &ThemeSynthesisRequest,
    ) -> Result<PlannedCall, EngineError> {
        if req.theme.trim().is_empty() || req.passages.is_empty() {
            return Err(EngineError::NothingRead);
        }
        let provider = self.provider(&req.provider)?;
        self.check_kept_project_provider(req.project_id, &req.provider)?;
        let model = self.analysis_model(&provider, &req.provider, &req.model)?;

        let formatted: Vec<String> = req
            .passages
            .iter()
            .map(|p| {
                let mut meta = vec![p.document_name.clone()];
                if let Some(speaker) = p.speaker.as_deref().filter(|s| !s.trim().is_empty()) {
                    meta.push(speaker.to_string());
                }
                if let Some(turn) = p.turn {
                    meta.push(format!("turn {turn}"));
                }
                let head = format!("[{}]", meta.join(" · "));
                match p.description.as_deref().filter(|d| !d.trim().is_empty()) {
                    Some(desc) => format!("{head} ({desc}) {}", p.quote),
                    None => format!("{head} {}", p.quote),
                }
            })
            .collect();
        let passages = Passages::new(&formatted);
        let numbered = passages.numbered();
        let schema = asked::schema();
        let language_choice = language_choice(req.language.as_deref());
        let counter_note = if req.counter_reading {
            "\nHighlight contradictions, dissenting voices, edge cases, and caveats across interviews first."
        } else {
            ""
        };
        let prompt_text = format!(
            "{}\nSynthesise how speakers across these interviews discuss the theme “{}”: \
             points of convergence, clear divergences, and contextual nuance.\nWrite clearly in {}.{}",
            asked::INSTRUCTIONS,
            req.theme.trim(),
            language_label(&language_choice),
            counter_note
        );
        let user_prompt = format!(
            "Theme: {}\n\nSynthesise what these numbered interview quotations say across cases. \
             Every sentence must be supported by exact verbatim quotations from the passages.",
            req.theme.trim()
        );
        let options = SetupOptions {
            reasoning: model.tuning(Task::Analysis, None).reasoning,
            counter_reading: req.counter_reading,
            ..SetupOptions::default()
        };
        let setup = Setup {
            id: SetupId::new(),
            label: model.name.clone(),
            provider: req.provider.clone(),
            model: req.model.clone(),
            prompt: PromptSnapshot {
                preset_id: None,
                preset_name: "Cross-interview theme synthesis".into(),
                template: prompt_text.clone(),
                text: prompt_text,
                user_prompt,
                schema: Some(schema.clone()),
            },
            options,
            merge: None,
            pages_cap: None,
            windows: None,
        };
        let key = CacheKey::project_answer(&setup, &numbered);
        let chars = numbered.chars().count() as u32;
        let items = req.passages.len() as u32;
        Ok(PlannedCall {
            provider,
            setup,
            schema,
            input: PreparedInput {
                piece: PieceRef::Whole,
                mime: "text/plain".into(),
                bytes: numbered.into_bytes(),
                file_name: "theme-passages.txt".into(),
            },
            languages: language_choice,
            key,
            passages: Some(passages),
            items,
            chars,
        })
    }

    fn plan_next_interview(&self, req: &NextInterviewRequest) -> Result<PlannedCall, EngineError> {
        if req.covered_themes.is_empty()
            && req.absent_guide_themes.is_empty()
            && req.unexplored_leads.is_empty()
        {
            return Err(EngineError::NothingRead);
        }
        let provider = self.provider(&req.provider)?;
        self.check_kept_project_provider(req.project_id, &req.provider)?;
        let model = self.analysis_model(&provider, &req.provider, &req.model)?;

        let mut corpus = String::new();
        if let Some(q) = req
            .research_question
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            corpus.push_str(&format!("Research description / question:\n{q}\n\n"));
        }
        if let Some(g) = req
            .guide
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            corpus.push_str(&format!("Interview guide:\n{g}\n\n"));
        }
        corpus.push_str("Covered themes across interviews (theme — interviews count):\n");
        for (theme, docs) in &req.covered_themes {
            corpus.push_str(&format!("- {theme} ({docs} interview(s))\n"));
        }
        if !req.absent_guide_themes.is_empty() {
            corpus.push_str("\nGuide themes absent so far:\n");
            for t in &req.absent_guide_themes {
                corpus.push_str(&format!("- {t}\n"));
            }
        }
        if !req.unexplored_leads.is_empty() {
            corpus.push_str("\nSilences, tensions or unexplored leads flagged in transcripts:\n");
            for l in &req.unexplored_leads {
                corpus.push_str(&format!("- {l}\n"));
            }
        }

        let schema = next_interview_schema();
        let language_choice = language_choice(req.language.as_deref());
        let instructions = format!(
            "You advise an anthropologist or qualitative researcher preparing the next fieldwork \
             interview based only on the project's coded coverage summary and guide provided. \
             Write clearly in {}. Be concrete, reflexive and faithful to what is listed.",
            language_label(&language_choice)
        );
        let user_prompt = "Review the coverage summary above and prepare a practical brief for \
            the next interview: what is already saturated, which guide themes need probing, concrete \
            open-ended follow-up questions, and emergent leads to pursue."
            .to_string();
        let options = SetupOptions {
            reasoning: model.tuning(Task::Analysis, None).reasoning,
            ..SetupOptions::default()
        };
        let setup = Setup {
            id: SetupId::new(),
            label: model.name.clone(),
            provider: req.provider.clone(),
            model: req.model.clone(),
            prompt: PromptSnapshot {
                preset_id: None,
                preset_name: "Next-interview preparation brief".into(),
                template: instructions.clone(),
                text: instructions,
                user_prompt,
                schema: Some(schema.clone()),
            },
            options,
            merge: None,
            pages_cap: None,
            windows: None,
        };
        let key = CacheKey::project_answer(&setup, &corpus);
        let chars = corpus.chars().count() as u32;
        let items = (req.covered_themes.len()
            + req.absent_guide_themes.len()
            + req.unexplored_leads.len()) as u32;
        Ok(PlannedCall {
            provider,
            setup,
            schema,
            input: PreparedInput {
                piece: PieceRef::Whole,
                mime: "text/plain".into(),
                bytes: corpus.into_bytes(),
                file_name: "fieldwork-coverage.txt".into(),
            },
            languages: language_choice,
            key,
            passages: None,
            items,
            chars,
        })
    }

    fn estimate_cross_plan(
        &self,
        plan: &PlannedCall,
    ) -> Result<CrossInterviewEstimate, EngineError> {
        let offline = plan.provider.reach() == Reach::ThisComputer;
        let cached = self.store.cached_result(&plan.key)?.is_some();
        let usd = (!cached)
            .then(|| {
                let catalog = self.current_catalog();
                let m = catalog.model(&plan.setup.provider, &plan.setup.model)?;
                let (input, output) = (m.pricing.input_per_mtok?, m.pricing.output_per_mtok?);
                let read = (plan.setup.prompt.text.len()
                    + plan.setup.prompt.user_prompt.len()
                    + plan.input.bytes.len()) as f64
                    / 4.0;
                Some((read * input + SYNTHESIS_OUTPUT_TOKENS * output) / 1_000_000.0)
            })
            .flatten()
            .filter(|usd| !(offline && *usd == 0.0));
        Ok(CrossInterviewEstimate {
            items: plan.items,
            chars: plan.chars,
            usd,
            offline,
            cached,
        })
    }

    async fn execute_cross_plan(
        &self,
        project: ProjectId,
        plan: &PlannedCall,
    ) -> Result<(StoredResult, Option<f64>, bool), EngineError> {
        self.check_kept_project_provider(project, &plan.setup.provider)?;
        if let Some(stored) = self.store.cached_result(&plan.key)? {
            return Ok((stored, None, true));
        }
        if self.month_ceiling_blocks(&plan.setup.provider, &plan.setup.model) {
            return Err(EngineError::MonthCeiling);
        }
        let api_key = if plan.provider.needs_key() {
            self.keys
                .key(&plan.setup.provider)
                .ok_or_else(|| EngineError::MissingKey(plan.setup.provider.to_string()))?
        } else {
            ApiKey::new("")
        };
        plan.provider
            .check_ready(&plan.setup.model, &plan.languages)
            .map_err(EngineError::NotReady)?;

        let started = Instant::now();
        let output = match self.send_cross_call(project, plan, &api_key).await {
            CallOutcome::Answer(out) => out,
            CallOutcome::Ceiling => return Err(EngineError::MonthCeiling),
            CallOutcome::Stopped => {
                return Err(EngineError::NotReady(ProviderError::Interrupted));
            }
            CallOutcome::Failed(e) => return Err(EngineError::NotReady(e)),
        };

        let catalog = self.current_catalog();
        let raw_cost = catalog
            .model(&plan.setup.provider, &plan.setup.model)
            .and_then(|m| catalog.actual_cost(m, &output.usage));
        let usage = output.usage.clone();
        let request = ProcessRequest {
            task: Task::Analysis,
            model: &plan.setup.model,
            prompt: &plan.setup.prompt.text,
            user_prompt: &plan.setup.prompt.user_prompt,
            input: &plan.input,
            languages: &plan.languages,
            options: &plan.setup.options,
            tuning: &self.tuning(
                Task::Analysis,
                &plan.setup.provider,
                &plan.setup.model,
                plan.setup.options.reasoning.as_deref(),
            ),
            analysis: Some(&plan.schema),
            stop: &StopSignal::default(),
        };
        let sent = plan.provider.sent_settings(&request, false);
        let stored = StoredResult {
            cache_key: plan.key.as_str().to_string(),
            provider: plan.setup.provider.clone(),
            model: plan.setup.model.clone(),
            output,
            request: sent,
            cost_usd: raw_cost,
            duration_ms: started.elapsed().as_millis() as u64,
            created_at: Timestamp::now(),
            read_on: None,
        };
        self.store.put_result(&stored)?;
        self.record_project_spending(
            SpendingKind::Answer,
            project,
            &plan.setup.provider,
            &plan.setup.model,
            &usage,
            raw_cost,
        )?;
        let here = plan.provider.reach() == Reach::ThisComputer;
        let cost = raw_cost
            .filter(|_| !self.inside_kalamu(&plan.setup.provider))
            .filter(|usd| !(here && *usd == 0.0));
        Ok((stored, cost, false))
    }

    async fn send_cross_call(
        &self,
        project: ProjectId,
        plan: &PlannedCall,
        api_key: &ApiKey,
    ) -> CallOutcome {
        let tuning = self.tuning(
            Task::Analysis,
            &plan.setup.provider,
            &plan.setup.model,
            plan.setup.options.reasoning.as_deref(),
        );
        let stop = StopSignal::default();
        let gate = self.gate(&plan.setup.provider);
        let mut retry = Retry::new(&self.config);
        let mut last = ProviderError::Other("no attempt".into());
        let mut first = true;
        while retry.may_send() {
            if gate.ready(&stop).await {
                return CallOutcome::Stopped;
            }
            if !std::mem::take(&mut first)
                && self.month_ceiling_blocks(&plan.setup.provider, &plan.setup.model)
            {
                return CallOutcome::Ceiling;
            }
            let request = ProcessRequest {
                task: Task::Analysis,
                model: &plan.setup.model,
                prompt: &plan.setup.prompt.text,
                user_prompt: &plan.setup.prompt.user_prompt,
                input: &plan.input,
                languages: &plan.languages,
                options: &plan.setup.options,
                tuning: &tuning,
                analysis: Some(&plan.schema),
                stop: &stop,
            };
            let answer = plan.provider.process(api_key, request).await;
            gate.tell(match &answer {
                Ok(_) => Told::Passed,
                Err(e) => Told::Failed(e),
            });
            match answer {
                Ok(output) => return CallOutcome::Answer(output),
                Err(ProviderError::Interrupted) => return CallOutcome::Stopped,
                Err(e) => {
                    if let Some(usage) = e.billed() {
                        self.record_cross_refusal(project, plan, usage);
                    }
                    let Some(delay) = retry.after(&e) else {
                        return CallOutcome::Failed(e);
                    };
                    last = e;
                    if wait_unless_stopped(delay, &stop).await {
                        return CallOutcome::Stopped;
                    }
                }
            }
        }
        CallOutcome::Failed(last)
    }

    fn record_cross_refusal(&self, project: ProjectId, plan: &PlannedCall, usage: &Usage) {
        let catalog = self.current_catalog();
        let cost = catalog
            .model(&plan.setup.provider, &plan.setup.model)
            .and_then(|m| catalog.actual_cost(m, usage));
        let _ = self.record_project_spending(
            SpendingKind::Refused,
            project,
            &plan.setup.provider,
            &plan.setup.model,
            usage,
            cost,
        );
    }
}

fn next_interview_schema() -> AnalysisSchema {
    let field = |key: &str, label: &str, instructions: &str, kind: FieldKind| Field {
        key: key.into(),
        label: label.into(),
        instructions: instructions.into(),
        kind,
        reason: false,
        no_dictionary: true,
    };
    AnalysisSchema {
        fields: vec![
            field(
                "summary",
                "Summary",
                "Overall assessment of thematic saturation and gaps in the fieldwork so far.",
                FieldKind::Text,
            ),
            field(
                "well_covered",
                "Well covered themes",
                "Themes already well attested across multiple interviews.",
                FieldKind::List { max: None },
            ),
            field(
                "under_explored",
                "Under-explored guide themes",
                "Guide themes that remain thin or absent across interviews.",
                FieldKind::List { max: None },
            ),
            field(
                "follow_up_probes",
                "Suggested follow-up probes",
                "Concrete open-ended questions for the next interview.",
                FieldKind::List { max: None },
            ),
            field(
                "emergent_leads",
                "Emergent leads to follow",
                "Unexpected leads, tensions or silences worth probing next.",
                FieldKind::List { max: None },
            ),
        ],
    }
}

fn language_choice(code: Option<&str>) -> LanguageChoice {
    match code.map(str::trim).filter(|s| !s.is_empty()) {
        Some(c) => LanguageChoice::Explicit(vec![LanguageCode::new(c)]),
        None => LanguageChoice::Auto,
    }
}

fn language_label(choice: &LanguageChoice) -> &str {
    match choice {
        LanguageChoice::Explicit(list) if !list.is_empty() => list[0].as_str(),
        _ => "the same language as the prompt",
    }
}

fn field_text(fields: &[FieldAnswer], key: &str) -> String {
    fields
        .iter()
        .find(|f| f.key == key)
        .map(|f| f.value.joined())
        .unwrap_or_default()
}

fn field_list(fields: &[FieldAnswer], key: &str) -> Vec<String> {
    fields
        .iter()
        .find(|f| f.key == key)
        .and_then(|f| match &f.value {
            FieldValue::List(items) => Some(items.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use async_trait::async_trait;
    use kalamu_catalog::Catalog;
    use kalamu_core::analysis::cited::{CitedValue, Claim};
    use kalamu_core::{FieldAnswer, JobStore, ProviderId, Usage};
    use kalamu_prompts::PromptLibrary;
    use kalamu_store::SqliteStore;

    use super::*;
    use crate::{EngineConfig, KeySource};

    struct NoKeys;
    impl KeySource for NoKeys {
        fn key(&self, _provider: &ProviderId) -> Option<ApiKey> {
            None
        }
    }

    struct CrossMock {
        id: ProviderId,
        calls: AtomicUsize,
    }

    impl CrossMock {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                id: ProviderId::new("cross-mock"),
                calls: AtomicUsize::new(0),
            })
        }
    }

    #[async_trait]
    impl Provider for CrossMock {
        fn id(&self) -> ProviderId {
            self.id.clone()
        }

        fn reach(&self) -> Reach {
            Reach::Cloud
        }

        fn needs_key(&self) -> bool {
            false
        }

        fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
            &["text/plain"]
        }

        async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
            Ok(vec!["m1".into()])
        }

        async fn process(
            &self,
            _api_key: &ApiKey,
            request: ProcessRequest<'_>,
        ) -> Result<ProcessOutput, ProviderError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let input_text = std::str::from_utf8(&request.input.bytes).unwrap_or("");
            let fields = if input_text.contains("Covered themes") {
                vec![
                    FieldAnswer {
                        key: "summary".into(),
                        value: FieldValue::Text("Land tenure covered in 2 interviews.".into()),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                    FieldAnswer {
                        key: "well_covered".into(),
                        value: FieldValue::List(vec!["Land tenure".into()]),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                    FieldAnswer {
                        key: "under_explored".into(),
                        value: FieldValue::List(vec!["Inheritance".into()]),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                    FieldAnswer {
                        key: "follow_up_probes".into(),
                        value: FieldValue::List(vec![
                            "Ask who arbitrates boundary disputes.".into(),
                        ]),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                    FieldAnswer {
                        key: "emergent_leads".into(),
                        value: FieldValue::List(vec!["Maternal uncles mentioned briefly.".into()]),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                ]
            } else {
                vec![
                    FieldAnswer {
                        key: asked::ANSWERED.into(),
                        value: FieldValue::Text(asked::YES.into()),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                    FieldAnswer {
                        key: asked::SENTENCES.into(),
                        value: FieldValue::Cited(CitedValue {
                            entries: vec![kalamu_core::analysis::cited::CitedEntry {
                                answers: vec![FieldAnswer {
                                    key: asked::SENTENCE.into(),
                                    value: FieldValue::Text(
                                        "Interlocutors stress lineage mediation.".into(),
                                    ),
                                    reason: None,
                                    inferred: None,
                                    context: None,
                                }],
                                evidence: Vec::new(),
                                claims: vec![Claim {
                                    turn: Some(1),
                                    end_turn: None,
                                    words: "We divided the plots together.".into(),
                                }],
                                added: false,
                            }],
                            left_out: 0,
                            dropped: 0,
                        }),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                ]
            };
            Ok(ProcessOutput {
                text: String::new(),
                fields,
                usage: Usage {
                    input_tokens: 100,
                    output_tokens: 50,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            })
        }
    }

    #[tokio::test]
    async fn theme_synthesis_checks_quotes_caches_and_records_spending() {
        let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|e| panic!("{e}")));
        let mock = CrossMock::new();
        let mut catalog = Catalog::bundled();
        let mut provider_info = catalog.providers[0].clone();
        provider_info.id = mock.id();
        provider_info.name = "CrossMock".into();
        let mut model_info = catalog
            .models
            .iter()
            .find(|m| m.tasks.contains(&Task::Analysis))
            .unwrap_or_else(|| panic!("no analysis model"))
            .clone();
        model_info.provider = mock.id();
        model_info.id = "m1".into();
        model_info.name = "Mock 1".into();
        catalog.providers = vec![provider_info];
        catalog.models = vec![model_info];

        let engine = Engine::new(
            store.clone(),
            vec![mock.clone()],
            catalog,
            PromptLibrary::in_memory(),
            Arc::new(NoKeys),
            EngineConfig::default(),
        );

        let project_id = ProjectId::new();
        let req = ThemeSynthesisRequest {
            project_id,
            theme: "Land tenure".into(),
            passages: vec![CrossPassage {
                document_name: "Awa".into(),
                speaker: Some("Awa".into()),
                turn: Some(2),
                quote: "We divided the plots together.".into(),
                description: None,
            }],
            language: Some("en".into()),
            provider: mock.id(),
            model: "m1".into(),
            counter_reading: true,
        };
        let est = engine
            .estimate_theme_synthesis(&req)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(!est.cached);
        let first = engine
            .synthesise_theme(req.clone())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(first.outcome, AnswerOutcome::Answered);
        assert_eq!(first.sentences.len(), 1);
        assert_eq!(
            first.sentences[0].quotes[0].quote,
            "We divided the plots together."
        );
        assert!(!first.cached);
        let second = engine
            .synthesise_theme(req)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(second.cached);
        assert_eq!(mock.calls.load(Ordering::SeqCst), 1);

        let spent = store
            .spent_this_month(&[])
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(spent > 0.0, "spent={spent}");

        let brief = engine
            .next_interview_brief(NextInterviewRequest {
                project_id,
                research_question: Some("How is land inherited?".into()),
                guide: Some("Inheritance\nDisputes".into()),
                covered_themes: vec![("Land tenure".into(), 2)],
                absent_guide_themes: vec!["Inheritance".into()],
                unexplored_leads: vec!["Maternal uncles".into()],
                language: Some("en".into()),
                provider: mock.id(),
                model: "m1".into(),
            })
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            brief.follow_up_probes,
            vec!["Ask who arbitrates boundary disputes."]
        );
        assert_eq!(mock.calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn theme_synthesis_respects_language_and_rejects_retired_or_non_analysis_models() {
        let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|e| panic!("{e}")));
        let mock = CrossMock::new();
        let mut catalog = Catalog::bundled();
        let mut provider_info = catalog.providers[0].clone();
        provider_info.id = mock.id();
        provider_info.name = "CrossMock".into();
        let base_model = catalog
            .models
            .iter()
            .find(|m| m.tasks.contains(&Task::Analysis))
            .unwrap_or_else(|| panic!("no analysis model"))
            .clone();
        let mut active = base_model.clone();
        active.provider = mock.id();
        active.id = "m-active".into();
        active.name = "Active".into();

        let mut retired = active.clone();
        retired.id = "m-retired".into();
        retired.retired = true;

        let mut non_analysis = active.clone();
        non_analysis.id = "m-ocr-only".into();
        non_analysis.tasks = vec![Task::TextExtraction];

        catalog.providers = vec![provider_info];
        catalog.models = vec![active, retired, non_analysis];

        let engine = Engine::new(
            store,
            vec![mock.clone()],
            catalog,
            PromptLibrary::in_memory(),
            Arc::new(NoKeys),
            EngineConfig::default(),
        );

        let project_id = ProjectId::new();
        let base_req = ThemeSynthesisRequest {
            project_id,
            theme: "Land tenure".into(),
            passages: vec![CrossPassage {
                document_name: "Awa".into(),
                speaker: Some("Awa".into()),
                turn: Some(1),
                quote: "We divided the plots together.".into(),
                description: None,
            }],
            language: Some("en".into()),
            provider: mock.id(),
            model: "m-active".into(),
            counter_reading: false,
        };

        let en = engine
            .synthesise_theme(base_req.clone())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(!en.cached);
        let mut fr_req = base_req.clone();
        fr_req.language = Some("fr".into());
        let fr = engine
            .synthesise_theme(fr_req)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(!fr.cached, "different language must not hit English cache");
        assert_eq!(mock.calls.load(Ordering::SeqCst), 2);

        let mut retired_req = base_req.clone();
        retired_req.model = "m-retired".into();
        assert!(matches!(
            engine.estimate_theme_synthesis(&retired_req),
            Err(EngineError::UnsupportedModel(_))
        ));

        let mut ocr_req = base_req;
        ocr_req.model = "m-ocr-only".into();
        assert!(matches!(
            engine.estimate_theme_synthesis(&ocr_req),
            Err(EngineError::UnsupportedModel(_))
        ));
    }
}
