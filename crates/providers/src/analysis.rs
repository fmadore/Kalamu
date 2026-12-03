//! What every provider shares for analyses: the JSON schema built from the researcher's fields,
//! the document as the model reads it, and reading the answer back.
//!
//! The document goes first and the request last, as both Google's and Anthropic's long-context
//! guidance advise, and the answer is constrained to a schema with each provider's structured
//! output rather than asked for in prose. The answer is then checked against the fields again
//! (`AnalysisSchema::read_answer`): structured output fixes the shape, not every rule.

use kalamu_core::{
    AnalysisSchema, BatchContext, ProcessOutput, ProcessRequest, ProviderError, Task,
};
use serde_json::Value;

pub(crate) use kalamu_core::structured::{document_text, finish, schema, tagged_document};

/// A stable, privacy-preserving `prompt_cache_key` for requests that share a model, system
/// prompt, and optional output schema: the same for every piece of a job and its batches, with
/// no prompt words or user data exposed.
pub(crate) fn prompt_cache_key(model: &str, prompt: &str, schema: Option<&Value>) -> String {
    let material = match schema {
        Some(schema) => format!("{model}\n{prompt}\n{schema}"),
        None => format!("{model}\n{prompt}"),
    };
    let hash = kalamu_core::fingerprint::sha256_hex(material.as_bytes());
    format!("kalamu-{}", &hash[..32])
}

/// The fields an analysis request carries; a request without them is a bug upstream.
pub(crate) fn fields<'a>(
    request: &ProcessRequest<'a>,
) -> Result<&'a AnalysisSchema, ProviderError> {
    request
        .analysis
        .ok_or_else(|| ProviderError::InvalidRequest("an analysis needs fields".into()))
}

/// An answer as its task reads it: an analysis's, a table of contents', a correction's or a
/// translation's is
/// checked against its fields; any other is kept as written.
pub(crate) fn read(
    context: BatchContext<'_>,
    output: ProcessOutput,
) -> Result<ProcessOutput, ProviderError> {
    match (context.task, context.analysis) {
        (
            Task::Analysis | Task::Contents | Task::TextCorrection | Task::Translation,
            Some(fields),
        ) => finish(output, fields),
        (Task::Analysis | Task::Contents | Task::TextCorrection | Task::Translation, None) => Err(
            ProviderError::InvalidRequest("an analysis needs fields".into()),
        ),
        _ => Ok(output),
    }
}
