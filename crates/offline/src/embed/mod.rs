//! An embedding model on this computer, for the search by meaning and the map of a project's
//! documents: Google's EmbeddingGemma 2, its text part only, with nothing sent anywhere and no
//! key.
//!
//! It runs in llama.cpp's server (`llama-server`), the processor build of the OCR and language
//! models' programs (Metal on a Mac), and shares their host, so it takes turns with them
//! (`host.rs`). The server is kept with its model loaded between two calls and ended once
//! unused, as every feature's is (`llama_server/warm.rs`): a question of the search is answered
//! without waiting for the model. Texts ([`text`]) and images, recordings and video ([`media`],
//! which needs the projector too) each have a server of their own. A vector is checked, cut to
//! the length asked for (the model's first dimensions carry the most, so 512, 256 or 128 of its
//! 768 still serve) and made of length 1 ([`vectors`]).
//!
//! The model is one file from ggml-org's conversion on Hugging Face at a pinned revision, at
//! 8-bit quantisation, downloaded and checked against its SHA-256 before use.

mod media;
mod text;
mod vectors;

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, EmbedLimits, EmbedRequest, Embedded, Embedder, MediaEmbedRequest, ProviderError,
    ProviderId, StopSignal,
};

use crate::cpu::{self, threads};
use crate::device::Placement;
use crate::hardware::MemoryRequirement;
use crate::host::LlamaHost;
use crate::llama::SILENCE;
use crate::llama_server::{Wanted, Warm, off_the_runtime, take_turn};
use crate::models::{ModelFile, ModelLease, ModelManager, ModelSet};

use vectors::{finish, vector};

/// The provider's id in the catalogue.
pub const EMBEDDING_ID: &str = "local-llm";
/// Optional multimodal projector id (`mmproj-embeddinggemma-2-Q8_0.gguf`), downloaded separately
/// from Settings › Offline models or `kalamu-cli offline download embeddinggemma-2-media`.
pub const EMBEDDING_MEDIA_ID: &str = "embeddinggemma-2-media";

/// ggml-org's GGUF conversion of Google's model (Apache 2.0), made with llama.cpp on 1 November
/// 2026: both the text weights (`embeddinggemma-2`) and the optional vision + audio projector
/// (`embeddinggemma-2-media`).
const EMBEDDINGGEMMA_2: &str = "https://huggingface.co/ggml-org/embeddinggemma-2-GGUF/resolve/6ea3e3a309d12a4779cfda98b8c19800d2d5da71";

/// The embedding model and its optional multimodal projector (vision + audio encoders). Q8_0
/// rather than BF16: 8 bits keep rankings all but unchanged at roughly half the size, and a
/// processor without bfloat16 reads it faster.
pub static EMBEDDING_MODELS: [ModelFile; 2] = [
    ModelFile {
        id: "embeddinggemma-2",
        file: "embeddinggemma-2-Q8_0.gguf",
        bytes: 309_855_456,
        sha256: "2188ac1deca4b77dffefd603c2776a9d76d9d74ec01841392982ebb840b09135",
        source: EMBEDDINGGEMMA_2,
        languages: &[],
        pair: None,
        memory: Some(MemoryRequirement::new(1.0, 8, false)),
    },
    ModelFile {
        id: EMBEDDING_MEDIA_ID,
        file: "mmproj-embeddinggemma-2-Q8_0.gguf",
        bytes: 554_821_056,
        sha256: "0531309472a6bc6f4b146c3736eee7795ec9db1903c25490d3c937490cef6dd8",
        source: EMBEDDINGGEMMA_2,
        languages: &[],
        pair: None,
        memory: Some(MemoryRequirement::new(1.8, 8, false)),
    },
];

pub static EMBEDDING: ModelSet = ModelSet {
    files: &EMBEDDING_MODELS,
    companion: None,
};

/// The length of EmbeddingGemma 2's vectors, and the shorter ones it was trained to be cut to.
pub const DIMENSIONS: [u32; 4] = [768, 512, 256, 128];

/// The most tokens one text may have. The model reads 8,192; half keeps the memory it takes
/// small on a laptop.
const CONTEXT: u32 = 4096;

/// The most characters in one text: two tokens a character, which no script passes (Gemma's
/// vocabulary holds most of the world's scripts whole; a character it lacks is read as its
/// bytes, which a rare emoji or ideograph may make three or four tokens, never a whole text of
/// them), leaving room for the task's prefix. About 300 words of French.
pub const MAX_CHARS: usize = 2000;

/// The most texts in one call: as many as are kept, or lost to a stop, together.
pub const MAX_TEXTS: usize = 32;

