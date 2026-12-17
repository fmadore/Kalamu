//! A quick decision on a server of the researcher's own, through the System One endpoint
//! (`POST /v1/systemone`) of llama.cpp's server (from v1.2.0, `tools/server/server-decision.cpp`)
//! and Ollama (from v0.35.0, `docs.ollama.com/api/systemone`): one piece and the job's questions
//! in one request, the answer read as probabilities alone ([`crate::decisions`]).
//!
//! Both speak one schema, written once here: `model`; `state`, the text read, or for a picture
//! [`PICTURE_STATE`], since both refuse a request without one (llama.cpp takes `null` for a few
//! models only, Ollama never); `questions` by their keys, a yes or no as `noul` with what `true`
//! and `false` mean where the set says, a choice's options by id with their descriptions (`null`
//! for none), a scale's levels the lowest first. They differ only in how a picture is given, in
//! `images`: llama.cpp takes data URLs alone, Ollama bare base64 alone ("URLs and data URLs are
//! not supported"); and Ollama is sent `keep_alive` as its other requests are. Which a server
//! speaks is its [`Dialect`], found when it was added: Ollama, or llama.cpp's server among the
//! OpenAI-style ones, whose other servers answer no System One and fail the trial.
//!
//! A PDF's page reaches here as a picture: the engine draws it (`media`), as for every model of
//! a server that reads pages, at the model's *Largest side of a picture*. Recordings and videos
//! are not sent: refused plainly before anything is.
//!
//! What is read: `answers` by key, `noul` the probability of yes, a choice's and a score's
//! `probabilities`, as llama.cpp's README and Ollama's schema give them. The servers' own
//! `choice`, `score` (llama.cpp gives the median level for lfm3-d1, not the mean) and
//! `confidence` (llama.cpp's and Ollama's are not the same measure) are never kept: Kalamu
//! derives the answer and its confidence itself, as for Gemini. `usage.input_tokens` is what
//! was read; `output_tokens` is 0 on llama.cpp and Ollama's scoring tokens, nothing written.

use std::time::Duration;

use kalamu_core::{
    ApiKey, ProcessOutput, ProcessRequest, ProviderError, Question, QuestionKind, QuestionSet,
    RequestSetting, Usage, structured,
};
use serde_json::{Map, Value, json};

use super::{Dialect, OwnServer};
use crate::http::{base64, upload_timeout};

/// The `state` a picture is sent with: both servers need one, and the question is about the
/// picture, which both place before it.
pub(super) const PICTURE_STATE: &str = "The attached picture.";

/// The least time a request is given: a server loads the model for its first request, and a
/// page drawn large takes a while to read.
const LEAST_WAIT: Duration = Duration::from_secs(900);

/// What a quick decision on a server reads: texts and pictures, a PDF's pages drawn as pictures.
/// Each model's catalogue entry, written from its trial, narrows it.
pub(super) const INPUTS: [&str; 3] = ["text/plain", "image/png", "image/jpeg"];

impl OwnServer {
    /// One piece's answers to its questions.
    pub(super) async fn decide(
        &self,
        key: &ApiKey,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let name = &self.config.name;
        let questions = request.questions.ok_or_else(|| {
            ProviderError::InvalidRequest("a quick decision was sent without its questions".into())
        })?;
        let mime = request.input.mime.as_str();
        if !INPUTS.contains(&mime) {
            return Err(ProviderError::Unsupported(format!(
                "{name} is not sent files of type {mime} for a quick decision: texts, pictures \
                 and PDF pages only"
            )));
        }
        let body = body(self.config.dialect, request, questions, self.keep_alive());
        let payload = serde_json::to_vec(&body).map_err(|e| ProviderError::Other(e.to_string()))?;
        let timeout = upload_timeout(payload.len()).max(LEAST_WAIT);
        let sent = self
            .client
            .post(url(self.config.dialect, self.base()))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .timeout(timeout)
            .body(payload);
        let response = self.send(sent, key, Some(request.model)).await?;
        parse(&response, questions, name)
    }
}

/// Where a server answers System One: under `/v1`, which an OpenAI-style server's address
/// already ends with when it was found there.
pub(super) fn url(dialect: Dialect, base: &str) -> String {
    match dialect {
        Dialect::OpenAi if base.ends_with("/v1") => format!("{base}/systemone"),
        Dialect::OpenAi | Dialect::Ollama => format!("{base}/v1/systemone"),
    }
}

/// The request for one piece, in the server's dialect.
pub(super) fn body(
    dialect: Dialect,
    request: &ProcessRequest<'_>,
    questions: &QuestionSet,
    keep_alive: Option<&str>,
) -> Value {
    let input = request.input;
    let asked: Map<String, Value> = questions
        .questions
        .iter()
        .map(|q| (q.key.clone(), question(q)))
        .collect();
    let mut body = json!({ "model": request.model, "questions": asked });
    if input.mime == "text/plain" {
        body["state"] = json!(structured::document_text(input));
    } else {
        body["state"] = json!(PICTURE_STATE);
        let data = base64(&input.bytes);
        body["images"] = json!([match dialect {
            Dialect::OpenAi => format!("data:{};base64,{data}", input.mime),
            Dialect::Ollama => data,
        }]);
    }
    if let (Dialect::Ollama, Some(keep_alive)) = (dialect, keep_alive) {
        body["keep_alive"] = json!(keep_alive);
    }
    body
}

/// What a request carries besides the piece and the questions, for provenance: the `state` a
/// picture is sent with.
pub(super) fn settings(mime: &str) -> Vec<RequestSetting> {
    if mime.starts_with("image/") {
        vec![RequestSetting::new("state", PICTURE_STATE)]
    } else {
        Vec::new()
    }
}

/// One question as both servers take it.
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
                criteria.insert("true".into(), yes.into());
            }
            if let Some(no) = described(no) {
                criteria.insert("false".into(), no.into());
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
                .map(|o| {
                    let description = o.description.trim();
                    let described = if description.is_empty() {
                        Value::Null
                    } else {
                        Value::from(description)
                    };
                    (o.id.clone(), described)
                })
                .collect::<Map<String, Value>>(),
        }),
        QuestionKind::Scale { levels } => json!({
            "type": "score",
            "instructions": q.instructions,
            "criteria": levels,
        }),
    }
}

/// The answers to `questions` as probabilities. An answer that cannot be read is refused as a
/// broken one and asked again; one left out, or one that does not fit its question, is the
/// engine's check to refuse.
pub(super) fn parse(
    response: &Value,
    questions: &QuestionSet,
    name: &str,
) -> Result<ProcessOutput, ProviderError> {
    let count = |at: &str| response.pointer(at).and_then(Value::as_u64).unwrap_or(0);
    let usage = Usage {
        input_tokens: count("/usage/input_tokens"),
        output_tokens: count("/usage/output_tokens"),
        ..Usage::default()
    };
    let broken = |reason: String| ProviderError::InvalidAnswer {
        reason,
        usage: usage.clone(),
    };
    let answers = response
        .get("answers")
        .and_then(Value::as_object)
        .ok_or_else(|| broken(format!("{name}'s answer holds no answers")))?;
    let decisions = crate::decisions::read_answers(answers, questions)
        .map_err(|key| broken(format!("{name}'s answer to {key:?} cannot be read")))?;
    Ok(ProcessOutput {
        decisions,
        usage,
        ..ProcessOutput::default()
    })
}

#[cfg(test)]
#[path = "decide_tests.rs"]
mod tests;
