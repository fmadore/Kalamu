//! Anthropic Claude through the Messages API, as raw HTTP (there is no official Rust SDK).
//!
//! API version 2026-10-21, which refuses sampling parameters, so none are sent. Effort is set to
//! `low`, the setting iwac-ai-pipelines uses for page transcription. On models the catalogue
//! says support it (`refusal_fallback`), a safety-classifier refusal is retried server-side on a
//! fallback model (`fallbacks: "default"`); the response's `model` field names the model that
//! wrote the text, and that is what provenance records. Each attempt is billed at the prices of
//! the model that ran it, as `usage.iterations` reports it ([`Anthropic::usage`]): a refusal
//! before any output only in the categories Anthropic bills, any that wrote output.
//!
//! A request sent on its own is streamed (`stream: true`), so that an answer of up to 128,000
//! tokens is not cut off by a limit on the whole request: it may take as long as it needs while
//! events keep coming, and fails only after [`IDLE`] without any ([`stream`]).
//!
//! The system prompt carries a cache marker: it is the part every page of a job shares, and on
//! the current models a prefix of 512 tokens or more is then read back at a tenth of the price
//! or less. The marker is on the system block, not at the request's top level, where the
//! automatic breakpoint would fall after the page and write every page to the cache for nothing.
//!
//! Economy mode uses Message Batches: the same requests at half price, answered within a day.
//! A batch refuses `fallbacks`, so batched requests go without it. Its requests are answered in
//! any order over hours, so a cache written for five minutes would rarely be read: a batched
//! request writes it for an hour (`ttl: "1h"`, at twice the input price rather than 1.25 times),
//! as Anthropic advises for batches.
//!
//! A batch leaves no file in the account's storage, but Anthropic keeps the batch itself, its
//! requests and its answers, for 29 days after it was made. Once it has ended and its answers
//! are stored, the batch is what [`Provider::batch_files`] names, and
//! `DELETE /v1/messages/batches/{id}` deletes it: Anthropic deletes only a batch that has ended,
//! so one still running or being cancelled names nothing yet and is asked about again later.

use std::time::Duration;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, Attempt, BatchContext, BatchLimits, BatchProgress, CutReason, ProcessOutput,
    ProcessRequest, Provider, ProviderError, ProviderId, RequestSetting, Task, Tuning, Usage,
};
use reqwest::{Client, RequestBuilder};
use serde_json::{Value, json};

use crate::analysis;
use crate::batch::{self, Answer, Body};
use crate::http::{
    base64, ids, next_chunk, send_json, send_json_if_found, send_streamed, send_text,
    with_json_body,
};

mod stream;

const BASE_URL: &str = "https://api.anthropic.com/v1";
const API_VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
/// For a model the catalogue lacks; one in the catalogue gets its own output limit (128,000 on
/// the current models) and the effort set for the job.
const MAX_TOKENS: u32 = 16_000;
const EFFORT: &str = "low";
/// How long a streamed answer may go without a byte, its headers included, before it is called
/// stalled and tried again. Claude sends a `ping` event every few seconds while it thinks, and
/// a fallback after a refusal delays the start by the refused attempt.
const IDLE: Duration = Duration::from_secs(600);
/// The most a streamed request may take in all, in place of the client's limit on a request
/// answered whole: 128,000 tokens at the slowest models' pace, with room to spare.
const STREAMED_LIMIT: Duration = Duration::from_secs(4 * 60 * 60);
/// The refusal categories Anthropic does not bill before any output (as of September 2026, a
/// refusal is billed before output only for `bio`, `frontier_llm` and `reasoning_extraction`).
/// A refusal with no category is not billed either; one in a category this build does not know
/// is counted as billed, to err on the side of a higher cost.
const UNBILLED_REFUSALS: &[&str] = &["cyber", "general_harms"];

