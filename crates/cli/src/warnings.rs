//! The warnings about a job's finished pieces, in English lines and in JSON: printed once a run
//! ends, and shown with the job by `status`.

use kalamu_core::timed::Wordless;
use kalamu_core::{
    Alphabet, CutReason, Job, OtherLetters, PieceRef, ResultWarning, TranslationDoubt, clock,
};
use kalamu_engine::{Engine, PieceWarning, Warned};
use serde_json::{Value, json};

use crate::exit::CliError;
use crate::output::{Out, short};
use crate::translations;

/// One warning, as a line (`livre.pdf 3: …`) and as its JSON fields.
pub(crate) struct Said {
    pub line: String,
    pub fields: Value,
}

/// Prints the warnings about a job's finished pieces, once the run ends.
pub(crate) fn print(engine: &Engine, job: &Job, out: Out) -> Result<(), CliError> {
    for warning in of_job(engine, job, out)? {
        let mut event = warning.fields;
        event["event"] = json!("warning");
        out.say(format!("Warning: {}", warning.line), event);
    }
    Ok(())
}

/// The warnings about a job's finished pieces, worded. For a person, a translation's pages to
/// read against their originals are one line, which says what lists them.
pub(crate) fn of_job(engine: &Engine, job: &Job, out: Out) -> Result<Vec<Said>, CliError> {
    let warnings = engine.job_warnings(job.id)?;
    let translated = |w: &PieceWarning| matches!(w.warning, Warned::Translation(_));
    let (pages, others): (Vec<PieceWarning>, Vec<PieceWarning>) = warnings
        .into_iter()
        .partition(|w| !out.json && translated(w));
    let mut all: Vec<Said> = others.iter().map(|warning| said(job, warning)).collect();
    if !pages.is_empty() {
        let line = format!(
            "{} page(s) of the translation to read against their original: `kalamu-cli \
             translation {}` lists where",
            pages.len(),
            short(job.id)
        );
        let fields = Value::Null;
        all.push(Said { line, fields });
    }
    Ok(all)
}

fn said(job: &Job, warning: &PieceWarning) -> Said {
    let source = job.sources.iter().find(|s| s.id == warning.source_id);
    let file = source.map_or("?", |s| s.file_name.as_str());
    let setup = job.setups.iter().find(|s| s.id == warning.setup_id);
    let setup = setup.map_or("?", |s| s.label.as_str());
    let piece = warning.piece.label();
    let message = words(warning);

    let mut line = file.to_string();
    if !piece.is_empty() {
        line.push_str(&format!(" {piece}"));
    }
    if job.setups.len() > 1 {
        line.push_str(&format!(" ({setup})"));
    }
    line.push_str(&format!(": {message}"));

    let mut fields = json!({ "file": file, "piece": piece, "setup": setup, "message": message });
    match &warning.warning {
        Warned::CutOff(reason) => {
            fields["warning"] = json!("truncated");
            fields["reason"] = json!(reason);
        }
        Warned::Answer(noticed) => fields["warning"] = json!(noticed),
        Warned::Wordless(stretches) => {
            fields["warning"] = json!("wordless");
            fields["stretches"] = json!(in_recording(&warning.piece, stretches));
        }
        Warned::OtherLetters(letters) => {
            fields["warning"] = json!("other_letters");
            fields["letters"] = json!(letters);
        }
        Warned::Translation(doubts) => {
            let each = |d: &TranslationDoubt| json!({ "key": d.key, "about": d.about });
            fields["warning"] = json!("translation");
            fields["passages"] = doubts.iter().map(each).collect();
        }
    }
    Said { line, fields }
}

/// Stretches of a piece as they stand in its recording.
fn in_recording(piece: &PieceRef, stretches: &[Wordless]) -> Vec<Wordless> {
    let begins = match piece {
        PieceRef::Segment { start_ms, .. } => *start_ms,
        _ => 0,
    };
    let placed = stretches.iter().map(|s| Wordless {
        from_ms: begins + s.from_ms,
        to_ms: begins + s.to_ms,
    });
    placed.collect()
}

