//! The offline language models: their files, pinned, and how each one runs.

use crate::device::Backend;
use crate::hardware::MemoryRequirement;
use crate::models::{ModelFile, ModelSet};

/// Pinned Hugging Face repositories, none of them gated (Apache 2.0, but for those that say
/// otherwise).
const E4B: &str = "https://huggingface.co/google/gemma-4-E4B-it-qat-q4_0-gguf/resolve/4b4a2c1d584be7264f87aac328a1bc739ce81b6c";
const E2B: &str = "https://huggingface.co/google/gemma-4-E2B-it-qat-q4_0-gguf/resolve/675cff42a74c774d6cb76f76d8eacb49b48c9b93";
const G12B: &str = "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/resolve/29d097773436b69ff9feafd636ab4cf873786537";
const G26B: &str = "https://huggingface.co/google/gemma-4-26B-A4B-it-qat-q4_0-gguf/resolve/d1c082be9cf3c8a514acf63b8761f4b41935842e";
const G31B: &str = "https://huggingface.co/google/gemma-4-31B-it-qat-q4_0-gguf/resolve/59dde24573e7e61570dba08b18a2e1fe246955ed";
const QWEN4_35B: &str = "https://huggingface.co/bartowski/Qwen4-35B-A3B-GGUF/resolve/beca70cfdea28322e3ed11e224848936fb0ccfc6";
/// ggml-org's GGUF conversion of Mistral 5 Nano (`mistralai/NemoChonk-Nano-95B-A7B-Preview`,
/// native MXFP4 routed experts + Q8_0 other weights + Q8_0 vision projector). Published under the
/// non-free Mistral 5 Ecosystem Open-Weight License (modified MIT with a Model-as-a-Service and
/// $1 billion annual revenue commercial clause). Requires llama.cpp with NemoChonk support
/// (`ggml-org/llama.cpp#35028`, `#35052`, `#35206`; bundled from `b13598`).
const MISTRAL_5_NANO: &str = "https://huggingface.co/ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF/resolve/f3fb9c7ea5b4f026692ac12c81666e7692a6ed2b";
/// The GGUF conversion of McGill NLP's AfriqueQwen 8B (`McGill-NLP/AfriqueQwen-8B`, CC BY 4.0):
/// Qwen 3 8B's base model trained further on twenty African languages. McGill NLP publishes no
/// GGUF of its own.
const AFRIQUE_QWEN_8B: &str = "https://huggingface.co/mradermacher/AfriqueQwen-8B-GGUF/resolve/3355a3d3572dcba20c18d1edba49f51e4042c7b9";
/// Sunbird AI's own GGUF of its Sunflower 9B (`Sunbird/Sunflower-Qwen3.5-9B`, Apache 2.0):
/// Qwen 3.5 9B trained further to translate between English and sixty-seven African languages.
const SUNFLOWER_9B: &str = "https://huggingface.co/Sunbird/Sunflower-Qwen3.5-9B-GGUF/resolve/1232dc2c0a6a2a0ac443fd1b5c4fa35560c67634";

/// The non-free licence carried by Mistral 5 Nano (`NemoChonk-Nano-95B-A7B-Preview`), as the
/// download names it.
pub const LICENCE_NAME: &str = "Mistral 5 Ecosystem Open-Weight License";
/// Where the licence is read, at the revision the files are pinned to.
pub const LICENCE_URL: &str = "https://huggingface.co/ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF/blob/f3fb9c7ea5b4f026692ac12c81666e7692a6ed2b/LICENSE.md";

/// Whether `id` is an offline language model published under the non-free Mistral 5 Ecosystem
/// Open-Weight License (currently `mistral-5-nano`; Gemma 4, Qwen 4 and Sunflower 9B are under
/// Apache 2.0, AfriqueQwen 8B under CC BY 4.0).
pub fn has_non_free_licence(id: &str) -> bool {
    id == "mistral-5-nano"
}

static E4B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-e4b-encoder",
    file: "gemma-4-E4B-it-mmproj.gguf",
    bytes: 991_552_256,
    sha256: "7498a37cb619e55f2fcf87eb931f56e99389ed6d432e4c5c66110694c0d65578",
    source: E4B,
    languages: &[],
    pair: None,
    memory: None,
};

static E2B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-e2b-encoder",
    file: "gemma-4-E2B-it-mmproj.gguf",
    bytes: 986_833_664,
    sha256: "021059cce659fe7f9170d5599761d7bbaf644b798dab9503aca30dc43e6beb14",
    source: E2B,
    languages: &[],
    pair: None,
    memory: None,
};

static G12B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-12b-encoder",
    file: "mmproj-gemma-4-12b-it-qat-q4_0.gguf",
    bytes: 175_115_616,
    sha256: "cb018338a7538a9814d994bfe54644c71eb7ed54e31eae2f721e45fd3c260da7",
    source: G12B,
    languages: &[],
    pair: None,
    memory: None,
};

