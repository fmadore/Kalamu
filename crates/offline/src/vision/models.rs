//! The offline OCR models: their files, pinned, how each one is asked and how its answer is read.

use crate::device::Backend;
use crate::hardware::MemoryRequirement;
use crate::llama::PageSize;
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

/// LightOnOCR-3 1B fine-tuned on whole pages of German handwriting, most of 1820 to 1880, by
/// Bernd Straub (CC BY-SA 4.0), in the author's own conversion.
const GERMAN: &str = "https://huggingface.co/b-straub/LightOnOCR-3-1B-Historic-German-Handwriting/resolve/88e5812e76894e89d95595ba67f5111661407726";
/// Nuqta OCR 0.8B, printed Arabic with the vowel marks the page has (Apache 2.0), in its authors'
/// own conversion. The 4B reads print no better and takes twice as long
/// (docs/decisions/2026-12-23-specialist-ocr-models.md).
const NUQTA: &str = "https://huggingface.co/SalahALHaismawi/Nuqta-Arabic-OCR-0.8B-GGUF/resolve/65f1372ac46f891145b453606af0659fd87e5913";
/// Qwen3-VL 2B fine-tuned on Urdu in Nastaliq (Apache 2.0), in its author's own conversion.
const URDU: &str = "https://huggingface.co/OmgItsAmmer/urdu-nastaliq-ocr-qwen3vl-2b-GGUF/resolve/09159ffbbd0d5b0efb63d832651136ea8d6ee3fd";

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

static GERMAN_ENCODER: ModelFile = ModelFile {
    id: "german-handwriting-1b-encoder",
    file: "mmproj-bf16.gguf",
    bytes: 828_905_408,
    sha256: "419421b9b894e7794e856087f729f7243ddbb3729db25dacda30525be60f545d",
    source: GERMAN,
    languages: &[],
    pair: None,
    memory: None,
};

static NUQTA_ENCODER: ModelFile = ModelFile {
    id: "nuqta-ocr-0.8b-encoder",
    file: "nuqta-ocr-0.8b-mmproj-f16.gguf",
    bytes: 204_986_688,
    sha256: "ca24aaf3a572147676411ba661f754eeadb66aa1daf8d133dc001e556370ed41",
    source: NUQTA,
    languages: &[],
    pair: None,
    memory: None,
};

static URDU_ENCODER: ModelFile = ModelFile {
    id: "urdu-nastaliq-2b-encoder",
    file: "urdu-ocr-2b-v3-mmproj-f16.gguf",
    bytes: 819_394_912,
    sha256: "f282698dbe50a592029cdb1f5a7eace8894936891848aa978912c180c5d48249",
    source: URDU,
    languages: &[],
    pair: None,
    memory: None,
};

