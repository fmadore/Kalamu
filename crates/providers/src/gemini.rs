//! Google Gemini through the `generateContent` REST endpoint, with the settings tested in
//! zmo- and iwac-ai-pipelines: high media resolution, a low thinking level, safety filters off
//! (historical documents trip them), and no temperature (lower values make Gemini 3 loop).
//! Summaries come back as JSON under a response schema.
//!
//! Google now recommends medium resolution for PDFs; high is kept because Kalamu's
//! material is dense historical print and handwriting, where iwac-ai-pipelines measured the
//! difference. Resolution is set for the whole request, the stable form, since each request
//! carries one piece.
//!
//! A YouTube video is sent as its link (`fileData.fileUri`), which Google fetches itself, at
//! low media resolution, for a transcription or an analysis (a visual description, a summary,
//! #476) alike: the words are in the sound track, and a video read for its picture is kept at
//! the same resolution and price, a frame a second (decision of 15 December 2026; whether small
//! text on screen is read well enough at low resolution is for a live run to show). On Gemini 3 and 4, low (as medium,
//! and as the default) reads 70 tokens a frame, one frame a second, against 280 at high, beside
//! the 25 tokens a second of its sound at every resolution: about 95 tokens a second of video
//! instead of 305. YouTube links are in preview.
//!
//! Every `generateContent` request, one by one or in a batch, carries `store: false`: Google
//! logs these calls in the account's project, for up to 55 days, by default for projects made
//! from 26 October 2026, and the request's own `store` takes precedence over the project's
//! setting. Embedding requests take no such field, and Google does not log them.
//!
//! Prompt caching: the system instruction comes first, and the response reports any part of
//! the prompt read from Google's cache. On models whose automatic caching bills cache writes
//! above the base input rate (Gemini 4 from 12 January 2027, at 1.25×, marked
//! `disable_cache_writes` in the catalogue), each request sets `cacheControl.mode` to `OFF` so
//! unique pages, documents and recordings stay at the 1.0× base rate. Economy mode sends pages
//! and documents through batch mode ([`batch`]), inline or, for a batch above Google's 20 MB,
//! as a JSON Lines file uploaded first; recordings and YouTube links, which a batch is not
//! documented to take, always go one by one.
//!
//! Google's speech-to-text models (`gemini-transcribe-1` and `gemini-3.5-transcribe`, which the
//! catalogue lists as taking no prompt) take a request of their own: the recording and
//! `audioTranscriptionConfig` only, no prompt, system instruction or thinking.
//! Speakers and word timings come back beside the text, one part per utterance.
//!
//! Texts are embedded for the search by meaning through `batchEmbedContents` ([`embed`]).
//!
//! A quick decision goes to the Decisions API instead, a request of its own ([`decide`]).

mod batch;
mod decide;
mod embed;
mod stream;
mod transcribe;

use std::time::Duration;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, BatchContext, BatchLimits, BatchProgress, CutReason, ProcessOutput, ProcessRequest,
    Provider, ProviderError, ProviderId, RequestSetting, Task, Tuning, UploadLog, Usage,
    YOUTUBE_LINK,
};
use reqwest::Client;
use serde_json::{Value, json};

use crate::analysis;
use crate::http::{STREAMED_LIMIT, base64, receive_streamed, send_json, upload_timeout};

const BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";

/// The most one piece sent inline may weigh. Google takes a request of up to 100 MB, files,
/// prompt and instructions together, and a PDF of up to 50 MB whether inline or uploaded
/// (its Files and document pages, December 2026); read as decimal megabytes, the smaller. A
/// file goes as base64, a third larger, so 72 MB leaves room for the prompt under 100 MB.
const INLINE_LIMIT: usize = 72_000_000;
const PDF_LIMIT: usize = 50_000_000;

/// For a model the catalogue lacks: Gemini's documented output limit, and the lowest thinking
/// level every current model accepts. A model in the catalogue gets its own.
const MAX_OUTPUT_TOKENS: u32 = 65_536;
const THINKING_LEVEL: &str = "low";
const MEDIA_RESOLUTION: &str = "MEDIA_RESOLUTION_HIGH";
const VIDEO_RESOLUTION: &str = "MEDIA_RESOLUTION_LOW";

