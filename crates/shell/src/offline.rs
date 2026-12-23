//! The offline engines' model files as both shells manage them (Settings › *Offline*, and
//! `kalamu-cli offline`): which engine a file is, every download stopped at once, and the
//! graphics processors offered. The downloads themselves, from their pinned sources with their
//! sizes and SHA-256 checked, are `kalamu_offline`'s ([`ModelManager`]).

use std::collections::BTreeMap;

use kalamu_offline::{HardwareProfile, ModelManager, ModelUsability, estimate_model};

use super::providers::Offline;

/// Each engine's files, in the order Settings lists them, by the name the command line gives
/// each engine.
pub fn engines(offline: &Offline) -> [(&'static str, &ModelManager); 9] {
    [
        ("whisper", &offline.models),
        ("cohere", offline.cohere.models()),
        ("gigaam", offline.gigaam.models()),
        ("diarisation", offline.diarizer.models()),
        ("tesseract", &offline.tessdata),
        ("ocr", offline.vision.models()),
        ("language", offline.llm.models()),
        ("decision", &offline.decisions),
        ("embedding", offline.embedder.models()),
    ]
}

/// The engine whose file `id` is: Tesseract's language data, Cohere Transcribe 2's, GigaAM's or
/// the diarisation's, an OCR, language, decision or embedding model or, failing those, Whisper's models,
/// which report an unknown id.
pub fn manager<'a>(offline: &'a Offline, id: &str) -> &'a ModelManager {
    engines(offline)
        .into_iter()
        .skip(1)
        .find(|(_, manager)| manager.find(id).is_some())
        .map_or(&offline.models, |(_, manager)| manager)
}

/// Stops the download under way, whichever engine's it is.
pub fn cancel_downloads(offline: &Offline) {
    for (_, manager) in engines(offline) {
        manager.cancel_download();
    }
}

/// Detected memory/GPU profile and traffic-light usability estimates (good / tight / unlikely)
/// for every offline model Kalamu manages, shared by Settings › *Offline* and `kalamu-cli offline`.
pub fn hardware_and_usability(
    offline: &Offline,
) -> (HardwareProfile, BTreeMap<String, ModelUsability>) {
    let hardware = offline.llama.hardware();
    let mut usability = BTreeMap::new();
    for (_, manager) in engines(offline) {
        for model in manager.list() {
            if let Some(fit) = estimate_model(&hardware, &model.id) {
                usability.insert(model.id, fit);
            }
        }
    }
    (hardware, usability)
}

/// The graphics processors Settings offers: the llama.cpp builds' in their order, then those
/// only Whisper's helper lists, each name once.
pub fn graphics_choices(llama: Vec<String>, whisper: Vec<String>) -> Vec<String> {
    let mut names = llama;
    for name in whisper {
        if !names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
            names.push(name);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_graphics_processor_is_offered_once_in_kalamu_s_order() {
        let names = |list: &[&str]| list.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            graphics_choices(
                names(&["NVIDIA GeForce RTX 4070", "AMD Radeon RX 6600"]),
                names(&[
                    "NVIDIA GeForce RTX 4070",
                    "AMD Radeon RX 6600",
                    "Intel(R) Arc(TM) A380 Graphics"
                ]),
            ),
            names(&[
                "NVIDIA GeForce RTX 4070",
                "AMD Radeon RX 6600",
                "Intel(R) Arc(TM) A380 Graphics"
            ])
        );
        assert_eq!(
            graphics_choices(Vec::new(), names(&["AMD Radeon RX 6600"])),
            names(&["AMD Radeon RX 6600"])
        );
        assert!(graphics_choices(Vec::new(), Vec::new()).is_empty());
    }
}
