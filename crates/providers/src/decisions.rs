//! What the decision dialects' answers share, read once: Google's Decisions API
//! (`gemini/decide.rs`) and the System One endpoint of llama.cpp's server and Ollama
//! (`own/decide.rs`) answer in the same shape, `answers` keyed by each question's key, each
//! with its `type`. Only probabilities are kept ([`kalamu_core::decision`]): `noul` as the
//! probability of yes, a choice's `probabilities` by option, a score's `probabilities` by level.
//! A dialect's own `choice`, `score` and `confidence` are never read: Kalamu derives the answer
//! and its confidence itself, the same way for every provider.

use kalamu_core::{Decision, Probabilities, Question, QuestionKind, QuestionSet};
use serde_json::{Map, Value};

/// The answers to `questions`, in their order, then any answer to a question not asked (kept
/// for the engine's check to name); `Err` with the key of the first answer that cannot be read.
/// One left out, or one that does not fit its question, is the engine's check to refuse.
pub(crate) fn read_answers(
    answers: &Map<String, Value>,
    questions: &QuestionSet,
) -> Result<Vec<Decision>, String> {
    let mut decisions = Vec::new();
    for q in &questions.questions {
        if let Some(answer) = answers.get(&q.key) {
            let read = probabilities(answer, Some(q)).ok_or_else(|| q.key.clone())?;
            decisions.push(Decision {
                key: q.key.clone(),
                answer: read,
            });
        }
    }
    for (key, answer) in answers {
        if questions.question(key).is_none() {
            let read = probabilities(answer, None).ok_or_else(|| key.clone())?;
            decisions.push(Decision {
                key: key.clone(),
                answer: read,
            });
        }
    }
    Ok(decisions)
}

/// One answer's probabilities, read by its `type`; `None` when it cannot be read.
fn probabilities(answer: &Value, asked: Option<&Question>) -> Option<Probabilities> {
    match answer.get("type")?.as_str()? {
        "noul" => Some(Probabilities::YesNo {
            yes: answer.get("noul")?.as_f64()?,
        }),
        "choice" => {
            let options = answer
                .get("probabilities")?
                .as_object()?
                .iter()
                .map(|(id, p)| Some((id.clone(), p.as_f64()?)))
                .collect::<Option<_>>()?;
            Some(Probabilities::Choice { options })
        }
        "score" => {
            let levels = asked.and_then(|q| match &q.kind {
                QuestionKind::Scale { levels } => Some(levels.as_slice()),
                _ => None,
            });
            Some(Probabilities::Scale {
                levels: score_levels(answer, levels)?,
            })
        }
        _ => None,
    }
}

/// A score's probabilities, the lowest level first. Every dialect keys them by each level's
/// index from 0, and its `legend` gives each index's description: where the legend names each
/// of the question's levels exactly once, the probabilities follow the question's levels
/// through it; otherwise they follow the indices. `None` when the keys are not the indices 0 to
/// n−1 or a probability is not a number.
pub(crate) fn score_levels(answer: &Value, asked: Option<&[String]>) -> Option<Vec<f64>> {
    let keyed = answer.get("probabilities")?.as_object()?;
    let mut by_index: Vec<Option<f64>> = vec![None; keyed.len()];
    for (index, p) in keyed {
        let slot = by_index.get_mut(index.parse::<usize>().ok()?)?;
        *slot = Some(p.as_f64()?);
    }
    let by_index: Vec<f64> = by_index.into_iter().collect::<Option<_>>()?;
    let legend = answer.get("legend").and_then(Value::as_object);
    let (Some(asked), Some(legend)) = (asked, legend) else {
        return Some(by_index);
    };
    let through_legend: Option<Vec<f64>> = asked
        .iter()
        .map(|level| {
            let mut named = legend
                .iter()
                .filter(|(_, d)| d.as_str().map(str::trim) == Some(level.trim()));
            match (named.next(), named.next()) {
                (Some((index, _)), None) => by_index.get(index.parse::<usize>().ok()?).copied(),
                _ => None,
            }
        })
        .collect();
    Some(through_legend.unwrap_or(by_index))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_score_follows_the_question_through_its_legend_else_the_indices() {
        let asked = ["Barely".to_string(), "In part".into(), "Fully".into()];
        // Keys written in any order are read by their index.
        let answer = json!({
            "type": "score",
            "probabilities": { "2": 0.7, "0": 0.1, "1": 0.2 },
            "legend": { "0": "Barely", "1": "In part", "2": "Fully" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.1, 0.2, 0.7])
        );
        // A legend that names the levels in another order puts them in the question's.
        let answer = json!({
            "type": "score",
            "probabilities": { "0": 0.7, "1": 0.2, "2": 0.1 },
            "legend": { "0": "Fully", "1": "In part", "2": "Barely" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.1, 0.2, 0.7])
        );
        // A legend that does not name each level once: the indices.
        let answer = json!({
            "type": "score",
            "probabilities": { "0": 0.7, "1": 0.2, "2": 0.1 },
            "legend": { "0": "Fully" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.7, 0.2, 0.1])
        );
        // Keys that are not the indices 0 to n−1 cannot be read.
        let answer = json!({ "type": "score", "probabilities": { "1": 0.5, "2": 0.5 } });
        assert_eq!(score_levels(&answer, Some(&asked)), None);
    }
}