/// Every filter Google lets a `generateContent` request adjust on its Gemini models, turned
/// off: historical documents about violence, religion or politics trip them otherwise. `OFF`
/// turns a filter off, where `BLOCK_NONE` lets everything through while it still rates.
/// `HARM_CATEGORY_CIVIC_INTEGRITY` is not sent: the API marks it deprecated (for
/// `enableEnhancedCivicAnswers`, which concerns answers about elections, not filtering), and the
/// safety page no longer names it. What Google always blocks (child safety, its terms) no
/// setting reaches; [`refusal`] says so.
const SAFETY_CATEGORIES: &[&str] = &[
    "HARM_CATEGORY_HARASSMENT",
    "HARM_CATEGORY_HATE_SPEECH",
    "HARM_CATEGORY_SEXUALLY_EXPLICIT",
    "HARM_CATEGORY_DANGEROUS_CONTENT",
    "HARM_CATEGORY_JAILBREAK",
];
const SAFETY_THRESHOLD: &str = "OFF";

pub struct Gemini {
    client: Client,
    base_url: String,
    /// Where files are uploaded (`…/upload/v1beta`) and Google's own files read
    /// (`…/download/v1beta`): beside the API's address, under a service of their own.
    upload_url: String,
    download_url: String,
}

impl Gemini {
    pub fn new(client: Client) -> Self {
        Self::with_base_url(client, BASE_URL)
    }

    pub fn with_base_url(client: Client, base_url: &str) -> Self {
        let base_url = base_url.trim_end_matches('/');
        Self {
            client,
            base_url: base_url.to_string(),
            upload_url: service_url(base_url, "upload"),
            download_url: service_url(base_url, "download"),
        }
    }

    fn body(request: &ProcessRequest<'_>) -> Value {
        let input = request.input;
        let youtube = input.mime == YOUTUBE_LINK;
        let media = if input.mime == "text/plain" {
            json!({ "text": analysis::tagged_document(input) })
        } else if youtube {
            json!({ "fileData": { "fileUri": String::from_utf8_lossy(&input.bytes) } })
        } else {
            json!({
                "inlineData": {
                    "mimeType": input.mime,
                    "data": base64(&input.bytes),
                }
            })
        };
        let (level, max) = tuned(request.tuning);
        let mut generation = json!({
            "maxOutputTokens": max,
            "responseMimeType": "text/plain",
            "thinkingConfig": { "thinkingLevel": level },
        });
        if let Some(resolution) = media_resolution(&input.mime) {
            generation["mediaResolution"] = json!(resolution);
        }
        if let Some(fields) = request.analysis {
            generation["responseMimeType"] = json!("application/json");
            generation["responseJsonSchema"] = analysis::schema(fields);
        }
        let mut body = json!({
            "systemInstruction": { "parts": [{ "text": request.prompt }] },
            "contents": [{
                "role": "user",
                "parts": [media, { "text": request.user_prompt }],
            }],
            "generationConfig": generation,
            "safetySettings": SAFETY_CATEGORIES
                .iter()
                .map(|c| json!({ "category": c, "threshold": SAFETY_THRESHOLD }))
                .collect::<Vec<_>>(),
            "store": false,
        });
        if request.tuning.disable_cache_writes {
            body["cacheControl"] = json!({ "mode": "OFF" });
        }
        body
    }

