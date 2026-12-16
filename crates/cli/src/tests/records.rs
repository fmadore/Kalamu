//! Pipelines exported to cite or share and imported again, and prompts deleted, copied, edited
//! (a ready-made one kept as an edited copy and reset), their fields changed, exported and
//! imported, each through the app's own libraries and record writer.

use super::*;

/// A folder of the researcher's own beside the data folder, for exported files.
fn shared(f: &Folder) -> PathBuf {
    let dir = f.dir.path().join("shared");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pipeline_exported_is_imported_beside_the_one_it_came_from() {
    let f = Folder::new();
    let mut shell = f.shell();
    let dir = shared(&f);
    // A Markdown file of the researcher's own where the record's would go: kept.
    std::fs::write(dir.join("letters.md"), "My notes on the letters.").unwrap();

    pipelines::export(&shell, "LETTERS", &dir.join("letters"), false, OUT).unwrap();
    let json = std::fs::read_to_string(dir.join("letters.json")).unwrap();
    assert!(json.contains("\"format\""), "{json}");
    assert_eq!(
        std::fs::read_to_string(dir.join("letters.md")).unwrap(),
        "My notes on the letters."
    );
    let markdown = std::fs::read_to_string(dir.join("letters (2).md")).unwrap();
    assert!(markdown.starts_with("# Letters"), "{markdown}");

    // The JSON file is replaced only when asked, and the record's own Markdown with it.
    let refused = pipelines::export(&shell, "letters", &dir.join("letters.json"), false, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    pipelines::export(&shell, "letters", &dir.join("letters.json"), true, OUT).unwrap();
    assert!(!dir.join("letters (3).md").exists());

    pipelines::import(&mut shell, &dir.join("letters.json"), OUT).unwrap();
    let names: Vec<String> = shell.pipelines.list().into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["Letters", "Letters (2)"]);
    let imported = pipelines::find(&shell, "letters (2)").unwrap();
    assert_eq!(imported.destination, OutputDestination::BesideSources);
    assert_eq!(imported.setups[0].model, MODEL);

    // A file that is not a pipeline's record, and one that is not there.
    std::fs::write(dir.join("other.json"), "{}").unwrap();
    let refused = pipelines::import(&mut shell, &dir.join("other.json"), OUT);
    assert!(matches!(refused, Err(CliError::Other(_))), "{refused:?}");
    let refused = pipelines::import(&mut shell, &dir.join("missing.json"), OUT);
    assert!(matches!(refused, Err(CliError::NotFound(_))), "{refused:?}");
    assert_eq!(shell.pipelines.list().len(), 2);
}

fn prompt(shell: &Shell, id: &str) -> kalamu_prompts::Preset {
    shell.engine.with_prompts(|l| l.get(id)).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_ready_made_prompt_is_edited_as_a_copy_and_reset() {
    let f = Folder::new();
    let shell = f.shell();
    let instructions = f.dir.path().join("instructions.md");
    std::fs::write(&instructions, "Read the hand, abbreviations kept.").unwrap();
    let edit =
        |prompt: &str, from: Option<PathBuf>, name: Option<&str>| -> Result<Code, CliError> {
            let asked = prompts::EditPromptArgs {
                prompt: prompt.into(),
                task: Some("text_extraction".into()),
                name: name.map(Into::into),
                description: None,
                from,
                request: None,
                fields: None,
                combine: None,
                question: None,
                themes: None,
            };
            prompts::edit(&shell, asked, OUT)
        };

    let id = "text_extraction.handwritten";
    let shipped = prompt(&shell, id);
    edit("handwritten", Some(instructions.clone()), None).unwrap();
    let edited = prompt(&shell, id);
    assert_eq!(edited.instructions, "Read the hand, abbreviations kept.");
    assert!(edited.builtin && edited.modified, "{edited:?}");
    assert_eq!(
        edited.user_prompt, shipped.user_prompt,
        "what is not named stays"
    );
    // Nothing named, nothing changed.
    let refused = edit("handwritten", None, None);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");

    // Reset only with the researcher's word.
    let refused = prompts::delete(&shell, "handwritten", Some("text_extraction"), false, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    prompts::delete(&shell, "handwritten", Some("text_extraction"), true, OUT).unwrap();
    assert_eq!(prompt(&shell, id), shipped);
    // An unchanged ready-made prompt has nothing to delete.
    let refused = prompts::delete(&shell, "handwritten", Some("text_extraction"), true, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");

    // A copy is the researcher's own, deleted for good.
    prompts::duplicate(
        &shell,
        "handwritten",
        Some("text_extraction"),
        "My hand",
        OUT,
    )
    .unwrap();
    let copy = shell
        .engine
        .with_prompts(|l| l.list(Some(Task::TextExtraction)))
        .into_iter()
        .find(|p| p.name == "My hand")
        .unwrap();
    assert!(!copy.builtin);
    assert_eq!(copy.instructions, shipped.instructions);
    let refused = prompts::duplicate(
        &shell,
        "handwritten",
        Some("text_extraction"),
        "my HAND",
        OUT,
    );
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    edit("my hand", None, Some("Dupuis's hand")).unwrap();
    assert_eq!(prompt(&shell, &copy.id).name, "Dupuis's hand");
    prompts::delete(&shell, "dupuis's hand", None, true, OUT).unwrap();
    assert!(shell.engine.with_prompts(|l| l.get(&copy.id)).is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_analysiss_fields_are_written_out_and_read_back() {
    let f = Folder::new();
    let shell = f.shell();
    let analysis = shell.engine.with_prompts(|l| l.default_for(Task::Analysis));
    let mut schema = analysis.schema.clone().unwrap();
    schema.fields.truncate(1);
    schema.fields[0].label = "Persons named".into();
    let file = f.dir.path().join("fields.json");
    std::fs::write(&file, serde_json::to_string_pretty(&schema).unwrap()).unwrap();

    let asked = prompts::EditPromptArgs {
        prompt: analysis.id.clone(),
        task: None,
        name: None,
        description: None,
        from: None,
        request: None,
        fields: Some(file.clone()),
        combine: None,
        question: Some("Trade in Kankan".into()),
        themes: None,
    };
    prompts::edit(&shell, asked, OUT).unwrap();
    let saved = prompt(&shell, &analysis.id);
    let fields = saved.schema.unwrap().fields;
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].label, "Persons named");
    assert_eq!(saved.question.as_deref(), Some("Trade in Kankan"));

    // Fields that cannot be an analysis's are refused by the library, as the editor refuses
    // them, and leave the prompt as it was.
    std::fs::write(&file, r#"{ "fields": [] }"#).unwrap();
    let asked = prompts::EditPromptArgs {
        prompt: analysis.id.clone(),
        task: None,
        name: None,
        description: None,
        from: None,
        request: None,
        fields: Some(file.clone()),
        combine: None,
        question: None,
        themes: None,
    };
    let refused = prompts::edit(&shell, asked, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    assert_eq!(prompt(&shell, &analysis.id).schema.unwrap().fields.len(), 1);

    // A text extraction has no fields.
    let refused = prompts::new(
        &shell,
        NewPrompt {
            name: "With fields".into(),
            task: "text_extraction".into(),
            from: f.dir.path().join("fields.json"),
            fields: Some(file),
            ..NewPrompt::default()
        },
        OUT,
    );
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn prompts_exported_are_imported_as_the_researchers_own() {
    let f = Folder::new();
    let shell = f.shell();
    let dir = shared(&f);
    let file = dir.join("prompts.json");
    prompts::export(
        &shell,
        &["handwritten".into(), "printed".into()],
        Some("text_extraction"),
        &file,
        false,
        OUT,
    )
    .unwrap();
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("kalamu-prompts")
    );
    let refused = prompts::export(&shell, &["printed".into()], None, &file, false, OUT);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");

    let before = shell.engine.with_prompts(|l| l.list(None)).len();
    prompts::import(&shell, &file, OUT).unwrap();
    let all = shell.engine.with_prompts(|l| l.list(None));
    assert_eq!(all.len(), before + 2);
    assert_eq!(all.iter().filter(|p| !p.builtin).count(), 2);
}
