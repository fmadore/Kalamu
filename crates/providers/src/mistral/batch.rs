//! Mistral batch jobs: OCR, chat or transcription requests written to a JSON Lines file, uploaded
//! to `/v1/files` (`purpose=batch`), and run as one job of `/v1/batch/jobs` naming it
//! (`input_files`), with a 24-hour limit: at half price for OCR and chat, at the usual price for
//! transcriptions, for which Mistral states no discount (the catalogue's `batch_discount` of 0).
//! Results are read inline (`?inline=true`), or from the output file when the job has one. The
//! reference types each result only as a map, so the common shapes are read.
//!
//! A recording cannot travel inside the requests' file: a transcription's `file_url` is an
//! address of at most 2,083 characters, not a data URL. Each recording is uploaded first
//! (`purpose=audio`, as the transcription guide uploads one for `file_id`), and its request
//! names it by `file_id`, with the same fields a request sent at once carries.
//!
//! The requests are not sent inline (`requests`), though Mistral takes them so: an inline job's
//! body is refused past about 2.5 MB with an HTML page, "Bad Request (400)", before the batch
//! service reads it, which two photographed pages already pass (1.10.0-rc2's test pass: a
//! 1.8 MB and a 0.13 MB JPEG, 2.6 MB once in base64). An uploaded file has no such limit.
//!
//! A job keeps its uploaded files in the account's storage (Mistral retains uploaded files for
//! 30 days and batch results for 24 hours after completion): the input file, the output file and
//! the error file, and for a transcription the recordings its requests name. Once a job has
//! settled, [`Mistral::files_of`] names them from the job (the recordings from its input file,
//! read before anything is deleted) and each is deleted with `DELETE /v1/files/{file_id}`.
//! The engine sends a batch in two steps ([`Mistral::upload_requests`], then
//! [`Mistral::create_from`]), and each file is told to it as soon as Mistral gives its id, so
//! the batch's record holds it before anything else is uploaded: a file no job names, because
//! making the job failed, its deletion failed or the app closed in between, is deleted from the
//! record later, as the engine cleans up an ended batch
//! ([decision](../../../../docs/decisions/2026-12-04-reliability-before-release.md)).

use bytes::Bytes;
use kalamu_core::{
    ApiKey, BatchContext, BatchProgress, ProcessOutput, ProcessRequest, ProviderError, Task,
    UploadList, UploadLog,
};
use reqwest::multipart::Form;
use serde_json::{Value, json};

use super::{Mistral, chat, transcribe};
use crate::analysis;
use crate::batch::{self, Answer, Body};
use crate::http::{part, send_json, shared, upload_timeout};

/// The endpoint a transcription job names, as its status gives it back.
const TRANSCRIPTIONS: &str = "/v1/audio/transcriptions";
const CHAT_COMPLETIONS: &str = "/v1/chat/completions";
const OCR: &str = "/v1/ocr";

impl Mistral {
    /// A batch sent in one step: its files uploaded, then the job made from them. The engine
    /// sends batches in two ([`Mistral::upload_requests`], then [`Mistral::create_from`]), each
    /// file recorded as it is uploaded; this is for a caller that keeps no record.
    pub(super) async fn submit(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let uploaded = UploadList::default();
        let made = match self.upload_requests(key, requests, &uploaded).await {
            Ok(file) => self.create_from(key, &file, requests).await,
            Err(e) => Err(e),
        };
        if made.is_err() {
            // No job will name these files and nothing recorded them: they are deleted now, or
            // they would stay in the account's storage with the pages or recordings they hold.
            for file in uploaded.files() {
                if let Err(err) = batch::delete_file(&self.client, &self.base_url, key, &file).await
                {
                    tracing::warn!(
                        provider = "mistral",
                        file_id = %file,
                        error = %err,
                        "could not delete orphan batch file"
                    );
                }
            }
        }
        made
    }

