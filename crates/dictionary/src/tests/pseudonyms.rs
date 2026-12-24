//! Pseudonyms (#214): replacements set on entries and forms, refused when they would hide
//! nothing, carried through a merge and gone with their entry; a copy made from them each time,
//! one replacement left as written; and the table, which no other export holds.

use kalamu_core::pseudonym::Piece;
use kalamu_core::{DictionaryStore, DocumentId, EntryId, ProjectStore};

use crate::PseudonymisedCopy;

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

/// The letter's document.
fn doc(f: &Fixture) -> DocumentId {
    f.store.documents(f.project).unwrap()[0].id
}

/// The letter with its two people merged into one entry, *Person 1*, and the town *Place 1*;
/// Awa Sawadogo is given no replacement.
fn replaced() -> (Fixture, EntryId) {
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
    (f, person.id)
}

/// The name pieces of a copy: where each starts, its entry and its spelling.
fn names(copy: &PseudonymisedCopy) -> Vec<(u32, EntryId, String)> {
    copy.pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Name {
                at, entry, written, ..
            } => Some((*at, *entry, written.clone())),
            Piece::Text { .. } | Piece::Part { .. } => None,
        })
        .collect()
}

/// Leaves the copy's `n`th name as written, or replaces it again.
fn leave(f: &Fixture, copy: &PseudonymisedCopy, n: usize, leave: bool) {
    let (at, entry, written) = names(copy)[n].clone();
    f.dictionary
        .leave_as_written(
            f.project,
            doc(f),
            TEXT,
            &copy.sha256,
            (at, entry, &written),
            leave,
        )
        .unwrap();
}

fn shown(f: &Fixture) -> PseudonymisedCopy {
    f.dictionary
        .pseudonymise(f.project, doc(f), "Letter to Moussa Ouédraogo", TEXT)
        .unwrap()
}

fn exported(f: &Fixture, copy: &PseudonymisedCopy) -> Result<String, DictionaryError> {
    f.dictionary
        .pseudonymised_text(f.project, doc(f), TEXT, &copy.sha256, &copy.made_with)
}

#[test]
fn labels_are_replaced_as_a_copy_replaces_its_title() {
    let (f, _) = replaced();
    let labels = f
        .dictionary
        .pseudonymise_labels(
            f.project,
            ["Moussa Ouédraogo", "Awa Sawadogo", "", "Koupéla"],
        )
        .unwrap();
    assert_eq!(labels, ["Person 1", "Awa Sawadogo", "", "Place 1"]);
    // Each as the copy's title is made, one at a time.
    for (label, made) in ["Moussa Ouédraogo", "Koupéla"]
        .iter()
        .zip(["Person 1", "Place 1"])
    {
        let title = f
            .dictionary
            .pseudonymise(f.project, doc(&f), label, "")
            .unwrap()
            .title;
        assert_eq!(title, made);
    }
}

#[test]
fn the_copy_replaces_every_spelling_and_leaves_what_the_researcher_chose() {
    let (f, _) = replaced();
    let copy = shown(&f);
    assert_eq!(copy.title, "Letter to Person 1");
    assert_eq!(copy.replacements, 2);
    assert_eq!(copy.found.len(), 2);
    assert_eq!(copy.set_aside, 0);
    let written: Vec<String> = names(&copy).into_iter().map(|n| n.2).collect();
    assert_eq!(written, ["Moussa Ouedraogo", "KOUPÉLA", "M. Ouédraogo"]);

    leave(&f, &copy, 2, true);
    let copy = shown(&f);
    assert_eq!(
        exported(&f, &copy).unwrap(),
        "Dear Person 1,\nAwa Sawadogo wrote from Place 1. M. Ouédraogo answered; Awa kept the \
         letter."
    );
    // The text changed since the copy was shown: refused, nothing left on other words.
    assert!(matches!(
        f.dictionary.pseudonymised_text(
            f.project,
            doc(&f),
            &format!("{TEXT} P.S."),
            &copy.sha256,
            &copy.made_with
        ),
        Err(DictionaryError::CopyChanged)
    ));
}

#[test]
fn a_name_left_as_written_is_kept_when_the_copy_is_shown_again_and_put_back() {
    let (f, _) = replaced();
    let copy = shown(&f);
    leave(&f, &copy, 1, true);
    // Shown again, as reopening the document's page does: the choice holds.
    let again = shown(&f);
    let kept: Vec<bool> = again
        .pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Name { kept, .. } => Some(*kept),
            Piece::Text { .. } | Piece::Part { .. } => None,
        })
        .collect();
    assert_eq!(kept, [false, true, false]);
    assert!(exported(&f, &again).unwrap().contains("from KOUPÉLA."));
    assert_eq!(
        f.store.left_as_written(f.project, doc(&f)).unwrap().len(),
        1
    );

    // Replaced again: forgotten.
    leave(&f, &again, 1, false);
    assert!(
        f.store
            .left_as_written(f.project, doc(&f))
            .unwrap()
            .is_empty()
    );
    assert!(exported(&f, &shown(&f)).unwrap().contains("from Place 1."));
}

