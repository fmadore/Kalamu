//! OpenAI: the Responses API for text extraction and summaries (PDF pages as `input_file`,
//! images as `input_image` at the detail the catalogue asks, `high` otherwise: [`picture`]) and
//! the transcriptions endpoint for audio: speaker labels from a model the catalogue says labels
//! speakers (the diarizing model, deprecated, shutting down 2027-02-26), plain text with several
//! language hints and the names to spell as keywords from any other (`gpt-transcribe`).
//!
//! Neither Python pipeline uses OpenAI for these tasks, so this follows the API reference
//! rather than ported code.
//!
//! Prompt caching is explicit: the instructions and schema come first and are shared by every
//! page, cached up to a breakpoint after the instructions, and the response reports the input
//! tokens read from or written to the cache. Economy
//! mode sends Responses requests through the Batch API ([`batch`]); the transcriptions endpoint
//! has no batch service, so recordings always go one by one.
//!
//! Texts are embedded for the search by meaning through the embeddings endpoint ([`embed`]).

mod batch;
mod embed;
mod picture;
mod stream;

use async_trait::async_trait;
use kalamu_core::timed::join_turns;
use kalamu_core::{
    ApiKey, BatchContext, BatchLimits, BatchProgress, Batching, CutReason, LanguageChoice,
    PieceRef, ProcessOutput, ProcessRequest, Provider, ProviderError, ProviderId, RequestSetting,
    Segment, SetupOptions, Task, Tuning, UploadLog, Usage,
};
use reqwest::Client;
use reqwest::multipart::Form;
use serde_json::{Value, json};

use crate::analysis;
use crate::http::{STREAMED_LIMIT, data_url, file_part, ids, receive_streamed, send_json};
use crate::turns::{check_transcript, secs_to_ms, speaker_label};

const BASE_URL: &str = "https://api.openai.com/v1";
/// For a model the catalogue lacks; one in the catalogue gets its own output limit (128,000 on
/// the current models).
const MAX_OUTPUT_TOKENS: u32 = 32_000;

pub struct OpenAi {
    client: Client,
    base_url: String,
}

impl OpenAi {
    pub fn new(client: Client) -> Self {
        Self::with_base_url(client, BASE_URL)
    }