    /// What a response reports consuming.
    fn usage(response: &Value) -> Usage {
        let usage = response.get("usageMetadata");
        let count = |key: &str| {
            usage
                .and_then(|u| u.get(key))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        Usage {
            input_tokens: count("promptTokenCount"),
            // Thinking tokens are billed as output.
            output_tokens: count("candidatesTokenCount") + count("thoughtsTokenCount"),
            // Part of `promptTokenCount`.
            cached_input_tokens: count("cachedContentTokenCount"),
            ..Usage::default()
        }
    }

    fn parse(response: &Value) -> Result<ProcessOutput, ProviderError> {
        // The request itself refused, before the model wrote: nothing to bill.
        if let Some(reason) = response
            .pointer("/promptFeedback/blockReason")
            .and_then(Value::as_str)
        {
            return Err(ProviderError::blocked(refusal(reason)));
        }
        // Stopped after the model wrote: the refusal carries what the response counted, so
        // the job's cost counts it.
        let blocked = |reason: String| ProviderError::Blocked {
            reason,
            usage: Self::usage(response).reported(),
        };
        let candidate = response
            .pointer("/candidates/0")
            .ok_or_else(|| ProviderError::Other("no candidate in the response".into()))?;
        let finish = candidate
            .get("finishReason")
            .and_then(Value::as_str)
            .unwrap_or("STOP");
        // Thought summaries are not part of the transcription.
        let text: String = candidate
            .pointer("/content/parts")
            .and_then(Value::as_array)
            .map(|parts| {
                parts
                    .iter()
                    .filter(|p| !p.get("thought").and_then(Value::as_bool).unwrap_or(false))
                    .filter_map(|p| p.get("text").and_then(Value::as_str))
                    .collect()
            })
            .unwrap_or_default();
        let has_content = !text.is_empty() || transcribe::has_transcript(candidate);
        match finish {
            "STOP" | "FINISH_REASON_UNSPECIFIED" => {}
            // Keep what was read, marked as cut off (`truncated`).
            "MAX_TOKENS" if has_content => {}
            "RECITATION" => {
                return Err(blocked(
                    "Gemini's copyright filter stopped this page (RECITATION)".into(),
                ));
            }
            other if !has_content => return Err(blocked(refusal(other))),
            // Stopped early for another reason (a filter, a language it will not write): what
            // was written is kept, marked as cut off like an answer at the output limit.
            _ => {}
        }
        Ok(ProcessOutput {
            decisions: Vec::new(),
            text,
            segments: Vec::new(),
            detected_language: None,
            usage: Self::usage(response),
            model_version: response
                .get("modelVersion")
                .and_then(Value::as_str)
                .map(str::to_string),
            fields: Vec::new(),
            regions: Vec::new(),
            truncated: !matches!(finish, "STOP" | "FINISH_REASON_UNSPECIFIED"),
            cut_reason: cut_reason(finish),
            timing: None,
            warnings: Vec::new(),
        })
    }

    /// A response as the task reads it: an analysis's answer is checked against its fields.
    fn read(context: BatchContext<'_>, response: &Value) -> Result<ProcessOutput, ProviderError> {
        analysis::read(context, Self::parse(response)?)
    }
}

#[async_trait]
impl Provider for Gemini {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::TextExtraction => &[
                "application/pdf",
                "image/png",
                "image/jpeg",
                "image/webp",
                "image/heic",
                "image/heif",
            ],
            Task::AudioTranscription => &[
                "audio/mpeg",
                "audio/wav",
                "audio/mp4",
                "audio/flac",
                "audio/ogg",
                "audio/aac",
                "audio/webm",
                YOUTUBE_LINK,
            ],
            // A YouTube video is analysed as it is transcribed, from its link: its description
            // or summary reads the picture as well as the sound (#476).
            Task::Analysis => &[
                "text/plain",
                "application/pdf",
                "image/png",
                "image/jpeg",
                "image/webp",
                "image/heic",
                "image/heif",
                YOUTUBE_LINK,
            ],
            Task::Contents | Task::TextCorrection | Task::Translation => &[
                "text/plain",
                "application/pdf",
                "image/png",
                "image/jpeg",
                "image/webp",
                "image/heic",
                "image/heif",
            ],
            Task::QuickDecision => decide::INPUTS,
        }
    }

    fn request_settings(&self, task: Task, _model: &str, tuning: &Tuning) -> Vec<RequestSetting> {
        // A quick decision sends the resolution of its pictures and pages, as for a page.
        if task == Task::QuickDecision {
            return decide::settings("application/pdf", tuning);
        }
        // Its speakers and word timings are the set-up's own options, which the record states
        // apart; it sends nothing else a pipeline could set.
        if transcribe::transcriber(tuning) {
            return Vec::new();
        }
        // As for a page, which every task but a transcription, a correction or a translation
        // reads.
        let page = match task {
            Task::AudioTranscription | Task::TextCorrection | Task::Translation => "text/plain",
            _ => "application/pdf",
        };
        settings(page, tuning)
    }

    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        if request.task == Task::QuickDecision {
            return decide::settings(&request.input.mime, request.tuning);
        }
        if transcribe::transcriber(request.tuning) {
            return transcribe::settings(request.options);
        }
        settings(&request.input.mime, request.tuning)
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        if request.task == Task::QuickDecision {
            return self.decide(key, &request).await;
        }
        if transcribe::transcriber(request.tuning) {
            if request.task != Task::AudioTranscription || request.input.mime == YOUTUBE_LINK {
                return Err(ProviderError::InvalidRequest(format!(
                    "{} transcribes recordings only",
                    request.model
                )));
            }
            let uploaded = if needs_transcribe_files_api(&request) {
                Some(
                    self.upload_media(
                        key,
                        &request.input.mime,
                        &request.input.file_name,
                        request.input.bytes.clone(),
                    )
                    .await?,
                )
            } else {
                None
            };
            let url = format!("{}/models/{}:generateContent", self.base_url, request.model);
            let body = match &uploaded {
                Some((_, uri)) => transcribe::body_for_file(&request, uri),
                None => transcribe::body(&request),
            };
            let payload =
                serde_json::to_vec(&body).map_err(|e| ProviderError::Other(e.to_string()))?;
            let timeout = upload_timeout(payload.len()).max(Duration::from_secs(900));
            let result = send_json(
                self.client
                    .post(url)
                    .header("x-goog-api-key", key.expose())
                    .header(reqwest::header::CONTENT_TYPE, "application/json")
                    .timeout(timeout)
                    .body(payload),
            )
            .await;
            if let Some((name, _)) = uploaded
                && let Err(err) = self.delete_file(key, &name).await
            {
                tracing::warn!(file = %name, error = %err, "could not delete temporary Gemini audio file");
            }
            let response = result?;
            return transcribe::parse(&response, &request.input.piece, request.options.diarize);
        }
        let limit = inline_limit(&request.input.mime);
        if request.input.bytes.len() > limit {
            let what = if request.input.mime == "application/pdf" {
                "a PDF"
            } else {
                "a file"
            };
            return Err(ProviderError::InvalidRequest(format!(
                "this piece is {} MB; Gemini accepts {what} of up to {} MB in one request",
                request.input.bytes.len().div_ceil(1_000_000),
                limit / 1_000_000,
            )));
        }
        let url = format!(
            "{}/models/{}:streamGenerateContent?alt=sse",
            self.base_url, request.model
        );
        let response = receive_streamed::<stream::Events>(
            self.client
                .post(url)
                .header("x-goog-api-key", key.expose())
                .header(reqwest::header::ACCEPT, "text/event-stream")
                .timeout(STREAMED_LIMIT)
                .json(&Self::body(&request)),
            "Gemini",
        )
        .await;
        let youtube = request.input.mime == YOUTUBE_LINK;
        let response = response.map_err(|e| if youtube { youtube_error(e) } else { e })?;
        let output = Self::parse(&response)?;
        if youtube && truncated(&response) {
            let (answer, read) = if request.task == Task::AudioTranscription {
                ("the transcript", "transcribe")
            } else {
                ("the answer", "read")
            };
            return Err(ProviderError::InvalidRequest(format!(
                "{answer} filled the longest answer Gemini can write before the video ended: this video is too long to {read} in one go"
            )));
        }
        if request.task.request_task() == Task::Analysis {
            analysis::finish(output, analysis::fields(&request)?)
        } else {
            Ok(output)
        }
    }

    fn batches(&self, task: Task, _model: &str) -> bool {
        !matches!(task, Task::AudioTranscription | Task::QuickDecision)
    }

    /// A batch above the 20 MB sent inline goes as a file, of up to 2 GB, with pages as base64
    /// (a third larger); the engine holds batches far smaller.
    fn batch_limits(&self) -> BatchLimits {
        BatchLimits {
            max_items: 1_000,
            max_bytes: 1024 * 1024 * 1024,
        }
    }

    async fn upload_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
        log: &dyn UploadLog,
    ) -> Result<Option<String>, ProviderError> {
        let file = self.upload(key, requests).await?;
        if let Some(file) = &file {
            log.uploaded(file)?;
        }
        Ok(file)
    }

    async fn submit_batch(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        self.submit(key, requests).await
    }

    async fn submit_uploaded_batch(
        &self,
        key: &ApiKey,
        file: &str,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        self.submit_file(key, file, requests).await
    }

    async fn poll_batch(
        &self,
        key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
        ids: &[String],
    ) -> Result<BatchProgress, ProviderError> {
        self.poll(key, batch_id, context, ids).await
    }

    async fn cancel_batch(&self, key: &ApiKey, batch_id: &str) -> Result<(), ProviderError> {
        send_json(
            self.client
                .post(format!("{}/{batch_id}:cancel", self.base_url))
                .header("x-goog-api-key", key.expose()),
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
        self.delete_file(key, file_id).await
    }

    async fn list_models(&self, key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        let response = send_json(
            self.client
                .get(format!("{}/models?pageSize=1000", self.base_url))
                .header("x-goog-api-key", key.expose()),
        )
        .await?;
        Ok(response
            .get("models")
            .and_then(Value::as_array)
            .map(|models| {
                models
                    .iter()
                    .filter_map(|m| m.get("name").and_then(Value::as_str))
                    .map(|n| n.trim_start_matches("models/").to_string())
                    .collect()
            })
            .unwrap_or_default())
    }
}

