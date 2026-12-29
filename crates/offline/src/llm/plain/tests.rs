//! How a text to translate is cut, asked for over a conversation and put back together; then the
//! whole of it through the provider, the server played by the decision models' stand-in
//! (`decide::tests::fake`).

use std::path::PathBuf;
use std::sync::Arc;

use kalamu_core::{
    ApiKey, FieldValue, LanguageChoice, PieceRef, PreparedInput, ProcessOutput, Provider,
    ProviderError, Segment, SetupOptions, StopSignal, Tuning,
};

use super::parts::LONG_SENTENCE;
use super::*;
use crate::host::LlamaHost;
use crate::llm::LocalLlm;
use crate::llm::models::recipe;
use crate::llm::tests::summary;
use crate::models::{ModelFile, ModelManager, ModelSet};

const REQUEST: &str = "Translate the text above into English.";
const LETTER: &str = "Wasiƙa ta farko.\n\nKalmar \"Ganusi\" ta shahara.\n\nKaduna, 3 ga Mayu.";

fn input(text: &str) -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: text.as_bytes().to_vec().into(),
        file_name: "wasiƙa.txt".into(),
    }
}

/// Everything of a request but its text and its fields.
#[derive(Default)]
struct Rest {
    options: SetupOptions,
    tuning: Tuning,
    stop: StopSignal,
}

impl Rest {
    fn request<'a>(
        &'a self,
        task: Task,
        model: &'a str,
        user_prompt: &'a str,
        input: &'a PreparedInput,
        fields: &'a AnalysisSchema,
    ) -> ProcessRequest<'a> {
        ProcessRequest {
            questions: None,
            task,
            model,
            prompt: "You translate texts for researchers.",
            user_prompt,
            input,
            languages: &LanguageChoice::Auto,
            options: &self.options,
            tuning: &self.tuning,
            analysis: Some(fields),
            stop: &self.stop,
        }
    }
}

fn asked(task: Task, model: &str, fields: &AnalysisSchema) -> Option<Translation> {
    let (input, rest) = (input(LETTER), Rest::default());
    let request = rest.request(task, model, REQUEST, &input, fields);
    Translation::of(&request, fields, recipe(model).unwrap())
}

fn translation(text: &str) -> Translation {
    let (input, rest) = (input(text), Rest::default());
    let fields = correction::translation_schema();
    let request = rest.request(Task::Translation, "sunflower-9b", REQUEST, &input, &fields);
    Translation::of(&request, &fields, recipe("sunflower-9b").unwrap()).unwrap()
}

/// Answers of the model, the tokens of each request and its answer as the server counts them.
fn said(answers: &[(&str, u64, u64)]) -> Vec<ChatAnswer> {
    let answer = |(text, input_tokens, output_tokens): &(&str, u64, u64)| ChatAnswer {
        text: (*text).into(),
        usage: Usage {
            input_tokens: *input_tokens,
            output_tokens: *output_tokens,
            ..Usage::default()
        },
        truncated: false,
    };
    answers.iter().map(answer).collect()
}

/// The translation as the engine reads it, once these answers have come and none is left to ask.
fn put_back(translation: &Translation, answers: &[&str]) -> Result<String, ProviderError> {
    let answers: Vec<_> = answers.iter().map(|text| (*text, 0, 0)).collect();
    let answers = said(&answers);
    assert_eq!(
        next(translation, &answers),
        None,
        "something is left to ask"
    );
    let output = ProcessOutput {
        text: translation.answered(&answers)?.0,
        ..ProcessOutput::default()
    };
    let output = structured::finish(output, &correction::translation_schema()).unwrap();
    Ok(correction::text(&output.fields))
}

/// The messages of what is asked next.
fn next(translation: &Translation, said: &[ChatAnswer]) -> Option<Value> {
    translation.next(said).map(|(messages, _)| messages)
}

/// What the last thing asked gives to translate, and how many messages came before it.
fn last(messages: &Value) -> (String, usize) {
    let messages = messages.as_array().unwrap();
    let asked = messages.last().unwrap()["content"].as_str().unwrap();
    let text = asked.split_once(">\n").unwrap().1;
    let text = text.split_once("\n</document>").unwrap().0;
    (text.to_owned(), messages.len() - 1)
}