#[test]
fn a_choice_made_on_another_text_is_set_aside_and_the_name_replaced() {
    let (f, _) = replaced();
    let copy = shown(&f);
    leave(&f, &copy, 0, true);
    // The text corrected since: the choice no longer applies, every name is replaced again.
    let corrected = format!("{TEXT} P.S. Moussa Ouédraogo.");
    let copy = f
        .dictionary
        .pseudonymise(f.project, doc(&f), "Letter", &corrected)
        .unwrap();
    assert_eq!(copy.set_aside, 1);
    let text = f
        .dictionary
        .pseudonymised_text(
            f.project,
            doc(&f),
            &corrected,
            &copy.sha256,
            &copy.made_with,
        )
        .unwrap();
    assert!(!text.contains("Moussa"), "{text}");
    // A choice made on a text not shown is refused.
    assert!(matches!(
        f.dictionary.leave_as_written(
            f.project,
            doc(&f),
            &corrected,
            &shown(&f).sha256,
            (5, EntryId::new(), "Moussa Ouedraogo"),
            true
        ),
        Err(DictionaryError::CopyChanged)
    ));
    // A name not where the copy says is refused too, and nothing is kept.
    assert!(matches!(
        f.dictionary.leave_as_written(
            f.project,
            doc(&f),
            &corrected,
            &copy.sha256,
            (6, EntryId::new(), "Moussa Ouedraogo"),
            true
        ),
        Err(DictionaryError::DictionaryChanged)
    ));
    // The next choice on the new text forgets the old one.
    leave_on(&f, &copy, &corrected, 0);
    let kept = f.store.left_as_written(f.project, doc(&f)).unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].sha256, copy.sha256);
}

fn leave_on(f: &Fixture, copy: &PseudonymisedCopy, text: &str, n: usize) {
    let (at, entry, written) = names(copy)[n].clone();
    f.dictionary
        .leave_as_written(
            f.project,
            doc(f),
            text,
            &copy.sha256,
            (at, entry, &written),
            true,
        )
        .unwrap();
}

#[test]
fn the_export_is_written_when_nothing_changed_since_the_copy_was_shown() {
    let (f, _) = replaced();
    let copy = shown(&f);
    leave(&f, &copy, 1, true);
    let copy = shown(&f);
    // Rows reviewed, a label changed elsewhere, a form with no replacement: nothing replaced
    // changes, and the copy is the one read.
    f.dictionary
        .set_reviewed(f.project, "people", &[form("Awa Sawadogo")], true)
        .unwrap();
    assert!(exported(&f, &copy).is_ok());
}

#[test]
fn the_export_is_refused_once_an_entry_is_given_a_replacement() {
    let (f, _) = replaced();
    let copy = shown(&f);
    f.dictionary
        .set_replacement(f.project, "people", &form("Awa Sawadogo"), Some("Person 2"))
        .unwrap();
    assert!(matches!(
        exported(&f, &copy),
        Err(DictionaryError::DictionaryChanged)
    ));
    // Shown again, it is written, the new name replaced.
    let copy = shown(&f);
    assert!(exported(&f, &copy).unwrap().contains("Person 2 wrote"));
}

#[test]
fn the_export_is_refused_once_entries_are_merged_or_split() {
    let (f, person) = replaced();
    let copy = shown(&f);
    let awa = f
        .dictionary
        .merge(
            f.project,
            "people",
            &[Item::Entry { id: person }, form("Awa Sawadogo")],
            "Moussa Ouédraogo",
        )
        .unwrap();
    assert!(matches!(
        exported(&f, &copy),
        Err(DictionaryError::DictionaryChanged)
    ));
    let copy = shown(&f);
    assert!(exported(&f, &copy).is_ok());
    f.dictionary
        .split(f.project, awa.id, &["Awa Sawadogo".to_string()])
        .unwrap();
    assert!(matches!(
        exported(&f, &copy),
        Err(DictionaryError::DictionaryChanged)
    ));
}

#[test]
fn the_export_is_refused_once_a_pseudonym_is_changed_or_removed() {
    let (f, person) = replaced();
    let copy = shown(&f);
    let item = Item::Entry { id: person };
    f.dictionary
        .set_replacement(f.project, "people", &item, Some("Respondent A"))
        .unwrap();
    assert!(matches!(
        exported(&f, &copy),
        Err(DictionaryError::DictionaryChanged)
    ));
    let copy = shown(&f);
    f.dictionary
        .set_replacement(f.project, "people", &item, None)
        .unwrap();
    assert!(matches!(
        exported(&f, &copy),
        Err(DictionaryError::DictionaryChanged)
    ));
}

#[test]
fn the_export_is_refused_once_a_name_is_left_or_replaced_elsewhere() {
    let (f, _) = replaced();
    let copy = shown(&f);
    // Left as written in another window, after this copy was shown.
    leave(&f, &copy, 0, true);
    assert!(matches!(
        exported(&f, &copy),
        Err(DictionaryError::DictionaryChanged)
    ));
}

