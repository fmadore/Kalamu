//! The offline OCR models: their files, pinned, how each one is asked and how its answer is read.

use crate::device::Backend;
use crate::hardware::MemoryRequirement;
use crate::models::{ModelFile, ModelSet};

/// LightOnOCR-3 1B (Apache 2.0), converted to GGUF by prithivMLmods; LightOn publishes no GGUF
/// of its own. Q8_0: the language model is small enough that a lower quantisation saves little
/// and costs accuracy.
const LIGHTON: &str = "https://huggingface.co/prithivMLmods/LightOnOCR-3-1B-GGUF/resolve/ff5c331ec2cfee9de1c8054c21ccf88b8c5b0faa";
/// LightOnOCR-3 4B (Apache 2.0, Qwen3.5 vision architecture), converted to GGUF by prithivMLmods.
/// Flagship of the LightOnOCR-3 family: stronger on degraded archival print, handwriting, tables,
/// and block grounding (~4.85 GB in Q8_0, recommended for 16 GB+ machines).
const LIGHTON_4B: &str = "https://huggingface.co/prithivMLmods/LightOnOCR-3-4B-GGUF/resolve/8a5f9c3f8687860e052bf30efa043e33ea1ebcb7";
/// GLM-OCR (MIT), converted by llama.cpp's own maintainers (ggml-org).
const GLM: &str =
    "https://huggingface.co/ggml-org/GLM-OCR-GGUF/resolve/65a42de1148dbed2297e922b5dbc7d9b70c36578";
/// Soma-1X Lite 2B (Apache 2.0), Amini's own Q8_0 GGUF conversion (Amini advises against 4-bit
/// quantisation because layout detection degrades).
const SOMA: &str = "https://huggingface.co/AminiTech/Soma-1X-lite-GGUF/resolve/1f69046c9f5e9cd3c5004cbcfe233ac845274812";

/// Soma-1X Lite's trained system prompt, verbatim from `AminiTech/Soma-1X-lite-GGUF`.
const SOMA_SYSTEM_PROMPT: &str = include_str!("soma_system_prompt.txt");
/// Minimal Qwen3.5 non-thinking Jinja template for `llama-mtmd-cli`. Soma's embedded GGUF template
/// both enables `<think>` by default and raises `No user query found in messages.` when
/// `llama-mtmd-cli` formats `-sys` ahead of `-p`; this template passes `-sys` cleanly and
/// prefills an empty `<think>` block, matching Amini's `enable_thinking: false` setting.
const SOMA_CHAT_TEMPLATE: &str = concat!(
    "{%- for m in messages %}<|im_start|>{{ m.role }}\n",
    "{{ m.content }}<|im_end|>\n",
    "{%- endfor %}{%- if add_generation_prompt %}<|im_start|>assistant\n",
    "<think>\n\n</think>\n\n{%- endif %}",
);

static LIGHTON_ENCODER: ModelFile = ModelFile {
    id: "lightonocr-3-1b-encoder",
    file: "LightOnOCR-3-1B.mmproj-q8_0.gguf",
    bytes: 449_452_288,
    sha256: "7bbf40e6f3e91626843fdcbba67c7fe774821f3f0c537dcc8c769026a528839a",
    source: LIGHTON,
    languages: &[],
    pair: None,
    memory: None,
};

static LIGHTON_4B_ENCODER: ModelFile = ModelFile {
    id: "lightonocr-3-4b-encoder",
    file: "LightOnOCR-3-4B.mmproj-q8_0.gguf",
    bytes: 366_894_656,
    sha256: "fd5acde1a7a7439b3f9a720d3cead67378beeaabbecc57fe4b30a7f9b301b102",
    source: LIGHTON_4B,
    languages: &[],
    pair: None,
    memory: None,
};

