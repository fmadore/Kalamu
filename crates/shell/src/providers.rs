//! The providers that never change while a shell runs: each cloud provider at its service's
//! address, and the engines inside Kalamu (Whisper, Tesseract, the OCR vision models, the small
//! language models) with their model folders in the data folder and their programs where the
//! system keeps Kalamu's bundled programs. The researcher's servers are added to them by each
//! shell ([`super::servers`]).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_core::{LanguageChoice, Provider};
use kalamu_offline::{
    Backend, DIARISATION, Diarizer, FAMILIES, LLM, Llama, LlamaHost, LocalEmbedder, LocalLlm,
    ModelManager, OMNILINGUAL_FOLDER, Omnilingual, SpeechEngine, TESSDATA, Tesseract,
    TranscribeCpp, VISION, Vision, WHISPER, Whisper,
};

/// The engines inside Kalamu, and the model folders the app's Settings manage. A clone shares
/// the same engines.
#[derive(Clone)]
pub struct Offline {
    /// Whisper's models.
    pub models: ModelManager,
    pub tessdata: ModelManager,
    /// llama.cpp, shared by the OCR, language and embedding models, which take turns.
    pub llama: Arc<LlamaHost>,
    pub vision: Arc<Vision>,
    /// The language models, and the decision models for quick decisions, which the same
    /// provider runs.
    pub llm: Arc<LocalLlm>,
    /// The decision models' files, run by `llm` in llama.cpp's server.
    pub decisions: ModelManager,
    /// The search by meaning's model on this computer.
    pub embedder: Arc<LocalEmbedder>,
    pub whisper: Arc<Whisper>,
    /// The other speech engines, in the order they are listed: what transcribe.cpp runs (Cohere
    /// Transcribe 2, GigaAM), each through a `transcribe-helper` of its own, then Omnilingual ASR.
    pub transcribers: Vec<Arc<dyn SpeechEngine>>,
    /// Offline speaker diarisation shared by the speech models.
    pub diarizer: Arc<Diarizer>,
}

impl Offline {
    /// Whether something installed on this computer can run a job without a key: a model its
    /// engine says is ready ([`Provider::check_ready`]), or any of Tesseract's language data,
    /// whose languages are chosen with the job. The search by meaning's model alone does not
    /// count: it runs no job.
    pub fn can_work(&self) -> bool {
        let ready = |engine: &dyn Provider, models: &ModelManager| {
            models
                .list()
                .iter()
                .any(|m| m.installed && engine.check_ready(&m.id, &LanguageChoice::Auto).is_ok())
        };
        self.tessdata.list().iter().any(|d| d.installed)
            || ready(self.whisper.as_ref(), &self.models)
            || self
                .transcribers
                .iter()
                .any(|t| ready(t.as_ref(), t.models()))
            || ready(self.vision.as_ref(), self.vision.models())
            || ready(self.llm.as_ref(), self.llm.models())
            || ready(self.llm.as_ref(), &self.decisions)
    }
}

/// The engines inside Kalamu, their models in `data` and their programs in `programs`;
/// `graphics_processor` is Settings' choice to read on the graphics processor when one is found,
/// and `preferred` the one chosen there by name (`None` for Kalamu's own choice).
pub fn offline(
    data: &Path,
    programs: &[PathBuf],
    graphics_processor: bool,
    preferred: Option<String>,
) -> Offline {
    let models = ModelManager::new(data.join("whisper-models"), &WHISPER);
    let tessdata = ModelManager::new(data.join("tesseract-data"), &TESSDATA);
    let llama = Llama::locate(programs);
    if llama.is_none() {
        tracing::warn!("llama.cpp not found: offline OCR and language models are unavailable");
    }
    if llama.is_some() && !llama.as_ref().is_some_and(Llama::serves) {
        tracing::warn!(
            "llama.cpp's server not found: offline language, decision and embedding models are \
             unavailable"
        );
    }
    // On Windows and Linux, its builds for the graphics processor (Vulkan; OpenCL for
    // Snapdragon's Adreno), asked which one they find once the shell is set up.
    let graphics = [
        Llama::locate_vulkan(programs).map(|p| (Backend::Vulkan, p)),
        Llama::locate_opencl(programs).map(|p| (Backend::OpenCl, p)),
    ]
    .into_iter()
    .flatten()
    .collect();
    // Shared by the OCR and language models, which take turns. The OpenCL build's compiled
    // kernels stay where the OCR models first kept them.
    let llama = Arc::new(LlamaHost::new(
        llama,
        graphics,
        graphics_processor,
        preferred.clone(),
        data.join("ocr-models").join("opencl-kernels"),
        // Each run's page image or text, emptied at start-up of what a crash left.
        data.join("offline-scratch"),
    ));
    let vision = Arc::new(Vision::new(
        ModelManager::new(data.join("ocr-models"), &VISION),
        llama.clone(),
    ));
    let decisions = ModelManager::new(data.join("decision-models"), &kalamu_offline::DECISION);
    let llm = Arc::new(
        LocalLlm::new(
            ModelManager::new(data.join("language-models"), &LLM),
            llama.clone(),
        )
        .with_decisions(decisions.clone()),
    );
    let embedder = Arc::new(LocalEmbedder::new(
        ModelManager::new(data.join("embedding-models"), &kalamu_offline::EMBEDDING),
        llama.clone(),
    ));
    let diarizer = Arc::new(Diarizer::new(ModelManager::new(
        data.join("diarisation-models"),
        &DIARISATION,
    )));
    // Whisper on Windows and Linux also has a helper for the graphics processor (Vulkan), which
    // follows the same Settings choice as the OCR and language models.
    let whisper = Arc::new(Whisper::with_helper_and_diarizer(
        models.clone(),
        Whisper::locate_helper(programs),
        graphics_processor,
        Some(diarizer.clone()),
    ));
    whisper.prefer_graphics_processor(preferred);
    let transcribe_helper = TranscribeCpp::locate_helper(programs);
    if transcribe_helper.is_none() {
        tracing::warn!("transcribe-helper not found: Cohere Transcribe and GigaAM are unavailable");
    }
    let mut transcribers: Vec<Arc<dyn SpeechEngine>> = Vec::new();
    for family in FAMILIES {
        transcribers.push(Arc::new(TranscribeCpp::new(
            family,
            data.join(family.folder),
            transcribe_helper.clone(),
            Some(diarizer.clone()),
        )));
    }
    transcribers.push(Arc::new(Omnilingual::new(
        data.join(OMNILINGUAL_FOLDER),
        Some(diarizer.clone()),
    )));
    Offline {
        models,
        tessdata,
        llama,
        vision,
        llm,
        decisions,
        embedder,
        whisper,
        transcribers,
        diarizer,
    }
}

