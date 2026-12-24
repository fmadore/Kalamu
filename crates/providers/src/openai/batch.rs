//! OpenAI's Batch API: the Responses requests written to a JSON Lines file, uploaded, and run as
//! one batch at half price within 24 hours. Answers come back in an output file and failures in
//! an error file, both keyed by `custom_id` and in any order.
//!
//! The three files stay in the account's storage until deleted: once a batch has settled,
//! [`OpenAi::files_of`] names them from the batch and each is deleted with
//! `DELETE /v1/files/{file_id}`. Should that never happen (the app uninstalled, the key
//! removed), each is set to expire anyway: the requests uploaded after [`INPUT_EXPIRES`], the
//! answers and errors after [`OUTPUT_EXPIRES`], each counted from the file's creation.

use kalamu_core::{ApiKey, BatchContext, BatchProgress, ProcessRequest, ProviderError};
use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};

use super::OpenAi;

/// How long the uploaded requests are kept at most: seven days. A batch is read within 24
/// hours of its creation, which follows the upload at once, and nothing reads the file after
/// it ends; the rest is room for a batch OpenAI is slow to start. Shorter than the 30 days
/// OpenAI keeps a batch file by default, as it holds the pages sent.
const INPUT_EXPIRES: u32 = 7 * 24 * 3600;
/// How long the answers and errors are kept at most: 30 days, the most OpenAI allows. A batch
/// paid for is collected when Kalamu next runs, which may be weeks after it ended (a researcher
/// away, the computer off), and an answer that expired first is lost though billed.
const OUTPUT_EXPIRES: u32 = 30 * 24 * 3600;
use crate::batch::{self, Answer, Body};
use crate::http::{send_json, upload_timeout};

impl OpenAi {
    /// Uploads the requests and makes the batch in one step, for a caller that records nothing
    /// in between.
    pub(super) async fn submit(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let file_id = self.upload_requests(key, requests).await?;
        let created = self.create(key, &file_id).await;
        if created.is_err() {
            // No batch will name the file: it is deleted now, or it would stay in the account's
            // storage with the pages it holds. Should the batch have been made all the same
            // (a request timed out), it then fails to start instead of being billed unread.
            if let Err(err) = batch::delete_file(&self.client, &self.base_url, key, &file_id).await
            {
                tracing::warn!(
                    provider = "openai",
                    %file_id,
                    error = %err,
                    "could not delete orphan batch file"
                );
            }
        }
        created
    }

    /// Uploads the requests as a file and returns its id, which the batch is made from
    /// ([`OpenAi::create`]).
    pub(super) async fn upload_requests(
        &self,
        key: &ApiKey,
        requests: &[(String, ProcessRequest<'_>)],
    ) -> Result<String, ProviderError> {
        let mut jsonl = Body::new("", requests);
        let (method, url) = (Value::from("POST"), Value::from("/v1/responses"));
        for (id, request) in requests {
            jsonl.line(&[
                ("body", &Self::extraction_body(request, true)),
                ("custom_id", &Value::from(id.as_str())),
                ("method", &method),
                ("url", &url),
            ])?;
        }
        let jsonl = jsonl.finish("");
        let timeout = upload_timeout(jsonl.len());
        let file = Part::bytes(jsonl)
            .file_name("batch.jsonl")
            .mime_str("application/jsonl")
            .map_err(|e| ProviderError::InvalidRequest(e.to_string()))?;
        let uploaded = send_json(
            self.client
                .post(format!("{}/files", self.base_url))
                .bearer_auth(key.expose())
                .timeout(timeout)
                .multipart(
                    Form::new()
                        .text("purpose", "batch")
                        .text("expires_after[anchor]", "created_at")
                        .text("expires_after[seconds]", INPUT_EXPIRES.to_string())
                        .part("file", file),
                ),
        )
        .await?;
        uploaded
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::Other("OpenAI gave the batch file no id".into()))
    }

    /// Makes a batch from the requests' uploaded file.
    pub(super) async fn create(
        &self,
        key: &ApiKey,
        file_id: &str,
    ) -> Result<String, ProviderError> {
        let created = send_json(
            self.client
                .post(format!("{}/batches", self.base_url))
                .bearer_auth(key.expose())
                .json(&json!({
                    "input_file_id": file_id,
                    "endpoint": "/v1/responses",
                    "completion_window": "24h",
                    // Counted from the output file's creation, not the batch's.
                    "output_expires_after": {
                        "anchor": "created_at",
                        "seconds": OUTPUT_EXPIRES,
                    },
                })),
        )
        .await?;
        created
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::Other("OpenAI gave the batch no id".into()))
    }

