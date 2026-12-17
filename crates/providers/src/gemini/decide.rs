//! A quick decision through Google's Decisions API (`POST /v1beta/decisions`): one piece and
//! the job's questions in one request, the answer read as probabilities alone
//! ([`kalamu_core::decision`]).
//!
//! What is sent: the model's id, the piece as one block of `input` and the questions by their
//! keys, which the model never sees. A picture goes as an `image` block and a PDF's page, which
//! the engine cuts into a PDF of one page, as a `document` block, both inline in base64 and read
//! at the resolution the set-up settled (`low`, `medium` or `high`, the catalogue's choice). A
//! page's document block asks for its picture alone (`processing.page_options.content_layers`):
//! by default Google also extracts the page's embedded text and bills both, which would make a
//! page cost twice what the estimate says and read a text layer that may be poor OCR. A text
//! goes as a `text` block, without its file's name. No Files API: a piece is sent inline or not
//! at all, refused above Google's inline limit as every Gemini request is.
//!
//! What is read: `answers` by key, `noul` as the probability of yes, a choice's `probabilities`
//! by option, and a score's `probabilities`, keyed by each level's index from 0, put in the
//! question's order of levels through its `legend` (index to description) where the legend names
//! each level once, by the index otherwise. Google's `confidence`, `choice` and `score` are not
//! kept: Kalamu derives the answer and its confidence itself, the same way for every provider.
//! `usage.total_input_tokens` is what is billed; a decision writes no output.
//!
//! Input Google's filters block comes back as a 400 with `error.code` naming the filter
//! (`safety`, `prohibited_content`, `blocklist`, `image_safety`, `content_blocked`), or, as the
//! SDK's types allow, a 200 with `prompt_feedback.block_reason`: both are a refusal for the
//! piece, never tried again. The request has no `store` field and Google's logging policy does
//! not mention the Decisions API: whether these calls are logged in the account's project is not
//! documented.

use std::time::Duration;

use kalamu_core::{
    ApiKey, Decision, Probabilities, ProcessOutput, ProcessRequest, ProviderError, Question,
    QuestionKind, QuestionSet, RequestSetting, Tuning, Usage, structured,
};
use reqwest::StatusCode;
use serde_json::{Map, Value, json};

use super::Gemini;
use crate::http::{base64, send_json_reading, upload_timeout};

/// What Google's Decisions API reads at when a set-up settled no resolution: its own default
/// for pictures and PDF pages, as its documentation gives it.
const RESOLUTION: &str = "medium";

/// What a quick decision reads: PDFs, the pictures every other Gemini request takes (the engine
/// converts any other picture to one of them), and texts. Google's page lists GIF, BMP and TIFF
/// too; Kalamu sends those as PNG, as it does to Gemini's other models.
pub(super) const INPUTS: &[&str] = &[
    "application/pdf",
    "image/png",
    "image/jpeg",
    "image/webp",
    "image/heic",
    "image/heif",
    "text/plain",
];

/// The codes with which a 400 says Google's filters blocked the input.
const BLOCKED: [&str; 5] = [
    "safety",
    "prohibited_content",
    "blocklist",
    "image_safety",
    "content_blocked",
];

/// What a page's document block asks Google to read of it: its picture alone.
const PAGE_LAYERS: &str = "page_image";

impl Gemini {
    /// One piece's answers to its questions.
    pub(super) async fn decide(
        &self,
        key: &ApiKey,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let questions = request.questions.ok_or_else(|| {
            ProviderError::InvalidRequest("a quick decision was sent without its questions".into())
        })?;
        let payload = serde_json::to_vec(&body(request, questions))
            .map_err(|e| ProviderError::Other(e.to_string()))?;
        let timeout = upload_timeout(payload.len()).max(Duration::from_secs(900));
        let response = send_json_reading(
            self.client
                .post(format!("{}/decisions", self.base_url))
                .header("x-goog-api-key", key.expose())
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .timeout(timeout)
                .body(payload),
            blocked_input,
        )
        .await?;
        parse(&response, questions)
    }
}

/// The resolution a picture or a page is read at: the set-up's, else Google's default.
fn resolution(tuning: &Tuning) -> &str {
    tuning.image_detail.as_deref().unwrap_or(RESOLUTION)
}