    /// Uploads what the job needs (each recording of a transcription, then the requests' file)
    /// and returns the requests' file id; each file is told to `log` as soon as it exists, and
    /// before the next is uploaded.
    pub(super) async fn upload_requests(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
        log: &dyn UploadLog,
    ) -> Result<String, ProviderError> {
        let Some((_, first)) = requests.first() else {
            return Err(ProviderError::InvalidRequest("an empty batch".into()));
        };
        // A recording travels as its uploaded file's id: no room for it in the requests' file.
        let mut jsonl = if first.task == Task::AudioTranscription {
            Body::new("", &[])
        } else {
            Body::new("", requests)
        };
        for (id, request) in requests {
            let item = match first.task {
                Task::TextExtraction if request.tuning.no_prompt => Self::ocr_body(request),
                Task::TextExtraction => chat::extraction_body(request),
                Task::AudioTranscription => {
                    let input = request.input;
                    let file = self
                        .upload(
                            key,
                            "audio",
                            &input.file_name,
                            &input.mime,
                            shared(&input.bytes),
                        )
                        .await?;
                    log.uploaded(&file)?;
                    transcribe::body(request, &file)
                }
                _ => chat::body(request, analysis::fields(request)?),
            };
            jsonl.line(&[("custom_id", &Value::from(id.as_str())), ("body", &item)])?;
        }
        let jsonl = jsonl.finish("");
        let file_id = self
            .upload(
                key,
                "batch",
                "batch.jsonl",
                "application/jsonl",
                jsonl.into(),
            )
            .await?;
        log.uploaded(&file_id)?;
        Ok(file_id)
    }

    /// The job made from the requests' file [`Mistral::upload_requests`] uploaded for these
    /// requests, on the endpoint of their task.
    pub(super) async fn create_from(
        &self,
        key: &ApiKey,
        file_id: &str,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let Some((_, first)) = requests.first() else {
            return Err(ProviderError::InvalidRequest("an empty batch".into()));
        };
        let endpoint = match first.task {
            Task::TextExtraction if first.tuning.no_prompt => OCR,
            Task::AudioTranscription => TRANSCRIPTIONS,
            Task::TextExtraction
            | Task::Analysis
            | Task::Contents
            | Task::TextCorrection
            | Task::Translation => CHAT_COMPLETIONS,
            Task::QuickDecision => {
                return Err(ProviderError::Unsupported(
                    "quick decisions in a batch".into(),
                ));
            }
        };
        self.create(key, file_id, endpoint, first.model).await
    }

