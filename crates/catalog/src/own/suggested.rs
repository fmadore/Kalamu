//! The models Kalamu suggests downloading to Ollama on this computer (#374): a short list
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
}

/// A model suggested for Ollama on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SuggestedModel {
    /// Ollama's name for it, with its tag (`gemma4:e2b`, `embeddinggemma:latest`).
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
        let left = ollama_suggested_without(&["embeddinggemma".into(), "Gemma4:E2B".into()]);
        assert_eq!(left.len(), all - 2);
        assert!(left.iter().all(|s| s.id != "gemma4:e2b"));
        // Another size of the same family is another model.
        assert_eq!(ollama_suggested_without(&["gemma4:e4b".into()]).len(), all);
    }

    #[test]
    fn only_a_model_on_the_list_is_found() {
        assert_eq!(
            ollama_suggestion("embeddinggemma").map(|s| s.id),
            Some("embeddinggemma:latest".into())
        );
        assert!(ollama_suggestion("gemma4:12b").is_some());
        // A model of the earlier list is no longer suggested.
        assert_eq!(ollama_suggestion("gemma3:4b"), None);
        assert_eq!(ollama_suggestion("llama3.1:405b"), None);
        assert_eq!(ollama_suggestion(""), None);
    }

    #[test]
    fn names_are_compared_with_their_tag() {
        assert!(same_model("embeddinggemma", "embeddinggemma:latest"));
        assert!(same_model("hf.co/org/model", "hf.co/org/model:latest"));
        assert!(same_model(
            "hf.co/org/model:Q4_K_M",
            "HF.CO/org/model:q4_k_m"
        ));
        assert!(!same_model("gemma3", "gemma3:4b"));
    }
}
