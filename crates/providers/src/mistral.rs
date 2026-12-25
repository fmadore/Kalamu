//! Mistral: the OCR endpoint (`/v1/ocr`) for dedicated OCR models (no prompt; returns Markdown
//! with layout blocks), Voxtral for transcription, as in iwac-ai-pipelines (`common/mistral_ocr.py`,
//! `02b_AI_transcribe_audio_voxtral.py`), and the chat models ([`chat`]) for analyses and for
//! prompted text extraction (where PDF pages are rendered to images so the vision encoder reads
//! handwriting and degraded scans directly instead of Document QnA's OCR), their answers streamed
//! ([`stream`]). Pages go inline as data URLs rather than through the file upload the Python code
//! uses, since each request carries a single page.
//!
//! Economy mode sends OCR and analysis requests as one batch job of an uploaded file
//! ([`batch`]), at half price; recordings too, each uploaded first and named by its id, at the
//! usual price, since Mistral states its batch discount for tokens and not for audio minutes.
//! Transcriptions are written in [`transcribe`].
//!
//! Texts are embedded for the search by meaning through the embeddings endpoint ([`embed`]).

mod batch;
mod chat;
mod embed;
mod stream;
mod transcribe;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, BatchContext, BatchLimits, BatchProgress, Batching, ProcessOutput, ProcessRequest,
    Provider, ProviderError, ProviderId, RequestSetting, Task, TextRegion, Tuning, UploadLog,
    Usage,
};
use reqwest::Client;
use serde_json::{Value, json};

use crate::analysis;
use crate::http::{STREAMED_LIMIT, data_url, ids, receive_streamed, send_json};

const BASE_URL: &str = "https://api.mistral.ai/v1";
/// Tables are asked for in HTML, which keeps merged cells. They then come apart from the page's
/// text ([`with_tables`]).
const OCR_TABLE_FORMAT: &str = "html";

pub struct Mistral {
    client: Client,
    base_url: String,
}

impl Mistral {
    pub fn new(client: Client) -> Self {
        Self::with_base_url(client, BASE_URL)
    }

    pub fn with_base_url(client: Client, base_url: &str) -> Self {
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    fn ocr_body(request: &ProcessRequest<'_>) -> Value {
        let url = data_url(&request.input.mime, &request.input.bytes);
        let document = if request.input.mime == "application/pdf" {
            json!({ "type": "document_url", "document_url": url })
        } else {
            json!({ "type": "image_url", "image_url": url })
        };
        json!({
            "model": request.model,
            "document": document,
            "include_image_base64": false,
            "table_format": OCR_TABLE_FORMAT,
            // Paragraph boxes, for searchable PDFs (OCR 4 and later).
            "include_blocks": true,
        })
    }

    /// Asks a chat model with `body` and reads its answer as it is written.
    async fn chat(&self, key: &ApiKey, mut body: Value) -> Result<ProcessOutput, ProviderError> {
        body["stream"] = json!(true);
        let response = receive_streamed::<stream::Events>(
            self.client
                .post(format!("{}/chat/completions", self.base_url))
                .bearer_auth(key.expose())
                .header(reqwest::header::ACCEPT, "text/event-stream")
                .timeout(STREAMED_LIMIT)
                .json(&body),
            "Mistral",
        )
        .await?;
        chat::parse(&response)
    }

    fn parse_ocr(response: &Value) -> Result<ProcessOutput, ProviderError> {
        let pages = response
            .get("pages")
            .and_then(Value::as_array)
            .ok_or_else(|| ProviderError::Other("no pages in the OCR response".into()))?;
        let text = pages
            .iter()
            .filter_map(with_tables)
            .map(|text| strip_image_links(&text))
            .collect::<Vec<_>>()
            .join("\n\n");
        let regions = pages.first().map(page_regions).unwrap_or_default();
        let processed = response
            .pointer("/usage_info/pages_processed")
            .and_then(Value::as_u64)
            .unwrap_or(pages.len() as u64);
        Ok(ProcessOutput {
            decisions: Vec::new(),
            text,
            segments: Vec::new(),
            detected_language: None,
            usage: Usage {
                pages: processed as u32,
                ..Usage::default()
            },
            model_version: response
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_string),
            fields: Vec::new(),
            regions,
            truncated: false,
            cut_reason: kalamu_core::CutReason::Limit,
            timing: None,
            warnings: Vec::new(),
        })
    }

