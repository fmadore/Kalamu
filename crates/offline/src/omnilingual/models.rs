//! Omnilingual ASR's files, pinned, and the languages of the catalogue it transcribes.

use crate::hardware::MemoryRequirement;
use crate::models::{ModelFile, ModelSet, VAD};

/// `k2-fsa`'s conversion to ONNX, its weights in 8 bits, of Meta's `omniASR_CTC_1B_v2` (Apache 2.0).
const REPO: &str = "https://huggingface.co/csukuangfj2/sherpa-onnx-omnilingual-asr-1600-languages-1B-ctc-v2-int8-2026-02-05/resolve/5243e02858d1428b8fbeeb5f7f1cc6fccf4d9433";

/// The version provenance names.
pub(super) const VERSION: &str = "omniASR_CTC_1B_v2-int8";

/// The languages of the catalogue it transcribes: all but Sotho, which it was not trained on, and
/// the older Hebrew print, which no one speaks.
pub const LANGUAGES: [&str; 89] = [
    "en", "fr", "ar", "de", "pt", "es", "it", "nl", "ha", "yo", "ig", "ff", "wo", "bm", "dyu",
    "mos", "ee", "fon", "tw", "dje", "kdh", "kbp", "gej", "ajg", "bba", "ddn", "gux", "bci", "snk",
    "ses", "kr", "mnk", "srr", "dag", "sus", "kri", "pcm", "sw", "so", "am", "ln", "zu", "xh",
    "af", "rw", "ny", "sg", "mg", "sn", "lg", "luo", "ki", "rn", "om", "ti", "tn", "bem", "kab",
    "fa", "tr", "ur", "hi", "ru", "pl", "zh", "ja", "ko", "vi", "id", "ms", "he", "el", "la", "kk",
    "ky", "uz", "uz-cyrl", "tg", "tk", "ug", "mn", "ps", "az", "tt", "ba", "hy", "ka", "be", "ro",
];

/// The characters the model writes, in the order of its answer's scores.
const CHARACTERS: ModelFile = ModelFile {
    id: "omnilingual-asr-characters",
    file: "tokens.txt",
    source: REPO,
    bytes: 90_630,
    sha256: "7d99997ef207ff14c2cfe825f2aa037528ea250113cc3c6392bfe49326884ba6",
    languages: &[],
    pair: None,
    memory: None,
};

pub const OMNILINGUAL_MODELS: [ModelFile; 1] = [ModelFile {
    id: "omnilingual-asr-1b",
    file: "model.int8.onnx",
    source: REPO,
    bytes: 1_032_239_439,
    sha256: "8af72da192fc2c8567c328d4f8059bdf47f182a0369077893c295ef39740c637",
    languages: &[],
    pair: Some(&CHARACTERS),
    memory: Some(MemoryRequirement::new(2.0, 8, false)),
}];

/// Omnilingual ASR's model, with Silero VAD so that silent passages are skipped even when Whisper
/// has never been downloaded.
pub static OMNILINGUAL: ModelSet = ModelSet {
    files: &OMNILINGUAL_MODELS,
    companion: Some(&VAD),
};
