use kalamu_core::{AnalysisSchema, FieldKind, LanguageChoice, LanguageCode, LineBreaks};

use super::*;

mod default_order;
mod interface_fields;
mod interface_references;
mod question;
mod question_edits;
mod question_sets;
mod records;
mod supported;
mod workflow_edits;

#[test]
fn every_task_has_defaults_and_ids_are_unique() {
    let library = PromptLibrary::in_memory();
    assert!(!library.list(Some(Task::TextExtraction)).is_empty());
    assert!(!library.list(Some(Task::AudioTranscription)).is_empty());
    let mut ids: Vec<_> = defaults::DEFAULTS.iter().map(|d| d.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), defaults::DEFAULTS.len());
    assert!(
        defaults::DEFAULTS
            .iter()
            .all(|d| !d.instructions.trim().is_empty())
    );
}

#[test]
fn editing_a_default_overrides_it_and_reset_restores_it() -> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(io)?;
    let mut library = PromptLibrary::open(dir.path())?;
    let mut preset = library.get("text_extraction.newspaper")?;
    preset.instructions = "Shorter.".into();
    library.save(preset)?;

    let reopened = PromptLibrary::open(dir.path())?;
    let edited = reopened.get("text_extraction.newspaper")?;
    assert_eq!(edited.instructions, "Shorter.");
    assert!(edited.modified);

    let mut library = reopened;
    library.delete("text_extraction.newspaper")?;
    let restored = library.get("text_extraction.newspaper")?;
    assert!(!restored.modified);
    assert!(restored.instructions.contains("## Reading order"));
    Ok(())
}

#[test]
fn a_retired_default_gives_the_one_that_replaced_it() -> Result<(), PromptError> {
    let library = PromptLibrary::in_memory();
    for (old, new) in defaults::RETIRED {
        assert!(!defaults::DEFAULTS.iter().any(|d| d.id == *old), "{old}");
        let replacement = library.get(old)?;
        assert_eq!(replacement.id, *new);
        assert!(replacement.builtin && !replacement.modified);
    }
    assert!(
        !library
            .list(None)
            .iter()
            .any(|p| defaults::RETIRED.iter().any(|(old, _)| *old == p.id))
    );
    Ok(())
}

/// A preset file edited by hand to give an id that is a path is not loaded, and deleting that
/// id removes nothing outside the folder.
#[test]
fn a_preset_whose_id_is_a_path_is_skipped_and_never_deleted() -> Result<(), PromptError> {
    let root = tempfile::tempdir().map_err(io)?;
    let dir = root.path().join("presets");
    fs::create_dir_all(&dir).map_err(io)?;
    let outside = root.path().join("settings.json");
    fs::write(&outside, "{}").map_err(io)?;
    let mut planted = PromptLibrary::in_memory().get("text_extraction.handwritten")?;
    planted.id = "../settings".into();
    planted.builtin = false;
    write_atomic(&dir.join("planted.json"), &planted)?;

    let mut library = PromptLibrary::open(&dir)?;
    assert!(library.get("../settings").is_err());
    assert!(library.delete("../settings").is_err());
    assert!(outside.is_file());
    Ok(())
}

#[test]
fn an_edited_retired_default_stays_the_researchers_own() -> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(io)?;
    let mut edited = PromptLibrary::in_memory().get("text_extraction.handwritten")?;
    edited.id = "text_extraction.handwriting_french".into();
    edited.name = "Handwritten letter or document (French)".into();
    edited.instructions = "Lettres du cercle de Kaya.".into();
    edited.modified = true;
    write_atomic(
        &dir.path().join("text_extraction.handwriting_french.json"),
        &edited,
    )?;

    let mut library = PromptLibrary::open(dir.path())?;
    let own = library.get("text_extraction.handwriting_french")?;
    assert_eq!(own.instructions, "Lettres du cercle de Kaya.");
    assert!(!own.builtin && !own.modified);
    let listed = library.list(Some(Task::TextExtraction));
    assert_eq!(listed.last().map(|p| p.id.as_str()), Some(own.id.as_str()));

    // Saving it again keeps its file; deleting it leaves the replacement.
    let saved = library.save(own)?;
    assert_eq!(saved.id, "text_extraction.handwriting_french");
    assert_eq!(fs::read_dir(dir.path()).map_err(io)?.count(), 1);
    library.delete(&saved.id)?;
    assert_eq!(
        library.get("text_extraction.handwriting_french")?.id,
        "text_extraction.handwritten"
    );
    Ok(())
}