    async fn transcribe(
        &self,
        key: &ApiKey,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let response = send_json(
            self.client
                .post(format!("{}/audio/transcriptions", self.base_url))
                .bearer_auth(key.expose())
                .multipart(transcribe::form(request)?),
        )
        .await?;
        transcribe::parse(&response, &request.input.piece, request.options.diarize)
    }
}

/// The page's Markdown with each of its tables where it stands. The answer gives them apart, in
/// `tables`, and `[tbl-0.html](tbl-0.html)` holds the place of each; one without a place there
/// comes last, so that none is lost.
fn with_tables(page: &Value) -> Option<String> {
    let mut text = page.get("markdown").and_then(Value::as_str)?.to_string();
    for (id, table) in tables(page) {
        let place = format!("[{id}]({id})");
        if text.contains(&place) {
            text = text.replace(&place, table);
        } else {
            text.push_str("\n\n");
            text.push_str(table);
        }
    }
    Some(text)
}

/// The tables a page's answer gives apart from its text, by id.
fn tables(page: &Value) -> impl Iterator<Item = (&str, &str)> {
    let given = page.get("tables").and_then(Value::as_array);
    given.into_iter().flatten().filter_map(|table| {
        let said = |key: &str| table.get(key).and_then(Value::as_str);
        Some((said("id")?, said("content")?.trim()))
    })
}

/// The page's text blocks with their boxes, as fractions of the page. Pictures and signatures
/// carry no text to search.
fn page_regions(page: &Value) -> Vec<TextRegion> {
    let size = |key: &str| {
        page.pointer(&format!("/dimensions/{key}"))
            .and_then(Value::as_f64)
            .filter(|v| *v > 0.0)
    };
    let (Some(width), Some(height)) = (size("width"), size("height")) else {
        return Vec::new();
    };
    page.get("blocks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|b| {
            !matches!(
                b.get("type").and_then(Value::as_str),
                Some("image" | "signature")
            )
        })
        .filter_map(|b| {
            let n = |key: &str| b.get(key).and_then(Value::as_f64);
            let (x0, y0, x1, y1) = (
                n("top_left_x")?,
                n("top_left_y")?,
                n("bottom_right_x")?,
                n("bottom_right_y")?,
            );
            // A table's block may name it only by its id.
            let id = b.get("table_id").and_then(Value::as_str);
            let table = id.and_then(|id| tables(page).find(|(of, _)| *of == id));
            let content = b.get("content").and_then(Value::as_str);
            let text = kalamu_core::plain_words(table.map(|(_, table)| table).or(content)?);
            (!text.is_empty() && x1 > x0 && y1 > y0).then(|| {
                TextRegion::block(
                    (x0 / width) as f32,
                    (y0 / height) as f32,
                    ((x1 - x0) / width) as f32,
                    ((y1 - y0) / height) as f32,
                    text,
                )
            })
        })
        .collect()
}

/// Mistral OCR leaves `![img-0.jpeg](img-0.jpeg)` where pictures were; they point nowhere. What
/// stands beside one on its line, a caption, is kept.
fn strip_image_links(markdown: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in markdown.lines() {
        let words = without_image_links(line);
        if words.trim().is_empty() {
            // A picture alone on its line leaves nothing, and the blank lines around it one.
            let pictures_alone = !line.trim().is_empty();
            if pictures_alone || out.last().is_some_and(|l| l.is_empty()) {
                continue;
            }
        }
        // Markdown's two-space line breaks mean nothing in a text file.
        out.push(words.trim_end().to_string());
    }
    out.join("\n").trim().to_string()
}

