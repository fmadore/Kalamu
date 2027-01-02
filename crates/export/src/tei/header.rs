//! The TEI header: what the source is, who read it, how the text was encoded and what the
//! researcher corrected and reviewed.

use std::fmt::Write as _;

use kalamu_core::provenance::ProvenanceDocument;
use kalamu_core::{DescriptionField, ExportDocument, InputKind, PieceRef, SourceFile, Task};

use super::languages;
use crate::html_table::{Stretch, stretches};
use crate::layout::{esc, esc_content};

pub(super) fn header(x: &mut String, doc: &ExportDocument, speakers: &[String], speech: bool) {
    let p = &doc.provenance;
    let title = match p.documents.as_slice() {
        [one] => one.title.as_deref(),
        _ => None,
    }
    .unwrap_or(&doc.source.file_name);
    let read = match doc.task {
        Task::AudioTranscription => "Transcribed by",
        Task::TextCorrection => "Corrected by",
        Task::Translation => "Translated by",
        _ => "Read by",
    };
    // Who made an imported transcript or XML extraction is recorded without fabricating a model.
    let (did, kind, name) = if let Some(imported) = &p.imported {
        (
            format!(
                "Imported from {} subtitles by",
                imported.captions.format.name()
            ),
            "software",
            p.generator.name.clone(),
        )
    } else if let Some(imported) = &p.imported_ocr {
        (
            format!("Imported from {} by", imported.format.name()),
            "software",
            imported
                .creator
                .clone()
                .unwrap_or_else(|| p.generator.name.clone()),
        )
    } else {
        (
            read.to_string(),
            "model",
            format!("{} {}", p.read_by(), p.model),
        )
    };
    let _ = write!(
        x,
        "  <teiHeader>\n    <fileDesc>\n      <titleStmt>\n        <title>{}</title>\n        \
<respStmt>\n          <resp>{did}</resp>\n          <name type=\"{kind}\">{}</name>\n        \
</respStmt>\n      </titleStmt>\n      <publicationStmt>\n        <p>Unpublished file \
written by {} {}.</p>\n      </publicationStmt>\n      <sourceDesc>\n",
        esc_content(title),
        esc_content(&name),
        esc_content(&p.generator.name),
        esc_content(&p.generator.version),
    );
    for document in &p.documents {
        described(x, document);
    }
    source(x, doc);
    x.push_str("      </sourceDesc>\n    </fileDesc>\n");
    encoding(x, doc, speech);
    profile(x, doc, speakers);
    revisions(x, doc);
    x.push_str("  </teiHeader>\n");
}

/// The source as the researcher describes it: where it is kept, then what it is. Nothing for a
/// document left unnamed, a pseudonymised copy's.
fn described(x: &mut String, document: &ProvenanceDocument) {
    let Some(title) = &document.title else {
        return;
    };
    let part = |field: DescriptionField| {
        document
            .description
            .get(&field)
            .map(|p| p.value.trim())
            .filter(|v| !v.is_empty())
    };
    let held: Vec<(&str, &str)> = [
        ("repository", DescriptionField::Repository),
        ("collection", DescriptionField::Fonds),
        ("collection type=\"series\"", DescriptionField::Series),
        ("collection type=\"file\"", DescriptionField::File),
        ("idno type=\"shelfmark\"", DescriptionField::Shelfmark),
    ]
    .into_iter()
    .filter_map(|(tag, field)| Some((tag, part(field)?)))
    .collect();
    if !held.is_empty() {
        x.push_str("        <msDesc>\n          <msIdentifier>\n");
        for (tag, value) in held {
            element(x, 12, tag, value);
        }
        x.push_str("          </msIdentifier>\n        </msDesc>\n");
    }
    x.push_str("        <bibl>\n");
    element(x, 10, "title", title);
    for (tag, field) in [
        ("author", DescriptionField::Creator),
        ("date", DescriptionField::Date),
        ("note type=\"citation\"", DescriptionField::Citation),
    ] {
        if let Some(value) = part(field) {
            element(x, 10, tag, value);
        }
    }
    if let Some(key) = &document.citation_key {
        element(x, 10, "idno type=\"citation-key\"", key);
    }
    if let Some(address) = part(DescriptionField::Url) {
        element(x, 10, "idno type=\"URL\"", address);
    }
    if let Some(rights) = part(DescriptionField::Rights) {
        x.push_str("          <availability>\n");
        element(x, 12, "p", rights);
        x.push_str("          </availability>\n");
    }
    x.push_str("        </bibl>\n");
}

/// `<tag …>value</tag>` on a line of its own.
fn element(x: &mut String, indent: usize, tag: &str, value: &str) {
    let name = tag.split(' ').next().unwrap_or(tag);
    let _ = writeln!(x, "{:indent$}<{tag}>{}</{name}>", "", esc_content(value));
}

