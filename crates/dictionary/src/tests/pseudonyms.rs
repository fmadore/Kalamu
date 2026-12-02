//! Pseudonyms (#214): replacements set on entries and forms, refused when they would hide
//! nothing, carried through a merge and gone with their entry; a copy made from them each time,
//! one replacement left as written; and the table, which no other export holds.

use kalamu_core::DictionaryStore;
use kalamu_core::pseudonym::Piece;

use super::*;

/// A letter naming two people and a town, read once.
fn letter() -> Fixture {
    let f = fixture();
    let letter = f.document("letter");
    f.analysis(
        std::slice::from_ref(&letter),
        &[&[(
            &["Moussa Ouédraogo", "M. Ouédraogo", "Awa Sawadogo"],
            &["Koupéla"],
        )]],
    );
    f
}

const TEXT: &str = "Dear Moussa Ouedraogo,\nAwa Sawadogo wrote from KOUPÉLA. M. Ouédraogo \
                    answered; Awa kept the letter.";

#[test]
fn a_replacement_set_on_a_form_makes_an_entry_and_shows_in_the_view() {
    let f = letter();
    f.dictionary
        .set_replacement(f.project, "places", &form("Koupéla"), Some("  Place   1 "))
        .unwrap();
    let view = f.view();
    let place = row(&view, "places", "Koupéla");
    assert!(place.entry.is_some(), "the form became an entry");
    assert!(!place.reviewed, "setting a replacement is not a review");
    assert_eq!(place.replacement.as_deref(), Some("Place 1"));
    assert_eq!(row(&view, "people", "Awa Sawadogo").replacement, None);
    assert_eq!(f.dictionary.replacement_count(f.project).unwrap(), 1);

    // Taken away again: the entry stays, its replacement goes.
    f.dictionary
        .set_replacement(f.project, "places", &form("Koupéla"), None)
        .unwrap();
    assert_eq!(row(&f.view(), "places", "Koupéla").replacement, None);
    assert_eq!(f.dictionary.replacement_count(f.project).unwrap(), 0);
}

#[test]
fn a_blank_replacement_or_one_of_the_names_is_refused() {
    let f = letter();
    let entry = f
        .dictionary
        .merge(
            f.project,
            "people",
            &[form("Moussa Ouédraogo"), form("M. Ouédraogo")],
            "Moussa Ouédraogo",
        )
        .unwrap();
    let item = Item::Entry { id: entry.id };
    assert!(matches!(
        f.dictionary
            .set_replacement(f.project, "people", &item, Some("   ")),
        Err(DictionaryError::NoReplacement)
    ));
    assert!(matches!(
        f.dictionary
            .set_replacement(f.project, "people", &item, Some("m. OUEDRAOGO")),
        Err(DictionaryError::ReplacementIsAName)
    ));
    assert!(matches!(
        f.dictionary.set_replacement(
            f.project,
            "people",
            &form("Awa Sawadogo"),
            Some("awa sawadogo")
        ),
        Err(DictionaryError::ReplacementIsAName)
    ));
    assert_eq!(f.dictionary.replacement_count(f.project).unwrap(), 0);
    assert_eq!(
        f.view().rows.iter().filter(|r| r.entry.is_some()).count(),
        1,
        "a refused replacement makes no entry"
    );
}

#[test]
fn a_suggestion_takes_the_next_free_number_of_its_kind() {
    let f = letter();
    let p = f.project;
    assert_eq!(
        f.dictionary.suggest_replacement(p, "Person").unwrap(),
        "Person 1"
    );
    f.dictionary
        .set_replacement(p, "people", &form("Awa Sawadogo"), Some("Person 1"))
        .unwrap();
    f.dictionary
        .set_replacement(p, "people", &form("M. Ouédraogo"), Some("person 7"))
        .unwrap();
    f.dictionary
        .set_replacement(p, "places", &form("Koupéla"), Some("Place 2"))
        .unwrap();
    assert_eq!(
        f.dictionary.suggest_replacement(p, "Person").unwrap(),
        "Person 8"
    );
    assert_eq!(
        f.dictionary.suggest_replacement(p, "Place").unwrap(),
        "Place 3"
    );
    assert_eq!(
        f.dictionary
            .suggest_replacement(p, " Organisation ")
            .unwrap(),
        "Organisation 1"
    );
}

