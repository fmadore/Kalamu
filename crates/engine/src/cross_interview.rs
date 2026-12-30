//! Cross-interview anthropological synthesis (#ethno):
//! - `estimate_theme_synthesis` / `synthesise_theme`: synthesises how speakers across multiple
//!   interviews address a reconciled theme, checking every citation word for word against the
//!   supplied interview quotations ([`kalamu_core::project_answer`]).
//! - `estimate_next_interview` / `next_interview_brief`: compares what is already covered across
//!   the corpus against the interview guide, absent guide themes and unexplored leads to prepare
//!   the next interview.
//!
//! Both go through the engine's one path for a project's calls ([`crate::project_call`]), so
//! kept-project locks, API keys, rate pacing, retries, caching, one call per cache key at a
//! time, spending ceilings and ledger entries apply as they do to an answer from a search's
//! passages. The `_stoppable` forms take an id that [`Engine::cancel_cross_interview`] stops
//! waiting for: the call goes on and its answer is kept, so asking again costs nothing.

use std::sync::Arc;

use kalamu_core::project_answer::{self as asked, AnswerOutcome, CheckedSentence, Passages};
use kalamu_core::{
    AnalysisSchema, CacheKey, Field, FieldAnswer, FieldKind, FieldValue, LanguageChoice,
    LanguageCode, PieceRef, PreparedInput, ProcessOutput, ProjectId, PromptSnapshot, ProviderId,
    Reach, Setup, SetupId, SetupOptions, SpendingKind, StopSignal, Task,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::asked::Waiting;
use crate::project_call::ProjectCall;
use crate::{Engine, EngineError, ReadFrom};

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
    /// What the passages were read from: never written with the request, which then stands for
    /// all of the project's documents.
    #[serde(skip)]
    #[ts(skip)]
    pub read_from: ReadFrom,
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
    /// What the themes were gathered from: as [`ThemeSynthesisRequest::read_from`].
    #[serde(skip)]
    #[ts(skip)]
    pub read_from: ReadFrom,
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
    call: ProjectCall,
    passages: Option<Passages>,
    items: u32,
    chars: u32,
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
        self.synthesise_theme_until(req, &StopSignal::default())
            .await
    }

    /// [`Engine::synthesise_theme`], waited for under `id` until
    /// [`Engine::cancel_cross_interview`] stops waiting: the call goes on and its answer is kept.
    pub async fn synthesise_theme_stoppable(
        &self,
        id: &str,
        req: ThemeSynthesisRequest,
    ) -> Result<ThemeSynthesisResult, EngineError> {
        let waiting = Waiting::new(&self.waiting.cross_interviews, id);
        self.synthesise_theme_until(req, &waiting.stop).await
    }

    async fn synthesise_theme_until(
        &self,
        req: ThemeSynthesisRequest,
        stop: &StopSignal,
    ) -> Result<ThemeSynthesisResult, EngineError> {
        let plan = self.plan_theme_synthesis(&req)?;
        let passages = plan.passages.ok_or(EngineError::NothingRead)?;
        let done = self.run_project_call(plan.call, stop).await?;
        let (cost_usd, cached) = (done.cost_usd, done.cached);
        // Placed before it was kept, as an answer from a search's passages is: the claims are
        // not stored, so a cached synthesis keeps its quotations only where they were placed.
        let checked = asked::read(&done.stored.output.fields, &passages);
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
        self.next_interview_brief_until(req, &StopSignal::default())
            .await
    }

    /// [`Engine::next_interview_brief`], waited for under `id` until
    /// [`Engine::cancel_cross_interview`] stops waiting: the call goes on and its answer is kept.
    pub async fn next_interview_brief_stoppable(
        &self,
        id: &str,
        req: NextInterviewRequest,
    ) -> Result<NextInterviewBrief, EngineError> {
        let waiting = Waiting::new(&self.waiting.cross_interviews, id);
        self.next_interview_brief_until(req, &waiting.stop).await
    }

    async fn next_interview_brief_until(
        &self,
        req: NextInterviewRequest,
        stop: &StopSignal,
    ) -> Result<NextInterviewBrief, EngineError> {
        let plan = self.plan_next_interview(&req)?;
        let done = self.run_project_call(plan.call, stop).await?;
        let (cost_usd, cached) = (done.cost_usd, done.cached);
        let fields = &done.stored.output.fields;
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

    /// Stops waiting for a cross-interview call asked with this id; nothing when it is not
    /// waiting. The call goes on, and an answer that comes is kept, so asking again costs
    /// nothing: asked again before it comes, the same waits for that call.
    pub fn cancel_cross_interview(&self, id: &str) {
        Waiting::cancel(&self.waiting.cross_interviews, id);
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
        self.check_kept_text(req.project_id, &req.provider, &req.read_from)?;
        let model = self.analysis_model(&provider, &req.provider, &req.model)?;

        let passages = Passages::introduced(
            req.passages
                .iter()
                .map(|p| (introduction(p), p.quote.as_str())),
        );
        let placed = passages.clone();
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
            call: ProjectCall {
                project: req.project_id,
                read_from: req.read_from.clone(),
                provider,
                setup,
                schema,
                input: PreparedInput {
                    piece: PieceRef::Whole,
                    mime: "text/plain".into(),
                    bytes: numbered.into_bytes().into(),
                    file_name: "theme-passages.txt".into(),
                },
                languages: language_choice,
                key,
                kind: SpendingKind::Answer,
                finish: Some(Box::new(move |output: &mut ProcessOutput| {
                    asked::place_all(&mut output.fields, &placed);
                    output.text = asked::schema().render(&output.fields);
                })),
                label: "theme synthesis",
            },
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
        self.check_kept_text(req.project_id, &req.provider, &req.read_from)?;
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
            call: ProjectCall {
                project: req.project_id,
                read_from: req.read_from.clone(),
                provider,
                setup,
                schema,
                input: PreparedInput {
                    piece: PieceRef::Whole,
                    mime: "text/plain".into(),
                    bytes: corpus.into_bytes().into(),
                    file_name: "fieldwork-coverage.txt".into(),
                },
                languages: language_choice,
                key,
                kind: SpendingKind::Answer,
                finish: None,
                label: "next-interview brief",
            },
            passages: None,
            items,
            chars,
        })
    }

    fn estimate_cross_plan(
        &self,
        plan: &PlannedCall,
    ) -> Result<CrossInterviewEstimate, EngineError> {
        let offline = plan.call.provider.reach() == Reach::ThisComputer;
        let cached = self.store.cached_result(&plan.call.key)?.is_some();
        let usd = (!cached)
            .then(|| {
                let catalog = self.current_catalog();
                let m = catalog.model(&plan.call.setup.provider, &plan.call.setup.model)?;
                let (input, output) = (m.pricing.input_per_mtok?, m.pricing.output_per_mtok?);
                let read = (plan.call.setup.prompt.text.len()
                    + plan.call.setup.prompt.user_prompt.len()
                    + plan.call.input.bytes.len()) as f64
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
}

fn next_interview_schema() -> AnalysisSchema {
    let field = |key: &str, label: &str, instructions: &str, kind: FieldKind| Field {
        key: key.into(),
        label: label.into(),
        instructions: instructions.into(),
        kind,
        reason: false,
        no_dictionary: true,
        part: None,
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

/// What a passage is sent after: its interview, its speaker and its turn, then what the analysis
/// that found it wrote of the theme there, a model's words that no quotation may be taken from.
fn introduction(p: &CrossPassage) -> String {
    let mut meta = vec![p.document_name.clone()];
    if let Some(speaker) = p.speaker.as_deref().filter(|s| !s.trim().is_empty()) {
        meta.push(speaker.to_string());
    }
    if let Some(turn) = p.turn {
        meta.push(format!("turn {turn}"));
    }
    let head = format!("[{}]", meta.join(" · "));
    match p.description.as_deref().filter(|d| !d.trim().is_empty()) {
        Some(desc) => format!("{head} ({desc}) "),
        None => format!("{head} "),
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
mod tests;