/// The request for one piece.
pub(super) fn body(request: &ProcessRequest<'_>, questions: &QuestionSet) -> Value {
    let input = request.input;
    let detail = resolution(request.tuning);
    let block = if input.mime == "text/plain" {
        json!({ "type": "text", "text": structured::document_text(input) })
    } else if input.mime == "application/pdf" {
        json!({
            "type": "document",
            "data": base64(&input.bytes),
            "mime_type": input.mime,
            "resolution": detail,
            "processing": {
                "type": "static",
                "page_options": { "content_layers": [PAGE_LAYERS] },
            },
        })
    } else {
        json!({
            "type": "image",
            "data": base64(&input.bytes),
            "mime_type": input.mime,
            "resolution": detail,
        })
    };
    let asked: Map<String, Value> = questions
        .questions
        .iter()
        .map(|q| (q.key.clone(), question(q)))
        .collect();
    json!({ "model": request.model, "input": [block], "questions": asked })
}

/// One question as Google's API takes it: a yes or no as `noul`, with what yes and no mean
/// where the set says; a choice with its options by id; a scale as a `score` of its levels,
/// the lowest first.
fn question(q: &Question) -> Value {
    match &q.kind {
        QuestionKind::YesNo { yes, no } => {
            let mut asked = json!({ "type": "noul", "instructions": q.instructions });
            let described = |text: &Option<String>| {
                text.as_deref()
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
            };
            let mut criteria = Map::new();
            if let Some(yes) = described(yes) {
                criteria.insert("true_description".into(), yes.into());
            }
            if let Some(no) = described(no) {
                criteria.insert("false_description".into(), no.into());
            }
            if !criteria.is_empty() {
                asked["criteria"] = Value::Object(criteria);
            }
            asked
        }
        QuestionKind::Choice { options } => json!({
            "type": "choice",
            "instructions": q.instructions,
            "criteria": options
                .iter()
                .map(|o| (o.id.clone(), Value::from(o.description.clone())))
                .collect::<Map<String, Value>>(),
        }),
        QuestionKind::Scale { levels } => json!({
            "type": "score",
            "instructions": q.instructions,
            "criteria": levels,
        }),
    }
}

/// What a request for an input of this type carries besides the piece and the questions, as
/// [`body`] decides it: the resolution of a picture or a page, and a page's layer.
pub(super) fn settings(mime: &str, tuning: &Tuning) -> Vec<RequestSetting> {
    if mime == "text/plain" {
        return Vec::new();
    }
    let mut settings = vec![RequestSetting::new("input.resolution", resolution(tuning))];
    if mime == "application/pdf" {
        settings.push(RequestSetting::new(
            "input.processing.page_options.content_layers",
            PAGE_LAYERS,
        ));
    }
    settings
}

/// A 400 whose code names one of Google's filters: the input refused, for this piece alone.
fn blocked_input(status: StatusCode, body: &str) -> Option<ProviderError> {
    if status != StatusCode::BAD_REQUEST {
        return None;
    }
    let parsed: Value = serde_json::from_str(body).ok()?;
    let code = ["/error/code", "/error/status"]
        .iter()
        .filter_map(|at| parsed.pointer(at)?.as_str())
        .map(str::to_ascii_lowercase)
        .find(|code| BLOCKED.contains(&code.as_str()))?;
    Some(ProviderError::blocked(super::decision_refusal(
        &code.to_ascii_uppercase(),
    )))
}