#[test]
fn only_a_translation_by_a_model_that_needs_it_is_asked_for_in_plain_text() {
    let fields = correction::translation_schema();
    assert!(asked(Task::Translation, "sunflower-9b", &fields).is_some());
    assert!(asked(Task::Translation, "gemma-4-e4b", &fields).is_none());
    assert!(asked(Task::TextCorrection, "sunflower-9b", &correction::schema()).is_none());
    assert!(asked(Task::Analysis, "sunflower-9b", &summary()).is_none());
}

/// Paragraphs of a third of a turn and a little more: two to a turn.
fn paragraph(word: &str) -> String {
    format!("{}.", vec![word; 130].join(" "))
}

/// The request and the document's name are said once; the text stays between its tags at every
/// turn, so that a question in it is translated and not answered.
#[test]
fn a_long_text_is_given_over_the_turns_of_one_conversation() {
    let [un, deux, trois] = ["ɗaya ta", "biyu ta", "uku ta"].map(paragraph);
    assert!(un.len() + deux.len() < TURN && un.len() + deux.len() + trois.len() > TURN);
    let translation = translation(&[un.as_str(), &deux, &trois].join("\n\n"));
    let turn = |role: &str, content: &str| json!({ "role": role, "content": content });
    let mut messages = vec![
        turn("system", "You translate texts for researchers."),
        turn(
            "user",
            &format!(
                "<document name=\"wasiƙa.txt\">\n{un}\n\n{deux}\n</document>\n\n\
                 Translate the text above into English.\n\n\
                 Answer with the translation alone, as plain text, without JSON. Keep the \
                 paragraphs of the text: a blank line between two."
            ),
        ),
    ];
    assert_eq!(next(&translation, &[]), Some(json!(messages)));

    messages.extend([
        turn("assistant", "One.\n\nTwo."),
        turn("user", &format!("<document>\n{trois}\n</document>")),
    ]);
    let answers = said(&[(" One.\n\nTwo.\n", 900, 10)]);
    assert_eq!(next(&translation, &answers), Some(json!(messages)));
    let back = put_back(&translation, &["One.\n\nTwo.", "Three."]).unwrap();
    assert_eq!(back, "One.\n\nTwo.\n\nThree.");
}

/// Sunflower 9B joins short lines, whatever it is told: what cannot be placed is not kept, but
/// the model has it before its eyes when it is asked for each paragraph.
#[test]
fn paragraphs_that_do_not_all_come_back_are_asked_for_again_one_at_a_time() {
    let letter = translation(LETTER);
    let together = "The first letter. The word \"Ganusi\" spread.\n\nKaduna.";
    let mut answers = said(&[(together, 100, 30)]);
    let again = next(&letter, &answers).unwrap();
    assert_eq!(last(&again), ("Wasiƙa ta farko.".into(), 3), "{again}");
    assert_eq!(again[2]["content"], together);
    answers.extend(said(&[("The first letter.", 140, 5)]));
    let again = next(&letter, &answers).unwrap();
    assert_eq!(last(&again), ("Kalmar \"Ganusi\" ta shahara.".into(), 5));
    assert_eq!(again[4]["content"], "The first letter.");
    answers.extend(said(&[
        ("\"Ganusi\" spread.", 160, 5),
        ("Kaduna, 3 May.", 180, 5),
    ]));
    assert_eq!(next(&letter, &answers), None);

    // All that was read and written is counted, what each request repeats only once.
    let (_, used) = letter.answered(&answers).unwrap();
    assert_eq!(
        used.input_tokens,
        100 + (140 - 130) + (160 - 145) + (180 - 165)
    );
    assert_eq!(used.output_tokens, 45);

    // Not before its eyes when few full stops say what is of which: it gave what follows too.
    let names = translation("Amadou Bala\n\nBala Kande\n\nKande Amadou");
    let joined = said(&[("Amadou Bala, Bala Kande, Kande Amadou", 0, 0)]);
    let again = next(&names, &joined).unwrap();
    assert_eq!(last(&again), ("Amadou Bala".into(), 1));
    assert!(again[1]["content"].as_str().unwrap().contains(REQUEST));
}

/// A translation cut short is asked for again paragraph by paragraph, and refused at once, with
/// nothing more asked, when a paragraph by itself is cut short too.
#[test]
fn a_translation_cut_short_is_never_kept() {
    let letter = translation(LETTER);
    let mut answers = said(&[("The first letter.\n\nThe word.\n\nKad", 0, 0)]);
    answers[0].truncated = true;
    assert_eq!(last(&next(&letter, &answers).unwrap()).1, 1);
    answers.extend(said(&[("One.", 0, 0), ("Two, two, two", 0, 0)]));
    answers[2].truncated = true;
    assert_eq!(next(&letter, &answers), None);
    let refused = letter.answered(&answers).unwrap_err().to_string();
    assert!(
        refused.contains("did not come to an end for part 2 of 3."),
        "{refused}"
    );
}