static G26B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-26b-encoder",
    file: "gemma-4-26B-it-mmproj.gguf",
    bytes: 1_194_828_160,
    sha256: "a359953a076b877db30c31dbbb4c6d93b4a6e017ee5db5784247e4d4c0dd4f3b",
    source: G26B,
    languages: &[],
    pair: None,
    memory: None,
};

static G31B_ENCODER: ModelFile = ModelFile {
    id: "gemma-4-31b-encoder",
    file: "gemma-4-31B-it-mmproj.gguf",
    bytes: 1_200_726_368,
    sha256: "6bd60bdb958548b4093196d38744b0f2290c12503a3fddd7486bffa9c5eb07a4",
    source: G31B,
    languages: &[],
    pair: None,
    memory: None,
};

static QWEN4_35B_ENCODER: ModelFile = ModelFile {
    id: "qwen-4-35b-a3b-encoder",
    file: "mmproj-Qwen4-35B-A3B-f16.gguf",
    bytes: 899_283_168,
    sha256: "96366d806953a079b225b2357bda77c5bed90712d0147e2815f6747667c7bbad",
    source: QWEN4_35B,
    languages: &[],
    pair: None,
    memory: None,
};

static MISTRAL_5_NANO_ENCODER: ModelFile = ModelFile {
    id: "mistral-5-nano-encoder",
    file: "mmproj-NemoChonk-Nano-95B-A7B-Preview-Q8_0.gguf",
    bytes: 1_827_190_752,
    sha256: "8684b6ce25ab0206fb4fdcf61d491ad9ae9d685c5f0282b580aee67778061345",
    source: MISTRAL_5_NANO,
    languages: &[],
    pair: None,
    memory: None,
};

/// The curated offline language models, each paired with its multimodal projector but for one that
/// reads texts only. `id` matches the model id in `crates/catalog/catalog.json`.
pub static LLM_MODELS: [ModelFile; 9] = [
    ModelFile {
        id: "gemma-4-e4b",
        file: "gemma-4-E4B_q4_0-it.gguf",
        bytes: 5_154_941_280,
        sha256: "676c35070db6dbe52f93e9c864ee0fba4eddea94b9c875d9cb10daff453fbaee",
        source: E4B,
        languages: &[],
        pair: Some(&E4B_ENCODER),
        memory: Some(MemoryRequirement::new(7.0, 8, true)),
    },
    ModelFile {
        id: "gemma-4-e2b",
        file: "gemma-4-E2B_q4_0-it.gguf",
        bytes: 3_349_516_256,
        sha256: "fa401b55b07ee70a54c6dae3903c783a6e65064312529ea57175cb5f8dec6634",
        source: E2B,
        languages: &[],
        pair: Some(&E2B_ENCODER),
        memory: Some(MemoryRequirement::new(5.0, 8, true)),
    },
    ModelFile {
        id: "gemma-4-12b",
        file: "gemma-4-12b-it-qat-q4_0.gguf",
        bytes: 6_975_879_296,
        sha256: "93567e57a8fe10b23569b9d9ec38cd005deedf71e29477c421a4b83f418a538b",
        source: G12B,
        languages: &[],
        pair: Some(&G12B_ENCODER),
        memory: Some(MemoryRequirement::new(9.5, 16, true)),
    },
    ModelFile {
        id: "afrique-qwen-8b",
        file: "AfriqueQwen-8B.Q4_K_M.gguf",
        bytes: 5_027_784_608,
        sha256: "cde2428c9a9b8167022597f0875df76e5a7501c1a406e2793ec0fe757d6b18fb",
        source: AFRIQUE_QWEN_8B,
        languages: &[],
        pair: None,
        memory: Some(MemoryRequirement::new(10.0, 16, true)),
    },
    ModelFile {
        id: "sunflower-9b",
        file: "sunflower-qwen3.5-9b-q4_k_m.gguf",
        bytes: 5_681_010_912,
        sha256: "d5e6ce1bc9c030a284d08901234e20bd39ae4353407bf9233c2154a10a2bc798",
        source: SUNFLOWER_9B,
        languages: &[],
        pair: None,
        memory: Some(MemoryRequirement::new(10.0, 16, true)),
    },
    ModelFile {
        id: "gemma-4-26b",
        file: "gemma-4-26B_q4_0-it.gguf",
        bytes: 14_439_363_584,
        sha256: "3eca3b8f6d7baf218a7dd6bba5fb59a56ee25fe2d567b6f5f589b4f697eca51d",
        source: G26B,
        languages: &[],
        pair: Some(&G26B_ENCODER),
        memory: Some(MemoryRequirement::new(17.5, 32, true)),
    },
    ModelFile {
        id: "gemma-4-31b",
        file: "gemma-4-31B_q4_0-it.gguf",
        bytes: 17_651_001_568,
        sha256: "179cfb99212709597eae5929112cfca677e1bbf566178b479ae1da0c4772874b",
        source: G31B,
        languages: &[],
        pair: Some(&G31B_ENCODER),
        // Peak RSS measured at 23.76 GiB on Apple Silicon at -c 32768: tight on 32 GB
        // (24 GiB comfortable Metal budget), comfortable on 48–64 GB.
        memory: Some(MemoryRequirement::new(24.5, 32, true)),
    },
    ModelFile {
        id: "qwen-4-35b-a3b",
        file: "Qwen4-35B-A3B-Q4_K_M.gguf",
        bytes: 37_308_182_816,
        sha256: "e460b427a02773d2efb8f7c267460763333991ef46fb7e6db632894f7a2da3e7",
        source: QWEN4_35B,
        languages: &[],
        pair: Some(&QWEN4_35B_ENCODER),
        memory: Some(MemoryRequirement::new(38.0, 64, true)),
    },
    ModelFile {
        id: "mistral-5-nano",
        file: "NemoChonk-Nano-95B-A7B-Preview-MXFP4.gguf",
        bytes: 53_382_640_032,
        sha256: "ddd9c24d20d8d7b0d7c0a0f20a57f547eb09296ad45817645e0c3a2baa1d6347",
        source: MISTRAL_5_NANO,
        languages: &[],
        pair: Some(&MISTRAL_5_NANO_ENCODER),
        // Live-measured on Apple Silicon (btsam2, 128 GB unified memory, llama-server b13598 at
        // -c 32768 with mmproj-Q8_0): 51.60 GiB idle, 51.91 GiB peak RSS. Tight on 64 GB,
        // comfortable on 96–128 GB.
        memory: Some(MemoryRequirement::new(55.0, 96, true)),
    },
];