#[test]
fn extraction_and_transcription_defaults_keep_the_engines_conventions() {
    let library = PromptLibrary::in_memory();
    for preset in library.list(Some(Task::TextExtraction)) {
        // The engine reads this exact answer as an empty page.
        assert!(
            preset.instructions.contains("`[BLANK PAGE]`"),
            "{}",
            preset.id
        );
        // A choice of lines made in New job replaces the preset's own.
        assert!(
            preset.instructions.contains("it replaces this section"),
            "{}",
            preset.id
        );
    }
    let two = RenderContext {
        speakers: Some(2),
        ..RenderContext::default()
    };
    for preset in library.list(Some(Task::AudioTranscription)) {
        let text = preset.snapshot(&two).text;
        assert!(text.contains("has 2 speaker(s)"), "{}", preset.id);
        // Lines the review reads as timed turns and speaker labels.
        assert!(text.contains("[00:00:01] Speaker 1: "), "{}", preset.id);
    }
}

#[test]
fn user_presets_are_saved_duplicated_and_deleted() -> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(io)?;
    let mut library = PromptLibrary::open(dir.path())?;
    let copy = library.duplicate("text_extraction.printed", "Colonial reports")?;
    assert!(copy.id.starts_with("user-"));
    assert!(!copy.builtin);
    assert_eq!(
        PromptLibrary::open(dir.path())?.get(&copy.id)?.name,
        "Colonial reports"
    );
    library.delete(&copy.id)?;
    assert!(matches!(
        library.get(&copy.id),
        Err(PromptError::NotFound(_))
    ));
    Ok(())
}