    pub fn with_base_url(client: Client, base_url: &str) -> Self {
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    fn extraction_body(request: &ProcessRequest<'_>, batched: bool) -> Value {
        let input = &request.input;
        let media = if input.mime == "text/plain" {
            json!({ "type": "input_text", "text": analysis::tagged_document(input) })
        } else if input.mime == "application/pdf" {
            json!({
                "type": "input_file",
                "filename": input.file_name,
                "file_data": data_url(&input.mime, &input.bytes),
            })
        } else {
            json!({
                "type": "input_image",
                "image_url": data_url(&input.mime, &input.bytes),
                "detail": picture::detail(request.tuning, input),
            })
        };
        let schema = request.analysis.map(analysis::schema);
        let cache_options = if batched {
            json!({ "mode": "explicit", "ttl": "12h" })
        } else {
            json!({ "mode": "explicit" })
        };
        // The instructions go in a developer message, as top-level `instructions` cannot hold
        // a cache breakpoint; explicit mode caches up to the breakpoint only, so each page is
        // not written to the cache at 1.25× the input price, as implicit mode does. Batches use
        // a 12-hour TTL (2.5× write) because items run asynchronously over up to 24 hours.
        let mut body = json!({
            "model": request.model,
            "prompt_cache_key": analysis::prompt_cache_key(request.model, request.prompt, schema.as_ref()),
            "prompt_cache_options": cache_options,
            "input": [
                {
                    "role": "developer",
                    "content": [{
                        "type": "input_text",
                        "text": request.prompt,
                        "prompt_cache_breakpoint": { "mode": "explicit" },
                    }],
                },
                {
                    "role": "user",
                    "content": [media, { "type": "input_text", "text": request.user_prompt }],
                },
            ],
            "max_output_tokens": request.tuning.max_output_tokens.unwrap_or(MAX_OUTPUT_TOKENS),
            "store": false,
        });
        if !batched {
            body["stream"] = json!(true);
        }
        // A model the catalogue lacks runs at its own default effort.
        if let Some(effort) = &request.tuning.reasoning {
            body["reasoning"] = json!({ "effort": effort });
        }
        if let Some(schema) = schema {
            body["text"] = json!({
                "format": {
                    "type": "json_schema",
                    "name": "analysis",
                    "schema": schema,
                    "strict": true,
                }
            });
        }
        body
    }

    /// What a response reports consuming.
    fn usage(response: &Value) -> Usage {
        let count = |key: &str| {
            response
                .pointer(&format!("/usage/{key}"))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        Usage {
            input_tokens: count("input_tokens"),
            output_tokens: count("output_tokens"),
            cached_input_tokens: count("input_tokens_details/cached_tokens"),
            cache_write_tokens: count("input_tokens_details/cache_write_tokens"),
            ..Usage::default()
        }
    }

    fn parse_extraction(response: &Value) -> Result<ProcessOutput, ProviderError> {
        // A refusal carries what the response says was consumed, so the job's cost counts it.
        let blocked = |reason: String| ProviderError::Blocked {
            reason,
            usage: Self::usage(response).reported(),
        };
        // At the output limit or for any other reason, an incomplete answer keeps what was
        // written, marked as cut off.
        let incomplete = (response.get("status").and_then(Value::as_str) == Some("incomplete"))
            .then(|| {
                response
                    .pointer("/incomplete_details/reason")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
            });
        if incomplete == Some("content_filter") {
            return Err(blocked("OpenAI's content filter stopped this page".into()));
        }
        let mut text = String::new();
        let mut refusal = None;
        for item in response
            .get("output")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            // A model may write what it is doing (`phase: commentary`) before its answer
            // (`final_answer`): only the answer is the page's text or the analysis's JSON.
            if item.get("type").and_then(Value::as_str) != Some("message")
                || item.get("phase").and_then(Value::as_str) == Some("commentary")
            {
                continue;
            }
            for part in item
                .get("content")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                match part.get("type").and_then(Value::as_str) {
                    Some("output_text") => {
                        text.push_str(part.get("text").and_then(Value::as_str).unwrap_or(""));
                    }
                    Some("refusal") => {
                        refusal = part
                            .get("refusal")
                            .and_then(Value::as_str)
                            .map(str::to_string);
                    }
                    _ => {}
                }
            }
        }
        // A refusal is the model declining, whatever text came with it: under a schema that text
        // is no answer (an analysis's lists left empty), so it is never kept as one.
        if let Some(r) = refusal {
            return Err(blocked(r));
        }
        if text.is_empty() {
            return Err(match incomplete {
                Some(reason) => blocked(format!(
                    "OpenAI stopped before writing any text ({reason}); try again, or choose \
                     another model"
                )),
                None => ProviderError::Unusable {
                    reason: "OpenAI returned no text".into(),
                    usage: Self::usage(response),
                },
            });
        }
        Ok(ProcessOutput {
            decisions: Vec::new(),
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
            truncated: incomplete.is_some(),
            // The content filter was refused above; what is left is the limit or anything else
            // (`interrupted`…).
            cut_reason: match incomplete {
                Some("max_output_tokens") | None => CutReason::Limit,
                Some(_) => CutReason::Other,
            },
            timing: None,
            warnings: Vec::new(),
        })
    }

    /// A response as the task reads it: an analysis's answer is checked against its fields.
    fn read(context: BatchContext<'_>, response: &Value) -> Result<ProcessOutput, ProviderError> {
        analysis::read(context, Self::parse_extraction(response)?)
    }