/// A service beside the API's address: `…/v1beta` becomes `…/{service}/v1beta`, as Google
/// serves uploads and downloads; another address (a test server's) takes it as a path.
fn service_url(base_url: &str, service: &str) -> String {
    match base_url.strip_suffix("/v1beta") {
        Some(root) => format!("{root}/{service}/v1beta"),
        None => format!("{base_url}/{service}"),
    }
}

/// Why Gemini returned nothing, in words a researcher can act on. The safety filters Kalamu can
/// turn off are off already; these refusals come from checks no request setting reaches, so the
/// way on is another model.
fn refusal(reason: &str) -> String {
    let what = match reason {
        "OTHER" => "Gemini gave no reason (OTHER), and no setting changes this".to_string(),
        other => refused_for(other).unwrap_or_else(|| format!("Gemini returned no text ({other})")),
    };
    format!("{what}. Try another model, such as Claude or Mistral")
}

/// Why Google refused content, for the reasons it names: its terms, or its own safety check.
fn refused_for(reason: &str) -> Option<String> {
    match reason {
        "PROHIBITED_CONTENT" | "BLOCKLIST" | "SPII" => {
            Some(format!("Gemini's terms rule out this content ({reason})"))
        }
        "SAFETY" | "IMAGE_SAFETY" | "CONTENT_BLOCKED" => {
            Some(format!("Gemini's own safety check stopped it ({reason})"))
        }
        _ => None,
    }
}