/// The providers that never change while the shell runs: the cloud providers at `addresses`,
/// then the engines inside Kalamu.
pub fn fixed(
    http: &reqwest::Client,
    addresses: &kalamu_providers::Addresses,
    offline: &Offline,
) -> Vec<Arc<dyn Provider>> {
    let mut fixed = kalamu_providers::registry_at(http.clone(), addresses);
    fixed.push(offline.whisper.clone());
    for transcriber in &offline.transcribers {
        fixed.push(transcriber.clone());
    }
    fixed.push(Arc::new(Tesseract::new(offline.tessdata.clone())));
    fixed.push(offline.vision.clone());
    fixed.push(offline.llm.clone());
    fixed
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A model's files in place by their names and lengths alone, as `ModelManager` tells them.
    fn put(models: &ModelManager, id: &str) {
        let model = models.find(id).unwrap();
        std::fs::create_dir_all(models.dir()).unwrap();
        for file in [Some(model), model.pair].into_iter().flatten() {
            let made = std::fs::File::create(models.dir().join(file.file)).unwrap();
            made.set_len(file.bytes).unwrap();
        }
        assert!(models.is_ready(model), "{id}");
    }

    #[test]
    fn something_installed_works_only_when_an_engine_here_runs_a_job_with_it() {
        let data = tempfile::tempdir().unwrap();
        let offline = offline(data.path(), &[], false, None);
        assert!(!offline.can_work(), "nothing downloaded");
        // The search by meaning's model runs no job, and a model without its program none either.
        put(offline.embedder.models(), "embeddinggemma-2");
        put(offline.vision.models(), "glm-ocr");
        let (in_the_app, with_a_program): (Vec<_>, Vec<_>) = offline
            .transcribers
            .iter()
            .partition(|transcriber| transcriber.available());
        for transcriber in with_a_program {
            put(transcriber.models(), &transcriber.models().list()[0].id);
        }
        assert!(!offline.can_work());
        // A speech engine that is part of the app needs none: its model is enough.
        assert!(!in_the_app.is_empty());
        for transcriber in in_the_app {
            put(transcriber.models(), &transcriber.models().list()[0].id);
            assert!(offline.can_work(), "{}", transcriber.name());
            std::fs::remove_dir_all(transcriber.models().dir()).unwrap();
        }
        assert!(!offline.can_work());
        // So is Tesseract: any of its language data is enough.
        put(&offline.tessdata, "tesseract-fra");
        assert!(offline.can_work());
    }

    /// The Mac App Store's build is started in its sandbox by `app-store.yml`, which looks in the
    /// log for each program the app did not find: by the words said here and in the app's
    /// `setup.rs`, or a program missing from the build passes for one that is there.
    #[test]
    fn the_sandbox_check_looks_for_every_program_as_the_log_names_it() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
        let quoted_after = |text: &str, start: &str| -> std::collections::BTreeSet<String> {
            text.split(start)
                .skip(1)
                .filter_map(|after| after.split('"').nth(1)?.split_once(" not found"))
                .map(|(program, _)| program.to_owned())
                .collect()
        };
        let logged = [
            read("crates/shell/src/providers.rs"),
            read("src-tauri/src/setup.rs"),
        ]
        .concat();
        let logged = quoted_after(&logged, "tracing::warn!(");
        assert!(logged.contains("FFmpeg") && logged.len() > 3, "{logged:?}");
        let workflow = read(".github/workflows/app-store.yml");
        assert_eq!(quoted_after(&workflow, "grep -q "), logged);
    }
}