pub static LLM: ModelSet = ModelSet {
    files: &LLM_MODELS,
    companion: None,
};

/// How one curated language model runs inside `llama-server`.
#[derive(Debug)]
pub(super) struct Recipe {
    pub model: &'static str,
    pub quantisation: &'static str,
    pub parameters: &'static str,
    pub context_tokens: u32,
    /// How a page image is given to it; none for a model that reads texts only.
    pub pages: Option<Pages>,
    /// Its translations are asked for in plain text, not in a JSON field (`plain.rs`).
    pub plain_translations: bool,
    /// Graphics backends this model may run on via `llama-server` (`--fit on`).
    pub graphics: &'static [Backend],
}

/// How a page image is given to a model with an image encoder.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pages {
    pub max_tokens: u32,
    /// The page's longest side, in pixels.
    pub max_side: u32,
}

/// The context window: 32K tokens holds ~20 pages of text plus instructions and JSON output
/// without ballooning KV cache memory on laptops.
const CONTEXT: u32 = 32_768;
/// Default page image budget and longest side (Gemma 4's highest text-reading budget; verified
/// on Qwen 4 35B-A3B as well on `samples/bulletin-page.jpg`).
const PAGES: Option<Pages> = Some(Pages {
    max_tokens: 1120,
    max_side: 1536,
});

pub(super) const RECIPES: [Recipe; 9] = [
    Recipe {
        model: "gemma-4-e4b",
        quantisation: "Q4_0 (QAT)",
        parameters: "E4B",
        context_tokens: CONTEXT,
        pages: PAGES,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-e2b",
        quantisation: "Q4_0 (QAT)",
        parameters: "E2B",
        context_tokens: CONTEXT,
        pages: PAGES,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-12b",
        quantisation: "Q4_0 (QAT)",
        parameters: "12B",
        context_tokens: CONTEXT,
        pages: PAGES,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "afrique-qwen-8b",
        quantisation: "Q4_K_M",
        parameters: "8B",
        context_tokens: CONTEXT,
        pages: None,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "sunflower-9b",
        quantisation: "Q4_K_M",
        parameters: "9B",
        context_tokens: CONTEXT,
        pages: None,
        plain_translations: true,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-26b",
        quantisation: "Q4_0 (QAT)",
        parameters: "26B-A4B",
        context_tokens: CONTEXT,
        pages: PAGES,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "gemma-4-31b",
        quantisation: "Q4_0 (QAT)",
        parameters: "31B",
        context_tokens: CONTEXT,
        pages: PAGES,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "qwen-4-35b-a3b",
        quantisation: "Q4_K_M",
        parameters: "35B-A3B",
        context_tokens: CONTEXT,
        pages: PAGES,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
    Recipe {
        model: "mistral-5-nano",
        quantisation: "MXFP4",
        parameters: "95B-A7B",
        context_tokens: CONTEXT,
        pages: PAGES,
        plain_translations: false,
        graphics: &[Backend::Vulkan],
    },
];

pub(super) fn recipe(model: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.model == model)
}