#[test]
fn a_conversation_that_fills_half_the_context_is_begun_anew() {
    let text = [
        "ɗaya ta", "biyu ta", "uku ta", "huɗu ta", "biyar ta", "shida ta",
    ];
    let translation = translation(&text.map(paragraph).join("\n\n"));
    let half = u64::from(recipe("sunflower-9b").unwrap().context_tokens) / 2;
    let answers = said(&[("One.\n\nTwo.", half, 20), ("Three.\n\nFour.", 90, 10)]);
    // The first answer filled it: the next turn has the request and nothing before it.
    let second = next(&translation, &answers[..1]).unwrap();
    assert_eq!(last(&second).1, 1);
    let asked = second[1]["content"].as_str().unwrap();
    assert!(
        asked.contains("uku ta") && asked.contains(REQUEST),
        "{asked}"
    );
    assert_eq!(last(&next(&translation, &answers).unwrap()).1, 3);
    assert_eq!(translation.talk(&answers).usage.input_tokens, half + 90);
}

/// A model that repeats itself is stopped long before its longest answer, wherever it does.
#[test]
fn each_answer_is_as_long_as_its_text_may_take() {
    let most = |translation: &Translation, answers| translation.next(answers).unwrap().1;
    let letter = translation(LETTER);
    let bytes = |text: &str| text.len() as u32;
    assert_eq!(most(&letter, &[]), 256 + 2 * bytes(LETTER));
    let together = said(&[("The first letter. The word spread.", 0, 0)]);
    assert_eq!(
        most(&letter, &together),
        256 + 2 * bytes("Wasiƙa ta farko.")
    );
}

#[test]
fn a_translation_is_put_back_with_its_lines_its_paragraphs_and_its_quotation_marks() {
    assert_eq!(
        put_back(
            &translation(LETTER),
            &["The first letter.\n \nThe word \"Ganusi\" spread.\n\n\nKaduna, 3 May.\n"]
        )
        .unwrap(),
        "The first letter.\n\nThe word \"Ganusi\" spread.\n\nKaduna, 3 May."
    );
    // Asked for with a blank line between two, a Word file's lines come back as lines.
    let word = translation("Layi na farko.\nLayi na biyu.\n\nƘarshe.");
    assert_eq!(
        last(&next(&word, &[]).unwrap()).0,
        "Layi na farko.\n\nLayi na biyu.\n\nƘarshe."
    );
    assert_eq!(
        put_back(&word, &["First line.\n\nSecond line.\n\nThe end."]).unwrap(),
        "First line.\nSecond line.\n\nThe end."
    );
    // A text of one paragraph is taken as it comes; a blank line would make two of it.
    let one = translation("Kaduna, 3 ga Mayu.");
    assert_eq!(
        put_back(&one, &["Kaduna,\n\n3 May."]).unwrap(),
        "Kaduna,\n3 May."
    );
}

#[test]
fn a_part_that_comes_back_empty_is_refused_unless_it_holds_no_word() {
    let refused = |translation: &Translation, answers: &[&str]| {
        let usage = Usage::default();
        match put_back(translation, answers) {
            Err(ProviderError::Unusable { reason, usage: u }) if u == usage => reason,
            other => panic!("kept: {other:?}"),
        }
    };
    let letter = translation(LETTER);
    assert_eq!(
        refused(&letter, &["", "The first letter.", " \n"]),
        "the model returned no text for part 2 of 3"
    );
    let one = translation("Wasiƙa.");
    assert_eq!(refused(&one, &[""]), "the model returned no text");
    let numbered = translation("Wasiƙa.\n\n— 12 —\n\nƘarshe.");
    assert_eq!(
        put_back(
            &numbered,
            &["A letter.\n\nThe end.", "A letter.", "", "The end."]
        )
        .unwrap(),
        "A letter.\n\n— 12 —\n\nThe end."
    );
}

/// The lines of a transcript, a second each: who speaks, and what they say.
fn transcript(lines: &[(&str, &str)]) -> Vec<Segment> {
    let line = |(i, (speaker, text)): (u64, &(&str, &str))| Segment {
        start_ms: i * 1_000,
        end_ms: (i + 1) * 1_000,
        speaker: Some((*speaker).to_owned()),
        text: (*text).to_owned(),
        cue: None,
    };
    (0..).zip(lines).map(line).collect()
}

