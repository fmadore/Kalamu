//! A quick decision on this computer: Liquid AI's d1-2B, a decision model that answers closed
//! questions about a text or a picture with probabilities, in one pass and without writing
//! anything, with nothing sent anywhere and no key.
//!
//! It runs in llama.cpp's server (`llama-server`), the only one of llama.cpp's programs that
//! answers System One's questions (`POST /v1/systemone`), shipped beside the processor build of
//! the other offline models' programs (Metal on a Mac) and sharing their host, so a request takes
//! its turn with them (`host.rs`). The server is started for the first piece that needs it and
//! kept, with its model loaded, for the pieces after it: loading two gigabytes for each page
//! would take longer than deciding it. It ends once nothing has asked it for a while
//! ([`IDLE_UNLOAD`]), when its model is removed in Settings, when a job is stopped in the middle
//! of a request, and with Kalamu (`server.rs`).
//!
//! The questions and answers are llama.cpp's System One dialect, shared with a server of the
//! researcher's own ([`kalamu_core::decision::system_one`]): a text is the request's state, a
//! picture (a photograph, or a PDF's page the engine drew) goes as an image with no state, sized
//! as the model's image encoder reads it. Only the probabilities are kept.
//!
//! The model is two files from Liquid AI's own repository on Hugging Face at a pinned revision,
//! the model and its image encoder, at 8-bit quantisation, downloaded together and checked
//! against their SHA-256 before use. Kalamu never distributes them: the researcher downloads
//! them under Liquid AI's licence (the LFM Open License v1.0), which Settings and the command
//! line name before the download.

use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use kalamu_core::decision::system_one;
use kalamu_core::{
    ModelIdentity, PreparedInput, ProcessOutput, ProcessRequest, ProviderError, QuestionSet,
    RequestSetting, Usage, structured,
};
use serde_json::{Value, json};

use crate::cpu::{self, threads};
use crate::device::Placement;
use crate::hardware::MemoryRequirement;
use crate::host::LlamaHost;
use crate::llama::{RunError, SILENCE, page_image};
use crate::models::{ModelFile, ModelManager, ModelSet};

use crate::llama_server::{Reply, Server, Wanted, Warm};

/// Liquid AI's GGUF conversion of d1-2B, reconverted on 17 December 2026 with the calibration
/// tables the model's answers are scaled by. Under the LFM Open License v1.0, not a free licence:
/// commercial use is licensed only below an annual revenue of 10 million US dollars.
const D1_2B: &str =
    "https://huggingface.co/LiquidAI/d1-2B-GGUF/resolve/929bede74eacc1f46df9785207e979717818c639";

/// Liquid AI's GGUF conversion of d1-Omni-2B, adding audio input beside text and pictures.
/// Same LFM Open License v1.0 as d1-2B.
const D1_OMNI_2B: &str = "https://huggingface.co/LiquidAI/d1-Omni-2B-GGUF/resolve/7caa4b216831f7bc2db635f1a8e996c4b0e2d2d7";

/// ggml-org's GGUF conversion of NVIDIA Nemotron 3.5 Decision 8B (text-only, single GGUF file,
/// no multimodal encoder). Upstream model (`nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16`) is
/// published under the permissive OpenMDW-1.1 licence. Supported natively in llama.cpp v1.2.0
/// (`ggml-org/llama.cpp#33620`, merged before v1.2.0).
const NEMOTRON_3_5_DECISION_8B: &str = "https://huggingface.co/ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF/resolve/be8a762f2ec4572a4e1498fd080c122e4cdbda04";

/// The non-free licence carried by Liquid AI's d1-2B and d1-Omni-2B, as the download names it.
pub const LICENCE_NAME: &str = "LFM Open License v1.0";
/// Where the licence is read, at the revision the files are pinned to.
pub const LICENCE_URL: &str = "https://huggingface.co/LiquidAI/d1-2B-GGUF/blob/929bede74eacc1f46df9785207e979717818c639/LICENSE";

static D1_2B_ENCODER: ModelFile = ModelFile {
    id: "d1-2b-encoder",
    file: "mmproj-d1-2B-Q8_0.gguf",
    bytes: 203_031_872,
    sha256: "577bf3ff355e0d68c3c6e06897e4aa3554b371114e063aabc8c8839fc2f3eecc",
    source: D1_2B,
    languages: &[],
    pair: None,
    memory: None,
};

