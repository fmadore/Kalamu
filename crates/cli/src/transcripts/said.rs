//! What `kalamu-cli transcripts` says: a subtitle file's look, what was imported, a recording.

use kalamu_core::captions::{CaptionNote, CaptionsPreview, Cue, CueAt, NameFound};
use kalamu_core::{CaptionMatter, Job, RecordingDoubt, clock};
use kalamu_engine::{CaptionsFound, CaptionsLook, RecordingLook};
use serde_json::json;

use crate::output::{Out, short};

/// What one file holds, or why it cannot be imported; whether it can.
pub(super) fn look(look: &CaptionsLook, out: Out) -> bool {
    let file = &look.file_name;
    let refused = |message: String, faults: serde_json::Value| {
        out.say(
            format!("{file}: cannot be imported: {message}"),
            json!({
                "event": "not_read",
                "file": file,
                "path": look.path,
                "message": message,
                "faults": faults,
            }),
        );
        false
    };
    let preview = match &look.found {
        CaptionsFound::Subtitles { preview } => preview,
        CaptionsFound::Refused(why) => {
            let more = why.count as usize - why.faults.len();
            let more = match more {
                0 => String::new(),
                more => format!("; and {more} more"),
            };
            return refused(format!("{why}{more}"), json!(why.faults));
        }
        CaptionsFound::Unreadable { reason } => {
            let why = reason.detail.as_ref().unwrap_or(&reason.id);
            return refused(format!("it could not be opened ({why})"), json!([]));
        }
    };
    let lines = lines_of(preview, look.recording.as_ref());
    out.say(
        std::iter::once(format!(
            "{file}: {} subtitle(s) in {}, {} to {}",
            preview.cues,
            preview.format.name(),
            clock(preview.start_ms),
            clock(preview.end_ms)
        ))
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n"),
        json!({
            "event": "subtitles",
            "file": file,
            "path": look.path,
            "preview": preview,
            "recording": look.recording,
        }),
    );
    true
}

/// What is said of a file under its first line.
fn lines_of(preview: &CaptionsPreview, beside: Option<&RecordingLook>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = |what: &str, said: String| lines.push(format!("  {what:<10}{said}"));
    if let Some(cue) = preview.first.first() {
        line("first", cue_line(cue));
    }
    if let Some(cue) = preview.last.last() {
        line("last", cue_line(cue));
    }
    if let Some(language) = &preview.language {
        line("language", language.as_str().to_string());
    }
    if !preview.voices.is_empty() {
        line("speakers", names(&preview.voices));
    }
    if !preview.names.is_empty() {
        let how = "read as speakers, unless you name others with --speaker or none with \
                   --no-speakers";
        line("names", format!("{}: {how}", names(&preview.names)));
    }
    for note in &preview.notes {
        line("note", note_line(note));
    }
    match beside {
        Some(found) => line("recording", recording(found)),
        None => line("recording", "none beside it under its name".into()),
    }
    lines
}

fn cue_line(cue: &Cue) -> String {
    let speaker = cue.speaker.as_ref().map(|s| format!("{s}: "));
    let words = cue.text.replace('\n', " / ");
    format!(
        "{}  {}{words}",
        clock(cue.start_ms),
        speaker.unwrap_or_default()
    )
}

fn names(found: &[NameFound]) -> String {
    let named = found.iter().map(|n| format!("{} ({})", n.name, n.cues));
    named.collect::<Vec<_>>().join(", ")
}

/// A recording, and why it may be another one's.
pub(crate) fn recording(found: &RecordingLook) -> String {
    let long = found.duration_ms.map(|ms| format!(", {}", clock(ms)));
    let doubt = found.doubt.map(|doubt| match doubt {
        RecordingDoubt::EndsBefore { subtitles_ms, .. } => format!(
            ": it may be another one's, as it ends before the last subtitle does ({})",
            clock(subtitles_ms)
        ),
        RecordingDoubt::GoesOn { subtitles_ms, .. } => format!(
            ": it may be another one's, as it goes on long after the last subtitle ({})",
            clock(subtitles_ms)
        ),
        RecordingDoubt::Unmeasured => {
            ": how long it is cannot be told, so it was not compared with the subtitles".into()
        }
    });
    format!(
        "{}{}{}",
        found.file_name,
        long.unwrap_or_default(),
        doubt.unwrap_or_default()
    )
}

fn note_line(note: &CaptionNote) -> String {
    let n = note.count;
    let of = |one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let said = match note.about {
        CaptionMatter::Overlap => of(
            "begins before another has ended: both keep their times",
            "begin before another has ended: each keeps its times",
        ),
        CaptionMatter::OutOfOrder => of(
            "begins before the one above it: the file's order is kept",
            "begin before the one above them: the file's order is kept",
        ),
        CaptionMatter::NoLength => of("ends when it begins", "end when they begin"),
        CaptionMatter::NoWords => of(
            "has no words, and is left out",
            "have no words, and are left out",
        ),
        CaptionMatter::EmptyLine => of(
            "has words after an empty line, which are kept with it",
            "have words after an empty line, which are kept with them",
        ),
        CaptionMatter::SeveralVoices => of(
            "has several people speaking: their names stay among the words",
            "have several people speaking: their names stay among the words",
        ),
        CaptionMatter::Formatting => of(
            "has italics, colours or the time of each word, which are not kept",
            "have italics, colours or the time of each word, which are not kept",
        ),
        CaptionMatter::Position => of(
            "says where it stands on the screen, which is not kept",
            "say where they stand on the screen, which is not kept",
        ),
        CaptionMatter::Comments => of(
            "comment or line belongs to no subtitle, and is not kept",
            "comments or lines belong to no subtitle, and are not kept",
        ),
        CaptionMatter::Styles => of(
            "style or region is not kept",
            "styles or regions are not kept",
        ),
        CaptionMatter::ShortFraction => of(
            "has a time with one or two digits after the comma, read as tenths or hundredths",
            "have a time with one or two digits after the comma, read as tenths or hundredths",
        ),
        CaptionMatter::Rolling => of(
            "begins with the words the one before ended on: those words are there twice",
            "begin with the words the one before ended on, as subtitles made while the recording \
             plays do: those words are there more than once",
        ),
    };
    let at = |cue: &CueAt| format!("subtitle {}, line {}", cue.number, cue.line);
    let first: Vec<String> = note.first.iter().map(at).collect();
    match first.is_empty() {
        true => said,
        false => format!("{said} ({})", first.join("; ")),
    }
}

/// A job just imported, and each of its transcripts.
pub(super) fn imported(job: &Job, out: Out) {
    out.say(
        format!(
            "Job {} “{}”: {} file(s) imported, no model asked",
            short(job.id),
            job.name,
            job.sources.len()
        ),
        json!({
            "event": "imported",
            "job": job.id,
            "name": job.name,
            "files": job.sources.len(),
            "languages": job.settings.languages,
        }),
    );
    for source in &job.sources {
        let Some(imported) = &source.imported else {
            continue;
        };
        let captions = &imported.captions;
        let paired = RecordingLook::paired_with(source);
        let mut human = format!("  {}: {} subtitle(s)", source.file_name, captions.cues);
        if !captions.names_read_as_speakers.is_empty() {
            let names = captions.names_read_as_speakers.join(", ");
            human.push_str(&format!("; speakers {names}"));
        }
        if let Some(found) = &paired {
            human.push_str(&format!("; recording {}", recording(found)));
        }
        out.say(
            human,
            json!({
                "event": "transcript",
                "job": job.id,
                "source": source.id,
                "file": source.file_name,
                "imported": captions,
                "recording": paired,
            }),
        );
    }
}
