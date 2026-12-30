//! A translation asked for in plain text and in parts, of a model that translates well and fills
//! a form badly ([`Recipe::plain_translations`](super::models::Recipe)).
//!
//! Every other model is given a text whole and answers in one JSON field. Asked so, Sunflower 9B
//! ran paragraphs together, joined a transcript's short lines and numbered them anew, and ended
//! its answer at the text's first quotation mark
//! ([decision](../../../../docs/decisions/2026-12-29-sunflower-9b-offline.md)).
//!
//! Here the text is given over the turns of one conversation, some paragraphs at a time
//! ([`parts`]). At each turn the model has read what came before with its own translation of it,
//! so a name stays the same, and its server reads only what is new. Paragraphs that do not all
//! come back are asked for again one at a time: nothing can then be joined, left out or moved,
//! since each answer is to the part it was asked. The whole is put in the field the request
//! asked for, and the engine reads it as any model's answer.
//!
//! A transcript is given by sentences, whose translation is shared out over the lines they were
//! said in. Given a line that stops in the middle of a sentence, the model went on by itself:
//! with a name, and fourteen passengers where the next line said five.

mod parts;

use std::ops::Range;

use kalamu_core::{
    AnalysisSchema, ProcessRequest, ProviderError, Task, Usage, aligned, correction, numbered,
    structured, timed::ends_sentence,
};
use serde_json::{Value, json};

use self::parts::{Form, Part};
use super::command::ChatAnswer;
use super::models::Recipe;

/// Added to the request, after the set-up's own: what makes the answer plain text, whatever the
/// prompt says of a field.
const ALONE: &str = "Answer with the translation alone, as plain text, without JSON.";
const PARAGRAPHS: &str = "Keep the paragraphs of the text: a blank line between two.";

/// The most of a text given in one turn, in bytes: enough for its sentences to be read together,
/// and its translation is far from the longest answer.
const TURN: usize = 3_000;

/// The most tokens the translation of some parts takes: these, and this many for each byte of
/// them. An English text put into Amharic took 0.8 a byte, the most seen. A model that goes past
/// it repeats itself, and would until its longest answer, half an hour on a processor.
const TOKENS: usize = 256;
const TOKENS_A_BYTE: usize = 2;

/// A text to translate, cut into parts, each of which must come back.
#[derive(Debug)]
pub(super) struct Translation {
    system: String,
    /// The document's name, given with the first turn's text: said again at each, it changed no
    /// translation and took its time.
    name: String,
    /// What is asked of the text, said once, after the first turn's.
    request: String,
    form: Form,
    parts: Vec<Part>,
    /// How many tokens fill a conversation: the next turn then begins another, so that a long
    /// text never passes the model's context.
    full: u64,
}

/// The conversation as the answers so far make it.
#[derive(Default)]
struct Talk<'a> {
    /// The parts given at each turn and what was answered.
    turns: Vec<(Range<usize>, &'a str)>,
    /// The first turn of the conversation under way.
    begun: usize,
    /// Each part's translation, in order.
    given: Vec<String>,
    /// Parts below this one are asked for one at a time.
    one_by_one: usize,
    /// A part that did not come back though it was asked for alone: nothing more is asked.
    lost: Option<(usize, Lost)>,
    usage: Usage,
}

/// How a part did not come back.
enum Lost {
    /// Its translation was cut short.
    Cut,
    Empty,
}

impl Translation {
    /// The text `request` gives to translate, for a model asked in plain text; `None` for any
    /// other request, which is asked for its fields.
    pub fn of(
        request: &ProcessRequest<'_>,
        fields: &AnalysisSchema,
        recipe: &Recipe,
    ) -> Option<Self> {
        if request.task != Task::Translation || !recipe.plain_translations {
            return None;
        }
        let text = structured::document_text(request.input);
        let (form, parts) = match fields.fields.as_slice() {
            [field] if field.key == correction::TEXT => Form::of_text(&text),
            [field] if field.key == numbered::LINES => Form::of_lines(&text),
            _ => return None,
        };
        // What is said of numbered lines goes: they are given as a text like another.
        let asked = request.user_prompt.replace(aligned::REQUEST, "");
        let how = match parts.len() {
            2.. => format!("{ALONE} {PARAGRAPHS}"),
            _ => ALONE.to_owned(),
        };
        Some(Self {
            system: request.prompt.to_owned(),
            name: request.input.file_name.clone(),
            request: format!("{}\n\n{how}", asked.trim()),
            form,
            parts,
            full: u64::from(recipe.context_tokens) / 2,
        })
    }

