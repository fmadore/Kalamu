//! A model tried before it is offered, with a few small requests through the same bodies and
//! readings as real work: an answer at all; a picture bundled with Kalamu that holds a number,
//! which the answer must contain; a form of two fields, which must come back filled. One that
//! reads pictures and fills no form may have been made for reading pages alone, and is shown a
//! bundled page to read in blocks, each where it stands ([`super::page_trial`]). A model is then
//! offered only for what it did. A model its server says reads pictures is shown the picture
//! and the page even when it answered nothing to the text question (a model made for reading
//! pages may answer nothing else), and is then offered for reading pages only.

use kalamu_core::{
    AnalysisSchema, ApiKey, Field, FieldKind, LanguageChoice, ModelLoad, PieceRef, PreparedInput,
    ProcessOutput, ProcessRequest, Provider, ProviderError, SetupOptions, StopSignal, Task, Tuning,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::page_trial::blocks_placed;
use super::{Dialect, ModelConfig, OwnServer, ServerConfig, TRIAL_CONTEXT};
use crate::http::shortened;

/// A small picture: "4729" in large black digits on white, and the word KALAMU.
const PICTURE: &[u8] = include_bytes!("trial.png");
/// The number the picture holds.
const NUMBER: &str = "4729";
/// The longest answer each request of the trial asks for: room for a model that writes a few
/// words before the answer, not for an essay.
pub(super) const ANSWER_TOKENS: u32 = 1_024;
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
    /// It read the number in the picture, or the page in its blocks: offered for reading pages.
    pub reads_pages: bool,
    /// It read the page in blocks, each where it stands: asked so for every page, which can then
    /// be written with its text's places. `None` when it was not shown the page.
    #[serde(default)]
    pub places_text: Option<bool>,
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
/// or no answer), `page_failed` (no answer to the page to read in blocks), `text_failed` (no
/// answer to the text question, the picture or the page read all the same).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialReason {
    pub code: String,
    pub words: Option<String>,
}

impl TrialReason {
    pub(super) fn new(code: &str, words: Option<String>) -> Self {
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
/// model reads no pictures, none is sent and the answer is no; where it says it does, a failed
/// text question does not end the trial. `think` is sent with each request, as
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
    let mut shown = Shown::default();
    let Err(e) = trial.answers().await else {
        let looked = if vision == Some(false) {
            shown.missed(
                "no_pictures",
                &format!("{name} says this model reads no pictures."),
                None,
            );
            false
        } else {
            shown.picture(trial).await
        };
        let form = shown.form(trial).await;
        // A model that fills forms takes the researcher's prompts, for its pages too. One that
        // does not may have been made for pages alone.
        if looked && form != Form::Right {
            shown.page(trial, form).await;
        }
        return shown.result(Ok(()));
    };
    let failure = TrialFailure {
        code: e.code().to_string(),
        words: shortened(&e.to_string()),
    };
    // A model that says it reads pictures may answer nothing but a picture: it is shown one,
    // and offered for reading pages only if it reads it. The form, a text, is not tried.
    // Skip the second request when the failure is systemic (auth, unreachable, timeout, OOM,
    // or the model is gone): sending a picture cannot succeed then either.
    if may_read_pages(vision, &e) {
        if shown.picture(trial).await {
            shown.page(trial, Form::Wrong).await;
        }
        if shown.reads_pages {
            shown.notes = vec![format!(
                "It did not answer the text question ({}), but read a picture.",
                failure.words
            )];
            shown
                .reasons
                .insert(0, TrialReason::new("text_failed", Some(failure.words)));
            return shown.result(Ok(()));
        }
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
            transcribes_audio: true,
            ..Shown::default().result(Ok(()))
        };
    }
    Shown::default().result(Err(failure))
}

/// What the requests have shown so far, and what went wrong in each: for the log in a sentence,
/// for the screen by a code.
#[derive(Default)]
struct Shown {
    reads_pages: bool,
    places_text: Option<bool>,
    fills_forms: bool,
    notes: Vec<String>,
    reasons: Vec<TrialReason>,
}

impl Shown {
    fn missed(&mut self, code: &str, note: &str, words: Option<String>) {
        self.notes.push(match &words {
            Some(words) => format!("{note} {words}"),
            None => note.to_string(),
        });
        self.reasons.push(TrialReason::new(code, words));
    }

    /// The picture. Gives whether the model looked at one, read right or not, so is worth
    /// showing a page: an answer with no text is still one, as a server that takes every word of
    /// such a model for its thinking gives.
    async fn picture(&mut self, trial: &Trial<'_>) -> bool {
        match trial.reads_picture().await {
            Ok(out) if out.text.contains(NUMBER) => {
                self.reads_pages = true;
                true
            }
            Ok(out) => {
                self.missed(
                    "picture_misread",
                    "It did not read the number in the picture; it answered:",
                    Some(shortened(out.text.trim())),
                );
                true
            }
            Err(e) => {
                self.missed(
                    "picture_failed",
                    "It could not read the picture:",
                    Some(shortened(&e.to_string())),
                );
                matches!(e, ProviderError::Unusable { .. })
            }
        }
    }

