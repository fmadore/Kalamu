//! Text embeddings on this computer: Google's EmbeddingGemma 2 run in Kalamu's bundled
//! `llama-server` on `127.0.0.1`, kept with its model loaded between two calls, so a question
//! waits for its own reading and not for the model's load (0.05 s where the embedding program
//! took 2 to 3 s for each).
//!
//! Each text is a request of its own, in the one slot the server is given: the same text gives
//! the same vector whatever is embedded beside it, the vector `llama-embedding` gave it alone
//! (measured cosine similarity 1.0000000 on the processor), so what was prepared before stays
//! comparable.

use std::path::PathBuf;
use std::process::Command;

use kalamu_core::{EmbedRole, ProviderError, StopSignal};
use serde_json::json;

use super::{CONTEXT, EMBED_LIMIT, START_LIMIT, too_long, vector};
use crate::llama_server::Server;

/// The engine, as errors and the log name it.
pub(super) const ENGINE_LABEL: &str = "offline embedding engine";

/// Starts the server for the text model at `model_path`.
pub(super) fn start(
    program: PathBuf,
    mut command: Command,
    model_id: &'static str,
    model_path: &str,
    threads: i32,
    stop: &StopSignal,
) -> Result<Server, ProviderError> {
    command.args(arguments(model_path, threads));
    Ok(Server::start(
        program,
        command,
        model_id,
        ENGINE_LABEL,
        stop,
        START_LIMIT,
    )?)
}

/// The raw vector of one text, given with its role's prefix ([`prompt`]).
pub(super) fn embed_one(
    server: &mut Server,
    prompt: &str,
    stop: &StopSignal,
) -> Result<Vec<f32>, ProviderError> {
    let body = json!({ "content": prompt }).to_string();
    let reply = server.post("/embedding", body.as_bytes(), stop, EMBED_LIMIT)?;
    if reply.status != 200 && String::from_utf8_lossy(&reply.body).contains("too large to process")
    {
        return Err(too_long());
    }
    vector(&reply, ENGINE_LABEL)
}

/// A text as the model reads it: with the task's prefix EmbeddingGemma 2 was trained with, a
/// question as a search query, a passage as a document without a title.
pub(super) fn prompt(role: EmbedRole, text: &str) -> String {
    let text = clean(text);
    match role {
        EmbedRole::Query => format!("task: search result | query: {text}"),
        EmbedRole::Passage => format!("title: none | text: {text}"),
    }
}

/// The text as it has been embedded since the first index: line breaks as `\n`, control
/// characters (but line breaks and tabs) each made a space. The rest (quotes, backslashes, any
/// script, emoji) passes as it is. Changing it would change the vectors of texts already
/// prepared.
fn clean(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .map(|c| {
            if c.is_control() && c != '\n' && c != '\t' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// The server's arguments: the model's own mean pooling, vectors of length 1, one text at a
/// time, and a context that holds the longest text the limits let through (the batch is the
/// context, so each text is read in one pass); on a Mac every layer on the graphics processor
/// with Metal, which the processor build elsewhere ignores.
fn arguments(model: &str, threads: i32) -> Vec<String> {
    let context = CONTEXT.to_string();
    [
        "-m",
        model,
        "--embedding",
        "--pooling",
        "mean",
        "--embd-normalize",
        "2",
        "-c",
        &context,
        "-b",
        &context,
        "-ub",
        &context,
        "-np",
        "1",
        "-t",
        &threads.to_string(),
        "-ngl",
        "99",
        "--no-warmup",
        "--offline",
        "--no-webui",
    ]
    .iter()
    .map(|a| (*a).to_owned())
    .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn each_role_has_its_prefix() {
        assert_eq!(
            prompt(EmbedRole::Query, "le chemin de fer Dakar-Niger"),
            "task: search result | query: le chemin de fer Dakar-Niger"
        );
        assert_eq!(
            prompt(EmbedRole::Passage, "Les cheminots sont en grève."),
            "title: none | text: Les cheminots sont en grève."
        );
    }

    #[test]
    fn a_text_keeps_its_lines_quotes_scripts_and_emoji() {
        let text = "« Il a dit : \"non\" »\nسلام عليكم\t😀 C:\\dossier\\n";
        assert_eq!(clean(text), text);
        // Windows line ends do not survive; nor a Ctrl-Z.
        assert_eq!(clean("a\r\nb\rc d\u{1a}e"), "a\nb\nc d e");
    }

    #[test]
    fn the_server_reads_one_text_at_a_time_in_one_pass() {
        let args = arguments("m.gguf", 6);
        let pair = |flag: &str| {
            let i = args.iter().position(|a| a == flag).unwrap();
            args[i + 1].clone()
        };
        assert_eq!(pair("-m"), "m.gguf");
        assert_eq!(pair("--embd-normalize"), "2");
        assert_eq!(pair("--pooling"), "mean");
        assert_eq!(pair("-c"), CONTEXT.to_string());
        assert_eq!(pair("-b"), CONTEXT.to_string());
        assert_eq!(pair("-ub"), CONTEXT.to_string());
        assert_eq!(pair("-np"), "1");
        assert_eq!(pair("-t"), "6");
        for flag in ["--embedding", "--offline", "--no-webui"] {
            assert!(args.iter().any(|a| a == flag), "{flag}");
        }
    }
}