/// What a warning says, in plain English.
fn words(warning: &PieceWarning) -> String {
    match &warning.warning {
        Warned::CutOff(CutReason::Limit) => {
            "the answer stopped at the model's length limit: the end may be missing".into()
        }
        Warned::CutOff(CutReason::Filter) => {
            "the provider's filter stopped the answer: the end may be missing".into()
        }
        Warned::CutOff(CutReason::Other | CutReason::Repetition) => {
            "the provider stopped the answer early: the end may be missing".into()
        }
        Warned::Wordless(stretches) => {
            let stretches = in_recording(&warning.piece, stretches);
            let each = stretches
                .iter()
                .map(|s| format!("from {} to {}", clock(s.from_ms), clock(s.to_ms)));
            let each: Vec<String> = each.collect();
            format!(
                "no words {}: a silence, or speech the model left out",
                each.join(", ")
            )
        }
        Warned::Answer(ResultWarning::NoSpeakers) => {
            "speakers were requested, but the model returned no speaker labels".into()
        }
        Warned::Answer(ResultWarning::EmptyTranscript) => {
            "the model returned no text for this piece".into()
        }
        Warned::Answer(ResultWarning::BadTimestamps) => {
            "some timestamps fall outside the piece or jump backwards".into()
        }
        Warned::Answer(ResultWarning::Untranslated) => {
            "the text came back word for word: not translated, or in that language already".into()
        }
        Warned::OtherLetters(letters) => {
            let letters: Vec<_> = letters.iter().map(in_words).collect();
            let letters = letters.join("; ");
            format!("letters from another alphabet, to check against the source: {letters}")
        }
        Warned::Translation(doubts) => {
            let each = doubts.iter().map(|d| translations::in_words(&d.about));
            let each: Vec<String> = each.collect();
            format!("to read against the original: {}", each.join("; "))
        }
    }
}

/// `Cyrillic in “dáлары”`, `Arabic in “ت”, “۲” and 3 more`.
fn in_words(letters: &OtherLetters) -> String {
    let name = match letters.alphabet {
        Alphabet::Latin => "Latin in ",
        Alphabet::Romanian => "Romanian in ",
        Alphabet::Greek => "Greek in ",
        Alphabet::Cyrillic => "Cyrillic in ",
        Alphabet::Arabic => "Arabic in ",
        Alphabet::Hebrew => "Hebrew in ",
        Alphabet::Ethiopic => "Ethiopic in ",
        Alphabet::Devanagari => "Devanagari in ",
        Alphabet::Armenian => "Armenian in ",
        Alphabet::Georgian => "Georgian in ",
        Alphabet::Chinese => "Chinese in ",
        Alphabet::Japanese => "Japanese in ",
        Alphabet::Korean => "Korean in ",
        Alphabet::Other => "",
    };
    let words: Vec<_> = letters.words.iter().map(|w| format!("“{w}”")).collect();
    let more = match letters.more {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!("{name}{}{more}", words.join(", "))
}

#[cfg(test)]
mod tests {
    use kalamu_core::{SetupId, SourceId};

    use super::*;

    fn part(warning: Warned) -> PieceWarning {
        PieceWarning {
            setup_id: SetupId::new(),
            source_id: SourceId::new(),
            index: 3,
            piece: PieceRef::Segment {
                index: 3,
                start_ms: 2_400_000,
                end_ms: 3_120_000,
            },
            warning,
        }
    }

    /// Placed in the recording, not in the part that was sent.
    #[test]
    fn minutes_without_words_are_placed_in_the_recording() {
        let stretch = |from_ms, to_ms| Wordless { from_ms, to_ms };
        let warned = part(Warned::Wordless(vec![
            stretch(62_000, 250_000),
            stretch(600_000, 720_000),
        ]));
        assert_eq!(
            words(&warned),
            "no words from 00:41:02 to 00:44:10, from 00:50:00 to 00:52:00: a silence, or speech \
             the model left out"
        );
    }

    #[test]
    fn an_answer_cut_off_says_what_stopped_it() {
        let said = |reason| words(&part(Warned::CutOff(reason)));
        assert!(said(CutReason::Limit).contains("length limit"));
        assert!(said(CutReason::Filter).contains("filter"));
        assert!(said(CutReason::Other).contains("stopped the answer early"));
    }
}
