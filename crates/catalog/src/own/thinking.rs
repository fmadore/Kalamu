//! A server's model that thinks, offered its levels as every model is (#371): the values of
//! `think` its server listed at the trial (Ollama's `/api/show`, `thinking.values`) written as
//! the entry's `reasoning`, so New job offers the level and the engine asks again with more
//! thought where an answer comes back empty, with no rule of its own for these models.
//!
//! The levels are in the words the catalogue's other models use: `false` is `none`; the levels
//! a server names (`low`, `medium`, `high`) are kept as named, and sent by name; a model that
//! takes only `true` has one level above `none`, `high`, as the providers' models that think
//! or do not (Mistral's `none` and `high`), sent as `true`. A level the scale does not know is
//! left out, never sent. Each model starts at its lowest level, for every task: off where the
//! model can stop, else the least it takes; no run has yet shown where a server's model should
//! start for an analysis.

use crate::Reasoning;

/// What [`Reasoning`] calls thinking turned off, sent as `think: false`.
const OFF: &str = "none";

/// The level that stands for `think: true` in a model that names no level.
const ON: &str = "high";

/// The levels a server may name that the scale knows, from least to most thinking.
const NAMED: [&str; 6] = ["minimal", "low", "medium", "high", "xhigh", "max"];

/// The levels of a model whose server listed `values` for `think` at its trial, and whether it
/// takes them by name; `None` for a model that does not think, or tried before the values were
/// kept (`values` absent), which is sent what it was sent before, its `think`, until it is
/// tried again. `think` is the `false` its trial was sent where the server said the model
/// thinks without listing what it takes.
pub(super) fn reasoning(
    values: Option<&[String]>,
    think: Option<bool>,
) -> Option<(Reasoning, bool)> {
    let values = values?;
    let takes = |v: &str| values.iter().any(|x| x == v);
    let named: Vec<String> = NAMED
        .iter()
        .filter(|level| takes(level))
        .map(|level| (*level).to_string())
        .collect();
    // A thinking model whose server lists nothing takes `false`, as its trial was sent, and
    // `true`, which every thinking model takes.
    let unsaid = values.is_empty() && think == Some(false);
    let off = takes("false") || unsaid;
    let by_name = !named.is_empty();
    let mut levels = Vec::new();
    if off {
        levels.push(OFF.to_string());
    }
    if by_name {
        levels.extend(named);
    } else if takes("true") || unsaid {
        levels.push(ON.to_string());
    }
    // `false` alone, or nothing a level can stand for: nothing to choose.
    if levels.iter().all(|l| l == OFF) {
        return None;
    }
    Some((
        Reasoning {
            levels,
            default: None,
            lowest_first: true,
        },
        by_name,
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use kalamu_core::Task;

    fn values(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_string()).collect()
    }

    fn levels(words: &[&str], think: Option<bool>) -> Option<(Vec<String>, bool)> {
        let values = values(words);
        reasoning(Some(&values), think).map(|(r, by_name)| (r.levels, by_name))
    }

    #[test]
    fn a_model_that_takes_true_and_false_is_offered_none_and_high() {
        assert_eq!(
            levels(&["true", "false"], Some(false)),
            Some((values(&["none", "high"]), false))
        );
        // Thinking, its values unsaid: what its trial was sent, and `true`.
        assert_eq!(
            levels(&[], Some(false)),
            Some((values(&["none", "high"]), false))
        );
    }

    #[test]
    fn a_model_that_cannot_stop_is_offered_only_what_it_takes() {
        // The recorded `qwen3:4b`: `[true]`.
        assert_eq!(levels(&["true"], None), Some((values(&["high"]), false)));
        assert_eq!(
            levels(&["low", "medium", "high"], None),
            Some((values(&["low", "medium", "high"]), true))
        );
        // Live Ollama 0.40.25 `mistral-5-nano:95b-a7b`: `["low", true, "high", "max"]`.
        assert_eq!(
            levels(&["low", "true", "high", "max"], None),
            Some((values(&["low", "high", "max"]), true))
        );
    }

    #[test]
    fn named_levels_are_kept_by_name_with_off_where_taken() {
        assert_eq!(
            levels(&["high", "false", "low", "true", "medium"], Some(false)),
            Some((values(&["none", "low", "medium", "high"]), true))
        );
        // A word the scale does not know is never sent.
        assert_eq!(
            levels(&["low", "turbo"], None),
            Some((values(&["low"]), true))
        );
    }

    #[test]
    fn a_model_without_thinking_or_tried_before_the_values_has_no_levels() {
        assert_eq!(levels(&[], None), None);
        assert_eq!(levels(&["false"], None), None);
        assert_eq!(levels(&["turbo"], None), None);
        assert!(reasoning(None, Some(false)).is_none());
        assert!(reasoning(None, None).is_none());
    }

    #[test]
    fn the_lowest_level_is_suggested_for_every_task() {
        let named = values(&["false", "low", "medium", "high"]);
        let (with_off, _) = reasoning(Some(&named), Some(false)).unwrap();
        let only = values(&["low", "medium", "high"]);
        let (without, _) = reasoning(Some(&only), None).unwrap();
        for task in [
            Task::TextExtraction,
            Task::Analysis,
            Task::Contents,
            Task::TextCorrection,
        ] {
            assert_eq!(with_off.suggested(task), Some("none"), "{task:?}");
            assert_eq!(without.suggested(task), Some("low"), "{task:?}");
        }
        // More thought after an empty answer: from off to the next level.
        assert_eq!(with_off.above("none", "high"), Some("low"));
        let (on_off, _) = reasoning(Some(&values(&["true", "false"])), Some(false)).unwrap();
        assert_eq!(on_off.above("none", "high"), Some("high"));
    }
}