static GLM_ENCODER: ModelFile = ModelFile {
    id: "glm-ocr-encoder",
    file: "mmproj-GLM-OCR-Q8_0.gguf",
    bytes: 484_403_648,
    sha256: "9c4b58e33e316ed142eb5dcb41abec3844d3e6e5dc361ffb782c3fa9d175141f",
    source: GLM,
    languages: &[],
    pair: None,
    memory: None,
};

static SOMA_ENCODER: ModelFile = ModelFile {
    id: "soma-1x-lite-encoder",
    file: "mmproj-Soma-1X-lite-F16.gguf",
    bytes: 668_227_104,
    sha256: "396820816a231080b34e53f85ceee02728f393c1bc5cdf627205234591004a38",
    source: SOMA,
    languages: &[],
    pair: None,
    memory: None,
};

/// The models, each with its image encoder. `id` is the model id in the catalogue.
pub static VISION_MODELS: [ModelFile; 4] = [
    ModelFile {
        id: "lightonocr-3-1b",
        file: "LightOnOCR-3-1B.Q8_0.gguf",
        bytes: 639_443_584,
        sha256: "2cf9771aaf236a1c25f389a344510c9ad4daa863e5fdd82651cf7d7834fede1c",
        source: LIGHTON,
        languages: &[],
        pair: Some(&LIGHTON_ENCODER),
        memory: Some(MemoryRequirement::new(3.0, 8, true)),
    },
    ModelFile {
        id: "lightonocr-3-4b",
        file: "LightOnOCR-3-4B.Q8_0.gguf",
        bytes: 4_482_403_264,
        sha256: "eb9f84e81a27f1449bd1fc91eb9b9f7eeeec49bd03483af0423839bc1bf5ffd4",
        source: LIGHTON_4B,
        languages: &[],
        pair: Some(&LIGHTON_4B_ENCODER),
        memory: Some(MemoryRequirement::new(6.0, 16, true)),
    },
    ModelFile {
        id: "glm-ocr",
        file: "GLM-OCR-Q8_0.gguf",
        bytes: 950_433_408,
        sha256: "45bc244a6446aff850521dc41f18bc8d7105ad5f0c2c8c28af04e7cc4f4d50b1",
        source: GLM,
        languages: &[],
        pair: Some(&GLM_ENCODER),
        memory: Some(MemoryRequirement::new(2.5, 8, true)),
    },
    ModelFile {
        id: "soma-1x-lite",
        file: "Soma-1X-lite-Q8_0.gguf",
        bytes: 2_012_011_264,
        sha256: "389ee2aa6aa08f22b701f8fe7c208d5de94e44950a0ce6c6ef95e175de8cb901",
        source: SOMA,
        languages: &[],
        pair: Some(&SOMA_ENCODER),
        memory: Some(MemoryRequirement::new(3.6, 8, true)),
    },
];

pub static VISION: ModelSet = ModelSet {
    files: &VISION_MODELS,
    companion: None,
};

/// How a model's answer reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading {
    /// Blocks of Markdown, each after a placeholder giving its kind and its box on the page,
    /// in thousandths: `![text](80,175,920,225)`.
    Grounded,
    /// XML layout blocks in reading order: `<block label="..." box="x0 y0 x1 y1">…</block>` on a
    /// 0–1000 grid (Soma-1X Lite).
    Blocks,
    /// Markdown for the whole page.
    Plain,
}