/// Why Google's Decisions API refused a piece, in the words of [`refusal`]: the Decisions API
/// has no safety setting at all, so nothing in Kalamu changes it, and no other model answers a
/// quick decision yet.
fn decision_refusal(reason: &str) -> String {
    let what = refused_for(reason)
        .unwrap_or_else(|| format!("Gemini refused to decide on this content ({reason})"));
    format!("{what}. No setting changes this, so this part is left without answers")
}

/// The most a piece of this type may weigh, sent inline.
fn inline_limit(mime: &str) -> usize {
    if mime == "application/pdf" {
        PDF_LIMIT
    } else {
        INLINE_LIMIT
    }
}

/// The resolution an input is read at: high for pages and pictures (ULTRA_HIGH is refused for
/// PDFs), low for a YouTube video, whose words are in its sound; none for a recording or a text.
fn media_resolution(mime: &str) -> Option<&'static str> {
    if mime == "application/pdf" || mime.starts_with("image/") {
        Some(MEDIA_RESOLUTION)
    } else if mime == YOUTUBE_LINK {
        Some(VIDEO_RESOLUTION)
    } else {
        None
    }
}

/// The thinking level and output limit sent: the model's, or Gemini's own for one the catalogue
/// lacks.
fn tuned(tuning: &Tuning) -> (&str, u32) {
    (
        tuning.reasoning.as_deref().unwrap_or(THINKING_LEVEL),
        tuning.max_output_tokens.unwrap_or(MAX_OUTPUT_TOKENS),
    )
}

/// The settings a request for an input of this type carries, decided as `body` decides them.
fn settings(mime: &str, tuning: &Tuning) -> Vec<RequestSetting> {
    let (level, max) = tuned(tuning);
    let mut settings = vec![
        RequestSetting::new("generationConfig.thinkingConfig.thinkingLevel", level),
        RequestSetting::new("generationConfig.maxOutputTokens", max),
        RequestSetting::new("safetySettings.*.threshold", SAFETY_THRESHOLD),
        RequestSetting::new("store", false),
    ];
    if let Some(resolution) = media_resolution(mime) {
        settings.push(RequestSetting::new(
            "generationConfig.mediaResolution",
            resolution,
        ));
    }
    if tuning.disable_cache_writes {
        settings.push(RequestSetting::new("cacheControl.mode", "OFF"));
    }
    settings
}

