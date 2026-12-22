//! The models Kalamu suggests downloading to Ollama on this computer (#374), or to a server the
//! researcher said leads to another computer, such as one reached through an SSH tunnel (#502):
//! a short list
//! shipped with the app in a file of its own (`ollama_suggested.json`), beside the catalogue
//! and never part of it. The downloaded catalogue may not name a server of one's own, and this
//! list names none: it names models by Ollama's names, each with the tasks it is suggested for,
//! its download size and the memory of a computer it is suggested for, a recommendation rather
//! than a measurement. A suggestion promises nothing: the model earns each task in its trial
//! once downloaded, as every model of a server does.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The list, as the app ships it.
pub const OLLAMA_SUGGESTED: &str = include_str!("../../ollama_suggested.json");

/// What a suggested model is suggested for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SuggestedTask {
    /// Text extraction from pages: the model reads pictures.
    ReadPages,
    /// Analyses, corrections and translations of text: the model fills a form.
    Analyse,
    /// The search by meaning, the documents' neighbours and their map: an embedding model.
    SearchByMeaning,
    /// Quick decisions: closed questions answered with probabilities (`/v1/systemone`).
    QuickDecision,
}

/// A model suggested for Ollama on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SuggestedModel {
    /// Ollama's name for it, with its tag (`gemma4:e2b`, `embeddinggemma-2:270m`).
    pub id: String,
    pub tasks: Vec<SuggestedTask>,
    /// What Ollama downloads, said before the download starts; none where unknown.
    #[serde(default)]
    #[ts(type = "number | null")]
    pub download_bytes: Option<u64>,
    /// The memory, in GB, of a computer the model is suggested for, that much or more; none
    /// where nothing is recommended. A recommendation, not a requirement Kalamu measured.
    #[serde(default)]
    pub for_memory_gb: Option<u32>,
    /// It thinks before it answers, and cannot be told not to: slower. False where that is not
    /// known.
    #[serde(default)]
    pub thinks: bool,
}

#[derive(Deserialize)]
struct List {
    models: Vec<SuggestedModel>,
}

/// A suggested model as the server it would go to is offered it: whether it fits the memory
/// known of that server ([`fits_memory`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Suggestion {
    pub model: SuggestedModel,
    /// It is suggested for that much memory or less; none where the memory is not known (Kalamu
    /// never reads this computer's, and Ollama's API does not report a server's) or the list
    /// recommends nothing.
    pub fits: Option<bool>,
}

/// What the server form and `kalamu-cli ollama` are told of the models to download: where they
/// would go, the memory known there, and the suggestions not already on the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OllamaSuggestions {
    /// The server is on another computer: the model goes to the server's disk, and its memory
    /// is the researcher's figure or unknown.
    pub another_computer: bool,
    /// The memory the suggestions were chosen for, in GB: the figure typed for a server on
    /// another computer, within [`super::SERVER_MEMORY_GB`]; none for this computer, whose
    /// memory Kalamu does not read.
    pub memory_gb: Option<u32>,
    pub models: Vec<Suggestion>,
}

/// THE rule a suggested model is chosen by, for this computer or a server alike: it fits when
/// the memory it is suggested for is no more than `memory_gb`. None when the memory is not known
/// or the list recommends no memory for it.
pub fn fits_memory(model: &SuggestedModel, memory_gb: Option<u32>) -> Option<bool> {
    Some(model.for_memory_gb? <= memory_gb?)
}

/// The suggestions for a server holding `present`, chosen for `memory_gb` by [`fits_memory`]:
/// those that fit first, each group in the list's order. `another_computer` is the server's
/// box; a memory outside [`super::SERVER_MEMORY_GB`], or given for this computer, counts as
/// unknown.
pub fn ollama_suggestions(
    present: &[String],
    another_computer: bool,
    memory_gb: Option<u32>,
) -> OllamaSuggestions {
    let memory_gb = memory_gb
        .filter(|_| another_computer)
        .filter(|gb| super::SERVER_MEMORY_GB.contains(gb));
    let mut models: Vec<Suggestion> = ollama_suggested_without(present)
        .into_iter()
        .map(|model| Suggestion {
            fits: fits_memory(&model, memory_gb),
            model,
        })
        .collect();
    // Stable: what fits first, then what is not known, then what does not.
    models.sort_by_key(|s| match s.fits {
        Some(true) => 0,
        None => 1,
        Some(false) => 2,
    });
    OllamaSuggestions {
        another_computer,
        memory_gb,
        models,
    }
}

