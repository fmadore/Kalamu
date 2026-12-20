//! A model tried for quick decisions before it is offered for them, as every task of a server is
//! earned: a small System One request of known answers, through the same body and reading as
//! real work ([`super::decide`]). A short invented letter is asked whether it is a letter (yes),
//! what kind of text it is (a letter, among three) and how warm it is (any level, read). A model
//! its server says reads pictures is then shown the trial's picture, which holds the number
//! 4729, and asked whether it shows that number (yes) and which of three it shows: only a model
//! that answers both is offered pictures and PDF pages. What the server lists (a decision model)
//! chooses which models are tried; only what the trial shows grants the task.

use kalamu_core::decision::{Answer, ChoiceOption, Decision};
use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, PreparedInput, ProcessRequest, Provider, Question,
    QuestionKind, QuestionSet, SetupOptions, StopSignal, Task, Tuning,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::{ModelConfig, OwnServer, ServerConfig, TRIAL_CONTEXT, TrialFailure, TrialReason};
use crate::http::shortened;

/// The trial's text: an invented letter.
const LETTER: &str = "Dear Ana, the parcel of seeds reached the village on Tuesday. The rain \
                      came the day after, so we sowed them at once. With love, Tomas.";
/// The trial's picture, the one the trial of pages reads: "4729" in large digits.
const PICTURE: &[u8] = include_bytes!("trial.png");
/// The number the picture holds, and two it does not.
const NUMBER: &str = "4729";
const OTHER_NUMBERS: [&str; 2] = ["1066", "8350"];

/// What a model did in its decision trial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionTrial {
    /// It answered the letter's questions as known: offered for quick decisions on texts.
    pub decides: bool,
    /// It answered the picture's questions as known too: offered for pictures and PDF pages.
    pub pictures: bool,
    /// When it gave no answer that can be read to the letter's questions: why, as every
    /// provider's failures say it.
    pub failure: Option<TrialFailure>,
    /// Why it was not found to decide, or to decide on pictures, for the screen:
    /// `decision_wrong` (with what it answered), `decision_no_pictures` (its server does not say
    /// it reads pictures, so none was shown), `decision_picture_wrong`, `decision_picture_failed`.
    pub reasons: Vec<TrialReason>,
}

/// Tries `model` on `server` for quick decisions. `vision` is what the server said of the
/// model's pictures: only a model it says reads them is shown the picture.
pub async fn try_decision(
    client: &Client,
    server: &ServerConfig,
    model: &str,
    vision: Option<bool>,
    key: Option<&ApiKey>,
) -> DecisionTrial {
    let config = ServerConfig {
        models: vec![ModelConfig {
            id: model.to_string(),
            context: TRIAL_CONTEXT,
        }],
        at_once: 1,
        ..server.clone()
    };
    let mut own = OwnServer::new(client.clone(), config);
    own.keep_loaded = false;
    let key = key.cloned().unwrap_or_else(|| ApiKey::new(""));
    let letter = letter_questions();
    let text = PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: LETTER.as_bytes().to_vec().into(),
        file_name: "trial.txt".into(),
    };
    let answered = match ask(&own, &key, model, &text, &letter).await {
        Ok(decisions) => decisions,
        Err(failure) => {
            return DecisionTrial {
                decides: false,
                pictures: false,
                failure: Some(failure),
                reasons: Vec::new(),
            };
        }
    };
    if let Err(words) = as_known(&letter, &answered, &[("letter", "yes"), ("kind", "letter")]) {
        return DecisionTrial {
            decides: false,
            pictures: false,
            failure: None,
            reasons: vec![TrialReason::new("decision_wrong", Some(words))],
        };
    }
    if vision != Some(true) {
        return DecisionTrial {
            decides: true,
            pictures: false,
            failure: None,
            reasons: vec![TrialReason::new("decision_no_pictures", None)],
        };
    }
    let seen = picture_questions();
    let picture = PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: PICTURE.to_vec().into(),
        file_name: "trial.png".into(),
    };
    let reason = match ask(&own, &key, model, &picture, &seen).await {
        Ok(decisions) => as_known(&seen, &decisions, &[("number", "yes"), ("which", NUMBER)])
            .err()
            .map(|words| TrialReason::new("decision_picture_wrong", Some(words))),
        Err(failure) => Some(TrialReason::new(
            "decision_picture_failed",
            Some(failure.words),
        )),
    };
    DecisionTrial {
        decides: true,
        pictures: reason.is_none(),
        failure: None,
        reasons: reason.into_iter().collect(),
    }
}