#[test]
fn a_merge_keeps_a_replacement_and_a_deleted_entry_takes_its_own() {
    let f = letter();
    let p = f.project;
    // The form without a replacement is made into an entry first, so it is the one kept.
    f.dictionary
        .set_reviewed(p, "people", &[form("Moussa Ouédraogo")], true)
        .unwrap();
    f.dictionary
        .set_replacement(p, "people", &form("M. Ouédraogo"), Some("Person 1"))
        .unwrap();
    let older = row(&f.view(), "people", "Moussa Ouédraogo").entry.unwrap();
    let younger = row(&f.view(), "people", "M. Ouédraogo").entry.unwrap();
    let kept = f
        .dictionary
        .merge(
            p,
            "people",
            &[Item::Entry { id: younger }, Item::Entry { id: older }],
            "Moussa Ouédraogo",
        )
        .unwrap();
    assert_eq!(kept.id, older);
    assert_eq!(
        row(&f.view(), "people", "Moussa Ouédraogo")
            .replacement
            .as_deref(),
        Some("Person 1")
    );

    // Every form taken out removes the entry, and its replacement with it.
    f.dictionary.split(p, kept.id, &kept.forms).unwrap();
    assert!(f.store.replacements(p).unwrap().is_empty());
}

#[test]
fn the_copy_replaces_every_spelling_and_leaves_what_the_researcher_chose() {
    let f = letter();
    let p = f.project;
    let person = f
        .dictionary
        .merge(
            p,
            "people",
            &[form("Moussa Ouédraogo"), form("M. Ouédraogo")],
            "Moussa Ouédraogo",
        )
        .unwrap();
    f.dictionary
        .set_replacement(
            p,
            "people",
            &Item::Entry { id: person.id },
            Some("Person 1"),
        )
        .unwrap();
    f.dictionary
        .set_replacement(p, "places", &form("Koupéla"), Some("Place 1"))
        .unwrap();
    // Awa Sawadogo is given no replacement: she stays, as the screen says names may.
    let copy = f
        .dictionary
        .pseudonymise(p, "Letter to Moussa Ouédraogo", TEXT, &[])
        .unwrap();
    assert_eq!(copy.title, "Letter to Person 1");
    assert_eq!(copy.replacements, 2);
    assert_eq!(copy.found.len(), 2);
    let names: Vec<&str> = copy
        .pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Name { written, .. } => Some(written.as_str()),
            Piece::Text { .. } => None,
        })
        .collect();
    assert_eq!(names, ["Moussa Ouedraogo", "KOUPÉLA", "M. Ouédraogo"]);

    let text = f
        .dictionary
        .pseudonymised_text(p, TEXT, &[2], &copy.sha256)
        .unwrap();
    assert_eq!(
        text,
        "Dear Person 1,\nAwa Sawadogo wrote from Place 1. M. Ouédraogo answered; Awa kept the \
         letter."
    );
    // The text changed since the copy was shown: refused, nothing left on other words.
    assert!(matches!(
        f.dictionary
            .pseudonymised_text(p, &format!("{TEXT} P.S."), &[2], &copy.sha256),
        Err(DictionaryError::CopyChanged)
    ));
}

#[test]
fn the_replacement_table_is_its_own_export_and_the_others_never_hold_it() {
    let f = letter();
    let p = f.project;
    f.dictionary
        .set_replacement(p, "places", &form("Koupéla"), Some("Place 1"))
        .unwrap();
    let table = f.dictionary.replacement_table(p).unwrap();
    assert_eq!(table.headings, ["field", "label", "forms", "replacement"]);
    assert_eq!(table.rows, [["places", "Koupéla", "Koupéla", "Place 1"]]);

    let json = f.dictionary.export_json(p).unwrap();
    assert!(
        !json.contains("Place 1"),
        "the dictionary's JSON holds no pseudonym"
    );
    let csv = kalamu_export::table_csv(&f.dictionary.forms_table(p).unwrap()).unwrap();
    assert!(!csv.contains("Place 1"), "nor its table of forms");
}