    async fn transcribe(
        &self,
        key: &ApiKey,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let input = request.input;
        let file = file_part(input)?;
        // A model the catalogue says labels speakers answers with them in a format of its own.
        let diarize = request.tuning.speakers;
        let mut form = Form::new()
            .part("file", file)
            .text("model", request.model.to_string())
            .text(
                "response_format",
                if diarize { "diarized_json" } else { "json" },
            );
        if diarize {
            // Required for recordings over 30 seconds with speaker labels.
            form = form.text("chunking_strategy", "auto");
        }
        if let LanguageChoice::Explicit(codes) = request.languages {
            // Only the codes the catalogue says the model's API takes: it refuses the whole
            // request for one it does not, and detects the others.
            let codes: Vec<&str> = codes
                .iter()
                .map(|c| c.as_str())
                .filter(|c| request.tuning.takes_language(c))
                .collect();
            if diarize {
                // One language only; for mixed recordings detection works better.
                if let [only] = codes.as_slice() {
                    form = form.text("language", (*only).to_string());
                }
            } else {
                // `gpt-transcribe` takes several hints, which helps with code-switching; it
                // replaces `language`, and the two must not be sent together.
                for code in codes {
                    form = form.text("languages[]", code.to_string());
                }
            }
        }
        // The names and words to spell, which the engine keeps only for a model the catalogue
        // says takes them: literal terms to listen for.
        for term in keywords(request.options) {
            form = form.text("keywords[]", term);
        }
        let response = send_json(
            self.client
                .post(format!("{}/audio/transcriptions", self.base_url))
                .bearer_auth(key.expose())
                .multipart(form),
        )
        .await?;
        let raw_segments: Vec<Segment> = response
            .get("segments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|s| Segment {
                start_ms: secs_to_ms(s.get("start")),
                end_ms: secs_to_ms(s.get("end")),
                speaker: s.get("speaker").and_then(Value::as_str).map(speaker_label),
                text: s
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string(),
                cue: None,
            })
            .collect();
        let segments = join_turns(raw_segments.clone());
        let mut output = ProcessOutput {
            decisions: Vec::new(),
            text: response
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            segments,
            // `gpt-transcribe` reports the languages it heard, each as `{ "code": "fr" }`, and
            // none when it could not tell.
            detected_language: response
                .pointer("/languages/0/code")
                .and_then(Value::as_str)
                .filter(|code| !code.is_empty())
                .map(kalamu_core::LanguageCode::new),
            usage: transcription_usage(&response, &input.piece),
            model_version: Some(request.model.to_string()),
            fields: Vec::new(),
            regions: Vec::new(),
            truncated: false,
            cut_reason: kalamu_core::CutReason::Limit,
            timing: None,
            warnings: Vec::new(),
        };
        check_transcript(
            &mut output,
            &raw_segments,
            &input.piece,
            request.options.diarize,
        )?;
        Ok(output)
    }
}

/// What a transcription reports consuming: tokens (`type: "tokens"`) or the recording's length
/// (`type: "duration"`). The length is the part's own when the response gives none, so a model
/// priced by the minute is costed whichever form OpenAI reports.
fn transcription_usage(response: &Value, piece: &PieceRef) -> Usage {
    let usage = response.get("usage");
    let count = |key: &str| {
        usage
            .and_then(|u| u.get(key))
            .and_then(Value::as_u64)
            .unwrap_or(0)
    };
    let reported = usage
        .and_then(|u| u.get("seconds"))
        .and_then(Value::as_f64)
        .filter(|s| *s > 0.0);
    let heard = match piece {
        PieceRef::Segment {
            start_ms, end_ms, ..
        } => end_ms.saturating_sub(*start_ms) as f64 / 1000.0,
        _ => 0.0,
    };
    Usage {
        input_tokens: count("input_tokens"),
        output_tokens: count("output_tokens"),
        audio_seconds: reported.unwrap_or(heard),
        ..Usage::default()
    }
}

