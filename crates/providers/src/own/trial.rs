//! A model tried before it is offered, with three small requests through the same bodies and
//! readings as real work: an answer at all; a picture bundled with Kalamu that holds a number,
//! which the answer must contain; a form of two fields, which must come back filled. A model is
//! then offered only for what it did. A model its server says reads pictures is shown the
//! picture even when it answered nothing to the text question (a model made for reading pages
//! may answer nothing else), and is then offered for reading pages only.

use kalamu_core::{
    AnalysisSchema, ApiKey, Field, FieldKind, LanguageChoice, ModelLoad, PieceRef, PreparedInput,
    ProcessOutput, ProcessRequest, Provider, ProviderError, SetupOptions, StopSignal, Task, Tuning,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::{Dialect, ModelConfig, OwnServer, ServerConfig, TRIAL_CONTEXT};
use crate::http::shortened;

/// A small picture: "4729" in large black digits on white, and the word KALAMU.
const PICTURE: &[u8] = include_bytes!("trial.png");
/// The number the picture holds.
const NUMBER: &str = "4729";
/// The longest answer each request of the trial asks for: room for a model that writes a few
/// words before the answer, not for an essay.
const ANSWER_TOKENS: u32 = 1_024;
/// The same for a model not told `think: false`, which may think and counts its reasoning
/// against the longest answer: on the run by hand of 10 December 2026, `qwen3:4b` (which cannot
/// stop thinking, so is sent no `think` and thinks by default) reasoned past 1,024 tokens over
/// the two-field form and came back with no text (`done_reason: length`), so the model Kalamu
/// suggests for analyses failed its trial. Room for the reasoning, within the trial's context of
/// [`TRIAL_CONTEXT`] tokens less the requests' few hundred; a model that does not think stops
/// long before it.
const THINKING_ANSWER_TOKENS: u32 = 3_072;

/// What a model did in its trial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialResult {
    /// Whether it answered at all; why not, when it did not.
    pub answers: Result<(), TrialFailure>,
    /// It read the number in the picture: offered for reading pages.
    pub reads_pages: bool,
    /// It filled the form: offered for analyses, contents, corrections and translations.
    pub fills_forms: bool,
    /// It answered `/audio/transcriptions` with a `text` field: offered for audio transcription.
    #[serde(default)]
    pub transcribes_audio: bool,
    /// What went wrong in the second or third request, for the log.
    pub note: Option<String>,
    /// The same, for the screen: each reason by a code the interface words, with the model's
    /// or the server's own words where there are some (#372).
    pub reasons: Vec<TrialReason>,
    /// How the model runs on the server once the trial loaded it (`/api/ps`, #375): its size
    /// and the share of it in the graphics memory. `None` where the server does not say.
    pub load: Option<ModelLoad>,
}

/// Why a model was not found to do what its trial asked, or did it only in part: `no_pictures`
/// (its server says it reads none), `picture_misread` and `picture_failed` (the picture's
/// number not read, or no answer), `form_wrong` and `form_failed` (the form not filled right,
/// or no answer), `text_failed` (no answer to the text question, the picture read all the
/// same).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialReason {
    pub code: String,
    pub words: Option<String>,
}

impl TrialReason {
    fn new(code: &str, words: Option<String>) -> Self {
        Self {
            code: code.to_string(),
            words,
        }
    }
}

/// Why a model did not answer its trial's first request: the failure's id, as every
/// provider's failures have one (`provider.invalid_request`, `provider.transient`…), and the
/// server's own words, shortened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialFailure {
    pub code: String,
    pub words: String,
}

/// Tries `model` on `server`, every request with a context of [`TRIAL_CONTEXT`] whatever
/// *Reads up to* will be. `vision` is what the server said of the model: where it says the
/// model reads no pictures, the picture is not sent and the answer is no; where it says it
/// does, a failed text question does not end the trial. `think` is sent with each request, as
/// the model's requests will carry it ([`crate::own::FoundModel::think`]). Each request may take
/// minutes, a model being loaded first; the caller shows progress.
pub async fn try_model(
    client: &Client,
    server: &ServerConfig,
    model: &str,
    vision: Option<bool>,
    audio: Option<bool>,
    think: Option<bool>,
    key: Option<&ApiKey>,
) -> TrialResult {
    let config = ServerConfig {
        models: vec![ModelConfig {
            id: model.to_string(),
            context: TRIAL_CONTEXT,
        }],
        at_once: 1,
        ..server.clone()
    };
    let mut own = OwnServer::new(client.clone(), config);
    // A trial leaves the model to the server's own time: only a job keeps it loaded.
    own.keep_loaded = false;
    let trial = Trial {
        server: own,
        model,
        key: key.cloned().unwrap_or_else(|| ApiKey::new("")),
        think,
    };
    let mut result = tried(&trial, &server.name, vision, audio).await;
    // How the model runs, now that the trial loaded it (#375): asked once it answered.
    if result.answers.is_ok() {
        result.load = trial.server.load_of(&trial.key, model).await;
    }
    result
}