static D1_OMNI_2B_ENCODER: ModelFile = ModelFile {
    id: "d1-omni-2b-encoder",
    file: "mmproj-d1-Omni-2B-Q8_0.gguf",
    bytes: 326_104_416,
    sha256: "df82c605f811ab76c6ad27dcdadb7573630a4e7fd8207b527bf5184beb2669b3",
    source: D1_OMNI_2B,
    languages: &[],
    pair: None,
    memory: None,
};

/// The offline decision models (`id` matches `crates/catalog/catalog.json`):
/// Liquid AI's d1-2B (~2.0 GB) and d1-Omni-2B (~2.2 GB, both Q8_0 with multimodal encoders), and
/// NVIDIA's Nemotron 3.5 Decision 8B (5.8 GB, Q4_K_M, text-only, no multimodal encoder).
pub static DECISION_MODELS: [ModelFile; 3] = [
    ModelFile {
        id: "d1-2b",
        file: "d1-2B-Q8_0.gguf",
        bytes: 1_846_242_048,
        sha256: "21ae6d9eb6cbb9f5817786b95f3b08f9ea307abef91acc7726ce852c4d7fa687",
        source: D1_2B,
        languages: &[],
        pair: Some(&D1_2B_ENCODER),
        memory: Some(MemoryRequirement::new(3.0, 8, true)),
    },
    ModelFile {
        id: "d1-omni-2b",
        file: "d1-Omni-2B-Q8_0.gguf",
        bytes: 1_846_242_656,
        sha256: "a8c0c2ecddd5276b3301c1065f0a65b6146ac237864e6efdf778d70815160d53",
        source: D1_OMNI_2B,
        languages: &[],
        pair: Some(&D1_OMNI_2B_ENCODER),
        memory: Some(MemoryRequirement::new(3.0, 8, true)),
    },
    ModelFile {
        id: "nemotron-3.5-decision-8b",
        file: "NVIDIA-Nemotron-3.5-Decision-8B-Q4_K_M.gguf",
        bytes: 5_765_711_136,
        sha256: "70d8ea741be0d1a896dac4b4dc57c750ac62a994dc919e5c47e6c72e8c0a0768",
        source: NEMOTRON_3_5_DECISION_8B,
        languages: &[],
        pair: None,
        // Live-measured on Apple Silicon (btsam2, llama-server v1.2.0 at -c 8192): 6.60 GiB idle
        // RSS, 6.93 GiB peak RSS at 6,073 tokens. Comfortable on 16 GB+ machines, too large for
        // 8 GB laptops.
        memory: Some(MemoryRequirement::new(7.5, 16, true)),
    },
];

pub static DECISION: ModelSet = ModelSet {
    files: &DECISION_MODELS,
    companion: None,
};

/// How a model is run and described.
struct Recipe {
    model: &'static str,
    quantisation: &'static str,
    parameters: &'static str,
    /// Whether the model has a vision encoder and reads pictures / PDF pages.
    pictures: bool,
    /// Whether the model's encoder decodes audio files (d1-Omni-2B only).
    audio: bool,
    /// Whether the model carries Liquid AI's non-free LFM Open License v1.0.
    non_free_licence: bool,
}

const RECIPES: [Recipe; 3] = [
    Recipe {
        model: "d1-2b",
        quantisation: "Q8_0",
        parameters: "2B",
        pictures: true,
        audio: false,
        non_free_licence: true,
    },
    Recipe {
        model: "d1-omni-2b",
        quantisation: "Q8_0",
        parameters: "2B",
        pictures: true,
        audio: true,
        non_free_licence: true,
    },
    Recipe {
        model: "nemotron-3.5-decision-8b",
        quantisation: "Q4_K_M",
        parameters: "8B",
        pictures: false,
        audio: false,
        non_free_licence: false,
    },
];

/// Whether `model` is an offline decision model published under Liquid AI's non-free licence
/// ([`LICENCE_NAME`]) rather than a permissive open licence.
pub fn has_non_free_licence(model: &str) -> bool {
    recipe(model).is_some_and(|r| r.non_free_licence)
}