/// Two rows kept apart is a decision about the dictionary's proposals, not about what is
/// replaced: the copy stays the one read, so its export is written. A form kept apart becomes
/// an entry without a replacement, which replaces nothing.
#[test]
fn a_pair_kept_apart_changes_nothing_replaced_and_the_export_is_written() {
    let (f, person) = replaced();
    let copy = shown(&f);
    f.dictionary
        .keep_apart(
            f.project,
            "people",
            &Item::Entry { id: person },
            &form("Awa Sawadogo"),
        )
        .unwrap();
    assert_eq!(exported(&f, &copy).unwrap(), {
        let again = shown(&f);
        assert_eq!(again.made_with, copy.made_with);
        exported(&f, &again).unwrap()
    });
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

/// What remains of the names in the copy of `text`: each word, how often, and what replaces the
/// names it is part of.
fn remains(f: &Fixture, text: &str) -> Vec<(String, u32, Vec<String>)> {
    f.dictionary
        .pseudonymise(f.project, doc(f), "Letter", text)
        .unwrap()
        .remains
        .into_iter()
        .map(|r| {
            let of = r.of.into_iter().map(|o| o.replacement).collect();
            (r.written, r.times, of)
        })
        .collect()
}

#[test]
fn a_surname_left_in_the_copy_is_listed_then_replaced_too_when_asked() {
    let (f, person) = replaced();
    let text = "Moussa Ouédraogo wrote. Ouédraogo’s wife, a Traoré, answered Ouédraogo.";
    let person_1 = vec!["Person 1".to_string()];
    assert_eq!(remains(&f, text), [("Ouédraogo".into(), 2, person_1)]);
    let copied = |f: &Fixture| {
        let copy = f
            .dictionary
            .pseudonymise(f.project, doc(f), "Letter", text)
            .unwrap();
        f.dictionary
            .pseudonymised_text(f.project, doc(f), text, &copy.sha256, &copy.made_with)
            .unwrap()
    };
    assert!(copied(&f).contains("Ouédraogo’s wife"), "never by rule");

    f.dictionary
        .replace_too(f.project, person, " Ouédraogo ")
        .unwrap();
    assert_eq!(remains(&f, text), []);
    assert_eq!(
        copied(&f),
        "Person 1 wrote. Person 1’s wife, a Traoré, answered Person 1."
    );
    // It is a spelling of the entry, taken out again like any other.
    let view = f.view();
    let entry = row(&view, "people", "Moussa Ouédraogo");
    let forms: Vec<&str> = entry.forms.iter().map(|v| v.form.as_str()).collect();
    assert_eq!(forms, ["Moussa Ouédraogo", "M. Ouédraogo", "Ouédraogo"]);
    f.dictionary
        .split(f.project, person, &["Ouédraogo".into()])
        .unwrap();
    assert_eq!(remains(&f, text).len(), 1);
}

#[test]
fn a_word_that_is_an_entry_of_its_own_takes_the_replacement_and_keeps_its_decisions() {
    let (f, person) = replaced();
    let p = f.project;
    let own = f
        .dictionary
        .merge(
            p,
            "people",
            &[form("Ouédraogo"), form("Ouedraogo")],
            "Ouédraogo (the family)",
        )
        .unwrap();
    f.dictionary.replace_too(p, person, "Ouédraogo").unwrap();
    let view = f.view();
    let kept = row(&view, "people", "Ouédraogo (the family)");
    assert_eq!(kept.entry, Some(own.id));
    assert_eq!(kept.replacement.as_deref(), Some("Person 1"));
    assert_eq!(kept.forms.len(), 2);
    assert_eq!(row(&view, "people", "Moussa Ouédraogo").forms.len(), 2);
}

#[test]
fn a_word_is_replaced_too_only_with_a_name_that_has_a_replacement() {
    let (f, person) = replaced();
    f.dictionary
        .set_reviewed(f.project, "people", &[form("Awa Sawadogo")], true)
        .unwrap();
    let awa = row(&f.view(), "people", "Awa Sawadogo").entry.unwrap();
    let asked = |entry, word| f.dictionary.replace_too(f.project, entry, word);
    assert!(matches!(
        asked(awa, "Awa"),
        Err(DictionaryError::NoReplacement)
    ));
    assert!(matches!(asked(person, "  "), Err(DictionaryError::NoLabel)));
    assert!(matches!(
        asked(person, "person 1"),
        Err(DictionaryError::ReplacementIsAName)
    ));
    assert!(matches!(
        asked(EntryId::new(), "Awa"),
        Err(DictionaryError::NoEntry)
    ));
}

#[test]
fn a_copys_title_keeps_no_part_of_a_name_it_replaces() {
    let (f, _) = replaced();
    for (title, copied) in [
        ("ouedraogo_moussa_1987", "Person 1"),
        ("Moussa_Ouédraogo_1987", "Person 1 1987"),
        ("Awa Sawadogo, Koupéla", "Awa Sawadogo, Place 1"),
    ] {
        let copy = f
            .dictionary
            .pseudonymise(f.project, doc(&f), title, TEXT)
            .unwrap();
        assert_eq!(copy.title, copied);
    }
}