    /// Uploads one file to `/v1/files` for `purpose` (`batch` for the requests, `audio` for a
    /// recording) and returns its id.
    async fn upload(
        &self,
        key: &ApiKey,
        purpose: &str,
        name: &str,
        mime: &str,
        bytes: Bytes,
    ) -> Result<String, ProviderError> {
        let timeout = upload_timeout(bytes.len());
        let file = part(bytes, name, mime)?;
        let uploaded = send_json(
            self.client
                .post(format!("{}/files", self.base_url))
                .bearer_auth(key.expose())
                .timeout(timeout)
                .multipart(
                    Form::new()
                        .text("purpose", purpose.to_string())
                        .part("file", file),
                ),
        )
        .await?;
        uploaded
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::Other("Mistral gave the uploaded file no id".into()))
    }

    /// A job of the requests in the file uploaded, on one endpoint and model.
    async fn create(
        &self,
        key: &ApiKey,
        file_id: &str,
        endpoint: &str,
        model: &str,
    ) -> Result<String, ProviderError> {
        let created = send_json(
            self.client
                .post(format!("{}/batch/jobs", self.base_url))
                .bearer_auth(key.expose())
                .json(&json!({
                    "input_files": [file_id],
                    "endpoint": endpoint,
                    "model": model,
                    "timeout_hours": 24,
                })),
        )
        .await?;
        created
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::Other("Mistral gave the batch no id".into()))
    }

    /// The files a settled job left: its input files, output file and error file. `None` while
    /// it may still write some (queued, running, cancellation requested).
    pub(super) async fn files_of(
        &self,
        key: &ApiKey,
        batch_id: &str,
    ) -> Result<Option<Vec<String>>, ProviderError> {
        let url = format!("{}/batch/jobs/{batch_id}", self.base_url);
        let Some(status) = batch::status_if_known(&self.client, url, key).await? else {
            return Ok(Some(Vec::new()));
        };
        match status.get("status").and_then(Value::as_str).unwrap_or("") {
            "SUCCESS" | "FAILED" | "TIMEOUT_EXCEEDED" | "CANCELLED" => {
                let mut files =
                    batch::named_files(&status, &["input_files", "output_file", "error_file"]);
                // A transcription job's recordings are named only inside its requests' file.
                if status.get("endpoint").and_then(Value::as_str) == Some(TRANSCRIPTIONS) {
                    for file in self.recordings_of(key, &status).await? {
                        if !files.contains(&file) {
                            files.push(file);
                        }
                    }
                }
                Ok(Some(files))
            }
            _ => Ok(None),
        }
    }

    /// The recordings a transcription job's requests name (`body.file_id`), read from the
    /// requests' files the job names. A file the service cannot give now (unreachable, busy) is
    /// asked again at the next round; one it refuses or no longer has names none, so the job's
    /// own files are still deleted and only the recordings are left, to be removed by hand.
    async fn recordings_of(
        &self,
        key: &ApiKey,
        status: &Value,
    ) -> Result<Vec<String>, ProviderError> {
        let mut recordings: Vec<String> = Vec::new();
        for input in batch::named_files(status, &["input_files"]) {
            let lines = batch::file_lines(
                &self.client,
                &self.base_url,
                key,
                &json!({ "file": input }),
                "file",
            )
            .await;
            let lines = match lines {
                Ok(lines) => lines,
                Err(err) if err.is_retryable() || err.is_fatal_for_job() => return Err(err),
                Err(_) => Vec::new(),
            };
            for line in lines {
                if let Some(id) = line.pointer("/body/file_id").and_then(Value::as_str)
                    && !recordings.iter().any(|r| r == id)
                {
                    recordings.push(id.to_string());
                }
            }
        }
        Ok(recordings)
    }

    pub(super) async fn poll(
        &self,
        key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
    ) -> Result<BatchProgress, ProviderError> {
        let status = send_json(
            self.client
                .get(format!(
                    "{}/batch/jobs/{batch_id}?inline=true",
                    self.base_url
                ))
                .bearer_auth(key.expose()),
        )
        .await?;
        let state = status.get("status").and_then(Value::as_str).unwrap_or("");
        if matches!(state, "QUEUED" | "RUNNING" | "CANCELLATION_REQUESTED" | "") {
            let finished = batch::count(status.get("completed_requests")).max(
                batch::count(status.get("succeeded_requests"))
                    + batch::count(status.get("failed_requests")),
            );
            return Ok(BatchProgress::Working {
                finished,
                total: batch::count(status.get("total_requests")),
            });
        }
        let mut results: Vec<Value> = status
            .get("outputs")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for file in ["output_file", "error_file"] {
            if results.is_empty() || file == "error_file" {
                results.extend(
                    batch::file_lines(&self.client, &self.base_url, key, &status, file).await?,
                );
            }
        }
        let endpoint = status.get("endpoint").and_then(Value::as_str);
        let answers: Vec<Answer> = results
            .iter()
            .filter_map(|line| answer(context, endpoint, line))
            .collect();
        // A job that timed out keeps what it finished; one that failed or was cancelled with
        // nothing to show is abandoned as a whole.
        if answers.is_empty() && state != "SUCCESS" {
            let reason = batch::first(&status, &["/errors/0/message"])
                .and_then(Value::as_str)
                .unwrap_or(state);
            return Ok(BatchProgress::Abandoned(reason.to_string()));
        }
        Ok(BatchProgress::Ended(answers))
    }
}