/// A passage of a transcript's lines to translate, as the engine asks for it.
fn passage(lines: &[Segment], range: Range<usize>) -> Translation {
    let (input, rest) = (input(&aligned::units(lines, range)), Rest::default());
    let fields = aligned::schema();
    let prompt = format!("{REQUEST}\n\n{}", aligned::REQUEST);
    let request = rest.request(Task::Translation, "sunflower-9b", &prompt, &input, &fields);
    Translation::of(&request, &fields, recipe("sunflower-9b").unwrap()).unwrap()
}

/// The lines as the engine reads them back, once these answers have come and none is left to ask:
/// the second each begins at, and its translation.
fn lines_back(
    translation: &Translation,
    answers: &[&str],
    lines: &[Segment],
    range: Range<usize>,
) -> Vec<(u64, String)> {
    let answers: Vec<_> = answers.iter().map(|text| (*text, 0, 0)).collect();
    let answers = said(&answers);
    assert_eq!(next(translation, &answers), None);
    let output = ProcessOutput {
        text: translation.answered(&answers).unwrap().0,
        ..ProcessOutput::default()
    };
    let output = structured::finish(output, &aligned::schema()).unwrap();
    let back = aligned::read(&output.fields, lines, range).unwrap();
    let back = back.into_iter().map(|l| (l.start_ms / 1_000, l.text));
    back.collect()
}

/// A line that stops in the middle of a sentence is never given alone: the model goes on by
/// itself, and makes up what the next line says.
#[test]
fn a_transcript_is_given_by_sentences_shared_out_over_their_lines() {
    let lines = transcript(&[
        ("Amina", "Sannu."),
        ("Bala", "Sarkin Buganda ne ya kashe su, Mwanga II,"),
        ("Bala", "don sun ƙi yadda su kafircewa imaninsu."),
        ("Amina", "Mutum nawa"),
        ("Bala", "[ana dariya] Sun kai arba'in"),
        ("Bala", "da biyar."),
    ]);
    let translation = passage(&lines, 1..6);
    let first = next(&translation, &[]).unwrap();
    // Without numbers, and without what is said of them. A question left without its mark ends
    // where another person speaks, and nothing is given with it that could be taken for its end.
    let given = "<document name=\"wasiƙa.txt\">\n\
                 Sarkin Buganda ne ya kashe su, Mwanga II, don sun ƙi yadda su kafircewa \
                 imaninsu.\n\nMutum nawa …\n</document>\n\n\
                 Translate the text above into English.\n\n\
                 Answer with the translation alone, as plain text, without JSON. \
                 Keep the paragraphs of the text: a blank line between two.";
    assert_eq!(first[1]["content"], given);
    let answers = [
        "They were killed by the King of Buganda, Mwanga II, for refusing to renounce their \
         faith.\n\nHow many people…",
        "[laughs] They were forty-five.",
    ];
    let expected = [
        "They were killed by the King of Buganda,",
        "Mwanga II, for refusing to renounce their faith.",
        "How many people",
        "[laughs] They were",
        "forty-five.",
    ];
    let expected: Vec<_> = (1..).zip(expected.map(str::to_owned)).collect();
    assert_eq!(lines_back(&translation, &answers, &lines, 1..6), expected);

    let silent = said(&[(answers[0], 0, 0), ("", 0, 0)]);
    let refused = translation.answered(&silent).unwrap_err().to_string();
    assert!(
        refused.ends_with("the model returned no text for lines 5 to 6"),
        "{refused}"
    );
}