/// The file the text was read from: a recording as one, anything else by its name; for an
/// imported transcript, the recording paired with it, then the subtitle file.
fn source(x: &mut String, doc: &ExportDocument) {
    let file = doc.layout_source();
    if let Some(recording) = file.recording() {
        of_file(x, recording);
    }
    of_file(x, file);
    if doc.source.imported_ocr.is_some() && doc.layout_source.is_some() {
        of_file(x, &doc.source);
    }
}

fn of_file(x: &mut String, file: &SourceFile) {
    let kind = match file.kind {
        InputKind::Audio => Some("audio"),
        InputKind::Video | InputKind::YouTube => Some("video"),
        _ => None,
    };
    match kind {
        Some(kind) => {
            let _ = write!(
                x,
                "        <recordingStmt>\n          <recording type=\"{kind}\">\n            \
<p>{}</p>\n          </recording>\n        </recordingStmt>\n",
                esc_content(&file.file_name)
            );
        }
        None => {
            let _ = writeln!(
                x,
                "        <bibl type=\"file\"><title>{}</title></bibl>",
                esc_content(&file.file_name)
            );
        }
    }
}

fn encoding(x: &mut String, doc: &ExportDocument, speech: bool) {
    let p = &doc.provenance;
    let rule = if speech && p.imported.is_some() {
        "Each utterance is a subtitle as imported, with its start and end on the timeline."
    } else if speech {
        "Each utterance is a turn as transcribed, with its start and end on the timeline."
    } else {
        "Paragraphs are the text's blank lines and line beginnings its line breaks. A paragraph \
         that runs over a page is two."
    };
    let holds_a_table = |text: &str| {
        let mut stretches = stretches(text).into_iter();
        stretches.any(|stretch| matches!(stretch, Stretch::Table(_)))
    };
    let tables = if !speech && doc.parts.iter().any(|part| holds_a_table(&part.text)) {
        " A table is the one the model wrote in HTML."
    } else {
        ""
    };
    let _ = write!(
        x,
        "    <encodingDesc>\n      <editorialDecl>\n        <p>Encoded by rule from the text \
above; no element was added by a model. {rule} [illegible] and [inaudible] are gap, [word?] is \
unclear, and emphasis marks are hi.{tables}</p>\n      </editorialDecl>\n      <appInfo>\n        \
<application ident=\"{}\" version=\"{}\">\n          <label>{}</label>\n        \
</application>\n      </appInfo>\n    </encodingDesc>\n",
        ident(&p.generator.name),
        version(&p.generator.version),
        esc_content(&p.generator.name),
    );
}

/// A name as an XML identifier.
fn ident(name: &str) -> String {
    let out: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
    if out.starts_with(|c: char| c.is_ascii_alphabetic()) {
        out
    } else {
        format!("app{out}")
    }
}

/// A version as TEI writes one: numbers and dots, whatever follows them left out.
fn version(version: &str) -> String {
    let out: String = version
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let out = out.trim_matches('.');
    if out.is_empty() { "0" } else { out }.to_string()
}

fn profile(x: &mut String, doc: &ExportDocument, speakers: &[String]) {
    let languages = languages(doc);
    if languages.is_empty() && speakers.is_empty() {
        return;
    }
    x.push_str("    <profileDesc>\n");
    if !languages.is_empty() {
        x.push_str("      <langUsage>\n");
        for code in languages {
            let _ = writeln!(
                x,
                "        <language ident=\"{0}\">{0}</language>",
                esc(&code)
            );
        }
        x.push_str("      </langUsage>\n");
    }
    if !speakers.is_empty() {
        x.push_str("      <particDesc>\n        <listPerson>\n");
        for (i, name) in speakers.iter().enumerate() {
            let _ = writeln!(
                x,
                "          <person xml:id=\"speaker_{}\"><persName>{}</persName></person>",
                i + 1,
                esc_content(name)
            );
        }
        x.push_str("        </listPerson>\n      </particDesc>\n");
    }
    x.push_str("    </profileDesc>\n");
}

/// What was done to the text, the last first, so a draft is told from a reviewed text.
fn revisions(x: &mut String, doc: &ExportDocument) {
    let p = &doc.provenance;
    let list = |numbers: &[u32]| {
        numbers
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let unit = if doc
        .parts
        .iter()
        .any(|p| matches!(p.piece, PieceRef::Page { .. }))
    {
        "Pages"
    } else {
        "Parts"
    };
    x.push_str("    <revisionDesc>\n");
    let reviewed = if p.reviewed.is_empty() {
        "Not reviewed by a person.".to_string()
    } else if p.reviewed.len() == doc.parts.len() {
        "Reviewed by the researcher.".to_string()
    } else {
        format!("{unit} reviewed by the researcher: {}.", list(&p.reviewed))
    };
    element(x, 6, "change", &reviewed);
    if !p.corrected.is_empty() {
        let corrected = format!(
            "{unit} corrected by the researcher: {}.",
            list(&p.corrected)
        );
        element(x, 6, "change", &corrected);
    }
    let made = format!("change when=\"{}\"", p.created_at.utc_date_time());
    element(x, 6, &made, "File written from the text above.");
    x.push_str("    </revisionDesc>\n");
}