/// The tokens one pass reads, the state, the pictures and up to sixteen questions together,
/// which the model reads at once: its whole prompt must fit one batch (`-b`, `-ub`), and a
/// picture may take half of it. 8,192, as the model's card starts the server: a picture keeps its
/// full budget of 4,096 tokens. The catalogue's `max_input_tokens` leaves room in it for the
/// questions, so a text too long is refused before its job starts.
const BATCH: u32 = 8192;
/// The longest side a picture is sent at: a page of A4's proportions then holds just under the
/// 1,638,400 pixels the image encoder reads, so it is not shrunk a second time.
const IMAGE_MAX_SIDE: u32 = 1520;
/// The engine, as the log and its failures name it.
const ENGINE_LABEL: &str = "offline decision model's engine";
/// How long the server may take to load its model: two gigabytes from a slow disk.
const START_LIMIT: Duration = SILENCE;
/// How long one request may take: a text of the model's whole context, read in one batch with
/// many questions on a slow processor. The server answers in one go and says nothing before, so
/// this bounds the whole answer, where a chat's only bounds a silence; on the processor alone,
/// where no graphics driver can hang.
const ASK_LIMIT: Duration = Duration::from_secs(3600);
/// What a picture is read as, without a state of its own: the picture is the whole state.
const NO_STATE: Value = Value::Null;

fn recipe(model: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.model == model)
}

impl Inner {
    /// The model's files, as the manager's set pins them, and how it runs.
    fn find(&self, model: &str) -> Result<(&'static ModelFile, &'static Recipe), ProviderError> {
        self.models.find(model).zip(recipe(model)).ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown offline decision model {model}"))
        })
    }
}

/// What a quick decision reads on this computer: texts, pictures (including a PDF's pages,
/// which the engine draws), and audio (WAV, MP3, FLAC, decoded natively by llama.cpp's mtmd for
/// d1-Omni-2B). Video files go to Gemini Decision 2.
pub(crate) const INPUTS: &[&str] = &[
    "text/plain",
    "image/png",
    "image/jpeg",
    "audio/wav",
    "audio/mpeg",
    "audio/flac",
];

/// The decision models' part of the offline language models' provider.
pub(crate) struct Decider {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    host: Arc<LlamaHost>,
    /// The server, while one runs.
    warm: Warm,
}

impl Decider {
    pub fn new(models: ModelManager, host: Arc<LlamaHost>) -> Self {
        let inner = Arc::new(Inner {
            warm: Warm::new(&host, &models, ENGINE_LABEL),
            models,
            host,
        });
        Self { inner }
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// Whether this copy of the app carries the server the models run in.
    pub fn available(&self) -> bool {
        self.inner.host.decides()
    }

    /// Whether `model` is one of the decision models.
    pub fn knows(model: &str) -> bool {
        recipe(model).is_some()
    }

    pub fn check_ready(&self, model: &str) -> Result<(), ProviderError> {
        self.inner.host.llama()?;
        if !self.available() {
            return Err(ProviderError::Unsupported(
                "This copy of Kalamu has no engine for the offline decision model".into(),
            ));
        }
        ensure_cpu()?;
        let (file, _) = self.inner.find(model)?;
        if self.inner.models.is_ready(file) {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(model.to_owned()))
        }
    }

    /// What every request to `model` is sent with, for provenance: the engine, the files and
    /// how the server reads.
    pub fn request_settings(&self, model: &str) -> Vec<RequestSetting> {
        let Ok((file, recipe)) = self.inner.find(model) else {
            return Vec::new();
        };
        let mut settings = vec![
            RequestSetting::new(
                "engine",
                format!("llama.cpp {} (llama-server)", self.inner.host.version()),
            ),
            RequestSetting::new("model_file", file.file),
            RequestSetting::new("model_sha256", file.sha256),
            RequestSetting::new("quantisation", recipe.quantisation),
            RequestSetting::new("batch_tokens", BATCH),
        ];
        if let Some(encoder) = file.pair {
            settings.push(RequestSetting::new("encoder_file", encoder.file));
            settings.push(RequestSetting::new("encoder_sha256", encoder.sha256));
        }
        settings
    }

    /// The settings, the picture's size for a picture, and where the model runs.
    pub fn sent_settings(&self, request: &ProcessRequest<'_>) -> Vec<RequestSetting> {
        let mut settings = self.request_settings(request.model);
        if !settings.is_empty() {
            if request.input.mime.starts_with("image/") {
                settings.push(RequestSetting::new("image_max_side", IMAGE_MAX_SIDE));
            }
            settings.push(RequestSetting::new("device", Placement::built_in().kind()));
        }
        settings
    }

