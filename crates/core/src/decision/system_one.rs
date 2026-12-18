//! The System One dialect of llama.cpp's server (`POST /v1/systemone`,
//! `tools/server/server-decision.cpp` and the server's README at v1.2.0), as pure JSON: the
//! questions as it takes them, and its answers read as probabilities alone. No I/O.
//!
//! Written once here because two callers speak it: Kalamu's own `llama-server`, which runs the
//! offline decision model (`offline/src/decide/`), and a server of the researcher's own that
//! speaks the same schema (llama.cpp's server, Ollama), whose requests and answers a provider
//! builds and reads around these. A dialect's picture, keep-alive or model fields stay with its
//! caller.
//!
//! The questions go by their keys: a yes or no as `noul`, with `criteria` naming what `true` and
//! `false` mean only where the set says; a choice as `choice`, its options by id with their
//! descriptions, `null` for one its id says all of; a scale as `score`, its levels the lowest
//! first (2 to 10, as Kalamu's sets are held to).
//!
//! What is read: `answers` by key, `noul` as the probability of yes, a choice's `probabilities`
//! by option, a score's `probabilities` by each level's index from 0. The server's own `choice`,
//! `score` (the median level for llama.cpp's `lfm3-d1` models, not the mean) and `confidence`
//! (not the same measure as Google's) are never kept: Kalamu derives the answer and its
//! confidence itself, the same way for every provider.

use serde_json::{Map, Value, json};

use super::{Decision, Probabilities, Question, QuestionKind, QuestionSet};

/// The questions of `set`, by their keys, as the server takes them in `questions`.
pub fn questions(set: &QuestionSet) -> Map<String, Value> {
    set.questions
        .iter()
        .map(|q| (q.key.clone(), question(q)))
        .collect()
}

/// One question.
fn question(q: &Question) -> Value {
    match &q.kind {
        QuestionKind::YesNo { yes, no } => {
            let mut asked = json!({ "type": "noul", "instructions": q.instructions });
            let described = |text: &Option<String>| {
                text.as_deref()
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
            };
            let mut criteria = Map::new();
            if let Some(yes) = described(yes) {
                criteria.insert("true".into(), yes.into());
            }
            if let Some(no) = described(no) {
                criteria.insert("false".into(), no.into());
            }
            if !criteria.is_empty() {
                asked["criteria"] = Value::Object(criteria);
            }
            asked
        }
        QuestionKind::Choice { options } => json!({
            "type": "choice",
            "instructions": q.instructions,
            "criteria": options
                .iter()
                .map(|o| {
                    let description = o.description.trim();
                    let described = if description.is_empty() {
                        Value::Null
                    } else {
                        Value::from(description)
                    };
                    (o.id.clone(), described)
                })
                .collect::<Map<String, Value>>(),
        }),
        QuestionKind::Scale { levels } => json!({
            "type": "score",
            "instructions": q.instructions,
            "criteria": levels,
        }),
    }
}

/// The answers of a System One response to `set`, in the set's order, then any answer to a
/// question not asked (kept for the engine's check to name); `Err` with the key of the first
/// answer that cannot be read, or `None` as the key when the response holds no `answers`. One
/// left out, or one that does not fit its question, is the engine's check to refuse.
pub fn read_answers(response: &Value, set: &QuestionSet) -> Result<Vec<Decision>, Option<String>> {
    let answers = response
        .get("answers")
        .and_then(Value::as_object)
        .ok_or(None)?;
    read_answer_map(answers, set).map_err(Some)
}