    async fn form(&mut self, trial: &Trial<'_>) -> Form {
        match trial.fills_form().await {
            Ok(out) => {
                let form = form_filled(&out);
                self.fills_forms = form != Form::Wrong;
                if form == Form::Wrong {
                    self.form_wrong(shortened(out.text.trim()));
                }
                form
            }
            Err(e) => {
                self.missed(
                    "form_failed",
                    "It could not fill the form:",
                    Some(shortened(&e.to_string())),
                );
                Form::Wrong
            }
        }
    }

    fn form_wrong(&mut self, words: String) {
        self.missed(
            "form_wrong",
            "It did not fill the form right; it answered:",
            Some(words),
        );
    }

    /// The page, to be read in blocks. A model that placed them read the page, whatever it made
    /// of the picture, and is asked for every page this way; a form it filled with words around
    /// the right ones was then filled by luck.
    async fn page(&mut self, trial: &Trial<'_>, form: Form) {
        let placed = match trial.reads_blocks().await {
            Ok(out) => {
                let placed = blocks_placed(&out.regions);
                if !placed {
                    self.notes
                        .push("It did not say where the text of a page stands.".into());
                }
                placed
            }
            Err(e) => {
                self.missed(
                    "page_failed",
                    "It could not read the page in blocks:",
                    Some(shortened(&e.to_string())),
                );
                false
            }
        };
        self.places_text = Some(placed);
        if placed {
            self.reads_pages = true;
            self.reasons.retain(|r| !r.code.starts_with("picture_"));
            self.fills_forms = false;
            if let Form::Loosely(words) = form {
                self.form_wrong(words);
            }
        }
    }

    fn result(self, answers: Result<(), TrialFailure>) -> TrialResult {
        TrialResult {
            answers,
            reads_pages: self.reads_pages,
            places_text: self.places_text,
            fills_forms: self.fills_forms,
            transcribes_audio: false,
            note: (!self.notes.is_empty()).then(|| self.notes.join(" ")),
            reasons: self.reasons,
            load: None,
        }
    }
}

/// One request of a trial.
pub(super) struct Asked<'a> {
    pub task: Task,
    pub prompt: &'a str,
    pub user_prompt: &'a str,
    pub input: PreparedInput,
    pub analysis: Option<&'a AnalysisSchema>,
    pub options: SetupOptions,
    /// The longest answer asked for.
    pub tokens: u32,
}

pub(super) struct Trial<'a> {
    server: OwnServer,
    model: &'a str,
    key: ApiKey,
    think: Option<bool>,
}

impl Trial<'_> {
    pub(super) async fn ask(&self, asked: Asked<'_>) -> Result<ProcessOutput, ProviderError> {
        let tuning = Tuning {
            max_output_tokens: Some(asked.tokens),
            think: self.think,
            ..Tuning::default()
        };
        let request = ProcessRequest {
            questions: None,
            task: asked.task,
            model: self.model,
            prompt: asked.prompt,
            user_prompt: asked.user_prompt,
            input: &asked.input,
            languages: &LanguageChoice::Auto,
            options: &asked.options,
            tuning: &tuning,
            analysis: asked.analysis,
            stop: &StopSignal::default(),
        };
        self.server.process(&self.key, request).await
    }

    /// A one-line question; any answer will do.
    async fn answers(&self) -> Result<ProcessOutput, ProviderError> {
        self.ask(Asked {
            task: Task::TextExtraction,
            prompt: "Answer in one short sentence.",
            user_prompt: "What is the name in this document?",
            input: text("trial.txt", "Kalamu"),
            analysis: None,
            options: SetupOptions::default(),
            tokens: answer_tokens(self.think),
        })
        .await
    }

    async fn reads_picture(&self) -> Result<ProcessOutput, ProviderError> {
        self.ask(Asked {
            task: Task::TextExtraction,
            prompt: "You transcribe the text of images exactly, and write nothing else.",
            user_prompt: "Transcribe the text in this image.",
            input: PreparedInput {
                piece: PieceRef::page(1),
                mime: "image/png".into(),
                bytes: PICTURE.to_vec().into(),
                file_name: "trial.png".into(),
            },
            analysis: None,
            options: SetupOptions::default(),
            tokens: answer_tokens(self.think),
        })
        .await
    }

    async fn fills_form(&self) -> Result<ProcessOutput, ProviderError> {
        let fields = form();
        self.ask(Asked {
            task: Task::Analysis,
            prompt: "Read the document and fill in the fields from it.",
            user_prompt: "Fill in the fields.",
            input: text(
                "letter.txt",
                "The letter was written in Bamako in 1957. It reached Dakar a week later.",
            ),
            analysis: Some(&fields),
            options: SetupOptions::default(),
            tokens: answer_tokens(self.think),
        })
        .await
    }

    async fn transcribes_audio(&self) -> Result<(), ProviderError> {
        self.server.try_audio(&self.key, self.model).await
    }
}

