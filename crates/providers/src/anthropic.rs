//! Anthropic Claude through the Messages API, as raw HTTP (there is no official Rust SDK).
//!
//! API version 2026-10-21, which refuses sampling parameters, so none are sent. Effort is set to
//! `low`, the setting iwac-ai-pipelines uses for page transcription. On models the catalogue
//! says support it (`refusal_fallback`), a safety-classifier refusal is retried server-side on a
//! fallback model (`fallbacks: "default"`); the response's `model` field names the model that
//! wrote the text, and that is what provenance records.
//!
//! The system prompt carries a cache marker: it is the part every page of a job shares, and on
//! the current models a prefix of 512 tokens or more is then read back at a tenth of the price
//! or less. The marker is on the system block, not at the request's top level, where the
//! automatic breakpoint would fall after the page and write every page to the cache for nothing.
//!
//! Economy mode uses Message Batches: the same requests at half price, answered within a day.
//! A batch refuses `fallbacks`, so batched requests go without it.
//!
//! A batch leaves no file in the account's storage, but Anthropic keeps the batch itself, its
//! requests and its answers, for 29 days after it was made. Once it has ended and its answers
//! are stored, the batch is what [`Provider::batch_files`] names, and
//! `DELETE /v1/messages/batches/{id}` deletes it: Anthropic deletes only a batch that has ended,
//! so one still running or being cancelled names nothing yet and is asked about again later.

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, BatchContext, BatchLimits, BatchProgress, CutReason, ProcessOutput, ProcessRequest,
    Provider, ProviderError, ProviderId, RequestSetting, Task, Tuning, Usage,
};
use reqwest::{Client, RequestBuilder};
use serde_json::{Value, json};

use crate::analysis;
use crate::batch::{self, Answer, Body};
use crate::http::{base64, ids, send_json, send_json_if_found, send_text, with_json_body};

const BASE_URL: &str = "https://api.anthropic.com/v1";
const API_VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
/// For a model the catalogue lacks; one in the catalogue gets its own output limit (128,000 on
/// the current models) and the effort set for the job.
const MAX_TOKENS: u32 = 16_000;
const EFFORT: &str = "low";

/// The effort and output limit sent: the model's, or the fallbacks above.
fn tuned(tuning: &Tuning) -> (&str, u32) {
    (
        tuning.reasoning.as_deref().unwrap_or(EFFORT),
        tuning.max_output_tokens.unwrap_or(MAX_TOKENS),
    )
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
                "cache_control": { "type": "ephemeral" },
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
        if let Some(fields) = request.analysis {
            body["output_config"]["format"] = json!({
                "type": "json_schema",
                "schema": analysis::schema(fields),
            });
        }
        body
    }

    /// What a message reports consuming.
    fn usage(response: &Value) -> Usage {
        let count = |key: &str| {
            response
                .pointer(&format!("/usage/{key}"))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        // `input_tokens` counts only what follows the last cache marker.
        let (read, written) = (
            count("cache_read_input_tokens"),
            count("cache_creation_input_tokens"),
        );
        Usage {
            input_tokens: count("input_tokens") + read + written,
            output_tokens: count("output_tokens"),
            cached_input_tokens: read,
            cache_write_tokens: written,
            ..Usage::default()
        }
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
            .json(&Self::body(&request, false));
        if sends_fallbacks(request.tuning, false) {
            http = http.header("anthropic-beta", FALLBACK_BETA);
        }
        let context = BatchContext {
            task: request.task,
            model: request.model,
            analysis: request.analysis,
        };
        Self::read(context, &send_json(http).await?)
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