#[test]
fn import_never_overwrites_existing_presets() -> Result<(), PromptError> {
    let mut library = PromptLibrary::in_memory();
    let shared = library.export(&["text_extraction.newspaper".to_string()])?;
    let imported = library.import(&shared)?;
    assert_eq!(imported.len(), 1);
    assert!(imported[0].id.starts_with("user-"));
    assert!(!library.get("text_extraction.newspaper")?.modified);
    assert!(matches!(
        library.import(r#"{"format":"other","version":1,"presets":[]}"#),
        Err(PromptError::InvalidImport(_))
    ));
    Ok(())
}

/// A shared file is added whole or not at all: one prompt of it that cannot be saved adds none
/// of the others (#582).
#[test]
fn an_import_with_a_prompt_refused_adds_none() -> Result<(), PromptError> {
    let mut library = PromptLibrary::in_memory();
    let shared = library.export(&[
        "text_extraction.newspaper".to_string(),
        "analysis.interview".to_string(),
        "analysis.tone".to_string(),
    ])?;
    let mut file: PresetFile = serde_json::from_str(&shared).map_err(io)?;
    file.presets[2].instructions = "  ".into();
    let refused = library.import(&serde_json::to_string(&file).map_err(io)?);
    assert!(matches!(refused, Err(PromptError::Incomplete)));
    assert!(library.list(None).iter().all(|p| p.builtin));
    assert_eq!(library.import(&shared)?.len(), 3);
    Ok(())
}

#[test]
fn chosen_languages_reach_the_prompt() {
    let ctx = RenderContext {
        languages: LanguageChoice::Explicit(vec![
            LanguageCode::new("fr"),
            LanguageCode::new("mos"),
        ]),
        language_names: vec!["French".into(), "Mooré".into()],
        speakers: Some(2),
        line_breaks: None,
        answers: false,
    };
    assert_eq!(
        render("Speakers: {speakers}. Languages: {languages}.", &ctx),
        "Speakers: 2. Languages: French, Mooré."
    );
    assert!(render("Transcribe.", &ctx).ends_with("The source is in French, Mooré."));
    assert_eq!(
        render("Transcribe.", &RenderContext::default()),
        "Transcribe."
    );
}

#[test]
fn an_answer_language_is_the_answers_not_the_sources() {
    let auto = RenderContext {
        answers: true,
        ..RenderContext::default()
    };
    let text = render("Write the fields in {languages}.", &auto);
    assert!(
        text.contains("the language the source is written in"),
        "{text}"
    );
    assert!(text.contains("even though these instructions are in English"));

    let english = RenderContext {
        languages: LanguageChoice::Explicit(vec![LanguageCode::new("en")]),
        language_names: vec!["English".into()],
        answers: true,
        ..RenderContext::default()
    };
    let note = render("Summarise.", &english);
    assert!(note.ends_with("Write your answers in English, whatever the language of the source; keep names as the source spells them."), "{note}");
    assert!(!note.contains("The source is in"));

    // A table of contents names the answer language in both steps, and never as the source's.
    let library = PromptLibrary::in_memory();
    for preset in library.list(Some(Task::Contents)) {
        let page = preset.snapshot(&english).text;
        let merge = preset
            .merge_snapshot(&english)
            .unwrap_or_else(|| panic!("no merge"))
            .text;
        assert!(
            page.contains("Write the fields in English"),
            "{}",
            preset.id
        );
        assert!(!page.contains("is in English"), "{}", preset.id);
        assert!(
            merge.contains("in that one language for every entry"),
            "{}",
            preset.id
        );
    }
}

#[test]
fn the_line_choice_overrides_the_preset() {
    let kept = RenderContext {
        line_breaks: Some(LineBreaks::AsOnPage),
        ..RenderContext::default()
    };
    let joined = RenderContext {
        line_breaks: Some(LineBreaks::RunningText),
        ..RenderContext::default()
    };
    let text = render("Join lines into paragraphs.", &kept);
    assert!(text.starts_with("Join lines into paragraphs.\n\n## Line breaks"));
    assert!(text.contains("keep end-of-line hyphens exactly"));
    assert!(text.ends_with("joining lines or removing hyphens."));
    assert!(render("Keep line breaks.", &joined).contains("rejoin a word split across two lines"));
}

#[test]
fn every_analysis_default_has_valid_fields_described_in_its_prompt() {
    let library = PromptLibrary::in_memory();
    let analyses = library.list(Some(Task::Analysis));
    assert!(analyses.len() >= 4);
    for preset in analyses {
        let schema = preset.schema.clone().unwrap_or_default();
        assert_eq!(schema.validate_analysis(), Ok(()), "{}", preset.id);
        let snapshot = preset.snapshot(&RenderContext::default());
        // The same fields, their instructions' variables filled in: the schema sent never
        // carries `{languages}` beside a prompt that names the language.
        let sent = snapshot.schema.clone().unwrap_or_default();
        let keys = |s: &AnalysisSchema| s.fields.iter().map(|f| f.key.clone()).collect::<Vec<_>>();
        assert_eq!(keys(&sent), keys(&schema), "{}", preset.id);
        let json = serde_json::to_string(&sent).unwrap_or_default();
        assert!(
            !json.contains("{languages}") && !json.contains("{speakers}"),
            "{}",
            preset.id
        );
        assert!(snapshot.text.contains("## What to find"), "{}", preset.id);
        for field in &schema.fields {
            assert!(snapshot.text.contains(&format!("(`{}`", field.key)));
        }
        assert!(!snapshot.text.contains("{languages}"));
    }
    // A language chosen is named in the fields sent, as in the prompt.
    let french = RenderContext {
        language_names: vec!["French".into()],
        answers: true,
        ..RenderContext::default()
    };
    let keywords = library
        .list(Some(Task::Analysis))
        .into_iter()
        .find(|p| {
            p.schema.as_ref().is_some_and(|s| {
                s.fields
                    .iter()
                    .any(|f| f.instructions.contains("{languages}"))
            })
        })
        .unwrap_or_else(|| panic!("a default whose field names the language"));
    let sent = keywords.snapshot(&french).schema.unwrap_or_default();
    assert!(
        sent.fields
            .iter()
            .any(|f| f.instructions.contains("French")),
        "{}",
        keywords.id
    );
    let tone = library
        .get("analysis.tone")
        .map(|p| p.snapshot(&RenderContext::default()));
    let text = tone.map(|s| s.text).unwrap_or_default();
    assert!(text.contains("(`tone`, exactly one of: Positive, Neutral, Negative, Mixed)"));
    assert!(text.contains("in `tone_reason`"));
}

/// The image description says it is made for images and the video presets for a YouTube video
/// (#476), edited or not; no other default does, and neither does a copy, which is the
/// researcher's own.
#[test]
fn only_the_image_and_video_presets_are_made_for_a_kind_of_source() -> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(|e| PromptError::Io(e.to_string()))?;
    let mut library = PromptLibrary::open(dir.path())?;
    let made_for: Vec<(String, kalamu_core::InputKind)> = library
        .list(None)
        .into_iter()
        .filter_map(|p| p.made_for.map(|k| (p.id, k)))
        .collect();
    let youtube = kalamu_core::InputKind::YouTube;
    assert_eq!(
        made_for,
        [
            (
                "audio_transcription.video_visual_notes".to_string(),
                youtube
            ),
            (
                "analysis.image_description".to_string(),
                kalamu_core::InputKind::Image
            ),
            ("analysis.video_description".to_string(), youtube),
            ("analysis.video_summary".to_string(), youtube),
        ]
    );
    let mut edited = library.get("analysis.image_description")?;
    edited.description = "Mine".into();
    edited.made_for = None;
    assert_eq!(
        library.save(edited)?.made_for,
        Some(kalamu_core::InputKind::Image)
    );
    let reopened = PromptLibrary::open(dir.path())?;
    assert_eq!(
        reopened.get("analysis.image_description")?.made_for,
        Some(kalamu_core::InputKind::Image)
    );
    let copy = library.duplicate("analysis.image_description", "My images")?;
    assert_eq!(copy.made_for, None);
    Ok(())
}

