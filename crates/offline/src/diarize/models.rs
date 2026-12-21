//! The two pinned ONNX models speaker diarisation downloads, and how provenance names them.

use crate::hardware::MemoryRequirement;
use crate::models::{ModelFile, ModelSet};

/// Model id shown in Settings › Offline models and carried in `JobHold::NotDownloaded`.
pub const DIARISER_ID: &str = "speaker-diarisation";

/// Provenance label naming the two pinned ONNX weights.
pub const DIARISATION_PROVENANCE_MODEL: &str =
    "pyannote-segmentation-3.0 + wespeaker-voxceleb-resnet34-LM";

/// `k2-fsa` ONNX conversion of `pyannote/segmentation-3.0` (MIT, CNRS).
const SEGMENTATION_REPO: &str = "https://huggingface.co/csukuangfj/sherpa-onnx-pyannote-segmentation-3-0/resolve/9403a6902bb58e3d5ae8c7e77c3422de279db2e0";
/// Official WeSpeaker ONNX export of `wespeaker-voxceleb-resnet34-LM` (CC-BY-4.0).
const EMBEDDING_REPO: &str = "https://huggingface.co/Wespeaker/wespeaker-voxceleb-resnet34-LM/resolve/f0c48c298fd835726c27956a5d617bad7115627e";

/// Segmentation ONNX model, paired with the WeSpeaker embedding model below.
pub const SEGMENTATION_MODEL: ModelFile = ModelFile {
    id: "pyannote-segmentation-3.0",
    file: "model.onnx",
    bytes: 5_992_913,
    sha256: "220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079",
    source: SEGMENTATION_REPO,
    languages: &[],
    pair: None,
    memory: None,
};

/// The downloadable speaker-labelling entry: WeSpeaker ResNet34-LM paired with
/// `pyannote-segmentation-3.0` (downloaded, sized, verified, and removed as one unit).
pub static DIARISATION_MODELS: [ModelFile; 1] = [ModelFile {
    id: DIARISER_ID,
    file: "voxceleb_resnet34_LM.onnx",
    bytes: 26_530_309,
    sha256: "7bb2f06e9df17cdf1ef14ee8a15ab08ed28e8d0ef5054ee135741560df2ec068",
    source: EMBEDDING_REPO,
    languages: &[],
    pair: Some(&SEGMENTATION_MODEL),
    // The pair together, on the processor: stated as every other model states its own, so the
    // list of offline models says of it what it says of them (it fits, on any computer Kalamu
    // runs on).
    memory: Some(MemoryRequirement::new(0.5, 4, false)),
}];

pub static DIARISATION: ModelSet = ModelSet {
    files: &DIARISATION_MODELS,
    companion: None,
};

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn model_set_pins_valid_hashes_and_pair() {
        assert_eq!(DIARISATION_MODELS.len(), 1);
        let main = &DIARISATION_MODELS[0];
        assert_eq!(main.id, DIARISER_ID);
        let pair = main.pair.unwrap();
        for file in [main, pair] {
            assert_eq!(file.sha256.len(), 64, "{}", file.id);
            assert!(
                file.sha256.chars().all(|c| c.is_ascii_hexdigit()),
                "{}",
                file.id
            );
            assert!(file.bytes > 1_000_000, "{}", file.id);
        }
    }
}