/// The names and words to spell as `gpt-transcribe` takes them: each on one line, without the
/// `<` and `>` for which its API refuses the whole request.
fn keywords(options: &SetupOptions) -> Vec<String> {
    options
        .vocabulary_terms()
        .into_iter()
        .map(|t| t.replace(['<', '>', '\r', '\n'], " ").trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

#[async_trait]
impl Provider for OpenAi {
    fn id(&self) -> ProviderId {
        ProviderId::new("openai")
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::TextExtraction => &["application/pdf", "image/png", "image/jpeg", "image/webp"],
            // The formats the speech-to-text guide lists (October 2026): not FLAC or Ogg.
            Task::AudioTranscription => &["audio/mpeg", "audio/wav", "audio/mp4", "audio/webm"],
            // OpenAI has no decision model.
            Task::QuickDecision => &[],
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
        match task {
            Task::TextExtraction
            | Task::Analysis
            | Task::Contents
            | Task::TextCorrection
            | Task::Translation => {
                let mut settings =
                    vec![RequestSetting::new("prompt_cache_options.mode", "explicit")];
                if let Some(effort) = &tuning.reasoning {
                    settings.push(RequestSetting::new("reasoning.effort", effort.as_str()));
                }
                settings.push(RequestSetting::new(
                    "max_output_tokens",
                    tuning.max_output_tokens.unwrap_or(MAX_OUTPUT_TOKENS),
                ));
                settings.push(RequestSetting::new("store", false));
                settings
            }
            Task::AudioTranscription | Task::QuickDecision => Vec::new(),
        }
    }

    /// The settings of [`Self::request_settings`], the 12-hour cache TTL on batches, and the
    /// detail a picture was sent at, which depends on the picture's size.
    fn sent_settings(&self, request: &ProcessRequest<'_>, batched: bool) -> Vec<RequestSetting> {
        let mut settings = self.request_settings(request.task, request.model, request.tuning);
        if batched && request.task != Task::AudioTranscription {
            settings.push(RequestSetting::new("prompt_cache_options.ttl", "12h"));
        }
        let input = request.input;
        if request.task != Task::AudioTranscription && input.mime.starts_with("image/") {
            settings.push(RequestSetting::new(
                "input.*.content.*.detail",
                picture::detail(request.tuning, input),
            ));
        }
        settings
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        match request.task {
            Task::TextExtraction
            | Task::Analysis
            | Task::Contents
            | Task::TextCorrection
            | Task::Translation => {
                let response = receive_streamed::<stream::Events>(
                    self.client
                        .post(format!("{}/responses", self.base_url))
                        .bearer_auth(key.expose())
                        .header(reqwest::header::ACCEPT, "text/event-stream")
                        .timeout(STREAMED_LIMIT)
                        .json(&Self::extraction_body(&request, false)),
                    "OpenAI",
                )
                .await?;
                let context = BatchContext {
                    task: request.task,
                    model: request.model,
                    analysis: request.analysis,
                    speakers: false,
                };
                Self::read(context, &response)
            }
            Task::AudioTranscription => self.transcribe(key, &request).await,
            Task::QuickDecision => Err(ProviderError::Unsupported(
                "OpenAI has no decision model for quick decisions".into(),
            )),
        }
    }

    async fn list_models(&self, key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        let response = send_json(
            self.client
                .get(format!("{}/models", self.base_url))
                .bearer_auth(key.expose()),
        )
        .await?;
        Ok(ids(&response))
    }

    fn batching(&self) -> Option<&dyn Batching> {
        Some(self)
    }
}

#[async_trait]
impl Batching for OpenAi {
    fn batches(&self, task: Task, _model: &str) -> bool {
        !matches!(task, Task::AudioTranscription | Task::QuickDecision)
    }

    /// 200 MB of JSON Lines a batch, with pages as base64 data URLs (a third larger).
    fn batch_limits(&self) -> BatchLimits {
        BatchLimits {
            max_items: 50_000,
            max_bytes: 140 * 1024 * 1024,
        }
    }

    async fn submit_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        self.submit(key, requests).await
    }

    async fn upload_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
        log: &dyn UploadLog,
    ) -> Result<Option<String>, ProviderError> {
        let file = self.upload_requests(key, requests).await?;
        log.uploaded(&file)?;
        Ok(Some(file))
    }

    async fn submit_uploaded_batch(
        &self,
        key: &ApiKey,
        file: &str,
        _requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        self.create(key, file).await
    }

    async fn poll_batch(
        &self,
        key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
        _ids: &[String],
    ) -> Result<BatchProgress, ProviderError> {
        self.poll(key, batch_id, context).await
    }

    async fn cancel_batch(&self, key: &ApiKey, batch_id: &str) -> Result<(), ProviderError> {
        send_json(
            self.client
                .post(format!("{}/batches/{batch_id}/cancel", self.base_url))
                .bearer_auth(key.expose()),
        )
        .await
        .map(|_| ())
    }

    async fn batch_files(
        &self,
        key: &ApiKey,
        batch_id: &str,
    ) -> Result<Option<Vec<String>>, ProviderError> {
        self.files_of(key, batch_id).await
    }

    async fn delete_batch_file(&self, key: &ApiKey, file_id: &str) -> Result<(), ProviderError> {
        crate::batch::delete_file(&self.client, &self.base_url, key, file_id).await
    }
}
