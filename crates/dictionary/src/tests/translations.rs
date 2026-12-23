//! The translations of the dictionary's entries (#167), and the glossary they make.

use super::*;

fn letter() -> Fixture {
    let f = fixture();
    let letter = f.document("letter");
    f.analysis(
        std::slice::from_ref(&letter),
        &[&[(&["Moussa Ouédraogo", "M. Ouédraogo"], &["Haute-Volta"])]],
    );
    f
}

#[test]
fn a_translation_makes_an_entry_and_a_glossary_with_every_spelling() {
    let f = letter();
    let set = |namespace: &str, form_: &str, language: &str, text: Option<&str>| {
        f.dictionary
            .set_translation(f.project, namespace, &form(form_), language, text)
            .unwrap();
    };
    // Taking away what no entry holds makes no entry.
    set("places", "Haute-Volta", "en", Some("  "));
    assert!(row(&f.view(), "places", "Haute-Volta").entry.is_none());

    set("places", "Haute-Volta", "en", Some(" Upper   Volta "));
    set("places", "Haute-Volta", "de", Some("Obervolta"));
    let view = f.view();
    let place = row(&view, "places", "Haute-Volta");
    assert!(place.entry.is_some() && !place.reviewed);
    assert_eq!(place.translations["en"], "Upper Volta");
    assert_eq!(place.translations["de"], "Obervolta");

    // A merge keeps the translation one of its parts had.
    set("people", "M. Ouédraogo", "en", Some("Mr Ouédraogo"));
    let view = f.view();
    let part = row(&view, "people", "M. Ouédraogo").entry.unwrap();
    f.dictionary
        .merge(
            f.project,
            "people",
            &[form("Moussa Ouédraogo"), Item::Entry { id: part }],
            "Moussa Ouédraogo",
        )
        .unwrap();
    let glossary = f.dictionary.glossary(f.project, "en").unwrap();
    let mut lines: Vec<&str> = glossary.lines().collect();
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "Haute-Volta = Upper Volta",
            "Moussa Ouédraogo | M. Ouédraogo = Mr Ouédraogo"
        ]
    );
    assert_eq!(f.dictionary.glossary(f.project, "fr").unwrap(), "");

    set("places", "Haute-Volta", "en", None);
    assert!(
        !f.dictionary
            .glossary(f.project, "en")
            .unwrap()
            .contains("Volta")
    );
}