/// The effort and output limit sent: the model's, or the fallbacks above.
fn tuned(tuning: &Tuning) -> (&str, u32) {
    (
        tuning.reasoning.as_deref().unwrap_or(EFFORT),
        tuning.max_output_tokens.unwrap_or(MAX_TOKENS),
    )
}

/// Whether a refusal of `category` that wrote `output_tokens` is billed: one that wrote anything
/// is; one before any output only in the categories Anthropic bills.
fn billed_refusal(category: Option<&str>, output_tokens: u64) -> bool {
    output_tokens > 0 || category.is_some_and(|c| !UNBILLED_REFUSALS.contains(&c))
}

/// The cache marker on the system prompt: kept an hour in a batch, five minutes otherwise.
fn cache_control(batched: bool) -> Value {
    if batched {
        json!({ "type": "ephemeral", "ttl": "1h" })
    } else {
        json!({ "type": "ephemeral" })
    }
}

/// A batch refuses `fallbacks`, so only a request sent on its own asks for them, of a model that
/// has them (Fable, Opus and Sonnet; Haiku has none).
fn sends_fallbacks(tuning: &Tuning, batched: bool) -> bool {
    !batched && tuning.refusal_fallback
}

/// The settings a request carries, decided as `body` decides them.
fn settings(task: Task, tuning: &Tuning, batched: bool) -> Vec<RequestSetting> {
    if task == Task::AudioTranscription {
        return Vec::new();
    }
    let (effort, max) = tuned(tuning);
    let mut settings = vec![
        RequestSetting::new("output_config.effort", effort),
        RequestSetting::new("max_tokens", max),
        RequestSetting::new("system.*.cache_control.type", "ephemeral"),
    ];
    if batched {
        settings.push(RequestSetting::new("system.*.cache_control.ttl", "1h"));
    }
    if sends_fallbacks(tuning, batched) {
        settings.push(RequestSetting::new("fallbacks", "default"));
    }
    settings
}

pub struct Anthropic {
    client: Client,
    base_url: String,
}

impl Anthropic {
    pub fn new(client: Client) -> Self {
        Self::with_base_url(client, BASE_URL)
    }