/// The same reading of `answers` themselves, for a caller that has taken them out of its
/// response: Google's Decisions API answers in this shape too. `Err` with the key of the first
/// answer that cannot be read.
pub fn read_answer_map(
    answers: &Map<String, Value>,
    set: &QuestionSet,
) -> Result<Vec<Decision>, String> {
    let mut decisions = Vec::new();
    for q in &set.questions {
        if let Some(answer) = answers.get(&q.key) {
            let read = probabilities(answer, Some(q)).ok_or_else(|| q.key.clone())?;
            decisions.push(Decision {
                key: q.key.clone(),
                answer: read,
            });
        }
    }
    for (key, answer) in answers {
        if set.question(key).is_none() {
            let read = probabilities(answer, None).ok_or_else(|| key.clone())?;
            decisions.push(Decision {
                key: key.clone(),
                answer: read,
            });
        }
    }
    Ok(decisions)
}

/// The tokens the server says it read (`usage.input_tokens`), 0 when it says nothing.
pub fn input_tokens(response: &Value) -> u64 {
    response
        .pointer("/usage/input_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0)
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

/// A score's probabilities, the lowest level first. The server keys them by each level's index
/// from 0, and its `legend` gives each index's description: where the legend names each of the
/// question's levels exactly once, the probabilities follow the question's levels through it;
/// otherwise they follow the indices. `None` when the keys are not the indices 0 to n−1 or a
/// probability is not a number.
fn score_levels(answer: &Value, asked: Option<&[String]>) -> Option<Vec<f64>> {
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
    // Never hide extra probabilities from the length check or count an index twice.
    if by_index.len() != asked.len() || legend.len() != asked.len() {
        return Some(by_index);
    }
    let mut used = std::collections::HashSet::new();
    let through_legend: Option<Vec<f64>> = asked
        .iter()
        .map(|level| {
            let mut named = legend
                .iter()
                .filter(|(_, d)| d.as_str().map(str::trim) == Some(level.trim()));
            match (named.next(), named.next()) {
                (Some((index, _)), None) => {
                    let i = index.parse::<usize>().ok()?;
                    if !used.insert(i) {
                        return None;
                    }
                    by_index.get(i).copied()
                }
                _ => None,
            }
        })
        .collect();
    Some(through_legend.unwrap_or(by_index))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::decision::ChoiceOption;

    fn set() -> QuestionSet {
        QuestionSet {
            questions: vec![
                Question {
                    key: "handwritten".into(),
                    instructions: "Is this page handwritten?".into(),
                    kind: QuestionKind::YesNo {
                        yes: Some("Written by hand ".into()),
                        no: Some("  ".into()),
                    },
                },
                Question {
                    key: "kind".into(),
                    instructions: "What is this document?".into(),
                    kind: QuestionKind::Choice {
                        options: vec![
                            ChoiceOption {
                                id: "letter".into(),
                                description: "A letter to someone".into(),
                            },
                            ChoiceOption {
                                id: "printed form".into(),
                                description: String::new(),
                            },
                        ],
                    },
                },
                Question {
                    key: "damage".into(),
                    instructions: "How damaged is this page?".into(),
                    kind: QuestionKind::Scale {
                        levels: vec!["Barely".into(), "In part".into(), "Fully".into()],
                    },
                },
            ],
        }
    }

    /// The questions as llama.cpp's README for v1.2.0 writes them: a yes or no's criteria only
    /// for what is described, a choice's undescribed option as `null`, a scale's levels the
    /// lowest first.
    #[test]
    fn the_questions_are_sent_as_the_server_takes_them() {
        let asked = Value::Object(questions(&set()));
        assert_eq!(
            asked,
            json!({
                "handwritten": {
                    "type": "noul",
                    "instructions": "Is this page handwritten?",
                    "criteria": { "true": "Written by hand" },
                },
                "kind": {
                    "type": "choice",
                    "instructions": "What is this document?",
                    "criteria": { "letter": "A letter to someone", "printed form": null },
                },
                "damage": {
                    "type": "score",
                    "instructions": "How damaged is this page?",
                    "criteria": ["Barely", "In part", "Fully"],
                },
            })
        );
        // A yes or no with nothing described sends no criteria at all.
        let bare = QuestionSet {
            questions: vec![Question {
                key: "seal".into(),
                instructions: "Is there a seal?".into(),
                kind: QuestionKind::YesNo {
                    yes: None,
                    no: None,
                },
            }],
        };
        assert!(questions(&bare)["seal"].get("criteria").is_none());
    }

    /// An answer in the shape of llama.cpp v1.2.0's README and `format_answer` (written from
    /// them, not recorded from a server): only the probabilities are kept.
    #[test]
    fn the_answers_are_read_as_probabilities_alone() {
        let response = json!({
            "model": "d1-2B-Q8_0.gguf",
            "answers": {
                "damage": {
                    "type": "score",
                    "score": 2.0,
                    "legend": { "0": "Barely", "1": "In part", "2": "Fully" },
                    "probabilities": { "2": 0.7, "0": 0.1, "1": 0.2 },
                    "confidence": 0.4,
                },
                "kind": {
                    "type": "choice",
                    "choice": "letter",
                    "probabilities": { "letter": 0.9, "printed form": 0.1 },
                    "confidence": 0.53,
                },
                "handwritten": { "type": "noul", "noul": 0.25 },
            },
            "usage": { "input_tokens": 239, "output_tokens": 0 },
        });
        let read = read_answers(&response, &set()).unwrap();
        assert_eq!(
            read,
            [
                Decision {
                    key: "handwritten".into(),
                    answer: Probabilities::YesNo { yes: 0.25 },
                },
                Decision {
                    key: "kind".into(),
                    answer: Probabilities::Choice {
                        options: BTreeMap::from([
                            ("letter".into(), 0.9),
                            ("printed form".into(), 0.1)
                        ]),
                    },
                },
                Decision {
                    key: "damage".into(),
                    answer: Probabilities::Scale {
                        levels: vec![0.1, 0.2, 0.7]
                    },
                },
            ]
        );
        assert_eq!(input_tokens(&response), 239);
        set().check_answers(&read).unwrap();
    }

    #[test]
    fn what_cannot_be_read_is_named() {
        assert_eq!(read_answers(&json!({}), &set()), Err(None));
        let broken = json!({ "answers": { "handwritten": { "type": "noul", "noul": "yes" } } });
        assert_eq!(
            read_answers(&broken, &set()),
            Err(Some("handwritten".into()))
        );
        // An answer to a question not asked is kept for the engine's check to refuse.
        let extra = json!({ "answers": { "other": { "type": "noul", "noul": 0.5 } } });
        let read = read_answers(&extra, &set()).unwrap();
        assert_eq!(read[0].key, "other");
        assert!(set().check_answers(&read).is_err());
        assert_eq!(input_tokens(&extra), 0);
    }

    #[test]
    fn a_score_follows_the_question_through_its_legend_else_the_indices() {
        let asked = ["Barely".to_string(), "In part".into(), "Fully".into()];
        let answer = json!({
            "type": "score",
            "probabilities": { "0": 0.7, "1": 0.2, "2": 0.1 },
            "legend": { "0": "Fully", "1": "In part", "2": "Barely" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.1, 0.2, 0.7])
        );
        assert_eq!(
            score_levels(&answer, Some(&asked[..2])),
            Some(vec![0.7, 0.2, 0.1])
        );
        let repeated = ["Fully".to_string(), "Fully".into(), "Barely".into()];
        assert_eq!(
            score_levels(&answer, Some(&repeated)),
            Some(vec![0.7, 0.2, 0.1])
        );
        let answer = json!({
            "type": "score",
            "probabilities": { "0": 0.7, "1": 0.2, "2": 0.1 },
            "legend": { "0": "Fully" },
        });
        assert_eq!(
            score_levels(&answer, Some(&asked)),
            Some(vec![0.7, 0.2, 0.1])
        );
        let answer = json!({ "type": "score", "probabilities": { "1": 0.5, "2": 0.5 } });
        assert_eq!(score_levels(&answer, Some(&asked)), None);
    }
}