/// How one model is asked to read a page: the fixed instruction it was trained with (they take
/// no other), how its answer reads, and the size of image it reads best.
#[derive(Debug)]
pub(super) struct Recipe {
    pub model: &'static str,
    pub prompt: &'static str,
    /// Optional fixed system prompt passed through `-sys` (CLI) or `role: system` (server).
    pub system_prompt: Option<&'static str>,
    /// Optional Jinja chat template passed through `--chat-template` on the CLI fallback.
    pub chat_template: Option<&'static str>,
    pub reading: Reading,
    /// The longest side of the page image sent, in pixels. The engine resizes larger images to
    /// what the model's encoder takes anyway; sending them smaller saves the time.
    pub max_side: u32,
    /// The most tokens the page image may take (`--image-max-tokens`): as many as a page of
    /// `max_side` makes, so the engine never makes it smaller. llama.cpp 1.2.0 caps an image at
    /// 2,116 tokens unless told otherwise, where b12110 let GLM-OCR take 4,096 and LightOnOCR-3
    /// as many as its longest side gave; with this the page is read at the size it was
    /// (docs/decisions/2026-12-17-llama-cpp-1-2-0.md).
    pub image_max_tokens: u32,
    /// The most tokens this model's answer may run to (`-n` / `max_tokens`).
    pub max_tokens: u32,
    /// Context window (`-c`): room for any system prompt, the page image's tokens and `max_tokens`.
    pub context: u32,
    pub quantisation: &'static str,
    /// The graphics builds it reads correctly with, in the order tried. LightOnOCR-3's image
    /// encoder reads wrongly on the Adreno through OpenCL, GLM-OCR's correctly
    /// (docs/decisions/2026-11-06-ocr-graphics-processor.md).
    pub graphics: &'static [Backend],
}

/// The most a page's answer may run to. A dense newspaper page in French is about 4,000 tokens;
/// a page that reaches this is marked as cut short.
const MAX_TOKENS: u32 = 6144;
/// Room for the page image's tokens (up to 3,025 for LightOnOCR's encoder, 4,096 for GLM-OCR's:
/// `image_max_tokens`) and the answer.
const CONTEXT: u32 = 10_240;

pub(super) const RECIPES: [Recipe; 4] = [
    // LightOn's own advice: pages at about 1540 pixels on their longest side. Its encoder
    // (`lightonocr`) makes a token of 28 pixels square (patches of 14, merged two by two), and
    // its preprocessing keeps the longest side at 1540, so a page takes at most 55 × 55 tokens.
    Recipe {
        model: "lightonocr-3-1b",
        prompt: "grounding",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Grounded,
        max_side: 1540,
        image_max_tokens: 55 * 55,
        max_tokens: MAX_TOKENS,
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
    // LightOnOCR-3 4B (Qwen3.5 vision, 16×16 patches with 2×2 merge = 32 px square per token):
    // at LightOn's 1540 px long edge a page takes at most 49 × 49 = 2,401 visual tokens, well
    // inside 55 × 55 = 3,025. Uses `--reasoning off` on `llama-server` to suppress Qwen3.5's
    // thinking wrapper while keeping `grounding` block coordinates intact.
    Recipe {
        model: "lightonocr-3-4b",
        prompt: "grounding",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Grounded,
        max_side: 1540,
        image_max_tokens: 55 * 55,
        max_tokens: MAX_TOKENS,
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
    // GLM-OCR's encoder (`glm4v`) also makes a token of 28 pixels square; a page of 1800 pixels
    // takes up to 64 × 64 tokens, the 4,096 its preprocessing allowed in b12110.
    Recipe {
        model: "glm-ocr",
        prompt: "Text Recognition:",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Plain,
        max_side: 1800,
        image_max_tokens: 64 * 64,
        max_tokens: MAX_TOKENS,
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan, Backend::OpenCl],
    },
    // Soma-1X Lite (Qwen3.5-2B): 16×16 patches with 2×2 merge = 32 px square per token. At
    // Amini's recommended 1792 px long edge, a page takes at most 56 × 56 = 3,136 visual tokens;
    // the 4.9 KB system prompt takes ~1,200 tokens, so a 12,288 context leaves full room for
    // MAX_TOKENS (6,144) of <block> markup.
    Recipe {
        model: "soma-1x-lite",
        prompt: "Parse the page into layout blocks with their text.",
        system_prompt: Some(SOMA_SYSTEM_PROMPT),
        chat_template: Some(SOMA_CHAT_TEMPLATE),
        reading: Reading::Blocks,
        max_side: 1792,
        image_max_tokens: 56 * 56,
        max_tokens: MAX_TOKENS,
        context: 12_288,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
];

pub(super) fn recipe(model: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.model == model)
}