    /// The conversation after the answers in `said`. The same answers always give the same.
    fn talk<'a>(&self, said: &'a [ChatAnswer]) -> Talk<'a> {
        let mut talk = Talk::default();
        // What the server has read of the conversation, which the next request repeats.
        let mut read = 0;
        for answer in said {
            let asked = self.turn(&talk);
            let parts = &self.parts[asked.clone()];
            let Usage {
                input_tokens,
                output_tokens,
                ..
            } = answer.usage;
            talk.usage.input_tokens += input_tokens.saturating_sub(read);
            talk.usage.output_tokens += output_tokens;
            let kept = match given(parts, answer) {
                Ok(given) => {
                    talk.given.extend(given);
                    true
                }
                Err(lost) if asked.len() == 1 => {
                    talk.lost = Some((asked.start, lost));
                    true
                }
                // One at a time, then, and with this answer before its eyes: without it, the
                // model put a crash in another State. Where few full stops say what is of which
                // part, it gave with each what follows too, and is better without.
                Err(lost) => {
                    talk.one_by_one = asked.end;
                    let ended = parts.iter().filter(|part| ends_sentence(&part.text));
                    matches!(lost, Lost::Empty) && ended.count() * 2 >= parts.len()
                }
            };
            if kept {
                talk.turns.push((asked, answer.text.trim()));
                read = input_tokens + output_tokens;
                if read > self.full {
                    (talk.begun, read) = (talk.turns.len(), 0);
                }
            }
        }
        talk
    }

    /// The parts to give next: none when they have all come back, or when one never will.
    fn turn(&self, talk: &Talk<'_>) -> Range<usize> {
        let from = talk.given.len();
        let mut to = from;
        if talk.lost.is_none() {
            let mut bytes = 0;
            for part in &self.parts[from..] {
                bytes += part.text.len();
                if to > from && bytes > TURN {
                    break;
                }
                to += 1;
                // What follows a part without its full stop would come back joined to it.
                if part.open || from < talk.one_by_one {
                    break;
                }
            }
        }
        from..to
    }

    /// The next request after the answers in `said`: the messages of the conversation with the
    /// next parts to translate, and the most tokens their translation may take. `None` when
    /// nothing is left to ask.
    pub fn next(&self, said: &[ChatAnswer]) -> Option<(Value, u32)> {
        let talk = self.talk(said);
        let next = self.turn(&talk);
        if next.is_empty() {
            return None;
        }
        let text = |asked: Range<usize>| {
            let parts = self.parts[asked].iter().map(|part| part.text.as_str());
            parts.collect::<Vec<_>>().join("\n\n")
        };
        let most = TOKENS + text(next.clone()).len() * TOKENS_A_BYTE;
        let mut messages = vec![json!({ "role": "system", "content": self.system })];
        let turns = talk.turns.into_iter().skip(talk.begun);
        let turns = turns.map(|(asked, answer)| (asked, Some(answer)));
        for (i, (asked, answer)) in turns.chain([(next, None)]).enumerate() {
            let content = match i {
                0 => {
                    let document = structured::tagged(Some(&self.name), &text(asked));
                    format!("{document}\n\n{}", self.request)
                }
                _ => structured::tagged(None, &text(asked)),
            };
            messages.push(json!({ "role": "user", "content": content }));
            if let Some(answer) = answer {
                messages.push(json!({ "role": "assistant", "content": answer }));
            }
        }
        let most = u32::try_from(most).unwrap_or(u32::MAX);
        Some((Value::Array(messages), most))
    }

    /// The translation in the field the request asked for, and what the answers used, each
    /// request counted without the conversation it repeats. Refused when a part came back cut
    /// short, or empty, rather than kept without it.
    pub fn answered(&self, said: &[ChatAnswer]) -> Result<(String, Usage), ProviderError> {
        let talk = self.talk(said);
        match talk.lost {
            None => Ok((self.form.put_back(&talk.given).to_string(), talk.usage)),
            // Greedy decoding writes the same again: not worth retrying.
            Some((part, Lost::Cut)) => Err(ProviderError::Other(format!(
                "The offline model's translation did not come to an end{}. Choose another model, \
                 or split a long paragraph into shorter ones",
                self.form.place(part)
            ))),
            Some((part, Lost::Empty)) => Err(ProviderError::Unusable {
                reason: format!("the model returned no text{}", self.form.place(part)),
                usage: talk.usage,
            }),
        }
    }
}

/// The translation of each of the `parts` given together, or how they were lost: also when there
/// are not as many, so that it cannot be told which is of which.
fn given(parts: &[Part], answer: &ChatAnswer) -> Result<Vec<String>, Lost> {
    if answer.truncated {
        return Err(Lost::Cut);
    }
    let paragraphs = match (parts.len(), paragraphs(&answer.text)) {
        // A blank line the model added would make two paragraphs of one.
        (1, paragraphs) => vec![paragraphs.join("\n")],
        (asked, paragraphs) if asked == paragraphs.len() => paragraphs,
        _ => return Err(Lost::Empty),
    };
    let given = parts.iter().zip(&paragraphs);
    let given = given.map(|(part, paragraph)| part.translated(paragraph));
    given.collect::<Option<_>>().ok_or(Lost::Empty)
}

/// What the blank lines of a text set apart.
fn paragraphs(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let paragraphs = lines.split(|line| line.is_empty());
    let paragraphs = paragraphs.filter(|lines| !lines.is_empty());
    paragraphs.map(|lines| lines.join("\n")).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