/// The suggested models, in the list's order; none if the list shipped cannot be read, which
/// a test rules out.
pub fn ollama_suggested() -> Vec<SuggestedModel> {
    serde_json::from_str::<List>(OLLAMA_SUGGESTED)
        .map(|list| list.models)
        .unwrap_or_default()
}

/// The suggested models not already among `present`, the models the server lists: a model on
/// the server is never offered again.
pub fn ollama_suggested_without(present: &[String]) -> Vec<SuggestedModel> {
    ollama_suggested()
        .into_iter()
        .filter(|s| !present.iter().any(|p| same_model(p, &s.id)))
        .collect()
}

/// The suggested model `id` names; none for a model not on the list, which Kalamu does not
/// download.
pub fn ollama_suggestion(id: &str) -> Option<SuggestedModel> {
    ollama_suggested()
        .into_iter()
        .find(|s| same_model(id, &s.id))
}

/// Whether two of Ollama's names are the same model: a name without a tag is its `latest`,
/// and case does not count.
fn same_model(a: &str, b: &str) -> bool {
    fn tagged(name: &str) -> String {
        let name = name.trim().to_lowercase();
        if name
            .rsplit('/')
            .next()
            .is_some_and(|last| last.contains(':'))
        {
            name
        } else {
            format!("{name}:latest")
        }
    }
    tagged(a) == tagged(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_shipped_is_read_whole_and_names_a_model_for_each_task() {
        let list = ollama_suggested();
        assert!(!list.is_empty());
        for task in [
            SuggestedTask::ReadPages,
            SuggestedTask::Analyse,
            SuggestedTask::SearchByMeaning,
            SuggestedTask::QuickDecision,
        ] {
            assert!(list.iter().any(|s| s.tasks.contains(&task)), "{task:?}");
        }
        for model in &list {
            assert!(model.id.contains(':'), "{} has its tag", model.id);
            assert!(!model.tasks.is_empty(), "{}", model.id);
        }
        // The list is no catalogue: it names no provider, no server and no address.
        assert!(!OLLAMA_SUGGESTED.contains("\"provider"));
        assert!(!OLLAMA_SUGGESTED.contains("http"));
    }

    #[test]
    fn a_model_on_the_server_is_not_offered_again_whatever_its_tag_or_case() {
        let all = ollama_suggested().len();
        assert_eq!(ollama_suggested_without(&[]).len(), all);
        let left = ollama_suggested_without(&["EmbeddingGemma-2:270M".into(), "Gemma4:E2B".into()]);
        assert_eq!(left.len(), all - 2);
        assert!(left.iter().all(|s| s.id != "gemma4:e2b"));
        // Another size of the same family is another model.
        assert_eq!(ollama_suggested_without(&["gemma4:e4b".into()]).len(), all);
    }

    #[test]
    fn the_first_embeddinggemma_on_the_server_still_leaves_version_2_offered() {
        // embeddinggemma and embeddinggemma-2 are two models: having the first, under any of
        // its names, neither hides the second nor is taken for it.
        for first in [
            "embeddinggemma",
            "embeddinggemma:latest",
            "embeddinggemma:300m",
        ] {
            let left = ollama_suggested_without(&[first.into()]);
            assert!(
                left.iter().any(|s| s.id == "embeddinggemma-2:270m"),
                "{first}"
            );
            assert_eq!(ollama_suggestion(first), None, "{first}");
        }
        // Having version 2 under the suggested tag counts as having it.
        let left = ollama_suggested_without(&["embeddinggemma-2:270m".into()]);
        assert!(left.iter().all(|s| s.id != "embeddinggemma-2:270m"));
        // Another tag of version 2 is another model, as another size of any family is: 570m
        // reads audio and is three times the download, and its latest (740m) reads images; even
        // a tag naming the same weights (270m-q8_0-text) is not taken for the suggestion, since
        // Kalamu compares names and never asks the registry what a tag holds.
        for other in [
            "embeddinggemma-2",
            "embeddinggemma-2:latest",
            "embeddinggemma-2:570m",
            "embeddinggemma-2:270m-q8_0-text",
        ] {
            let left = ollama_suggested_without(&[other.into()]);
            assert!(
                left.iter().any(|s| s.id == "embeddinggemma-2:270m"),
                "{other}"
            );
            assert_eq!(ollama_suggestion(other), None, "{other}");
        }
    }

    #[test]
    fn only_a_model_on_the_list_is_found() {
        assert_eq!(
            ollama_suggestion("EmbeddingGemma-2:270m").map(|s| s.id),
            Some("embeddinggemma-2:270m".into())
        );
        // The first EmbeddingGemma was suggested until #507: no longer.
        assert_eq!(ollama_suggestion("embeddinggemma:latest"), None);
        assert!(ollama_suggestion("gemma4:12b").is_some());
        assert_eq!(
            ollama_suggestion("nemotron-3.5-decision:8b").map(|s| s.tasks),
            Some(vec![SuggestedTask::QuickDecision])
        );
        assert_eq!(
            ollama_suggestion("mistral-5-nano:95b-a7b").map(|s| (s.tasks, s.thinks)),
            Some((vec![SuggestedTask::Analyse], true))
        );
        // A model of the earlier list is no longer suggested.
        assert_eq!(ollama_suggestion("gemma3:4b"), None);
        assert_eq!(ollama_suggestion("llama3.1:405b"), None);
        assert_eq!(ollama_suggestion(""), None);
    }

    #[test]
    fn a_model_fits_a_memory_by_one_rule_and_an_unknown_memory_recommends_none() {
        let list = ollama_suggested();
        let small = list
            .iter()
            .find(|s| s.for_memory_gb == Some(8))
            .unwrap_or_else(|| panic!("one for 8 GB"));
        let large = list
            .iter()
            .find(|s| s.for_memory_gb == Some(64))
            .unwrap_or_else(|| panic!("one for 64 GB"));
        assert_eq!(fits_memory(small, Some(8)), Some(true));
        assert_eq!(fits_memory(large, Some(32)), Some(false));
        assert_eq!(fits_memory(large, Some(128)), Some(true));
        assert_eq!(fits_memory(large, None), None);

        // This computer: its memory is never read, whatever is handed in.
        let here = ollama_suggestions(&[], false, Some(128));
        assert_eq!(here.memory_gb, None);
        assert!(here.models.iter().all(|s| s.fits.is_none()));
        assert_eq!(here.models.len(), list.len());
        // A server on another computer, its memory unknown: listed, nothing recommended.
        let unknown = ollama_suggestions(&[], true, None);
        assert!(unknown.another_computer && unknown.memory_gb.is_none());
        assert!(unknown.models.iter().all(|s| s.fits.is_none()));
        // Its memory typed: chosen for it, what fits first.
        let known = ollama_suggestions(&[], true, Some(16));
        assert_eq!(known.memory_gb, Some(16));
        assert_eq!(known.models.len(), list.len());
        assert!(known.models[0].fits == Some(true));
        assert!(
            known
                .models
                .iter()
                .filter(|s| s.model.for_memory_gb.is_some_and(|gb| gb > 16))
                .all(|s| s.fits == Some(false))
        );
        // A figure that is no computer's is no memory.
        assert_eq!(ollama_suggestions(&[], true, Some(0)).memory_gb, None);
    }

    #[test]
    fn names_are_compared_with_their_tag() {
        assert!(same_model("embeddinggemma", "embeddinggemma:latest"));
        // A name that begins another is not that model.
        assert!(!same_model("embeddinggemma", "embeddinggemma-2"));
        assert!(!same_model(
            "embeddinggemma:latest",
            "embeddinggemma-2:latest"
        ));
        assert!(!same_model(
            "embeddinggemma-2:270m",
            "embeddinggemma-2:570m"
        ));
        assert!(same_model("hf.co/org/model", "hf.co/org/model:latest"));
        assert!(same_model(
            "hf.co/org/model:Q4_K_M",
            "HF.CO/org/model:q4_k_m"
        ));
        assert!(!same_model("gemma3", "gemma3:4b"));
    }
}