/// What the answer reports consuming: input alone.
fn usage(response: &Value) -> Usage {
    Usage {
        input_tokens: response
            .pointer("/usage/total_input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        output_tokens: 0,
        ..Usage::default()
    }
}

/// The answers to `questions`, in their order, as probabilities. An answer that cannot be read
/// is refused as a broken one, billed and asked again; one left out, or one that does not fit
/// its question, is the engine's check to refuse.
pub(super) fn parse(
    response: &Value,
    questions: &QuestionSet,
) -> Result<ProcessOutput, ProviderError> {
    if let Some(reason) = response
        .pointer("/prompt_feedback/block_reason")
        .and_then(Value::as_str)
        .filter(|r| !r.is_empty())
    {
        return Err(ProviderError::blocked(super::decision_refusal(
            &reason.to_ascii_uppercase(),
        )));
    }
    let usage = usage(response);
    let broken = |reason: String| ProviderError::InvalidAnswer {
        reason,
        usage: usage.clone(),
    };
    let answers = response
        .get("answers")
        .and_then(Value::as_object)
        .ok_or_else(|| broken("Gemini's answer holds no answers".into()))?;
    let mut decisions = Vec::new();
    for q in &questions.questions {
        if let Some(answer) = answers.get(&q.key) {
            let read = probabilities(answer, Some(q))
                .ok_or_else(|| broken(format!("Gemini's answer to {:?} cannot be read", q.key)))?;
            decisions.push(Decision {
                key: q.key.clone(),
                answer: read,
            });
        }
    }
    // An answer to a question not asked is kept for the check to name.
    for (key, answer) in answers {
        if questions.question(key).is_none() {
            let read = probabilities(answer, None)
                .ok_or_else(|| broken(format!("Gemini's answer to {key:?} cannot be read")))?;
            decisions.push(Decision {
                key: key.clone(),
                answer: read,
            });
        }
    }
    Ok(ProcessOutput {
        decisions,
        usage,
        ..ProcessOutput::default()
    })
}

/// One answer's probabilities, read by its `type`; `None` when it cannot be read.
fn probabilities(answer: &Value, asked: Option<&Question>) -> Option<Probabilities> {
    match answer.get("type")?.as_str()? {
        "noul" => Some(Probabilities::YesNo {
            yes: answer.get("noul")?.as_f64()?,
        }),
        "choice" => {
            let options = answer
                .get("probabilities")?
                .as_object()?
                .iter()
                .map(|(id, p)| Some((id.clone(), p.as_f64()?)))
                .collect::<Option<_>>()?;
            Some(Probabilities::Choice { options })
        }
        "score" => {
            let levels = asked.and_then(|q| match &q.kind {
                QuestionKind::Scale { levels } => Some(levels.as_slice()),
                _ => None,
            });
            Some(Probabilities::Scale {
                levels: score_levels(answer, levels)?,
            })
        }
        _ => None,
    }
}

/// A score's probabilities, the lowest level first. Google keys them by each level's index from
/// 0, and its `legend` gives each index's description: where the legend names each of the
/// question's levels exactly once, the probabilities follow the question's levels through it;
/// otherwise they follow the indices. `None` when the keys are not the indices 0 to n−1 or a
/// probability is not a number.
fn score_levels(answer: &Value, asked: Option<&[String]>) -> Option<Vec<f64>> {
    let keyed = answer.get("probabilities")?.as_object()?;
    let mut by_index: Vec<Option<f64>> = vec![None; keyed.len()];
    for (index, p) in keyed {
        let slot = by_index.get_mut(index.parse::<usize>().ok()?)?;
        *slot = Some(p.as_f64()?);
    }
    let by_index: Vec<f64> = by_index.into_iter().collect::<Option<_>>()?;
    let legend = answer.get("legend").and_then(Value::as_object);
    let (Some(asked), Some(legend)) = (asked, legend) else {
        return Some(by_index);
    };
    let through_legend: Option<Vec<f64>> = asked
        .iter()
        .map(|level| {
            let mut named = legend
                .iter()
                .filter(|(_, d)| d.as_str().map(str::trim) == Some(level.trim()));
            match (named.next(), named.next()) {
                (Some((index, _)), None) => by_index.get(index.parse::<usize>().ok()?).copied(),
                _ => None,
            }
        })
        .collect();
    Some(through_legend.unwrap_or(by_index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_score_follows_the_question_through_its_legend_else_the_indices() {
        let asked = ["Barely".to_string(), "In part".into(), "Fully".into()];
        // Keys written in any order are read by their index.
        let answer = json!({
            "type": "score",
            "probabilities": { "2": 0.7, "0": 0.1, "1": 0.2 },
            "legend": { "0": "Barely", "1": "In part", "2": "Fully" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.1, 0.2, 0.7])
        );
        // A legend that names the levels in another order puts them in the question's.
        let answer = json!({
            "type": "score",
            "probabilities": { "0": 0.7, "1": 0.2, "2": 0.1 },
            "legend": { "0": "Fully", "1": "In part", "2": "Barely" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.1, 0.2, 0.7])
        );
        // A legend that does not name each level once: the indices.
        let answer = json!({
            "type": "score",
            "probabilities": { "0": 0.7, "1": 0.2, "2": 0.1 },
            "legend": { "0": "Fully" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.7, 0.2, 0.1])
        );
        // Keys that are not the indices 0 to n−1 cannot be read.
        let answer = json!({ "type": "score", "probabilities": { "1": 0.5, "2": 0.5 } });
        assert_eq!(score_levels(&answer, Some(&asked)), None);
    }
}
