//! The offline engines' model files as both shells manage them (Settings › *Offline*, and
//! `kalamu-cli offline`): which engine a file is, every download stopped at once, and the
//! graphics processors offered. The downloads themselves, from their pinned sources with their
//! sizes and SHA-256 checked, are `kalamu_offline`'s ([`ModelManager`]).

use std::collections::BTreeMap;

use kalamu_offline::{EngineName, HardwareProfile, ModelManager, ModelUsability, estimate_model};

use super::providers::Offline;

/// One engine inside Kalamu, as Settings and the command line list it.
pub struct Engine<'a> {
    /// The name both shells know it by.
    pub name: EngineName,
    /// Its files.
    pub models: &'a ModelManager,
    /// Whether this copy of Kalamu carries the program it runs with; true for one built in.
    pub available: bool,
}

/// Every engine, in the order Settings lists them: the one list both shells read.
pub fn engines(offline: &Offline) -> Vec<Engine<'_>> {
    let engine = |name, models, available| Engine {
        name,
        models,
        available,
    };
    let mut engines = vec![engine(EngineName::Whisper, &offline.models, true)];
    engines.extend(
        offline
            .transcribers
            .iter()
            .map(|t| engine(t.family().engine, t.models(), t.available())),
    );
    engines.extend([
        engine(EngineName::Diarisation, offline.diarizer.models(), true),
        engine(EngineName::Tesseract, &offline.tessdata, true),
        engine(
            EngineName::Ocr,
            offline.vision.models(),
            offline.vision.available(),
        ),
        engine(
            EngineName::Language,
            offline.llm.models(),
            offline.llm.available(),
        ),
        engine(
            EngineName::Decision,
            &offline.decisions,
            offline.llm.decides(),
        ),
        engine(
            EngineName::Embedding,
            offline.embedder.models(),
            offline.embedder.available(),
        ),
    ]);
    engines
}

/// The files of the engine `id` belongs to or, failing that, Whisper's, which report an unknown
/// id.
pub fn manager<'a>(offline: &'a Offline, id: &str) -> &'a ModelManager {
    engines(offline)
        .into_iter()
        .map(|engine| engine.models)
        .find(|models| models.find(id).is_some())
        .unwrap_or(&offline.models)
}

/// Stops the download under way, whichever engine's it is.
pub fn cancel_downloads(offline: &Offline) {
    for engine in engines(offline) {
        engine.models.cancel_download();
    }
}

/// Detected memory/GPU profile and traffic-light usability estimates (good / tight / unlikely)
/// for every offline model Kalamu manages, shared by Settings › *Offline* and `kalamu-cli offline`.
pub fn hardware_and_usability(
    offline: &Offline,
) -> (HardwareProfile, BTreeMap<String, ModelUsability>) {
    let hardware = offline.llama.hardware();
    let mut usability = BTreeMap::new();
    for engine in engines(offline) {
        for model in engine.models.list() {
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
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn every_engine_s_folder_counts_as_models_in_storage() {
        let data = tempfile::tempdir().unwrap();
        let offline = crate::providers::offline(data.path(), &[], false, None);
        let engines = engines(&offline);
        assert_eq!(engines.len(), 9);
        for engine in engines {
            let folder = engine.models.dir().strip_prefix(data.path()).unwrap();
            assert_eq!(
                kalamu_storage::part_of(&folder.join("model.gguf")),
                kalamu_storage::Part::Models,
                "{}",
                engine.name
            );
        }
    }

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