    /// The exact model behind `model`: its file's SHA-256, pinned, and the engine's build.
    pub fn identity(&self, model: &str) -> Option<ModelIdentity> {
        let (file, recipe) = self.inner.find(model).ok()?;
        Some(ModelIdentity {
            digest: Some(format!("sha256:{}", file.sha256)),
            quantisation: Some(recipe.quantisation.to_owned()),
            parameter_size: Some(recipe.parameters.to_owned()),
            server_version: Some(format!("llama.cpp {}", self.inner.host.version())),
            ..ModelIdentity::default()
        })
    }

    pub fn list_models(&self) -> Vec<String> {
        self.inner
            .models
            .set
            .files
            .iter()
            .filter(|m| recipe(m.id).is_some() && self.inner.models.is_ready(m))
            .map(|m| m.id.to_owned())
            .collect()
    }

    /// One piece's answers to its questions.
    pub async fn decide(
        &self,
        request: &ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let questions = request.questions.ok_or_else(|| {
            ProviderError::InvalidRequest("a quick decision was sent without its questions".into())
        })?;
        ensure_cpu()?;
        let (model, recipe) = self.inner.find(request.model)?;
        // What cannot be read is refused here, before anything waits or starts; the request
        // itself (a picture decoded and resized, a recording encoded) is made on the blocking
        // thread, off the runtime's workers.
        let piece = Piece::of(request, recipe)?;
        let input = request.input.clone();
        let asked = Value::Object(system_one::questions(questions));
        self.inner.warm.keep_swept();
        let inner = self.inner.clone();
        let stop = request.stop.clone();
        let (reply, version) = tokio::task::spawn_blocking(move || {
            let turn = inner.host.turn();
            if stop.is_stopped() {
                return Err(ProviderError::Interrupted);
            }
            // Under way from here: a pause lets it finish, only a stop at once ends it.
            let stop = stop.in_flight();
            let body = serde_json::to_vec(&body(piece, &input, asked)?)
                .map_err(|e| ProviderError::Other(format!("Could not write the request: {e}")))?;
            drop(input);
            let leases = inner.models.verified_leases(model)?;
            let (program, mut command) = inner.host.llama()?.server_command().ok_or_else(|| {
                ProviderError::Unsupported(
                    "This copy of Kalamu has no engine for the offline decision model".into(),
                )
            })?;
            let asked = inner.warm.with(
                &turn,
                Wanted::of(model, &leases, Placement::built_in()),
                || {
                    let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
                    let encoder = leases.get(1).map(|l| path(l.path()));
                    command.args(arguments(&path(leases[0].path()), encoder.as_deref()));
                    let server = Server::start(
                        program,
                        command,
                        model.id,
                        ENGINE_LABEL,
                        &stop,
                        START_LIMIT,
                    )?;
                    Ok::<_, RunError>((server, ()))
                },
                |server, ()| server.ask(&body, &stop, ASK_LIMIT),
            );
            Ok((asked?, inner.host.version().to_owned()))
        })
        .await
        .map_err(|e| {
            ProviderError::Other(format!(
                "The offline decision model stopped unexpectedly: {e}"
            ))
        })??;
        let answer = read(reply, questions)?;
        Ok(ProcessOutput {
            model_version: Some(format!(
                "{} llama.cpp {version}",
                model.file.trim_end_matches(".gguf")
            )),
            ..answer
        })
    }
}

fn ensure_cpu() -> Result<(), ProviderError> {
    cpu::ensure("the offline decision model", "use a cloud model")
}

/// The server's arguments: its model and optional multimodal encoder, the batch every pass must
/// fit in, one request at a time, and no network, chat page or logs of each request.
fn arguments(model: &str, encoder: Option<&str>) -> Vec<String> {
    let logical = std::thread::available_parallelism().map_or(2, usize::from);
    let batch = BATCH.to_string();
    let mut args = vec!["-m".to_owned(), model.to_owned()];
    if let Some(encoder) = encoder {
        args.push("--mmproj".to_owned());
        args.push(encoder.to_owned());
    }
    args.extend(
        [
            "-c",
            &batch,
            "-b",
            &batch,
            "-ub",
            &batch,
            "-np",
            "1",
            "-t",
            &threads(logical).to_string(),
            "--offline",
            "--no-webui",
            "--no-slots",
        ]
        .iter()
        .map(|a| (*a).to_owned()),
    );
    args
}

/// What a piece is, for the request made of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece {
    Text,
    Recording,
    Picture,
}