/// Sentences are given together, as paragraphs are, and one by one when they do not all come
/// back. Lines without a full stop come back in one piece: some of them are given at a time.
#[test]
fn sentences_are_given_together_and_lines_without_a_full_stop_a_few_at_a_time() {
    let lines = transcript(&[
        ("Amina", "Ina kwana?"),
        ("Bala", "Lafiya lau."),
        ("Amina", "Na gode."),
    ]);
    let translation = passage(&lines, 0..3);
    let together = last(&next(&translation, &[]).unwrap());
    assert_eq!(
        together,
        ("Ina kwana?\n\nLafiya lau.\n\nNa gode.".into(), 1)
    );
    let joined = said(&[("Good morning? Very well. Thank you.", 0, 0)]);
    let again = last(&next(&translation, &joined).unwrap());
    assert_eq!(again, ("Ina kwana?".into(), 3));

    let words = "ina zuwa gida ".repeat(5);
    let lines: Vec<_> = (0..20).map(|_| ("Bala", words.trim())).collect();
    let translation = passage(&transcript(&lines), 0..20);
    let first = last(&next(&translation, &[]).unwrap()).0;
    assert!(first.ends_with("gida …"), "{first}");
    let given = |text: &str| text.matches("ina zuwa gida").count() / 5;
    assert_eq!(given(&first), LONG_SENTENCE / words.len() + 1);
    let second = last(&next(&translation, &said(&[("I am going home", 0, 0)])).unwrap());
    assert_eq!((given(&second.0), second.1), (given(&first), 3));
}

/// A model file small enough for a test, pinned as the real one is (the SHA-256 of "abc").
static TINY: [ModelFile; 1] = [ModelFile {
    id: "sunflower-9b",
    file: "tiny.gguf",
    bytes: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    source: "",
    languages: &[],
    pair: None,
    memory: None,
}];
static TINY_SET: ModelSet = ModelSet {
    files: &TINY,
    companion: None,
};

struct Setup {
    dir: tempfile::TempDir,
    llm: LocalLlm,
}

impl Setup {
    /// The stand-in answers with the last text it is given, in capitals, its paragraphs run
    /// together.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (models, seen) = (dir.path().join("models"), dir.path().join("seen"));
        std::fs::create_dir_all(&models).unwrap();
        std::fs::create_dir_all(&seen).unwrap();
        std::fs::write(models.join("tiny.gguf"), b"abc").unwrap();
        let host = Arc::new(LlamaHost::new(
            Some(crate::decide::tests::fake("chat", &seen)),
            Vec::new(),
            false,
            None,
            PathBuf::new(),
            dir.path().join("scratch"),
        ));
        let llm = LocalLlm::new(ModelManager::new(models, &TINY_SET), host);
        Self { dir, llm }
    }

    async fn translated(&self, text: &str) -> Result<ProcessOutput, ProviderError> {
        let (input, rest) = (input(text), Rest::default());
        let fields = correction::translation_schema();
        let request = rest.request(Task::Translation, "sunflower-9b", REQUEST, &input, &fields);
        self.llm.process(&ApiKey::new(""), request).await
    }

    fn seen(&self, what: &str) -> Vec<String> {
        let seen = std::fs::read_to_string(self.dir.path().join("seen").join(what)).unwrap();
        seen.lines().map(str::to_owned).collect()
    }
}

#[tokio::test]
async fn a_text_whose_paragraphs_run_together_is_put_back_together_from_each_of_them() {
    let setup = Setup::new();
    let output = setup.translated(LETTER).await.unwrap();
    assert_eq!(
        output.fields[0].value,
        FieldValue::Text(LETTER.to_uppercase())
    );
    // The whole letter, then its three paragraphs, none held to a form.
    let requests = setup.seen("requests");
    assert_eq!(requests.len(), 4);
    assert!(requests.iter().all(|r| !r.contains("response_format")));
    let used = Usage {
        input_tokens: 400,
        output_tokens: 40,
        ..Usage::default()
    };
    assert_eq!(output.usage, used);

    // A paragraph it says nothing for: refused with what it used, not kept without it, and
    // nothing asked of what follows.
    let silent = LETTER.replace("Kalmar \"Ganusi\" ta shahara.", "(silence)");
    match setup.translated(&silent).await {
        Err(ProviderError::Unusable { reason, usage }) => {
            assert_eq!(reason, "the model returned no text for part 2 of 3");
            assert_eq!((usage.input_tokens, usage.output_tokens), (300, 30));
        }
        other => panic!("kept: {other:?}"),
    }
    assert_eq!(setup.seen("starts").len(), 1, "one server for all of it");
}

#[test]
fn the_record_says_that_a_translation_was_asked_for_in_plain_text() {
    let llm = Setup::new().llm;
    let format = |task| {
        let settings = llm.request_settings(task, "sunflower-9b", &Tuning::default());
        let said = settings.into_iter().find(|s| s.name == "answer_format");
        said.map(|s| s.value)
    };
    let said = format(Task::Translation);
    assert_eq!(said.as_deref(), Some("plain text, in parts"));
    assert_eq!(format(Task::Analysis), None);
}