/// How long the server may take to load its files, and to read one text, image or recording.
const START_LIMIT: Duration = SILENCE;
const EMBED_LIMIT: Duration = SILENCE;

pub struct LocalEmbedder {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    host: Arc<LlamaHost>,
    /// The server that reads texts, kept warm.
    text: Warm,
    /// Warm multimodal `llama-server`, while images/audio/video are being embedded, with the
    /// media marker of its start.
    media: Warm<String>,
}

impl LocalEmbedder {
    /// The embedding model in `models` (made with [`EMBEDDING`]), run in `host`'s programs,
    /// which the OCR and language models share.
    pub fn new(models: ModelManager, host: Arc<LlamaHost>) -> Self {
        let inner = Arc::new(Inner {
            text: Warm::new(&host, &models, text::ENGINE_LABEL),
            media: Warm::new(&host, &models, media::ENGINE_LABEL),
            models,
            host,
        });
        Self { inner }
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// Whether this copy of the app carries the server the model runs in.
    pub fn available(&self) -> bool {
        self.inner.host.serves()
    }
}

impl Inner {
    /// The model's file, from this manager's list (which tests replace).
    fn find(&self, model: &str) -> Result<&'static ModelFile, ProviderError> {
        self.models.find(model).ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown offline embedding model {model}"))
        })
    }

    /// The server's program and the command that starts it, with the threads to give it.
    fn engine(&self) -> Result<(PathBuf, Command, i32), ProviderError> {
        let (program, command) = self.host.llama()?.server_command().ok_or_else(no_engine)?;
        let logical = std::thread::available_parallelism().map_or(2, usize::from);
        Ok((program, command, threads(logical)))
    }
}

/// Reads `items` one after another with `one`. The outer error is the server's, which is then
/// ended; the inner one leaves it running: a stop between two items, or an item refused for what
/// it is.
fn read_each<I>(
    items: &[I],
    stop: &StopSignal,
    mut one: impl FnMut(&I) -> Result<Vec<f32>, ProviderError>,
) -> Result<Result<Vec<Vec<f32>>, ProviderError>, ProviderError> {
    let started = Instant::now();
    let mut raw = Vec::with_capacity(items.len());
    for item in items {
        if stop.is_stopped() {
            return Ok(Err(ProviderError::Interrupted));
        }
        match one(item) {
            Ok(vector) => raw.push(vector),
            Err(refused @ ProviderError::InvalidRequest(_)) => return Ok(Err(refused)),
            Err(e) => return Err(e),
        }
    }
    tracing::debug!(
        items = raw.len(),
        seconds = started.elapsed().as_secs_f32(),
        "offline embedding run"
    );
    Ok(Ok(raw))
}

fn ensure_cpu() -> Result<(), ProviderError> {
    cpu::ensure(
        "the offline search by meaning",
        "choose a cloud model for it",
    )
}

fn no_engine() -> ProviderError {
    ProviderError::Unsupported(
        "This copy of Kalamu has no engine for the offline search by meaning".into(),
    )
}

/// The path of the file a lease holds, as the server is given it.
fn path_of(lease: &ModelLease) -> String {
    lease.path().to_string_lossy().into_owned()
}

/// The length of vector asked for, the model's own when none is.
fn dimensions(asked: Option<u32>) -> Result<usize, ProviderError> {
    let dimensions = asked.unwrap_or(DIMENSIONS[0]);
    if DIMENSIONS.contains(&dimensions) {
        Ok(dimensions as usize)
    } else {
        Err(ProviderError::InvalidRequest(format!(
            "EmbeddingGemma 2 gives vectors of 768, 512, 256 or 128 numbers, not {dimensions}"
        )))
    }
}

/// A text longer than one call may hold, in words a researcher can act on.
fn too_long() -> ProviderError {
    ProviderError::InvalidRequest(format!(
        "A passage is too long for the offline search by meaning, which reads at most {MAX_CHARS} \
         characters at once"
    ))
}

