//! Answers with the passages that show them (#670): the ready-made analysis for a literature
//! review, and the researcher's own fields of that kind, saved, copied, shared and printed as
//! any field; the interviews' and the screening's quotations asked for as they always were.

use kalamu_core::{Field, FieldKind, PromptSnapshot, structured};

use super::*;

const EVIDENCE: &str = "analysis.literature_evidence";

fn text_field(label: &str) -> Field {
    Field {
        key: String::new(),
        label: label.into(),
        instructions: String::new(),
        kind: FieldKind::Text,
        reason: false,
        no_dictionary: false,
        part: None,
    }
}

/// *Whether the authors speak of women traders*, as a researcher adds it to an analysis.
fn own_question() -> Field {
    Field {
        kind: FieldKind::Cited {
            fields: vec![text_field("Answer")],
            max: Some(3),
            answer: true,
        },
        instructions: "What the text says of women traders".into(),
        ..text_field("Women traders")
    }
}

fn answers(fields: &[Field]) -> Vec<&str> {
    fields
        .iter()
        .filter(|f| matches!(f.kind, FieldKind::Cited { answer: true, .. }))
        .map(|f| f.key.as_str())
        .collect()
}

#[test]
fn the_literature_analysis_tells_the_authors_own_work_from_what_they_report()
-> Result<(), PromptError> {
    let library = PromptLibrary::in_memory();
    let preset = library.get(EVIDENCE)?;
    let schema = preset.schema.clone().unwrap_or_default();
    assert_eq!(schema.validate_analysis(), Ok(()));
    assert_eq!(
        answers(&schema.fields),
        [
            "central_argument",
            "sources_and_data",
            "findings",
            "limitations"
        ]
    );
    let french = RenderContext {
        languages: LanguageChoice::Auto,
        language_names: vec!["French".into()],
        answers: true,
        ..RenderContext::default()
    };
    let PromptSnapshot { text, schema, .. } = preset.snapshot(&french);
    // One argument, several findings, each left out when nothing shows it.
    assert!(text.contains("(`central_argument`, a list of at most one answer,"));
    assert!(text.contains("(`findings`, a list of answers (at most 8), most important first,"));
    assert_eq!(
        text.matches("leave out an answer that no words of the text show")
            .count(),
        4
    );
    // Whose work it is, asked beside each source and each finding.
    assert!(text.contains("exactly one of: Used by the authors, Only discussed"));
    assert!(text.contains("exactly one of: The authors' own, Reported from others"));
    assert!(!text.contains("{languages}"));
    // What is sent beside the prompt says the same.
    let sent = structured::schema(&schema.unwrap_or_default()).to_string();
    assert!(sent.contains("in French"));
    assert!(sent.contains("An answer that no words of the text show is not given at all."));
    // Read in parts, it has the step that brings them together.
    let step = preset
        .consolidation_snapshot(&french)
        .unwrap_or_else(|| panic!("no step"));
    assert!(
        step.text
            .contains("Make one entry of a source or a finding")
    );
    Ok(())
}

#[test]
fn a_question_answered_with_its_passages_is_kept_copied_and_shared() -> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(io)?;
    let mut library = PromptLibrary::open(dir.path())?;
    let mut own = library.get("analysis.summary_research")?;
    own.id = String::new();
    own.name = "Women traders".into();
    if let Some(schema) = own.schema.as_mut() {
        schema.fields.push(own_question());
    }
    let saved = library.save(own.clone())?;
    let kept = saved.schema.clone().unwrap_or_default();
    assert_eq!(answers(&kept.fields), ["women_traders"]);

    let reopened = PromptLibrary::open(dir.path())?.get(&saved.id)?;
    assert_eq!(reopened.schema, saved.schema);
    assert_eq!(library.duplicate(&saved.id, "Copy")?.schema, saved.schema);
    let file = library.export(std::slice::from_ref(&saved.id))?;
    assert_eq!(library.import(&file)?[0].schema, saved.schema);
    // Sent as asked, its variables filled in and nothing lost on the way.
    let sent = saved.snapshot(&RenderContext::default());
    assert_eq!(
        answers(&sent.schema.unwrap_or_default().fields),
        ["women_traders"]
    );

    // An answer needs a field to be written in.
    let mut bare = own;
    if let Some(FieldKind::Cited { fields, .. }) = bare
        .schema
        .as_mut()
        .and_then(|s| s.fields.last_mut())
        .map(|f| &mut f.kind)
    {
        fields.clear();
    }
    let refused = library.save(bare).err();
    assert_eq!(
        refused.map(|e| (e.code(), e.to_string())),
        Some((
            "prompt.no_answer_field",
            "\"Women traders\" needs a field for what each answer says".into()
        ))
    );
    Ok(())
}

/// The quotations the shipped analyses ask for are asked for in the same words, and their files
/// read and written without the new flag: nothing kept of an earlier job is asked again.
#[test]
fn quotations_asked_for_themselves_are_asked_as_before() -> Result<(), PromptError> {
    let mut library = PromptLibrary::in_memory();
    for id in [
        "analysis.interview",
        "analysis.interview_emic",
        "analysis.interview_interactional",
        "analysis.interview_life_history",
        "analysis.interview_focus_group",
        "analysis.quasi_identifiers",
        "analysis.screening",
    ] {
        let preset = library.get(id)?;
        let schema = preset.schema.clone().unwrap_or_default();
        assert!(answers(&schema.fields).is_empty(), "{id}");
        let text = preset.snapshot(&RenderContext::default()).text;
        assert!(!text.contains("leave out an answer"), "{id}");
        let sent = structured::schema(&schema).to_string();
        assert!(!sent.contains("An answer that no words"), "{id}");

        let file = library.export(&[id.to_string()])?;
        assert!(!file.contains("\"answer\""), "{id}");
        assert_eq!(library.import(&file)?[0].schema, preset.schema, "{id}");
    }
    Ok(())
}