/// What the trial's requests showed.
async fn tried(
    trial: &Trial<'_>,
    name: &str,
    vision: Option<bool>,
    audio: Option<bool>,
) -> TrialResult {
    // An OpenAI-style model whose server declares it as audio-only goes straight to
    // `/audio/transcriptions` rather than hitting `/chat/completions` first.
    if trial.server.config.dialect == Dialect::OpenAi && audio == Some(true) {
        return match trial.transcribes_audio().await {
            Ok(()) => TrialResult {
                answers: Ok(()),
                reads_pages: false,
                fills_forms: false,
                transcribes_audio: true,
                note: None,
                reasons: Vec::new(),
                load: None,
            },
            Err(e) => TrialResult {
                answers: Err(TrialFailure {
                    code: e.code().to_string(),
                    words: shortened(&e.to_string()),
                }),
                reads_pages: false,
                fills_forms: false,
                transcribes_audio: false,
                note: None,
                reasons: Vec::new(),
                load: None,
            },
        };
    }
    if let Err(e) = trial.answers().await {
        let failure = TrialFailure {
            code: e.code().to_string(),
            words: shortened(&e.to_string()),
        };
        // A model that says it reads pictures may answer nothing but a picture: it is shown one,
        // and offered for reading pages only if it reads it. The form, a text, is not tried.
        // Skip the second request when the failure is systemic (auth, unreachable, timeout, OOM,
        // or the model is gone): sending a picture cannot succeed then either.
        if vision == Some(true)
            && worth_trying_picture(&e)
            && let Ok(out) = trial.reads_picture().await
            && out.text.contains(NUMBER)
        {
            return TrialResult {
                answers: Ok(()),
                reads_pages: true,
                fills_forms: false,
                transcribes_audio: false,
                note: Some(format!(
                    "It did not answer the text question ({}), but read the picture.",
                    failure.words
                )),
                reasons: vec![TrialReason::new("text_failed", Some(failure.words))],
                load: None,
            };
        }
        // Dedicated speech servers (`speaches`, `whisper.cpp` server, `vLLM` with Whisper) often
        // list models on `/v1/models` with no metadata and reject `/v1/chat/completions` (404,
        // 400, 405, 422). Probe `/audio/transcriptions` before giving up.
        if trial.server.config.dialect == Dialect::OpenAi
            && audio != Some(false)
            && worth_trying_audio(&e)
            && trial.transcribes_audio().await.is_ok()
        {
            return TrialResult {
                answers: Ok(()),
                reads_pages: false,
                fills_forms: false,
                transcribes_audio: true,
                note: None,
                reasons: Vec::new(),
                load: None,
            };
        }
        return TrialResult {
            answers: Err(failure),
            reads_pages: false,
            fills_forms: false,
            transcribes_audio: false,
            note: None,
            reasons: Vec::new(),
            load: None,
        };
    }
    let mut notes = Vec::new();
    let mut reasons = Vec::new();
    let reads_pages = if vision == Some(false) {
        notes.push(format!("{name} says this model reads no pictures."));
        reasons.push(TrialReason::new("no_pictures", None));
        false
    } else {
        match trial.reads_picture().await {
            Ok(out) if out.text.contains(NUMBER) => true,
            Ok(out) => {
                let words = shortened(out.text.trim());
                notes.push(format!(
                    "It did not read the number in the picture; it answered: {words}"
                ));
                reasons.push(TrialReason::new("picture_misread", Some(words)));
                false
            }
            Err(e) => {
                let words = shortened(&e.to_string());
                notes.push(format!("It could not read the picture: {words}"));
                reasons.push(TrialReason::new("picture_failed", Some(words)));
                false
            }
        }
    };
    let fills_forms = match trial.fills_form().await {
        Ok(out) if form_filled(&out) => true,
        Ok(out) => {
            let words = shortened(out.text.trim());
            notes.push(format!(
                "It did not fill the form right; it answered: {words}"
            ));
            reasons.push(TrialReason::new("form_wrong", Some(words)));
            false
        }
        Err(e) => {
            let words = shortened(&e.to_string());
            notes.push(format!("It could not fill the form: {words}"));
            reasons.push(TrialReason::new("form_failed", Some(words)));
            false
        }
    };
    TrialResult {
        answers: Ok(()),
        reads_pages,
        fills_forms,
        transcribes_audio: false,
        note: (!notes.is_empty()).then(|| notes.join(" ")),
        reasons,
        load: None,
    }
}

