//! Correcting or translating existing text: each page or passage is sent as text and comes back
//! corrected or translated, as the one field of an answer, so every provider's structured output
//! holds it whole, a broken answer is asked for again, and an empty one is refused
//! ([`refuse_empty`]) rather than stored.

use crate::{AnalysisSchema, Field, FieldAnswer, FieldKind, ProcessOutput, ProviderError};

/// The field that holds the corrected or translated text.
pub const TEXT: &str = "text";

/// Letters past which a text cannot plausibly leave nothing once corrected or translated: a page
/// of scanner noise, which a correction may drop, holds fewer.
const SOME_LETTERS: usize = 100;

/// A correction's answer: the page or passage corrected.
pub fn schema() -> AnalysisSchema {
    one_field(
        "Corrected text",
        "The whole page or passage, corrected, and nothing else.",
    )
}

/// A translation's answer: the page or passage translated, in the same one field, so a
/// translation is stored and read back as a correction is.
pub fn translation_schema() -> AnalysisSchema {
    one_field(
        "Translated text",
        "The whole page or passage, translated, and nothing else.",
    )
}

fn one_field(label: &str, instructions: &str) -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![Field {
            key: TEXT.to_string(),
            label: label.to_string(),
            instructions: instructions.to_string(),
            kind: FieldKind::Text,
            reason: false,
            no_dictionary: false,
            part: None,
        }],
    }
}

/// The corrected or translated text in an answer.
pub fn text(answers: &[FieldAnswer]) -> String {
    crate::analysis::answer_text(answers, TEXT)
}

/// Refuses an answer that holds nothing for a page or passage that has a text, so that it fails
/// and says so instead of being kept, empty, as done: AfriqueQwen 8B answered 150 words of Igbo
/// with nothing. Not asked again at once, as no answer with no text is
/// ([`ProviderError::Unusable`]). `sent` gives the text it was asked about, `None` when that
/// cannot be read any more, and is only called for an empty answer. Numbered lines, which come in
/// a field of their own, are left to their own check, which asks for them again.
pub fn refuse_empty(
    output: ProcessOutput,
    sent: impl FnOnce() -> Option<String>,
) -> Result<ProcessOutput, ProviderError> {
    let empty = |answer: &FieldAnswer| answer.key == TEXT && answer.value.is_empty();
    if output.fields.iter().any(empty) && sent().is_some_and(|sent| has_a_text(&sent)) {
        return Err(ProviderError::Unusable {
            reason: "the model returned no text".into(),
            usage: output.usage,
        });
    }
    Ok(output)
}

/// Whether a translation is, word for word, the text it was made from, whatever its line breaks:
/// AfriqueQwen 8B gave three stories of 150 words back so. It may be a page in the language asked
/// for already, which the prompt says to keep, so it is pointed out, not refused. A few words (a
/// name, a date) can be the same in two languages.
pub fn given_back(translation: &str, sent: &str) -> bool {
    has_a_text(sent) && translation.split_whitespace().eq(sent.split_whitespace())
}

fn has_a_text(sent: &str) -> bool {
    let letters = sent.chars().filter(|c| c.is_alphabetic());
    letters.take(SOME_LETTERS).count() == SOME_LETTERS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FieldValue, Usage};

    fn answer(text: &str) -> ProcessOutput {
        ProcessOutput {
            fields: vec![FieldAnswer {
                key: TEXT.into(),
                value: FieldValue::Text(text.into()),
                reason: None,
                inferred: None,
                context: None,
            }],
            usage: Usage {
                input_tokens: 1262,
                output_tokens: 14,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        }
    }

    #[test]
    fn nothing_for_a_page_that_has_a_text_is_refused_and_billed() {
        let igbo = "Ahụrụ otu onye njem na enweghị mmekpa ahụ ka ofugoro abalị abụọ. ".repeat(3);
        for nothing in ["", " \n"] {
            match refuse_empty(answer(nothing), || Some(igbo.clone())) {
                Err(ProviderError::Unusable { reason, usage }) => {
                    assert_eq!(reason, "the model returned no text");
                    assert_eq!((usage.input_tokens, usage.output_tokens), (1262, 14));
                }
                other => panic!("not refused: {other:?}"),
            }
        }
        // Written without spaces between its words.
        let chinese = "他们在大学相识".repeat(20);
        assert!(refuse_empty(answer(""), || Some(chinese)).is_err());
    }

    #[test]
    fn nothing_is_kept_for_a_page_that_holds_none_or_cannot_be_read_again() {
        let noise = "| . — ~ ' i ; l -- * \" , ".repeat(20);
        assert!(refuse_empty(answer(""), || Some(noise)).is_ok());
        assert!(refuse_empty(answer(""), || None).is_ok());
        // An answer that says something is kept without reading what was sent.
        let kept = refuse_empty(answer("A lone traveller"), || panic!("read for nothing"));
        assert_eq!(kept.map(|o| text(&o.fields)), Ok("A lone traveller".into()));
        // Numbered lines have a check of their own.
        let mut lines = answer("");
        lines.fields[0].key = crate::numbered::LINES.into();
        assert!(refuse_empty(lines, || panic!("read for nothing")).is_ok());
    }

    #[test]
    fn a_text_is_given_back_when_every_word_is_the_same() {
        let hausa = "Cairo, Babban birnin Misira,\nshi ne babban birni a faɗin ƙasashen Afrika. ";
        let sent = hausa.repeat(2);
        assert!(given_back(&sent.replace('\n', " "), &sent));
        assert!(!given_back(&sent.replace("shi ne", "is"), &sent));
        assert!(!given_back(&sent[..hausa.len()], &sent), "half of it");
        assert!(!given_back("Kankan, 3 mai 1957", "Kankan, 3 mai 1957"));
    }
}