/// The transcript with visual notes asks for each note on a timed line of its own, under the
/// mark the exports know (`kalamu_core::timed::VISUAL_NOTE`): its own example reads as speech and
/// notes, and subtitles of it leave the notes out (#476).
#[test]
fn a_video_s_visual_notes_are_asked_under_the_mark_the_exports_know() -> Result<(), PromptError> {
    use kalamu_core::timed::{VISUAL_NOTE, is_visual_note, segments_from_text, spoken};
    let library = PromptLibrary::in_memory();
    let notes = library.get("audio_transcription.video_visual_notes")?;
    assert_eq!(notes.task, Task::AudioTranscription);
    assert!(notes.instructions.contains(VISUAL_NOTE));
    assert!(notes.instructions.contains("{speakers}"));
    let example = notes
        .instructions
        .split("For example:")
        .nth(1)
        .unwrap_or_default();
    let lines = segments_from_text(example, 0);
    let seen = lines.iter().filter(|l| is_visual_note(&l.text)).count();
    assert_eq!((lines.len(), seen), (5, 2), "{lines:?}");
    assert!(
        lines
            .iter()
            .all(|l| l.speaker.is_none() == is_visual_note(&l.text))
    );
    assert_eq!(spoken(&lines).len(), 3);

    // The description and the summary are analyses of the video, with timestamps in their
    // text; neither cites words, which a video has none of to find.
    for id in ["analysis.video_description", "analysis.video_summary"] {
        let preset = library.get(id)?;
        assert_eq!(preset.task, Task::Analysis);
        assert!(preset.instructions.contains("[hh:mm:ss]"), "{id}");
        assert!(preset.user_prompt.contains("video above"), "{id}");
        let schema = preset.schema.unwrap_or_default();
        assert!(
            schema
                .fields
                .iter()
                .all(|f| !matches!(f.kind, FieldKind::Cited { .. } | FieldKind::Entries { .. })),
            "{id}"
        );
    }
    Ok(())
}