    /// The files a settled batch left: the requests uploaded, the answers and the errors.
    /// `None` while it may still write some (validating, running, finalizing, cancelling).
    pub(super) async fn files_of(
        &self,
        key: &ApiKey,
        batch_id: &str,
    ) -> Result<Option<Vec<String>>, ProviderError> {
        let url = format!("{}/batches/{batch_id}", self.base_url);
        let Some(status) = batch::status_if_known(&self.client, url, key).await? else {
            return Ok(Some(Vec::new()));
        };
        match status.get("status").and_then(Value::as_str).unwrap_or("") {
            "completed" | "failed" | "expired" | "cancelled" => Ok(Some(batch::named_files(
                &status,
                &["input_file_id", "output_file_id", "error_file_id"],
            ))),
            _ => Ok(None),
        }
    }

    pub(super) async fn poll(
        &self,
        key: &ApiKey,
        batch_id: &str,
        context: BatchContext<'_>,
    ) -> Result<BatchProgress, ProviderError> {
        let status = send_json(
            self.client
                .get(format!("{}/batches/{batch_id}", self.base_url))
                .bearer_auth(key.expose()),
        )
        .await?;
        let counts = |name: &str| batch::count(status.pointer(&format!("/request_counts/{name}")));
        match status.get("status").and_then(Value::as_str).unwrap_or("") {
            // An expired or cancelled batch keeps what it finished; the rest are in the error
            // file.
            "completed" | "expired" | "cancelled" => {
                let mut lines =
                    batch::file_lines(&self.client, &self.base_url, key, &status, "output_file_id")
                        .await?;
                lines.extend(
                    batch::file_lines(&self.client, &self.base_url, key, &status, "error_file_id")
                        .await?,
                );
                Ok(BatchProgress::Ended(
                    lines
                        .iter()
                        .filter_map(|line| answer(context, line))
                        .collect(),
                ))
            }
            "failed" => Ok(BatchProgress::Abandoned(
                batch::first(&status, &["/errors/data/0/message", "/errors/0/message"])
                    .and_then(Value::as_str)
                    .unwrap_or("OpenAI refused the batch")
                    .to_string(),
            )),
            _ => Ok(BatchProgress::Working {
                finished: counts("completed") + counts("failed"),
                total: counts("total"),
            }),
        }
    }
}

/// One line of the output or error file.
fn answer(context: BatchContext<'_>, line: &Value) -> Option<Answer> {
    let id = line.get("custom_id")?.as_str()?.to_string();
    let status = line
        .pointer("/response/status_code")
        .and_then(Value::as_u64);
    let answer = match (status, line.pointer("/response/body")) {
        (Some(200), Some(body)) => match OpenAi::read(context, body) {
            Ok(mut out) => {
                // Batched requests write the 12-hour cache (2.5× input price).
                out.usage.cache_write_hour_tokens = out.usage.cache_write_tokens;
                Ok(out)
            }
            Err(mut err) => {
                if let Some(usage) = err.billed_mut() {
                    usage.cache_write_hour_tokens = usage.cache_write_tokens;
                }
                Err(err)
            }
        },
        _ => {
            let error = batch::first(line, &["/error", "/response/body/error"]);
            if error.and_then(|e| e.get("code")).and_then(Value::as_str) == Some("batch_expired") {
                Err(ProviderError::Transient(
                    "the batch ended before OpenAI reached this piece".into(),
                ))
            } else {
                Err(batch::item_error(error))
            }
        }
    };
    Some((id, answer))
}
