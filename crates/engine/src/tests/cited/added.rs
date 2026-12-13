//! A quotation the researcher adds from a passage selected in the frozen transcript: found in
//! the text, its speaker and time the turn's, kept in their corrections with the model's answer
//! unchanged, put back as it stood (the toast's Undo) and refused once altered, and written in
//! the quotations table as theirs.

use kalamu_core::analysis::cited::CitedEdit;

use super::*;

/// Where `words` stand in the text, in characters.
fn span(text: &str, words: &str) -> (u32, u32) {
    let at = text.find(words).unwrap_or_else(|| panic!("{words}"));
    let start = text[..at].chars().count() as u32;
    (start, start + words.chars().count() as u32)
}

#[tokio::test]
async fn a_passage_selected_in_the_transcript_is_added_as_the_researchers_quotation() {
    let f = interviews();
    let frozen = f.frozen().await;
    f.model.script(&[answer()]);
    let mut job = f
        .analysis(vec![frozen.clone()], None)
        .unwrap_or_else(|e| panic!("{e}"));
    job.output.formats = vec![ExportFormat::Csv];
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let (setup, source) = (job.setups[0].id, job.sources[0].id);
    let text = f
        .engine
        .cited_source(job.id, source)
        .unwrap_or_else(|e| panic!("{e}"))
        .text;
    let (start, end) = span(&text, "Et ensuite ?");
    let before = f
        .engine
        .store
        .source_corrections(job.id, setup, source)
        .unwrap_or_default();
    f.engine
        .edit_cited(
            job.id,
            setup,
            source,
            0,
            "themes",
            &CitedEdit::AddQuotation {
                entry: 1,
                start,
                end,
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let corrected = f.fields(&job, 0);
    let added = cited(&corrected, "themes").entries[1]
        .evidence
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("no quotation added"));
    assert!(added.added);
    assert_eq!(added.quote, "Et ensuite ?");
    // The interviewer's turn, and its time, from the transcript.
    assert_eq!(added.turn, 3);
    assert_eq!(added.speaker.as_deref(), Some("Interviewer"));
    assert_eq!(added.start_ms, Some(70_000));
    // The model's answer is unchanged.
    let model = f.engine.source_pieces(job.id, source).unwrap_or_default()[0]
        .ai_fields
        .clone();
    assert!(
        cited(&model, "themes")
            .entries
            .iter()
            .flat_map(|e| &e.evidence)
            .all(|e| !e.added)
    );

    // Written as theirs in the quotations table.
    let path = f
        .engine
        .write_outputs(&job, setup, source)
        .unwrap_or_default()
        .into_iter()
        .find(|p| p.ends_with(".quotations.csv"))
        .unwrap_or_default();
    let rows = std::fs::read_to_string(path).unwrap_or_default();
    assert!(rows.contains("Et ensuite ?,3,,researcher"), "{rows}");

    // Saved again as it stands (a toast's Undo puts a correction back so), it is kept; altered,
    // or starting with whitespace, it is refused; whereas spanning 2 turns succeeds with end_turn
    // and both speakers.
    let now = f
        .engine
        .store
        .source_corrections(job.id, setup, source)
        .unwrap_or_default();
    f.engine
        .save_correction(now[0].clone())
        .unwrap_or_else(|e| panic!("{e}"));
    let mut altered = now[0].clone();
    if let Some(fields) = altered.fields.as_mut()
        && let Some(FieldValue::Cited(value)) = fields
            .iter_mut()
            .find(|a| a.key == "themes")
            .map(|a| &mut a.value)
        && let Some(e) = value.entries[1].evidence.last_mut()
    {
        e.quote = "Et après ?".into();
    }
    assert!(matches!(
        f.engine.save_correction(altered),
        Err(EngineError::Cited(_))
    ));
    let (_, across) = span(&text, "Ensuite, «");
    f.engine
        .edit_cited(
            job.id,
            setup,
            source,
            0,
            "themes",
            &CitedEdit::AddQuotation {
                entry: 0,
                start,
                end: across,
            },
        )
        .unwrap_or_else(|e| panic!("two-turn quote should succeed: {e}"));
    let with_multi = f.fields(&job, 0);
    let multi_ev = cited(&with_multi, "themes").entries[0]
        .evidence
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("no multi-turn quotation"));
    assert_eq!(multi_ev.turn, 3);
    assert_eq!(multi_ev.end_turn, Some(4));
    assert_eq!(
        multi_ev.speakers,
        vec!["Interviewer".to_string(), "Awa".to_string()]
    );

    // Researcher can also add a whole new entry with an initial quotation.
    f.engine
        .edit_cited(
            job.id,
            setup,
            source,
            0,
            "themes",
            &CitedEdit::AddEntry {
                answers: std::collections::BTreeMap::from([("name".into(), "Solidarité".into())]),
                start: Some(start),
                end: Some(end),
            },
        )
        .unwrap_or_else(|e| panic!("add entry should succeed: {e}"));
    let with_new = f.fields(&job, 0);
    assert_eq!(cited(&with_new, "themes").entries.len(), 3);
    assert!(before.is_empty());
}

/// An interview's analysis written in the formats its dialog sends writes both tables as Excel
/// workbooks beside their CSV files, as every table is (the 1.10.0-rc2 test pass found no
/// `.xlsx`).
#[tokio::test]
async fn an_interview_analysis_writes_each_table_as_a_workbook_beside_its_csv() {
    let f = interviews();
    let frozen = f.frozen().await;
    f.model.script(&[answer()]);
    let mut job = f
        .analysis(vec![frozen], None)
        .unwrap_or_else(|e| panic!("{e}"));
    job.output.formats = vec![
        ExportFormat::Markdown,
        ExportFormat::Json,
        ExportFormat::Xlsx,
        ExportFormat::Csv,
    ];
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let written = f
        .engine
        .write_outputs(&job, job.setups[0].id, job.sources[0].id)
        .unwrap_or_default();
    for suffix in [
        ".analysis.md",
        ".analysis.json",
        ".analysis.xlsx",
        ".analysis.csv",
        ".analysis.quotations.xlsx",
        ".analysis.quotations.csv",
    ] {
        assert!(
            written.iter().any(|p| p.ends_with(suffix)),
            "{suffix} in {written:?}"
        );
    }
}