/// The answer stopped at the output limit. A page keeps what was read, but a video's transcript
/// would end part-way with nothing to show where. `CONTINUATION` is Gemini 4's stop at the most
/// one request writes (64K tokens, 32K for Carbon and Argon without streaming) when more was
/// asked for: the catalogue asks for no more, but a model whose entry did would stop so.
fn truncated(response: &Value) -> bool {
    matches!(
        response
            .pointer("/candidates/0/finishReason")
            .and_then(Value::as_str),
        Some("MAX_TOKENS" | "CONTINUATION")
    )
}

/// Audio pieces longer than 15 minutes or larger than 15 MB go through Google's Files API
/// instead of inline base64 (#466): Google warns synchronous inline audio over 15 minutes can
/// time out, and the uploaded file is deleted immediately after `generateContent` returns.
const TRANSCRIBE_FILES_API_MS: u64 = 15 * 60_000;
const TRANSCRIBE_FILES_API_BYTES: usize = 15_000_000;

fn needs_transcribe_files_api(request: &ProcessRequest<'_>) -> bool {
    let long_piece = match request.input.piece {
        kalamu_core::PieceRef::Segment {
            start_ms, end_ms, ..
        } => end_ms.saturating_sub(start_ms) > TRANSCRIBE_FILES_API_MS,
        _ => false,
    };
    long_piece || request.input.bytes.len() > TRANSCRIBE_FILES_API_BYTES
}

/// Why an answer that stopped before its end did: the output limit (`MAX_TOKENS`,
/// `CONTINUATION`), one of Gemini's filters, or another reason (`LANGUAGE`, `OTHER`…).
fn cut_reason(finish: &str) -> CutReason {
    match finish {
        "SAFETY"
        | "RECITATION"
        | "BLOCKLIST"
        | "PROHIBITED_CONTENT"
        | "SPII"
        | "IMAGE_SAFETY"
        | "IMAGE_PROHIBITED_CONTENT"
        | "IMAGE_RECITATION" => CutReason::Filter,
        "MAX_TOKENS" | "CONTINUATION" | "STOP" | "FINISH_REASON_UNSPECIFIED" => CutReason::Limit,
        _ => CutReason::Other,
    }
}

/// Gemini's refusals of a YouTube link, in words a researcher can act on. A private video comes
/// back as "permission denied", which must not read as a rejected key and stop the job.
fn youtube_error(err: ProviderError) -> ProviderError {
    let message = match &err {
        ProviderError::Auth(m) | ProviderError::InvalidRequest(m) | ProviderError::Other(m) => m,
        ProviderError::QuotaExhausted(m) => {
            let lower = m.to_lowercase();
            return if lower.contains("youtube") || lower.contains("video") {
                ProviderError::QuotaExhausted(
                    "the free tier's daily allowance of YouTube video (8 hours) is used up; try again tomorrow or use a key on a paid plan"
                        .into(),
                )
            } else {
                err
            };
        }
        _ => return err,
    };
    let lower = message.to_lowercase();
    if lower.contains("api key") || lower.contains("api_key") {
        return err;
    }
    if lower.contains("private") || lower.contains("unlisted") || lower.contains("permission") {
        ProviderError::InvalidRequest(
            "this video is private or unlisted; Gemini reads public videos only".into(),
        )
    } else if lower.contains("not found")
        || lower.contains("unavailable")
        || lower.contains("removed")
        || lower.contains("does not exist")
    {
        ProviderError::InvalidRequest(
            "this video is not available on YouTube; it may have been removed".into(),
        )
    } else if lower.contains("token") && (lower.contains("exceed") || lower.contains("maximum")) {
        ProviderError::InvalidRequest(
            "this video is too long for the model to read in one request".into(),
        )
    } else if let ProviderError::Auth(m) = err {
        // A 403 that does not mention the key concerns the video, not the account.
        ProviderError::InvalidRequest(m)
    } else {
        err
    }
}