/// Whether a model that failed the text question may still read pages: its server says it reads
/// pictures, or says nothing of it and the model did answer, with no text to show for it. A model
/// made for reading pages may answer nothing else, and a server that takes every word of one
/// for its thinking gives an answer that is empty.
fn may_read_pages(vision: Option<bool>, error: &ProviderError) -> bool {
    match vision {
        Some(sees) => sees && worth_trying_picture(error),
        None => matches!(error, ProviderError::Unusable { .. }),
    }
}

/// Whether a failed text question still warrants trying the bundled picture for a vision model.
fn worth_trying_picture(error: &ProviderError) -> bool {
    match error {
        ProviderError::Auth(_)
        | ProviderError::Unreachable(_)
        | ProviderError::Interrupted
        | ProviderError::RateLimited { .. } => false,
        ProviderError::InvalidRequest(m) => super::failure::refused_for(m) == (false, false),
        ProviderError::Transient(m) => !super::failure::gave_up_waiting(m),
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
        ProviderError::InvalidRequest(m) => !super::failure::refused_for(m).0,
        ProviderError::Transient(m) => !super::failure::gave_up_waiting(m),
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
        bytes: words.as_bytes().to_vec().into(),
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
        part: None,
    };
    AnalysisSchema {
        fields: vec![
            field("city", "City", "The city where the letter was written."),
            field("year", "Year", "The year the letter was written."),
        ],
    }
}

/// How the form came back.
#[derive(Debug, PartialEq, Eq)]
enum Form {
    /// Both values, and nothing else.
    Right,
    /// Both values among other words, given here. Most models that write so fill forms well
    /// enough; one made for reading pages alone does too, by luck: in twenty tries on 25
    /// December 2026, Soma-1X Lite gave the right city with "They were in Bamako in 1957. It
    /// reached Dakar a week later." or the like for the year, and once the two values alone.
    Loosely(String),
    Wrong,
}

/// The longest city that is a name rather than a sentence: "Bamako, Mali" is right.
const CITY_CHARS: usize = 24;

/// Whether both fields came back, with the right values, and how.
fn form_filled(output: &ProcessOutput) -> Form {
    let value = |key: &str| {
        output
            .fields
            .iter()
            .find(|a| a.key == key)
            .map(|a| a.value.joined().to_lowercase())
            .unwrap_or_default()
    };
    let (city, year) = (value("city"), value("year"));
    if !(city.contains("bamako") && year.contains("1957")) {
        return Form::Wrong;
    }
    let alone = |v: &str| v.trim().trim_end_matches('.').to_string();
    let (city, year) = (alone(&city), alone(&year));
    if city.starts_with("bamako") && city.chars().count() <= CITY_CHARS && year == "1957" {
        Form::Right
    } else {
        Form::Loosely(shortened(output.text.trim()))
    }
}

#[cfg(test)]
mod tests {
    use kalamu_core::{FieldAnswer, FieldValue};

    use super::*;

    #[test]
    fn a_form_is_right_loosely_filled_or_wrong() {
        let filled = |city: &str, year: &str| {
            let field =
                |key: &str, value: &str| FieldAnswer::new(key, FieldValue::Text(value.into()));
            form_filled(&ProcessOutput {
                text: format!("City: {city}\nYear: {year}"),
                fields: vec![field("city", city), field("year", year)],
                ..ProcessOutput::default()
            })
        };
        for (city, year) in [
            ("Bamako", "1957"),
            ("bamako.", " 1957. "),
            ("Bamako, Mali", "1957"),
        ] {
            assert_eq!(filled(city, year), Form::Right, "{city} {year}");
        }
        for (city, year) in [
            ("Bamako", ": 1957, "),
            (
                "Bamako",
                "They were in Bamako in 1957. It reached Dakar a week later.",
            ),
            ("The letter was written in Bamako in 1957.", "1957"),
        ] {
            assert!(matches!(filled(city, year), Form::Loosely(words) if words.contains(city)));
        }
        for (city, year) in [("Dakar", "1957"), ("Bamako", "1950s"), ("", "")] {
            assert_eq!(filled(city, year), Form::Wrong, "{city} {year}");
        }
    }
}