/// The models, each with its image encoder. `id` is the model id in the catalogue.
pub static VISION_MODELS: [ModelFile; 7] = [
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
    ModelFile {
        id: "german-handwriting-1b",
        file: "text-q8_0.gguf",
        bytes: 639_443_296,
        sha256: "94c54222e13e26a94a653fa157d329960e5783286cb198ac4e809fef59a2d681",
        source: GERMAN,
        languages: &[],
        pair: Some(&GERMAN_ENCODER),
        memory: Some(MemoryRequirement::new(3.5, 8, true)),
    },
    ModelFile {
        id: "nuqta-ocr-0.8b",
        file: "nuqta-ocr-0.8b-Q8_0.gguf",
        bytes: 872_607_744,
        sha256: "9e668a31aaaa0262134737262298d53f8240f390004f5ff72270334acc90532c",
        source: NUQTA,
        languages: &[],
        pair: Some(&NUQTA_ENCODER),
        memory: Some(MemoryRequirement::new(2.0, 8, true)),
    },
    ModelFile {
        id: "urdu-nastaliq-2b",
        file: "urdu-ocr-2b-v3-Q8_0.gguf",
        bytes: 1_834_427_616,
        sha256: "569cf9a54485a02b8731d31aaddff625980c8d2d30217c66d5b0bdd97455802b",
        source: URDU,
        languages: &[],
        pair: Some(&URDU_ENCODER),
        memory: Some(MemoryRequirement::new(4.4, 8, true)),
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
    /// The page as it is written, a line for a line, with a sign of its own for a line break
    /// inside a table's cell.
    Lines,
}

/// How much less likely a word just written is made, for a model that otherwise writes the same
/// words over and over on a page it reads badly.
#[derive(Debug, Clone, Copy)]
pub(super) struct Repeats {
    pub penalty: f64,
    /// How many of the last tokens count as just written.
    pub window: u32,
}

/// How one model is asked to read a page: the fixed instruction it was trained with (they take
/// no other), how its answer reads, and the size of image it reads best.
#[derive(Debug)]
pub(super) struct Recipe {
    pub model: &'static str,
    /// Empty for a model that is given the page and nothing else.
    pub prompt: &'static str,
    /// Optional fixed system prompt passed through `-sys` (CLI) or `role: system` (server).
    pub system_prompt: Option<&'static str>,
    /// Optional Jinja chat template passed through `--chat-template` on the CLI fallback.
    pub chat_template: Option<&'static str>,
    pub reading: Reading,
    /// The size the page image is sent at. The engine resizes larger images to what the model's
    /// encoder takes anyway; sending them smaller saves the time.
    pub size: PageSize,
    /// The most tokens the page image may take (`--image-max-tokens`): as many as a page of
    /// `size` makes, so the engine never makes it smaller. llama.cpp 1.2.0 caps an image at
    /// 2,116 tokens unless told otherwise, where b12110 let GLM-OCR take 4,096 and LightOnOCR-3
    /// as many as its longest side gave; with this the page is read at the size it was
    /// (docs/decisions/2026-12-17-llama-cpp-1-2-0.md).
    pub image_max_tokens: u32,
    /// The most tokens this model's answer may run to (`-n` / `max_tokens`).
    pub max_tokens: u32,
    /// Against words written over and over, where its authors ask for it.
    pub repeats: Option<Repeats>,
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

pub(super) const RECIPES: [Recipe; 7] = [
    // LightOn's own advice: pages at about 1540 pixels on their longest side. Its encoder
    // (`lightonocr`) makes a token of 28 pixels square (patches of 14, merged two by two), and
    // its preprocessing keeps the longest side at 1540, so a page takes at most 55 × 55 tokens.
    Recipe {
        model: "lightonocr-3-1b",
        prompt: "grounding",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Grounded,
        size: PageSize::Longest(1540),
        image_max_tokens: 55 * 55,
        max_tokens: MAX_TOKENS,
        repeats: None,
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
        size: PageSize::Longest(1540),
        image_max_tokens: 55 * 55,
        max_tokens: MAX_TOKENS,
        repeats: None,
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
        size: PageSize::Longest(1800),
        image_max_tokens: 64 * 64,
        max_tokens: MAX_TOKENS,
        repeats: None,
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
        size: PageSize::Longest(1792),
        image_max_tokens: 56 * 56,
        max_tokens: MAX_TOKENS,
        repeats: None,
        context: 12_288,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
    // The German handwriting model takes the page alone, at LightOnOCR-3's size, and keeps its
    // author's guard against runaway pages: a penalty over the last twenty tokens only, which
    // leaves a form's repeated words alone.
    Recipe {
        model: "german-handwriting-1b",
        prompt: "",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Lines,
        size: PageSize::Longest(1540),
        image_max_tokens: 55 * 55,
        max_tokens: MAX_TOKENS,
        repeats: Some(Repeats {
            penalty: 1.1,
            window: 20,
        }),
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
    // Nuqta was trained on pages of 2.4 megapixels, and a small scan sent as it is costs it many
    // words. At 32 pixels square a token, such a page takes about 2,350.
    Recipe {
        model: "nuqta-ocr-0.8b",
        prompt: "Transcribe the Arabic text in this image exactly as written. Include only the diacritics (tashkeel) that are visible in the image.",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Plain,
        size: PageSize::Page(2_400_000),
        image_max_tokens: 64 * 64,
        max_tokens: MAX_TOKENS,
        repeats: None,
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
    // Nastaliq's letters are small for their line: a cutting under 1.6 megapixels is made larger
    // so that a letter fills more than one of the encoder's squares of 32 pixels.
    Recipe {
        model: "urdu-nastaliq-2b",
        prompt: "Read the Urdu text in this image and write it out exactly, in Urdu script. Keep the original words and punctuation. Output only the text, nothing else.",
        system_prompt: None,
        chat_template: None,
        reading: Reading::Plain,
        size: PageSize::Between(1_600_000, 2_400_000),
        image_max_tokens: 64 * 64,
        max_tokens: MAX_TOKENS,
        repeats: Some(Repeats {
            penalty: 1.05,
            window: 64,
        }),
        context: CONTEXT,
        quantisation: "Q8_0",
        graphics: &[Backend::Vulkan],
    },
];

pub(super) fn recipe(model: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|r| r.model == model)
}