/// One result: `{custom_id, response: {status_code, body}}`, a bare body, or an error.
fn answer(context: BatchContext<'_>, endpoint: Option<&str>, line: &Value) -> Option<Answer> {
    let id = line.get("custom_id")?.as_str()?.to_string();
    let status = line
        .pointer("/response/status_code")
        .and_then(Value::as_u64);
    let body = batch::first(line, &["/response/body", "/body", "/response"]);
    let failed = status.is_some_and(|s| s != 200)
        || line.get("error").is_some_and(|e| !e.is_null())
        || body.is_none();
    let answer = if failed {
        Err(batch::item_error(batch::first(
            line,
            &["/error", "/response/body/error", "/response/body"],
        )))
    } else {
        body.map_or_else(
            || Err(ProviderError::Other("Mistral returned no answer".into())),
            |body| read(context, endpoint, body),
        )
    };
    Some((id, answer))
}

fn read(
    context: BatchContext<'_>,
    endpoint: Option<&str>,
    body: &Value,
) -> Result<ProcessOutput, ProviderError> {
    match (context.task, context.analysis) {
        (
            Task::Analysis | Task::Contents | Task::TextCorrection | Task::Translation,
            Some(fields),
        ) => analysis::finish(chat::parse(body)?, fields),
        (Task::Analysis | Task::Contents | Task::TextCorrection | Task::Translation, None) => Err(
            ProviderError::InvalidRequest("an analysis needs fields".into()),
        ),
        (Task::AudioTranscription, _) => {
            transcribe::parse(body, &kalamu_core::PieceRef::Whole, context.speakers)
        }
        (Task::TextExtraction, _) => {
            if endpoint == Some(CHAT_COMPLETIONS)
                || (endpoint.is_none() && body.get("choices").is_some())
            {
                chat::parse(body)
            } else {
                Mistral::parse_ocr(body)
            }
        }
        (Task::QuickDecision, _) => Err(ProviderError::Unsupported(
            "quick decisions in a batch".into(),
        )),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_results_wrapped_or_bare() {
        let context = BatchContext {
            task: Task::TextExtraction,
            model: "mistral-ocr-4-1",
            analysis: None,
            speakers: false,
        };
        let page = json!({ "pages": [{ "markdown": "Page one" }], "usage_info": { "pages_processed": 1 } });
        let wrapped =
            json!({ "custom_id": "p0", "response": { "status_code": 200, "body": page } });
        let (id, text) = answer(context, Some(OCR), &wrapped).unwrap();
        assert_eq!(
            (id.as_str(), text.unwrap().text.as_str()),
            ("p0", "Page one")
        );

        let bare = json!({ "custom_id": "p1", "body": page });
        assert!(answer(context, None, &bare).unwrap().1.is_ok());

        let failed = json!({ "custom_id": "p2", "response": { "status_code": 422,
            "body": { "message": "unreadable document" } } });
        assert_eq!(
            answer(context, Some(OCR), &failed).unwrap().1,
            Err(ProviderError::InvalidRequest("unreadable document".into()))
        );
    }

    #[test]
    fn reads_chat_text_extraction_results() {
        let context = BatchContext {
            task: Task::TextExtraction,
            model: "mistral-5-nano",
            analysis: None,
            speakers: false,
        };
        let chat_body = json!({
            "model": "mistral-5-nano",
            "choices": [{
                "index": 0,
                "finish_reason": "stop",
                "message": {
                    "role": "assistant",
                    "content": [
                        { "type": "thinking", "thinking": [{ "type": "text", "text": "Reading page." }] },
                        { "type": "text", "text": "BULLETIN DE L'AFRIQUE" }
                    ]
                }
            }],
            "usage": { "prompt_tokens": 1900, "completion_tokens": 80, "total_tokens": 1980 }
        });
        let wrapped = json!({
            "custom_id": "p0",
            "response": { "status_code": 200, "body": chat_body }
        });
        let (id, out) = answer(context, Some(CHAT_COMPLETIONS), &wrapped).unwrap();
        let out = out.unwrap();
        assert_eq!(id, "p0");
        assert_eq!(out.text, "BULLETIN DE L'AFRIQUE");
        assert_eq!(out.usage.input_tokens, 1900);
        assert_eq!(out.usage.output_tokens, 80);

        // Without an endpoint header, the choices shape still parses as chat.
        let (_, bare_out) = answer(context, None, &wrapped).unwrap();
        assert_eq!(bare_out.unwrap().text, "BULLETIN DE L'AFRIQUE");
    }
}