#[test]
fn the_image_description_describes_what_is_seen_and_lists_only_written_names()
-> Result<(), PromptError> {
    let library = PromptLibrary::in_memory();
    let preset = library.get("analysis.image_description")?;
    assert!(preset.builtin && preset.task == Task::Analysis);
    assert!(
        library
            .list(Some(Task::Analysis))
            .iter()
            .any(|p| p.id == preset.id)
    );
    let french = RenderContext {
        languages: LanguageChoice::Explicit(vec![LanguageCode::new("fr")]),
        language_names: vec!["French".into()],
        answers: true,
        ..RenderContext::default()
    };
    let snapshot = preset.snapshot(&french);
    assert!(snapshot.text.contains("- Write in French."));
    assert!(!snapshot.text.contains("{languages}"));
    assert!(
        snapshot
            .text
            .contains("Never name a person from their face")
    );
    assert!(snapshot.text.contains(
        "(`kind_of_image`, exactly one of: Photograph, Poster or advertisement, Map or plan, \
         Drawing or painting, Printed page, Manuscript page, Object, Other)"
    ));
    assert!(
        snapshot
            .text
            .contains("(`keywords`, a list of names or terms, at most 12")
    );
    assert!(snapshot.text.contains("(`text_in_the_image`, text)"));
    assert!(snapshot.user_prompt.contains("image above"));

    // Its names are lists under the entities preset's labels, so the dictionary gathers both.
    let schema = snapshot.schema.unwrap_or_default();
    let lists: Vec<&str> = schema
        .fields
        .iter()
        .filter(|f| matches!(f.kind, FieldKind::List { .. }))
        .map(|f| f.label.as_str())
        .collect();
    assert_eq!(lists, ["Keywords", "People", "Places", "Organisations"]);
    let entities = library.get("analysis.entities")?.schema.unwrap_or_default();
    for label in ["People", "Places", "Organisations"] {
        assert!(entities.fields.iter().any(|f| f.label == label), "{label}");
    }
    Ok(())
}

#[test]
fn an_analysis_cannot_be_saved_without_fields_and_others_lose_theirs() {
    let mut library = PromptLibrary::in_memory();
    let mut analysis = library
        .get("analysis.entities")
        .unwrap_or_else(|e| panic!("{e}"));
    analysis.id = String::new();
    analysis.schema = None;
    assert!(matches!(
        library.save(analysis.clone()),
        Err(PromptError::Schema(SchemaError::Empty))
    ));
    let mut extraction = library
        .get("text_extraction.newspaper")
        .unwrap_or_else(|e| panic!("{e}"));
    extraction.id = String::new();
    extraction.schema = library.get("analysis.tone").ok().and_then(|p| p.schema);
    let saved = library.save(extraction).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(saved.schema, None);
}