impl Piece {
    /// What `request`'s piece is to `recipe`'s model, or why the model does not read it.
    fn of(request: &ProcessRequest<'_>, recipe: &Recipe) -> Result<Self, ProviderError> {
        let mime = request.input.mime.as_str();
        if mime == "text/plain" {
            Ok(Self::Text)
        } else if mime.starts_with("audio/") {
            if recipe.audio {
                Ok(Self::Recording)
            } else if recipe.pictures {
                Err(ProviderError::Unsupported(format!(
                    "{} reads texts and pictures, not audio; choose d1-Omni-2B or Gemini Decision 2",
                    request.model
                )))
            } else {
                Err(ProviderError::Unsupported(format!(
                    "{} reads texts only, not audio; choose d1-Omni-2B or Gemini Decision 2",
                    request.model
                )))
            }
        } else if mime.starts_with("image/") {
            if recipe.pictures {
                Ok(Self::Picture)
            } else {
                Err(ProviderError::Unsupported(format!(
                    "{} reads texts only, not pictures; choose d1-2B, d1-Omni-2B or Gemini Decision 2",
                    request.model
                )))
            }
        } else {
            Err(ProviderError::Unsupported(format!(
                "The offline decision model reads texts, pictures and audio, not {mime}"
            )))
        }
    }
}

/// The request for one piece: a text as its state, a picture as an image with no state, or an
/// audio recording as a data URI in `files` with no state (for models whose encoder decodes audio,
/// `d1-Omni-2B`); `asked` being the questions by their keys. Decodes and resizes a picture: run
/// on a blocking thread.
fn body(piece: Piece, input: &PreparedInput, asked: Value) -> Result<Value, ProviderError> {
    match piece {
        Piece::Text => {
            let state = structured::document_text(input);
            Ok(json!({ "state": state, "questions": asked }))
        }
        Piece::Recording => {
            let data = base64::engine::general_purpose::STANDARD.encode(&input.bytes);
            Ok(json!({
                "state": NO_STATE,
                "files": [format!("data:{};base64,{data}", input.mime)],
                "questions": asked,
            }))
        }
        Piece::Picture => {
            let (picture, extension) = page_image(&input.bytes, &input.mime, IMAGE_MAX_SIDE)?;
            let mime = if extension == "png" {
                "image/png"
            } else {
                "image/jpeg"
            };
            let data = base64::engine::general_purpose::STANDARD.encode(picture);
            Ok(json!({
                "state": NO_STATE,
                "images": [format!("data:{mime};base64,{data}")],
                "questions": asked,
            }))
        }
    }
}

/// The server's reply read: the answers as probabilities, and the tokens it read; a refusal in
/// words a researcher can act on.
fn read(reply: Reply, questions: &QuestionSet) -> Result<ProcessOutput, ProviderError> {
    let parsed: Option<Value> = serde_json::from_slice(&reply.body).ok();
    if reply.status != 200 {
        let message = parsed
            .as_ref()
            .and_then(|v| v.pointer("/error/message"))
            .and_then(Value::as_str)
            .map_or_else(|| format!("status {}", reply.status), str::to_owned);
        if message.contains("too large to process") || message.contains("exceeds the model limit") {
            return Err(ProviderError::InvalidRequest(
                "This file is too long for the offline decision model: it reads about 4,000 words \
                 at once, with the questions. Split it into shorter documents, or choose a cloud \
                 model."
                    .into(),
            ));
        }
        return Err(if reply.status < 500 {
            ProviderError::InvalidRequest(format!(
                "The offline decision model refused the request: {message}"
            ))
        } else {
            ProviderError::Other(format!("The offline decision model failed: {message}"))
        });
    }
    let usage = Usage {
        input_tokens: parsed.as_ref().map_or(0, system_one::input_tokens),
        ..Usage::default()
    };
    let unreadable = |reason: String| ProviderError::InvalidAnswer {
        reason,
        usage: usage.clone(),
    };
    let parsed = parsed.ok_or_else(|| unreadable("the answer is not JSON".into()))?;
    let decisions = system_one::read_answers(&parsed, questions).map_err(|key| {
        unreadable(match key {
            Some(key) => format!("the answer to {key} cannot be read"),
            None => "the answer has no answers".into(),
        })
    })?;
    Ok(ProcessOutput {
        decisions,
        usage,
        ..ProcessOutput::default()
    })
}

#[cfg(test)]
pub(crate) mod tests;