#[async_trait]
impl Embedder for LocalEmbedder {
    fn id(&self) -> ProviderId {
        ProviderId::new(EMBEDDING_ID)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, model: &str) -> Result<(), ProviderError> {
        if !self.inner.host.serves() {
            return Err(no_engine());
        }
        ensure_cpu()?;
        let file = self.inner.find(model)?;
        if self.inner.models.is_ready(file) {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(model.to_owned()))
        }
    }

    fn limits(&self, _model: &str) -> EmbedLimits {
        EmbedLimits {
            texts: MAX_TEXTS,
            chars: MAX_CHARS,
        }
    }

    async fn embed(
        &self,
        _key: Option<&ApiKey>,
        request: EmbedRequest<'_>,
    ) -> Result<Embedded, ProviderError> {
        let dimensions = dimensions(request.dimensions)?;
        let count = request.texts.len();
        if count == 0 {
            return Ok(Embedded {
                vectors: Vec::new(),
                input_tokens: 0,
            });
        }
        if count > MAX_TEXTS {
            return Err(ProviderError::InvalidRequest(format!(
                "The offline search by meaning embeds at most {MAX_TEXTS} passages at once, \
                 not {count}"
            )));
        }
        if request.texts.iter().any(|t| t.chars().count() > MAX_CHARS) {
            return Err(too_long());
        }
        ensure_cpu()?;
        let model = self.inner.find(request.model)?;
        let prompts: Vec<String> = request
            .texts
            .iter()
            .map(|text| text::prompt(request.role, text))
            .collect();
        let inner = self.inner.clone();
        let stop = request.stop.clone();
        self.inner.text.keep_swept();
        let raw = off_the_runtime("The offline embedding model", move || {
            // Its own stop, not the one under way: a pause ends the run between two texts.
            let (turn, _) = take_turn(&inner.host, &stop)?;
            let leases = inner.models.verified_leases(model)?;
            let (program, command, threads) = inner.engine()?;
            inner.text.with(
                &turn,
                Wanted::of(model, &leases, Placement::built_in()),
                || {
                    let file = path_of(&leases[0]);
                    text::start(program, command, model.id, &file, threads, &stop)
                        .map(|server| (server, ()))
                },
                |server, ()| {
                    read_each(&prompts, &stop, |prompt| {
                        text::embed_one(server, prompt, &stop)
                    })
                },
            )?
        })
        .await?;
        let vectors = finish(raw, count, DIMENSIONS[0] as usize, dimensions)?;
        Ok(Embedded {
            vectors,
            input_tokens: 0,
        })
    }

    fn supports_media(&self, model: &str) -> bool {
        model == "embeddinggemma-2"
    }

    fn check_media_ready(&self, model: &str) -> Result<(), ProviderError> {
        if !self.supports_media(model) {
            return Err(ProviderError::Unsupported(format!(
                "Unknown offline multimodal embedding model {model}"
            )));
        }
        if !self.inner.host.serves() {
            return Err(no_engine());
        }
        ensure_cpu()?;
        let base = self.inner.find(model)?;
        if !self.inner.models.is_ready(base) {
            return Err(ProviderError::NotInstalled(model.to_owned()));
        }
        let media = self.inner.find(EMBEDDING_MEDIA_ID)?;
        if !self.inner.models.is_ready(media) {
            return Err(ProviderError::NotInstalled(EMBEDDING_MEDIA_ID.to_owned()));
        }
        Ok(())
    }

    async fn embed_media(
        &self,
        _key: Option<&ApiKey>,
        request: MediaEmbedRequest<'_>,
    ) -> Result<Embedded, ProviderError> {
        self.check_media_ready(request.model)?;
        let dimensions = dimensions(request.dimensions)?;
        let count = request.items.len();
        if count == 0 {
            return Ok(Embedded {
                vectors: Vec::new(),
                input_tokens: 0,
            });
        }
        let base = self.inner.find(request.model)?;
        let projector = self.inner.find(EMBEDDING_MEDIA_ID)?;
        let items = request.items.to_vec();
        let stop = request.stop.clone();
        let inner = self.inner.clone();
        self.inner.media.keep_swept();
        let raw = off_the_runtime("The offline multimodal embedding model", move || {
            // Its own stop, not the one under way: a pause ends the run between two items.
            let (turn, _) = take_turn(&inner.host, &stop)?;
            let mut leases = inner.models.verified_leases(base)?;
            leases.extend(inner.models.verified_leases(projector)?);
            let wanted = Wanted {
                // The memory the two files take together is the projector's entry.
                memory_gib: projector.memory.map(|memory| memory.working_memory_gib),
                ..Wanted::of(base, &leases, Placement::built_in())
            };
            let (program, command, threads) = inner.engine()?;
            inner.media.with(
                &turn,
                wanted,
                || {
                    let (model, projector) = (path_of(&leases[0]), path_of(&leases[1]));
                    media::start(
                        program, command, base.id, &model, &projector, threads, &stop,
                    )
                },
                |server, marker| {
                    read_each(&items, &stop, |item| {
                        media::embed_one(server, marker, item, &stop)
                    })
                },
            )?
        })
        .await?;
        let vectors = finish(raw, count, DIMENSIONS[0] as usize, dimensions)?;
        Ok(Embedded {
            vectors,
            input_tokens: 0,
        })
    }
}

#[cfg(test)]
mod tests;