#[test]
fn a_table_of_contents_freezes_both_steps_with_the_entry_fields() {
    let library = PromptLibrary::in_memory();
    for preset in library.list(Some(Task::Contents)) {
        assert!(preset.merge_instructions.is_some(), "{}", preset.id);
        let ctx = RenderContext {
            languages: LanguageChoice::Explicit(vec![LanguageCode::new("fr")]),
            language_names: vec!["French".into()],
            ..RenderContext::default()
        };
        let page = preset.snapshot(&ctx);
        let merge = preset
            .merge_snapshot(&ctx)
            .unwrap_or_else(|| panic!("no merge"));
        let page_schema = page.schema.unwrap_or_else(|| panic!("no page schema"));
        assert_eq!(page_schema.fields[0].key, kalamu_core::contents::ENTRIES);
        assert!(page.text.contains("`title`") && page.text.contains("`continues`"));
        assert!(merge.text.contains("`pages`"));
        assert!(merge.text.contains("French") && !merge.text.contains("{languages}"));
        assert_eq!(merge.user_prompt, MERGE_REQUEST);
        assert_eq!(
            kalamu_core::contents::entry_fields(&page_schema),
            preset.schema.clone().map(|s| s.fields).unwrap_or_default()
        );
    }
    assert!(
        library
            .get("text_extraction.newspaper")
            .unwrap_or_else(|e| panic!("{e}"))
            .merge_snapshot(&RenderContext::default())
            .is_none()
    );
}

#[test]
fn a_contents_preset_needs_its_fields_and_its_second_step() {
    let mut library = PromptLibrary::in_memory();
    let mut own = library
        .get("contents.archival_file")
        .unwrap_or_else(|e| panic!("{e}"));
    own.id = String::new();
    own.merge_instructions = Some(" ".into());
    assert!(matches!(
        library.save(own.clone()),
        Err(PromptError::Incomplete)
    ));
    own.merge_instructions = Some("Combine.".into());
    if let Some(schema) = own.schema.as_mut() {
        schema.fields[0].key = "pages".into();
    }
    assert!(matches!(
        library.save(own.clone()),
        Err(PromptError::Schema(_))
    ));
    own.schema = library
        .get("contents.archival_file")
        .ok()
        .and_then(|p| p.schema);
    assert!(library.save(own).is_ok());
}

#[test]
fn a_correction_answers_with_its_text_in_one_field() {
    let library = PromptLibrary::in_memory();
    let preset = library.default_for(Task::TextCorrection);
    assert_eq!(preset.id, "text_correction.general");
    let snapshot = preset.snapshot(&RenderContext {
        line_breaks: Some(LineBreaks::AsOnPage),
        ..RenderContext::default()
    });
    assert_eq!(snapshot.schema, Some(kalamu_core::correction::schema()));
    assert!(snapshot.text.contains("in the field `text`"));
    assert!(snapshot.text.contains("## Line breaks"));
    assert!(!snapshot.text.contains("## What to find"));
}

#[test]
fn a_translation_answers_in_one_field_in_the_language_chosen() {
    let library = PromptLibrary::in_memory();
    let preset = library.default_for(Task::Translation);
    assert_eq!(preset.id, "translation.research");
    let snapshot = preset.snapshot(&RenderContext {
        languages: LanguageChoice::Explicit(vec![LanguageCode::new("en")]),
        language_names: vec!["English".into()],
        answers: Task::Translation.answers_in_language(),
        line_breaks: None,
        ..RenderContext::default()
    });
    assert_eq!(
        snapshot.schema,
        Some(kalamu_core::correction::translation_schema())
    );
    assert!(snapshot.text.contains("in the field `text`"));
    assert!(snapshot.text.contains("Translate everything into English"));
    assert!(!snapshot.text.contains("{languages}"));
    // The target is named in the prompt itself, so no note is added after it; nor a choice of
    // lines, which a translation does not have.
    assert!(!snapshot.text.contains("## Language\n\nWrite your answers"));
    assert!(!snapshot.text.contains("## Line breaks"));
    assert!(!snapshot.user_prompt.is_empty());
}

