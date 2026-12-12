//! The default prompts' fields and texts as shipped, written for the interface as ts-rs writes
//! the types: `cargo test` keeps the files current and CI checks they are committed. The interface
//! shows a default field's label, help and choices in its own language only where they are, word
//! for word, the text in `defaultFields.json`, and a default's instructions and request translated
//! for reading only where they are, word for word, the text in `defaultPrompts.json` (#435); its
//! tests check that each has a translation made from that very text.

use std::collections::BTreeMap;

use kalamu_core::Field;
use serde::Serialize;

use super::*;

#[test]
fn export_default_fields_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
    let fields: BTreeMap<String, Vec<Field>> = PromptLibrary::in_memory()
        .list(None)
        .into_iter()
        // The dictionary's prompt is read and edited in Prompts only: its answer is never shown
        // as fields.
        .filter(|p| p.builtin && p.id != DICTIONARY_MERGES)
        .filter_map(|p| p.schema.map(|s| (p.id, s.fields)))
        .collect();
    assert!(fields.contains_key("analysis.entities"));
    kalamu_core::test_support::write_interface_json("src/lib/i18n/defaultFields.json", &fields)
}

/// A default's texts as the model receives them, before its variables are filled.
#[derive(Serialize)]
struct ShippedPrompt {
    instructions: String,
    user_prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    merge_instructions: Option<String>,
}

#[test]
fn export_default_prompts_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
    // The dictionary's prompt included: Prompts shows it to be read like any default.
    let prompts: BTreeMap<String, ShippedPrompt> = PromptLibrary::in_memory()
        .list(None)
        .into_iter()
        .filter(|p| p.builtin && !p.modified)
        .map(|p| {
            let text = ShippedPrompt {
                instructions: p.instructions,
                user_prompt: p.user_prompt,
                merge_instructions: p.merge_instructions,
            };
            (p.id, text)
        })
        .collect();
    assert!(prompts.contains_key(DICTIONARY_MERGES));
    assert!(prompts["contents.book"].merge_instructions.is_some());
    kalamu_core::test_support::write_interface_json("src/lib/i18n/defaultPrompts.json", &prompts)
}
