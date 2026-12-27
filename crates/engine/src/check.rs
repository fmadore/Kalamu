//! A check an answer must pass before it is kept, given by whoever asks for it
//! ([`Engine::call`](crate::Engine)): what the request asks beyond the set-up's own (other
//! fields, a sentence added to the prompt) and how the answer is read against it.
//!
//! An answer the check refuses is refused like any broken answer: billed and charged to the
//! piece, asked again within `max_attempts` with the same request, and the piece fails with
//! the reason when no answer passes. An analysis's answer that left every field empty for a long
//! text ([`refuse_empty`]) is asked again with more thinking where the model has it
//! ([`Engine::call`](crate::Engine)), the same request having failed the same way; this is
//! asked before any caller's check, so a cited analysis's empty answer is refused too. A
//! correction or a translation that holds nothing for a page that has a text is refused there
//! as well, and not asked again ([`kalamu_core::correction::refuse_empty`]). An answer that
//! passes is kept as the check gives it back, which may be changed or completed from what the
//! caller knows (a translation's lines given back their times). Numbered lines ([`crate::aligned::Passage`]) are the first check.

use kalamu_core::{
    AnalysisSchema, PreparedInput, ProcessOutput, ProviderError, QuestionSet, RequestSetting,
    SetupOptions, Task, correction, structured,
};

pub(crate) trait AnswerCheck: Send + Sync {
    /// The fields asked for instead of the set-up's own, if any.
    fn schema(&self) -> Option<AnalysisSchema> {
        None
    }

    /// Added to the request after the prompt's own, after a blank line, if anything.
    fn request(&self) -> Option<&str> {
        None
    }

    /// What the request carried besides the prompt that the record of its answer keeps (the
    /// parts of a long text a second step brought together), if anything.
    fn settings(&self) -> Vec<RequestSetting> {
        Vec::new()
    }

    /// The answer as it is kept, or why it is refused: a sentence a researcher can read, which
    /// provenance and the piece's error show.
    fn check(&self, output: ProcessOutput) -> Result<ProcessOutput, String>;
}

/// An answer read by a check: kept as the check gives it back, or refused as a broken answer
/// with the check's reason, billed for what the answer used.
pub(crate) fn checked(
    check: &dyn AnswerCheck,
    output: ProcessOutput,
) -> Result<ProcessOutput, ProviderError> {
    let usage = output.usage.clone();
    check
        .check(output)
        .map_err(|reason| ProviderError::InvalidAnswer { reason, usage })
}

/// An analysis's answer that left every field empty for a long text, refused as a broken answer
/// ([`kalamu_core::structured::refuse_empty`]): asked again, and the piece fails with the reason
/// when no answer passes. `input` is what was sent, when known; only a text is measured, a scan
/// or a picture never refused for it. A correction or a translation that holds nothing for a
/// text is refused too ([`correction::refuse_empty`]). Every other task's answer, and an answer
/// with nothing to measure, is kept as it is.
pub(crate) fn refuse_empty(
    task: Task,
    fields: Option<&AnalysisSchema>,
    input: Option<&PreparedInput>,
    fallback_text: impl FnOnce() -> Option<String>,
    output: ProcessOutput,
) -> Result<ProcessOutput, ProviderError> {
    if task.rewrites_text() {
        return correction::refuse_empty(output, || {
            input
                .filter(|input| input.mime == "text/plain")
                .map(structured::document_text)
                .or_else(fallback_text)
        });
    }
    refuse_empty_of(task, fields, input.and_then(words_of), output)
}

/// How many words a text sent holds, as [`refuse_empty`] counts them; none for a scan or a
/// picture.
pub(crate) fn words_of(input: &PreparedInput) -> Option<u64> {
    (input.mime == "text/plain").then(|| structured::word_count(&structured::document_text(input)))
}

/// [`refuse_empty`] for an analysis of a text of `words` words, when the input itself is gone (a
/// batch's answers are read long after their inputs were sent).
pub(crate) fn refuse_empty_of(
    task: Task,
    fields: Option<&AnalysisSchema>,
    words: Option<u64>,
    output: ProcessOutput,
) -> Result<ProcessOutput, ProviderError> {
    match (task, fields) {
        (Task::Analysis, Some(fields)) => structured::refuse_empty(output, fields, words),
        _ => Ok(output),
    }
}

/// The questions a request asks: a quick decision's set-up's, none for any other task.
pub(crate) fn questions_of(task: Task, options: &SetupOptions) -> Option<&QuestionSet> {
    options
        .questions
        .as_ref()
        .filter(|_| task == Task::QuickDecision)
}

/// A quick decision's answer, kept only when it answers each of its questions once, in the
/// question's kind, with probabilities between 0 and 1
/// ([`QuestionSet::check_answers`]): one that does not is refused as a broken answer, billed,
/// asked again within the attempts and the piece's failure when none fits, never a stored
/// result. A quick decision with no questions frozen has nothing to answer and is refused too.
/// Every other task's answer is kept as it is.
pub(crate) fn fits_questions(
    task: Task,
    options: &SetupOptions,
    output: ProcessOutput,
) -> Result<ProcessOutput, ProviderError> {
    if task != Task::QuickDecision {
        return Ok(output);
    }
    let fits = match &options.questions {
        Some(questions) => questions.check_answers(&output.decisions),
        None => Err(kalamu_core::DecisionError::NoQuestion),
    };
    match fits {
        Ok(()) => Ok(output),
        Err(e) => Err(ProviderError::InvalidAnswer {
            reason: e.to_string(),
            usage: output.usage,
        }),
    }
}

#[cfg(test)]
mod tests {
    use kalamu_core::Usage;

    use super::*;

    /// Keeps an answer that says "yes", marked; refuses any other.
    struct Yes;

    impl AnswerCheck for Yes {
        fn check(&self, mut output: ProcessOutput) -> Result<ProcessOutput, String> {
            if output.text == "yes" {
                output.text.push_str(" (checked)");
                Ok(output)
            } else {
                Err(format!("the answer was {:?}", output.text))
            }
        }
    }

    fn answer(text: &str) -> ProcessOutput {
        ProcessOutput {
            text: text.into(),
            usage: Usage {
                input_tokens: 10,
                output_tokens: 2,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        }
    }

    #[test]
    fn a_check_keeps_an_answer_as_it_gives_it_back_or_refuses_it_billed() {
        assert_eq!(Yes.schema(), None);
        assert_eq!(Yes.request(), None);
        let kept = checked(&Yes, answer("yes")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(kept.text, "yes (checked)");
        match checked(&Yes, answer("no")) {
            Err(ProviderError::InvalidAnswer { reason, usage }) => {
                assert_eq!(reason, "the answer was \"no\"");
                assert_eq!((usage.input_tokens, usage.output_tokens), (10, 2));
            }
            other => panic!("not refused: {other:?}"),
        }
        // A refusal is billed, so the engine charges it and asks again.
        let refused = checked(&Yes, answer("no")).err();
        assert!(refused.as_ref().is_some_and(|e| e.billed().is_some()));
        assert!(refused.is_some_and(|e| e.is_retryable()));
    }
}