#[test]
fn the_dictionarys_prompt_is_listed_and_edited_but_never_offered_for_documents()
-> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(io)?;
    let mut library = PromptLibrary::open(dir.path())?;
    assert!(
        library
            .list(None)
            .iter()
            .any(|p| p.id == DICTIONARY_MERGES && p.builtin)
    );
    assert!(
        !library
            .list(Some(Task::Analysis))
            .iter()
            .any(|p| p.id == DICTIONARY_MERGES)
    );
    assert_ne!(library.default_for(Task::Analysis).id, DICTIONARY_MERGES);

    // The words change; the fields the dictionary reads do not.
    let mut preset = library.get(DICTIONARY_MERGES)?;
    preset.instructions = "Group only exact transliterations.".into();
    preset.schema = None;
    library.save(preset)?;
    let reopened = PromptLibrary::open(dir.path())?;
    let edited = reopened.get(DICTIONARY_MERGES)?;
    assert_eq!(edited.instructions, "Group only exact transliterations.");
    assert!(edited.modified);
    assert_eq!(
        edited.schema,
        Some(kalamu_core::dictionary::proposal::schema())
    );

    let mut library = reopened;
    library.delete(DICTIONARY_MERGES)?;
    assert!(
        library
            .get(DICTIONARY_MERGES)?
            .instructions
            .contains("Never group rows the researcher kept apart")
    );
    Ok(())
}

#[test]
fn the_newspaper_default_is_dense_and_its_copies_keep_it() -> Result<(), PromptError> {
    let mut library = PromptLibrary::in_memory();
    let dense: Vec<String> = library
        .list(None)
        .into_iter()
        .filter(Preset::is_dense)
        .map(|p| p.id)
        .collect();
    assert_eq!(dense, ["text_extraction.newspaper"]);

    // A researcher's own copy is sized like the default, whatever it is called.
    let copy = library.duplicate("text_extraction.newspaper", "Le Réveil")?;
    assert!(copy.id.starts_with("user-") && copy.is_dense());
    // And their own prompt may be marked dense, or not, whatever its name says.
    let mut own = library.get("text_extraction.printed")?;
    own.id = String::new();
    own.name = "Gazettes".into();
    own.dense = Some(true);
    assert!(library.save(own)?.is_dense());
    let mut named = library.get("text_extraction.printed")?;
    named.id = String::new();
    named.name = "Newspaper pages".into();
    assert!(!library.save(named)?.is_dense());
    // Only pages read for their text go together, so no other task's prompt is dense.
    let mut analysis = library.get("analysis.entities")?;
    analysis.dense = Some(true);
    assert!(!library.save(analysis)?.is_dense());
    Ok(())
}

/// Files written before the hint existed: an edited default, a researcher's prompt and a
/// shared file, none of which says.
#[test]
fn presets_saved_before_the_density_hint_read_as_they_did() -> Result<(), PromptError> {
    let dir = tempfile::tempdir().map_err(io)?;
    let mut library = PromptLibrary::open(dir.path())?;
    let mut edited = library.get("text_extraction.newspaper")?;
    edited.instructions = "Shorter.".into();
    library.save(edited)?;
    let mut own = library.get("text_extraction.printed")?;
    own.id = String::new();
    let own = library.save(own)?;
    for id in ["text_extraction.newspaper", own.id.as_str()] {
        let path = dir.path().join(format!("{id}.json"));
        let mut file: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).map_err(io)?).map_err(io)?;
        assert!(file.get("dense").is_some(), "{id}: the hint is written");
        if let Some(fields) = file.as_object_mut() {
            fields.remove("dense");
        }
        fs::write(&path, file.to_string()).map_err(io)?;
    }
    let reopened = PromptLibrary::open(dir.path())?;
    assert!(reopened.get("text_extraction.newspaper")?.is_dense());
    assert!(!reopened.get(&own.id)?.is_dense());

    let mut library = reopened;
    let old_file = library
        .export(&["text_extraction.newspaper".to_string()])?
        .replace("\"dense\": true,", "")
        .replace(",\n      \"dense\": true", "");
    assert!(!old_file.contains("dense"), "{old_file}");
    assert!(library.import(&old_file)?[0].is_dense());
    Ok(())
}
