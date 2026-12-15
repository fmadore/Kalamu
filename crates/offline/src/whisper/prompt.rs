//! What Whisper is told and what it invents: the names and words to spell as its prompt, the
//! prompt read back, and the lines it writes over a window it judged silent.

use crate::speech_protocol::RawSegment;
use crate::transcription::text::bare;

/// Longest list of names and words offered as the prompt, before the model's tokenizer has its
/// say: whisper.cpp keeps at most 223 tokens, which this much Latin text stays well within.
const MAX_PROMPT_CHARS: usize = 600;
const PROMPT_SEPARATORS: [char; 4] = [',', '、', '，', '،'];

// whisper.cpp's own defaults (`no_speech_thold` 0.6, `logprob_thold` -1.0, as in OpenAI's
// reference implementation), which it applies to a whole decoding pass, averaging over every
// token in the window: one confident sentence carries a weak trailing line past them, the
// "Thank you." Whisper invents over room noise. Applied to each line, as Live Translation does,
// they drop that line and nothing else: confident speech has a mean log-probability well above
// -1 however noisy the window is judged to be.
const NO_SPEECH_THRESHOLD: f32 = 0.6;
const LOGPROB_THRESHOLD: f32 = -1.0;

/// The terms offered to the prompt: the researcher's list in order, without the NUL a C string
/// cannot hold, as much of it as [`MAX_PROMPT_CHARS`] allows.
fn offered(terms: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    let mut length = 0;
    for term in terms {
        let term: String = term.chars().filter(|c| *c != '\0').collect();
        let term = term.trim();
        if term.is_empty() {
            continue;
        }
        length += term.len() + 2;
        if length > MAX_PROMPT_CHARS {
            break;
        }
        kept.push(term.to_owned());
    }
    kept
}

/// The prompt as provenance records it before the model is loaded: the terms offered, joined.
/// [`Prompt::fit`] writes the same text when they all fit the model's budget, as a list of this
/// length does in the scripts researchers' names are mostly written in; when one does not, the
/// log says so (`whisper/transcribe.rs`).
pub(super) fn initial_prompt(terms: &[String]) -> Option<String> {
    let kept = offered(terms);
    (!kept.is_empty()).then(|| format!("{}.", kept.join(", ")))
}

/// Whether whisper.cpp judged the window silent and was unsure of this line: text it invented.
pub(super) fn is_silence(segment: &RawSegment) -> bool {
    segment.no_speech > NO_SPEECH_THRESHOLD && segment.mean_logprob < LOGPROB_THRESHOLD
}

/// The names and words to spell, as Whisper's prompt: tokens rather than text, so the model's
/// own tokenizer decides how many fit. Ported from Live Translation's `whisper/prompt.rs`.
#[derive(Debug, Default)]
pub(super) struct Prompt {
    /// Given to every window with `FullParams::set_tokens`, which, unlike
    /// `set_initial_prompt`, neither tokenizes again per window nor leaks a C string per call.
    pub tokens: Vec<i32>,
    /// The list as kept, for provenance: the terms that fit, joined as the model reads them.
    pub text: String,
    /// How many of the researcher's terms made it in.
    count: usize,
    /// Comma-split, normalised pieces of the terms that made it in, in order, each tagged with
    /// the index of the term it came from. Splitting on commas keeps `is_echo` matching entries
    /// like `"Ki-Zerbo, Joseph"`, while the term index keeps a single comma-containing name
    /// spoken on its own from being mistaken for an echo.
    pieces: Vec<(usize, String)>,
}

impl Prompt {
    /// The first of `terms`, in the researcher's order and within [`MAX_PROMPT_CHARS`], that
    /// fit `budget` tokens as one list, written as [`initial_prompt`] writes it. whisper.cpp
    /// keeps the *last* tokens of a prompt that is too long; stopping at the first term that
    /// does not fit keeps the top of the list instead.
    #[cfg(test)]
    pub fn fit(
        terms: &[String],
        budget: usize,
        mut tokenize: impl FnMut(&str) -> Option<Vec<i32>>,
    ) -> Self {
        match Self::try_fit(terms, budget, |text| {
            Ok::<_, std::convert::Infallible>(tokenize(text))
        }) {
            Ok(prompt) => prompt,
        }
    }

    /// Like [`Self::fit`], propagating helper failures (crash, timeout, stop) rather than
    /// mistaking them for a term the tokenizer refused.
    pub fn try_fit<E>(
        terms: &[String],
        budget: usize,
        mut tokenize: impl FnMut(&str) -> Result<Option<Vec<i32>>, E>,
    ) -> Result<Self, E> {
        let mut prompt = Self::default();
        let mut list = String::new();
        for term in offered(terms) {
            let candidate = if list.is_empty() {
                term.clone()
            } else {
                format!("{list}, {term}")
            };
            let text = format!("{candidate}.");
            match tokenize(&text)? {
                Some(tokens) if tokens.len() <= budget => {
                    let index = prompt.count;
                    prompt.tokens = tokens;
                    prompt.count += 1;
                    for piece in term
                        .split(PROMPT_SEPARATORS)
                        .map(bare)
                        .filter(|part| !part.is_empty())
                    {
                        prompt.pieces.push((index, piece));
                    }
                    prompt.text = text;
                    list = candidate;
                }
                _ => break,
            }
        }
        Ok(prompt)
    }