/// One request of the trial, its answer checked as the engine checks every answer.
async fn ask(
    own: &OwnServer,
    key: &ApiKey,
    model: &str,
    input: &PreparedInput,
    questions: &QuestionSet,
) -> Result<Vec<Decision>, TrialFailure> {
    let options = SetupOptions::default();
    let tuning = Tuning::default();
    let stop = StopSignal::default();
    let request = ProcessRequest {
        questions: Some(questions),
        task: Task::QuickDecision,
        model,
        prompt: "",
        user_prompt: "",
        input,
        languages: &LanguageChoice::Auto,
        options: &options,
        tuning: &tuning,
        analysis: None,
        stop: &stop,
    };
    let failed = |code: &str, words: String| TrialFailure {
        code: code.to_string(),
        words,
    };
    let output = own
        .process(key, request)
        .await
        .map_err(|e| failed(e.code(), shortened(&e.to_string())))?;
    questions
        .check_answers(&output.decisions)
        .map_err(|e| failed("provider.invalid_answer", e.to_string()))?;
    Ok(output.decisions)
}

/// Whether each of `expected` (a question's key and the answer known: `yes`, or an option)
/// was answered so; else what the model answered, for the screen.
fn as_known(
    questions: &QuestionSet,
    decisions: &[Decision],
    expected: &[(&str, &str)],
) -> Result<(), String> {
    let mut said = Vec::new();
    let mut right = true;
    for (key, known) in expected {
        let answer = questions.question(key).and_then(|q| {
            decisions
                .iter()
                .find(|d| d.key == *key)
                .and_then(|d| d.answer.answer(q))
        });
        let given = match answer {
            Some(Answer::YesNo(true)) => "yes".to_string(),
            Some(Answer::YesNo(false)) => "no".to_string(),
            Some(Answer::Choice(option)) => option,
            Some(Answer::Scale { level, .. }) => level.to_string(),
            None => "nothing".to_string(),
        };
        right &= given == *known;
        said.push(format!("{key}: {given}"));
    }
    if right { Ok(()) } else { Err(said.join("; ")) }
}

fn choice(key: &str, instructions: &str, options: &[&str]) -> Question {
    Question {
        key: key.into(),
        instructions: instructions.into(),
        kind: QuestionKind::Choice {
            options: options
                .iter()
                .map(|o| ChoiceOption {
                    id: (*o).into(),
                    description: String::new(),
                })
                .collect(),
        },
    }
}

fn yes_no(key: &str, instructions: &str) -> Question {
    Question {
        key: key.into(),
        instructions: instructions.into(),
        kind: QuestionKind::YesNo {
            yes: None,
            no: None,
        },
    }
}

/// The letter's questions: two of known answer, and a scale only read.
fn letter_questions() -> QuestionSet {
    QuestionSet {
        questions: vec![
            yes_no("letter", "Is this text a letter?"),
            choice(
                "kind",
                "What kind of text is this?",
                &["letter", "recipe", "weather report"],
            ),
            Question {
                key: "tone".into(),
                instructions: "How warm is the tone of this text?".into(),
                kind: QuestionKind::Scale {
                    levels: vec!["Cold".into(), "Neutral".into(), "Warm".into()],
                },
            },
        ],
    }
}

/// The picture's questions, both of known answer.
fn picture_questions() -> QuestionSet {
    QuestionSet {
        questions: vec![
            yes_no(
                "number",
                &format!("Does the picture show the number {NUMBER}?"),
            ),
            choice(
                "which",
                "Which number does the picture show?",
                &[NUMBER, OTHER_NUMBERS[0], OTHER_NUMBERS[1]],
            ),
        ],
    }
}

#[cfg(test)]
mod tests {
    use kalamu_core::Probabilities;

    use super::*;

    #[test]
    fn the_trial_s_questions_can_be_asked() {
        assert!(letter_questions().validate().is_ok());
        assert!(picture_questions().validate().is_ok());
    }

    #[test]
    fn an_answer_is_right_only_as_known() {
        let questions = letter_questions();
        let decisions = |yes: f64, letter: f64| {
            vec![
                Decision {
                    key: "letter".into(),
                    answer: Probabilities::YesNo { yes },
                },
                Decision {
                    key: "kind".into(),
                    answer: Probabilities::Choice {
                        options: [
                            ("letter".to_string(), letter),
                            ("recipe".to_string(), 1.0 - letter),
                            ("weather report".to_string(), 0.0),
                        ]
                        .into(),
                    },
                },
            ]
        };
        let known = [("letter", "yes"), ("kind", "letter")];
        assert!(as_known(&questions, &decisions(0.8, 0.9), &known).is_ok());
        assert_eq!(
            as_known(&questions, &decisions(0.3, 0.9), &known),
            Err("letter: no; kind: letter".into())
        );
        assert_eq!(
            as_known(&questions, &decisions(0.8, 0.2), &known),
            Err("letter: yes; kind: recipe".into())
        );
    }
}