struct Trial<'a> {
    server: OwnServer,
    model: &'a str,
    key: ApiKey,
    think: Option<bool>,
}

impl Trial<'_> {
    async fn ask(
        &self,
        task: Task,
        prompt: &str,
        user_prompt: &str,
        input: PreparedInput,
        analysis: Option<&AnalysisSchema>,
    ) -> Result<ProcessOutput, ProviderError> {
        let tuning = Tuning {
            max_output_tokens: Some(answer_tokens(self.think)),
            think: self.think,
            ..Tuning::default()
        };
        let request = ProcessRequest {
            task,
            model: self.model,
            prompt,
            user_prompt,
            input: &input,
            languages: &LanguageChoice::Auto,
            options: &SetupOptions::default(),
            tuning: &tuning,
            analysis,
            stop: &StopSignal::default(),
        };
        self.server.process(&self.key, request).await
    }

    /// A one-line question; any answer will do.
    async fn answers(&self) -> Result<ProcessOutput, ProviderError> {
        self.ask(
            Task::TextExtraction,
            "Answer in one short sentence.",
            "What is the name in this document?",
            text("trial.txt", "Kalamu"),
            None,
        )
        .await
    }

    async fn reads_picture(&self) -> Result<ProcessOutput, ProviderError> {
        self.ask(
            Task::TextExtraction,
            "You transcribe the text of images exactly, and write nothing else.",
            "Transcribe the text in this image.",
            PreparedInput {
                piece: PieceRef::page(1),
                mime: "image/png".into(),
                bytes: PICTURE.to_vec(),
                file_name: "trial.png".into(),
            },
            None,
        )
        .await
    }

    async fn fills_form(&self) -> Result<ProcessOutput, ProviderError> {
        let fields = form();
        self.ask(
            Task::Analysis,
            "Read the document and fill in the fields from it.",
            "Fill in the fields.",
            text(
                "letter.txt",
                "The letter was written in Bamako in 1957. It reached Dakar a week later.",
            ),
            Some(&fields),
        )
        .await
    }

    async fn transcribes_audio(&self) -> Result<(), ProviderError> {
        self.server.try_audio(&self.key, self.model).await
    }
}

/// Whether a failed text question still warrants trying the bundled picture for a vision model.
fn worth_trying_picture(error: &ProviderError) -> bool {
    match error {
        ProviderError::Auth(_)
        | ProviderError::Unreachable(_)
        | ProviderError::Interrupted
        | ProviderError::RateLimited { .. } => false,
        ProviderError::InvalidRequest(m) => {
            !m.contains("has not the memory to run") && !m.contains("is no longer on")
        }
        ProviderError::Transient(m) => !m.contains("in time") && !m.contains("sent nothing for"),
        _ => true,
    }
}

/// Whether a failed `/chat/completions` call on an OpenAI-style server still warrants probing
/// `/audio/transcriptions`: skips auth, unreachable, timeouts and OOM, but still probes on 404
/// (gateways like OpenAI and vLLM return 404 with "not a chat model" for Whisper).
fn worth_trying_audio(error: &ProviderError) -> bool {
    match error {
        ProviderError::Auth(_)
        | ProviderError::Unreachable(_)
        | ProviderError::Interrupted
        | ProviderError::RateLimited { .. } => false,
        ProviderError::InvalidRequest(m) => !m.contains("has not the memory to run"),
        ProviderError::Transient(m) => !m.contains("in time") && !m.contains("sent nothing for"),
        _ => true,
    }
}

/// The longest answer a trial's request asks for: more where the model may think.
fn answer_tokens(think: Option<bool>) -> u32 {
    if think == Some(false) {
        ANSWER_TOKENS
    } else {
        THINKING_ANSWER_TOKENS
    }
}

fn text(file_name: &str, words: &str) -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: words.as_bytes().to_vec(),
        file_name: file_name.into(),
    }
}

fn form() -> AnalysisSchema {
    let field = |key: &str, label: &str, instructions: &str| Field {
        key: key.into(),
        label: label.into(),
        instructions: instructions.into(),
        kind: FieldKind::Text,
        reason: false,
        no_dictionary: false,
    };
    AnalysisSchema {
        fields: vec![
            field("city", "City", "The city where the letter was written."),
            field("year", "Year", "The year the letter was written."),
        ],
    }
}

/// Both fields came back, with the right values.
fn form_filled(output: &ProcessOutput) -> bool {
    let value = |key: &str| {
        output
            .fields
            .iter()
            .find(|a| a.key == key)
            .map(|a| a.value.joined().to_lowercase())
            .unwrap_or_default()
    };
    value("city").contains("bamako") && value("year").contains("1957")
}