    /// How many of the terms offered made it in.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Whether a line is the prompt read back rather than speech: pieces spanning two or more
    /// of its terms in a row, in the list's order, and nothing else, as Whisper writes over noise
    /// or music it cannot make out. A single term said on its own (even one containing a comma,
    /// like `"Ki-Zerbo, Joseph"`) is kept: that is what the list is for.
    pub fn is_echo(&self, text: &str) -> bool {
        let parts: Vec<String> = text
            .split(PROMPT_SEPARATORS)
            .map(bare)
            .filter(|part| !part.is_empty())
            .collect();
        parts.len() >= 2
            && self.pieces.windows(parts.len()).any(|run| {
                run[0].0 != run[run.len() - 1].0
                    && run.iter().map(|(_, piece)| piece).eq(parts.iter())
            })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// One token per word: enough to count a budget by.
    fn words(text: &str) -> Option<Vec<i32>> {
        Some(
            text.split([' ', ','])
                .filter(|word| !word.is_empty())
                .map(|_| 1)
                .collect(),
        )
    }

    fn terms(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_top_of_the_list_is_kept_when_it_does_not_all_fit() {
        let list = terms(&["Samory Touré", "Ouaga\0dougou", "Bobo-Dioulasso", "IWAC"]);
        let prompt = Prompt::fit(&list, 4, words);
        assert_eq!(prompt.text, "Samory Touré, Ouagadougou, Bobo-Dioulasso.");
        assert_eq!(prompt.tokens.len(), 4);
        assert_eq!(Prompt::fit(&list, 100, words).len(), 4);
        assert!(Prompt::fit(&[], 100, words).tokens.is_empty());
        // A term the tokenizer refuses ends the list there.
        let refused = Prompt::fit(&list, 100, |t| (!t.contains("Bobo")).then(|| vec![0]));
        assert_eq!(refused.text, "Samory Touré, Ouagadougou.");
    }

    #[test]
    fn provenance_records_the_prompt_the_model_is_given() {
        let names = terms(&["Samory Touré", "Ouaga\0dougou"]);
        let recorded = initial_prompt(&names);
        assert_eq!(recorded.as_deref(), Some("Samory Touré, Ouagadougou."));
        assert_eq!(Some(Prompt::fit(&names, 223, words).text), recorded);
        assert_eq!(initial_prompt(&[]), None);
        let many: Vec<String> = (0..500).map(|i| format!("Name {i}")).collect();
        assert!(initial_prompt(&many).unwrap().len() <= MAX_PROMPT_CHARS);
    }

    #[test]
    fn the_list_read_back_is_an_echo_and_speech_is_not() {
        let prompt = Prompt::fit(&terms(&["IWAC", "Samory Touré", "Bouaké"]), 100, words);
        assert!(prompt.is_echo(" IWAC, Samory Touré, Bouaké."));
        assert!(prompt.is_echo("samory touré, bouaké"));
        assert!(!prompt.is_echo("IWAC."));
        assert!(!prompt.is_echo("Bouaké, IWAC"));
        assert!(!prompt.is_echo("IWAC, which Samory Touré founded"));
        assert!(!Prompt::default().is_echo("IWAC, Bouaké"));
    }

    #[test]
    fn only_unlikely_text_in_a_window_judged_silent_is_dropped() {
        let judged = |no_speech: f32, mean_logprob: f32| RawSegment {
            text: "Thank you.".into(),
            start_cs: 0,
            end_cs: 100,
            no_speech,
            mean_logprob,
        };
        assert!(is_silence(&judged(0.9, -1.4)));
        assert!(!is_silence(&judged(0.9, -0.2)));
        assert!(!is_silence(&judged(0.2, -1.6)));
    }

    #[test]
    fn comma_containing_entries_are_caught_in_echoes_but_kept_when_spoken_alone() {
        let prompt = Prompt::fit(
            &terms(&["Ki-Zerbo, Joseph", "Madore, Frédérick", "IWAC"]),
            100,
            words,
        );
        assert_eq!(prompt.len(), 3);
        assert!(prompt.is_echo("Ki-Zerbo, Joseph, Madore, Frédérick"));
        assert!(prompt.is_echo("Ki-Zerbo, Joseph, Madore, Frédérick, IWAC."));
        assert!(prompt.is_echo("Madore, Frédérick, IWAC"));
        assert!(prompt.is_echo("Joseph, Madore, Frédérick"));
        // One comma-containing name spoken on its own is real speech, not an echo.
        assert!(!prompt.is_echo("Ki-Zerbo, Joseph"));
        assert!(!prompt.is_echo("Madore, Frédérick."));
    }
}
