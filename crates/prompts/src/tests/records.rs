//! Records analyses in the library: the two ready-made ones, and the researcher's own saved
//! with their columns keyed and checked.

use kalamu_core::{Field, FieldKind, records};

use super::*;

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

#[test]
fn the_ready_made_records_read_every_entry_as_written() -> Result<(), PromptError> {
    let library = PromptLibrary::in_memory();
    for id in ["analysis.directory", "analysis.register"] {
        let preset = library.get(id)?;
        let schema = preset.schema.clone().unwrap_or_default();
        assert!(records::is_records(&schema), "{id}");
        let text = preset.snapshot(&RenderContext::default()).text;
        // The columns are described under their group, each by its key.
        for column in records::columns(&schema) {
            assert!(text.contains(&format!("(`{}`", column.key)), "{id}");
        }
        // Literal readings: repetition marks kept, nothing carried down.
        assert!(text.contains("ditto mark"), "{id}");
        assert!(text.contains("Do not carry a value down"), "{id}");
        assert!(preset.user_prompt.contains("this page"), "{id}");
    }
    Ok(())
}

#[test]
fn a_records_analysis_is_saved_with_its_columns_keyed_and_checked() -> Result<(), PromptError> {
    let mut library = PromptLibrary::in_memory();
    let mut own = library.get("analysis.directory")?;
    own.id = String::new();
    own.name = "Annuaire".into();
    if let Some(FieldKind::Entries { fields }) = own.schema.as_mut().map(|s| &mut s.fields[0].kind)
    {
        fields.push(text_field("Street"));
    }
    let saved = library.save(own.clone())?;
    let keys: Vec<String> = records::columns(saved.schema.as_ref().unwrap_or(&Default::default()))
        .iter()
        .map(|c| c.key.clone())
        .collect();
    assert_eq!(keys.last().map(String::as_str), Some("street"));

    // A field beside the group, and a group with no column, are refused with their own ids.
    let mut beside = own.clone();
    if let Some(schema) = beside.schema.as_mut() {
        schema.fields.push(text_field("Year"));
    }
    let refused = library.save(beside).err();
    assert_eq!(refused.map(|e| e.code()), Some("prompt.group_alone"));
    let mut empty = own;
    if let Some(FieldKind::Entries { fields }) =
        empty.schema.as_mut().map(|s| &mut s.fields[0].kind)
    {
        fields.clear();
    }
    let refused = library.save(empty).err();
    assert_eq!(refused.map(|e| e.code()), Some("prompt.empty_group"));
    Ok(())
}

#[test]
fn the_ready_made_bibliography_has_a_column_for_every_part_of_a_reference()
-> Result<(), PromptError> {
    use kalamu_core::ReferencePart;

    let mut library = PromptLibrary::in_memory();
    let preset = library.get("analysis.references")?;
    let schema = preset.schema.clone().unwrap_or_default();
    assert!(kalamu_core::bibliography::is_bibliography(&schema));
    let columns = records::columns(&schema);
    for part in ReferencePart::ALL {
        let held: Vec<_> = columns.iter().filter(|c| c.part == Some(part)).collect();
        assert_eq!(held.len(), 1, "{part:?}");
        // The works' authors are no people of the project's.
        assert_eq!(held[0].no_dictionary, part.is_names(), "{part:?}");
    }
    // Each kind of work it offers is one the files tell apart, but the last.
    if let Some(FieldKind::Choice { values }) = columns.get(1).map(|c| &c.kind) {
        let kinds: Vec<_> = values
            .iter()
            .map(|v| kalamu_core::bibliography::WorkKind::read(v))
            .collect();
        let distinct: std::collections::HashSet<_> = kinds.iter().collect();
        assert_eq!(distinct.len(), values.len(), "{kinds:?}");
    } else {
        panic!("the second column is the kind of work");
    }

    // A researcher's own version, a column renamed and one removed, is a bibliography still.
    let mut own = preset;
    own.id = String::new();
    own.name = "Bibliographie".into();
    if let Some(FieldKind::Entries { fields }) = own.schema.as_mut().map(|s| &mut s.fields[0].kind)
    {
        fields[2].label = "Auteurs".into();
        fields.pop();
    }
    let saved = library.save(own.clone())?;
    let schema = saved.schema.unwrap_or_default();
    let authors = kalamu_core::bibliography::column(&schema, ReferencePart::Authors);
    assert_eq!(authors.map(|c| c.label.as_str()), Some("Auteurs"));
    // Two columns for one part are refused.
    if let Some(FieldKind::Entries { fields }) = own.schema.as_mut().map(|s| &mut s.fields[0].kind)
    {
        fields[3].part = Some(ReferencePart::Authors);
    }
    let refused = library.save(own).err();
    assert_eq!(refused.map(|e| e.code()), Some("prompt.two_parts"));
    Ok(())
}