    pub fn with_base_url(client: Client, base_url: &str) -> Self {
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    fn body(request: &ProcessRequest<'_>, batched: bool) -> Value {
        let input = request.input;
        let data = base64(&input.bytes);
        let media = if input.mime == "text/plain" {
            json!({
                "type": "document",
                "source": {
                    "type": "text",
                    "media_type": "text/plain",
                    "data": analysis::document_text(input),
                },
                "title": input.file_name,
            })
        } else if input.mime == "application/pdf" {
            json!({
                "type": "document",
                "source": { "type": "base64", "media_type": "application/pdf", "data": data },
            })
        } else {
            json!({
                "type": "image",
                "source": { "type": "base64", "media_type": request.input.mime, "data": data },
            })
        };
        let (effort, max) = tuned(request.tuning);
        let mut body = json!({
            "model": request.model,
            "max_tokens": max,
            "system": [{
                "type": "text",
                "text": request.prompt,
                "cache_control": cache_control(batched),
            }],
            "messages": [{
                "role": "user",
                "content": [media, { "type": "text", "text": request.user_prompt }],
            }],
            "output_config": { "effort": effort },
        });
        if sends_fallbacks(request.tuning, batched) {
            body["fallbacks"] = json!("default");
        }
        if !batched {
            body["stream"] = json!(true);
        }
        if let Some(fields) = request.analysis {
            body["output_config"]["format"] = json!({
                "type": "json_schema",
                "schema": analysis::schema(fields),
            });
        }
        body
    }

    /// What one usage object counts: the whole input (Claude's `input_tokens` counts only what
    /// follows the last cache marker), what was read from and written to the cache, and of the
    /// writes those kept an hour.
    fn counted(usage: Option<&Value>) -> Usage {
        let count = |pointer: &str| {
            usage
                .and_then(|u| u.pointer(pointer))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        let (read, written) = (
            count("/cache_read_input_tokens"),
            count("/cache_creation_input_tokens"),
        );
        Usage {
            input_tokens: count("/input_tokens") + read + written,
            output_tokens: count("/output_tokens"),
            cached_input_tokens: read,
            cache_write_tokens: written,
            cache_write_hour_tokens: count("/cache_creation/ephemeral_1h_input_tokens")
                .min(written),
            ..Usage::default()
        }
    }

    /// What a message reports consuming, as Anthropic bills it. The top-level counts are those of
    /// the attempt that wrote the message; after a fallback, `usage.iterations` lists every
    /// attempt with its model, each refused one matched in order to the `fallback` block that
    /// gives its category, and the billed ones are kept as [`Usage::attempts`] to be priced at
    /// their own models' prices. A refusal Anthropic does not bill counts nothing.
    fn usage(response: &Value) -> Usage {
        let refused = response.get("stop_reason").and_then(Value::as_str) == Some("refusal");
        let category = response
            .pointer("/stop_details/category")
            .and_then(Value::as_str);
        let top = Self::counted(response.get("usage"));
        let iterations = response
            .pointer("/usage/iterations")
            .and_then(Value::as_array)
            .filter(|all| {
                all.iter()
                    .any(|i| i.get("type").and_then(Value::as_str) == Some("fallback_message"))
            });
        let Some(iterations) = iterations else {
            if refused && !billed_refusal(category, top.output_tokens) {
                return Usage::default();
            }
            return top;
        };
        // Each model that declined, in order, with the category it declined in.
        let mut declined = response
            .get("content")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|b| b.get("type").and_then(Value::as_str) == Some("fallback"))
            .map(|b| b.pointer("/trigger/category").and_then(Value::as_str));
        let named = response.get("model").and_then(Value::as_str).unwrap_or("");
        let mut total = Usage::default();
        let mut attempts = Vec::new();
        for (n, iteration) in iterations.iter().enumerate() {
            let usage = Self::counted(Some(iteration));
            let model = iteration
                .get("model")
                .and_then(Value::as_str)
                .unwrap_or(named);
            let billed = if iteration.get("type").and_then(Value::as_str) == Some("message") {
                // A hop with no block to say why it declined is counted as billed.
                declined
                    .next()
                    .is_none_or(|category| billed_refusal(category, usage.output_tokens))
            } else if refused && n + 1 == iterations.len() {
                billed_refusal(category, usage.output_tokens)
            } else {
                true
            };
            if billed {
                total.add(&usage);
                attempts.push(Attempt {
                    model: model.to_string(),
                    usage,
                });
            }
        }
        total.attempts = attempts;
        total
    }

    fn parse(response: &Value) -> Result<ProcessOutput, ProviderError> {
        let stop = response
            .get("stop_reason")
            .and_then(Value::as_str)
            .unwrap_or("end_turn");
        if stop == "refusal" {
            let category = response
                .pointer("/stop_details/category")
                .and_then(Value::as_str)
                .unwrap_or("unspecified");
            // Claude bills a refusal's tokens; the job's cost counts them.
            return Err(ProviderError::Blocked {
                reason: format!("Claude declined this page (category: {category})"),
                usage: Self::usage(response).reported(),
            });
        }
        let text: String = response
            .get("content")
            .and_then(Value::as_array)
            .map(|blocks| {
                blocks
                    .iter()
                    .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                    .filter_map(|b| b.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("")
            })
            .unwrap_or_default();
        if text.is_empty() && stop != "max_tokens" {
            return Err(ProviderError::Other("Claude returned no text".into()));
        }
        Ok(ProcessOutput {
            text,
            segments: Vec::new(),
            detected_language: None,
            usage: Self::usage(response),
            model_version: response
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_string),
            fields: Vec::new(),
            regions: Vec::new(),
            // Claude stops part-way only at a limit, of the answer or of its context window: a
            // refusal (its filter) was turned away above.
            truncated: matches!(stop, "max_tokens" | "model_context_window_exceeded"),
            cut_reason: CutReason::Limit,
        })
    }

    /// A message as the task reads it: an analysis's answer is checked against its fields.
    fn read(context: BatchContext<'_>, response: &Value) -> Result<ProcessOutput, ProviderError> {
        analysis::read(context, Self::parse(response)?)
    }

    fn authorised(&self, request: RequestBuilder, key: &ApiKey) -> RequestBuilder {
        request
            .header("x-api-key", key.expose())
            .header("anthropic-version", API_VERSION)
    }

    /// Sends a streamed request and puts its answer back together, failing after [`IDLE`] with
    /// nothing received. A server that answers with the whole message rather than a stream (a
    /// proxy that buffers it, a test's stand-in) is read as it is.
    async fn streamed(request: RequestBuilder) -> Result<Value, ProviderError> {
        let stalled = || ProviderError::Transient("Claude sent nothing for ten minutes".into());
        let mut response = tokio::time::timeout(IDLE, send_streamed(request))
            .await
            .map_err(|_| stalled())??;
        let events = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|t| t.starts_with("text/event-stream"));
        if !events {
            let body = tokio::time::timeout(IDLE, response.text())
                .await
                .map_err(|_| stalled())?
                .map_err(|e| ProviderError::Transient(e.to_string()))?;
            return serde_json::from_str(&body)
                .map_err(|e| ProviderError::Other(format!("invalid JSON: {e}")));
        }
        let mut read = stream::Events::default();
        while let Some(chunk) = tokio::time::timeout(IDLE, next_chunk(&mut response))
            .await
            .map_err(|_| stalled())??
        {
            read.feed(chunk.as_ref())?;
        }
        read.finish()
    }