/// A line without its `![…](…)`, each with the spaces before what follows it.
fn without_image_links(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find("![") {
        let after = &rest[at + 2..];
        let link = after
            .split_once("](")
            .filter(|(name, _)| !name.contains([']', '[']))
            .and_then(|(_, target)| target.split_once(')'))
            .filter(|(target, _)| !target.contains(char::is_whitespace));
        match link {
            Some((_, following)) => {
                out.push_str(&rest[..at]);
                rest = following.trim_start();
            }
            None => {
                out.push_str(&rest[..at + 2]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[async_trait]
impl Provider for Mistral {
    fn id(&self) -> ProviderId {
        ProviderId::new("mistral")
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        match task {
            Task::TextExtraction => &["application/pdf", "image/png", "image/jpeg", "image/webp"],
            Task::AudioTranscription => &[
                "audio/mpeg",
                "audio/wav",
                "audio/mp4",
                "audio/flac",
                "audio/ogg",
                "audio/webm",
            ],
            // Mistral has no decision model.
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

    fn accepted_inputs_for(&self, task: Task, tuning: &Tuning) -> &'static [&'static str] {
        // Dedicated OCR (`no_prompt`) reads PDF pages directly at `/v1/ocr`; multimodal chat
        // models receive rendered page images for text extraction so their vision encoder sees
        // handwriting and degraded scans instead of Document QnA's OCR text.
        if task == Task::TextExtraction && !tuning.no_prompt {
            &["image/png", "image/jpeg", "image/webp"]
        } else {
            self.accepted_inputs(task)
        }
    }

    fn request_settings(&self, task: Task, _model: &str, tuning: &Tuning) -> Vec<RequestSetting> {
        match task {
            Task::TextExtraction if tuning.no_prompt => vec![
                RequestSetting::new("include_image_base64", false),
                RequestSetting::new("table_format", OCR_TABLE_FORMAT),
                RequestSetting::new("include_blocks", true),
            ],
            Task::TextExtraction
            | Task::Analysis
            | Task::Contents
            | Task::TextCorrection
            | Task::Translation => chat::request_settings(tuning),
            Task::AudioTranscription => {
                vec![RequestSetting::new("timestamp_granularities", "segment")]
            }
            Task::QuickDecision => Vec::new(),
        }
    }

    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        match request.task {
            Task::AudioTranscription => transcribe::settings(request),
            _ => self.request_settings(request.task, request.model, request.tuning),
        }
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        match request.task {
            Task::TextExtraction if request.tuning.no_prompt => {
                let response = send_json(
                    self.client
                        .post(format!("{}/ocr", self.base_url))
                        .bearer_auth(key.expose())
                        .json(&Self::ocr_body(&request)),
                )
                .await?;
                Self::parse_ocr(&response)
            }
            Task::TextExtraction => self.chat(key, chat::extraction_body(&request)).await,
            Task::AudioTranscription => self.transcribe(key, &request).await,
            Task::QuickDecision => Err(ProviderError::Unsupported(
                "Mistral has no decision model for quick decisions".into(),
            )),
            Task::Analysis | Task::Contents | Task::TextCorrection | Task::Translation => {
                let fields = analysis::fields(&request)?;
                let answer = self.chat(key, chat::body(&request, fields)).await?;
                analysis::finish(answer, fields)
            }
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
impl Batching for Mistral {
    fn batches(&self, task: Task, _model: &str) -> bool {
        task != Task::QuickDecision
    }

    /// A batch file holds up to 100,000 requests and 512 MB; a batch is kept far below, to a
    /// size that uploads in reasonable time and whose answers are read back at once.
    fn batch_limits(&self) -> BatchLimits {
        BatchLimits {
            max_items: 1_000,
            max_bytes: 50 * 1024 * 1024,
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
        self.upload_requests(key, requests, log).await.map(Some)
    }

    async fn submit_uploaded_batch(
        &self,
        key: &ApiKey,
        file: &str,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        self.create_from(key, file, requests).await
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
                .post(format!("{}/batch/jobs/{batch_id}/cancel", self.base_url))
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture's link points nowhere and goes; the caption beside it is the page's (#581).
    #[test]
    fn a_picture_s_link_goes_and_its_caption_stays() {
        let page = "# Le port\n\n![img-0.jpeg](img-0.jpeg)\n\n\
                    ![img-1.jpeg](img-1.jpeg) Fig. 3. Le quai (détail)\n\
                    Vue du ![img-2.jpeg](img-2.jpeg) wharf  \n\
                    | ![img-3.jpeg](img-3.jpeg) | Lomé |\n\n\
                    Prix ![!] : [voir la note](1)";
        assert_eq!(
            strip_image_links(page),
            "# Le port\n\nFig. 3. Le quai (détail)\nVue du wharf\n| | Lomé |\n\n\
             Prix ![!] : [voir la note](1)"
        );
        assert_eq!(strip_image_links("![img-0.jpeg](img-0.jpeg)"), "");
    }
}