    /// One line of a batch's results.
    fn answer(context: BatchContext<'_>, line: &Value) -> Option<Answer> {
        let id = line.get("custom_id")?.as_str()?.to_string();
        let result = line.get("result");
        let answer = match result.and_then(|r| r.get("type")).and_then(Value::as_str) {
            Some("succeeded") => match result.and_then(|r| r.get("message")) {
                Some(message) => Self::read(context, message),
                None => Err(ProviderError::Other("Claude returned no message".into())),
            },
            Some("expired") => Err(ProviderError::Transient(
                "the batch ended before Claude reached this piece".into(),
            )),
            Some("canceled") => Err(ProviderError::Interrupted),
            _ => Err(batch::item_error(
                result.and_then(|r| batch::first(r, &["/error/error", "/error"])),
            )),
        };
        Some((id, answer))
    }
}

#[async_trait]
impl Provider for Anthropic {
    fn id(&self) -> ProviderId {
        ProviderId::new("anthropic")
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::TextExtraction => &["application/pdf", "image/png", "image/jpeg", "image/webp"],
            Task::AudioTranscription => &[],
            Task::Analysis | Task::Contents | Task::TextCorrection | Task::Translation => &[
                "text/plain",
                "application/pdf",
                "image/png",
                "image/jpeg",
                "image/webp",
            ],
        }
    }

    fn request_settings(&self, task: Task, _model: &str, tuning: &Tuning) -> Vec<RequestSetting> {
        settings(task, tuning, false)
    }

    fn sent_settings(&self, request: &ProcessRequest<'_>, batched: bool) -> Vec<RequestSetting> {
        settings(request.task, request.tuning, batched)
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        if request.task == Task::AudioTranscription {
            return Err(ProviderError::Unsupported(
                "Claude does not accept audio".into(),
            ));
        }
        let mut http = self
            .authorised(self.client.post(format!("{}/messages", self.base_url)), key)
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .timeout(STREAMED_LIMIT)
            .json(&Self::body(&request, false));
        if sends_fallbacks(request.tuning, false) {
            http = http.header("anthropic-beta", FALLBACK_BETA);
        }
        let context = BatchContext {
            task: request.task,
            model: request.model,
            analysis: request.analysis,
        };
        Self::read(context, &Self::streamed(http).await?)
    }

    async fn list_models(&self, key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        let response = send_json(
            self.authorised(
                self.client
                    .get(format!("{}/models?limit=1000", self.base_url)),
                key,
            ),
        )
        .await?;
        Ok(ids(&response))
    }

    fn batches(&self, task: Task, _model: &str) -> bool {
        task != Task::AudioTranscription
    }

    /// 256 MB of requests a batch, with pages sent as base64 (a third larger).
    fn batch_limits(&self) -> BatchLimits {
        BatchLimits {
            max_items: 100_000,
            max_bytes: 150 * 1024 * 1024,
        }
    }

    async fn submit_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let mut body = Body::new(r#"{"requests":["#, requests);
        for (id, request) in requests {
            let id = Value::from(id.as_str());
            body.item(&[("custom_id", &id), ("params", &Self::body(request, true))])?;
        }
        let response = send_json(with_json_body(
            self.authorised(
                self.client
                    .post(format!("{}/messages/batches", self.base_url)),
                key,
            ),
            body.finish("]}"),
        ))
        .await?;
        response
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::Other("Claude gave the batch no id".into()))
    }

    async fn poll_batch(
        &self,
        key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
        _ids: &[String],
    ) -> Result<BatchProgress, ProviderError> {
        let url = format!("{}/messages/batches/{batch_id}", self.base_url);
        let status = send_json(self.authorised(self.client.get(&url), key)).await?;
        let counts = |name: &str| batch::count(status.pointer(&format!("/request_counts/{name}")));
        if status.get("processing_status").and_then(Value::as_str) != Some("ended") {
            let finished = counts("succeeded") + counts("errored") + counts("canceled");
            return Ok(BatchProgress::Working {
                finished,
                total: finished + counts("processing") + counts("expired"),
            });
        }
        let results = status
            .get("results_url")
            .and_then(Value::as_str)
            .map_or_else(|| format!("{url}/results"), str::to_string);
        let body = send_text(self.authorised(self.client.get(results), key)).await?;
        Ok(BatchProgress::Ended(
            batch::lines(&body)
                .iter()
                .filter_map(|line| Self::answer(context, line))
                .collect(),
        ))
    }

    async fn cancel_batch(&self, key: &ApiKey, batch_id: &str) -> Result<(), ProviderError> {
        let url = format!("{}/messages/batches/{batch_id}/cancel", self.base_url);
        send_json(self.authorised(self.client.post(url), key))
            .await
            .map(|_| ())
    }

    /// What an ended batch leaves is the batch itself, named by its own id; none for a batch
    /// Anthropic no longer knows, and nothing yet for one still running or being cancelled,
    /// which cannot be deleted.
    async fn batch_files(
        &self,
        key: &ApiKey,
        batch_id: &str,
    ) -> Result<Option<Vec<String>>, ProviderError> {
        let url = format!("{}/messages/batches/{batch_id}", self.base_url);
        let Some(status) = send_json_if_found(self.authorised(self.client.get(url), key)).await?
        else {
            return Ok(Some(Vec::new()));
        };
        match status.get("processing_status").and_then(Value::as_str) {
            Some("ended") => Ok(Some(vec![batch_id.to_string()])),
            _ => Ok(None),
        }
    }

    /// Deletes an ended batch, its requests and answers with it; one already gone (404) counts
    /// as deleted.
    async fn delete_batch_file(&self, key: &ApiKey, file_id: &str) -> Result<(), ProviderError> {
        let url = format!("{}/messages/batches/{file_id}", self.base_url);
        send_json_if_found(self.authorised(self.client.delete(url), key))
            .await
            .map(|_| ())
    }
}
