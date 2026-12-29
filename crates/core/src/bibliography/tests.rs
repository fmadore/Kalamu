use super::ReferencePart::*;
use super::doubts::Doubt;
use super::*;
use crate::analysis::PageContext;
use crate::records::context::Before;
use crate::{FieldAnswer, FieldKind, Timestamp};

/// The columns the tests fill, by the part each holds.
const COLUMNS: [(ReferencePart, FieldKindOf); 11] = [
    (ReferencePart::Printed, FieldKindOf::Text),
    (ReferencePart::Kind, FieldKindOf::Choice),
    (ReferencePart::Authors, FieldKindOf::List),
    (ReferencePart::Editors, FieldKindOf::List),
    (ReferencePart::Title, FieldKindOf::Text),
    (ReferencePart::Container, FieldKindOf::Text),
    (ReferencePart::Date, FieldKindOf::Text),
    (ReferencePart::Volume, FieldKindOf::Text),
    (ReferencePart::Pages, FieldKindOf::Text),
    (ReferencePart::Doi, FieldKindOf::Text),
    (ReferencePart::Doubt, FieldKindOf::Text),
];

#[derive(Clone, Copy)]
enum FieldKindOf {
    Text,
    List,
    Choice,
}

fn field(key: &str, kind: FieldKind, part: Option<ReferencePart>) -> Field {
    Field {
        key: key.into(),
        label: format!("My {key}"),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part,
    }
}

pub(super) fn schema() -> AnalysisSchema {
    let columns = COLUMNS
        .iter()
        .map(|(part, kind)| {
            let kind = match kind {
                FieldKindOf::Text => FieldKind::Text,
                FieldKindOf::List => FieldKind::List { max: None },
                FieldKindOf::Choice => FieldKind::Choice {
                    values: ["Journal article", "Book", "Book chapter", "Other"]
                        .map(String::from)
                        .to_vec(),
                },
            };
            field(part.as_str(), kind, Some(*part))
        })
        .collect();
    AnalysisSchema {
        fields: vec![field(
            "references",
            FieldKind::Entries { fields: columns },
            None,
        )],
    }
}

/// A row, its cells given as `part=value` and a list's items separated by semicolons.
fn row(cells: &[(ReferencePart, &str)]) -> Vec<FieldAnswer> {
    COLUMNS
        .iter()
        .map(|(part, kind)| {
            let text = cells
                .iter()
                .find(|(p, _)| p == part)
                .map_or("", |(_, value)| *value);
            let value = match kind {
                FieldKindOf::List => FieldValue::List(
                    text.split(';')
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                        .map(String::from)
                        .collect(),
                ),
                _ => FieldValue::Text(text.into()),
            };
            FieldAnswer::new(part.as_str(), value)
        })
        .collect()
}

/// A whole article: nothing in it is to be checked.
fn article(who: &str, year: &str, title: &str) -> Vec<FieldAnswer> {
    let printed = format!("{who} ({year}). {title}. Revue, 12, 1–9.");
    row(&[
        (Printed, &printed),
        (Kind, "Journal article"),
        (Authors, who),
        (Date, year),
        (Title, title),
        (Container, "Revue"),
        (Volume, "12"),
        (Pages, "1–9"),
    ])
}

fn answers(rows: Vec<Vec<FieldAnswer>>, continues: bool) -> Vec<FieldAnswer> {
    let mut answer = FieldAnswer::new("references", FieldValue::Entries(rows));
    if continues {
        answer.context = Some(Box::new(PageContext {
            before: Before::Read,
            continues: true,
            left_out: 0,
            rows: Vec::new(),
            only_checked: false,
        }));
    }
    vec![answer]
}

/// A document as the tests keep it: each page's model answers and its corrected ones.
struct Document {
    schema: AnalysisSchema,
    pieces: Vec<PieceRef>,
    model: Vec<Option<Vec<FieldAnswer>>>,
    left: Vec<Option<Vec<FieldAnswer>>>,
    reviewed: Vec<bool>,
}

impl Document {
    fn of(pages: Vec<Option<Vec<FieldAnswer>>>) -> Self {
        Self {
            schema: schema(),
            pieces: (0..pages.len() as u32)
                .map(|n| PieceRef::page(n + 24))
                .collect(),
            left: pages.clone(),
            reviewed: vec![false; pages.len()],
            model: pages,
        }
    }

    fn pages(&self) -> Vec<PageRows<'_>> {
        self.pieces
            .iter()
            .enumerate()
            .map(|(i, piece)| PageRows {
                index: i as u32,
                piece,
                answers: self.left[i].as_deref(),
                read_at: Some(Timestamp(100 + i as i64)),
                reviewed: self.reviewed[i],
                cut_off: false,
            })
            .collect()
    }

    fn references(&self) -> Vec<CitedReference> {
        gathered(&self.schema, &self.pages(), None)
    }

    fn edit(
        &mut self,
        index: u32,
        row: u32,
        change: ReferenceEdit,
    ) -> Result<(), ReferenceEditError> {
        let model = self.model.get(index as usize).cloned().flatten();
        let model = model.unwrap_or_default();
        let answers = edit::edit(
            &self.schema,
            &self.pages(),
            &model,
            ReferenceAt { index, row },
            &change,
            Timestamp(900),
        )?;
        let read = self.model[index as usize].clone();
        self.left[index as usize] = answers.or(read);
        Ok(())
    }
}

fn keys(references: &[CitedReference]) -> Vec<&str> {
    references.iter().map(|r| r.key.as_str()).collect()
}

fn doubts(reference: &CitedReference) -> Vec<&Doubt> {
    reference.doubts.iter().collect()
}

/// The issue's own example: an article begun on page 24 and ended on page 25.
fn over_a_page_break() -> Document {
    let begun = row(&[
        (Printed, "Diallo, A. & S. Koné (2019). Archives et mémoire."),
        (Kind, "Book"),
        (Authors, "Diallo, A.; Koné, S."),
        (Date, "2019"),
        (Title, "Archives et mémoire"),
    ]);
    let ended = row(&[
        (Printed, "Revue des études locales, 12(2), 41–58."),
        (Kind, "Journal article"),
        (Container, "Revue des études locales"),
        (Volume, "12"),
        (Pages, "41–58"),
    ]);
    Document::of(vec![
        Some(answers(
            vec![article("Bâ, M.", "2001", "Sahel"), begun],
            false,
        )),
        Some(answers(
            vec![ended, article("Ly, O.", "1999", "Fouta")],
            true,
        )),
    ])
}

#[test]
fn a_reference_cut_by_a_page_break_is_one_with_both_its_pages() {
    let found = over_a_page_break().references();
    assert_eq!(
        keys(&found),
        ["ba2001sahel", "diallo2019archives", "ly1999fouta"]
    );
    let cut = &found[1];
    assert_eq!(cut.rows.len(), 2);
    let pages: Vec<String> = cut.rows.iter().map(|r| r.piece.label()).collect();
    assert_eq!(pages, ["24", "25"]);
    assert_eq!(
        cut.printed(),
        "Diallo, A. & S. Koné (2019). Archives et mémoire. Revue des études locales, 12(2), 41–58."
    );
    // The page read last, with the entry before it at hand, says what the work is.
    assert_eq!(cut.text(Kind), "Journal article");
    assert_eq!(cut.names(Authors), ["Diallo, A.", "Koné, S."]);
    assert_eq!(cut.text(Container), "Revue des études locales");
    assert_eq!(cut.text(Doi), "");
    assert_eq!(doubts(cut), Vec::<&Doubt>::new());
    assert!(!cut.to_check && !cut.corrected());
}

#[test]
fn a_mistaken_continuation_is_undone_and_an_entry_read_as_two_joined() {
    let mut document = over_a_page_break();
    document.edit(1, 0, ReferenceEdit::Separate).unwrap();
    let found = document.references();
    assert_eq!(found.len(), 4);
    assert_eq!(found[1].text(Kind), "Book");
    // The rest has a key of its own, and none of the others' changed.
    assert_eq!(
        keys(&found),
        ["ba2001sahel", "diallo2019archives", "ref", "ly1999fouta"]
    );
    assert_eq!(
        document.edit(1, 0, ReferenceEdit::Separate),
        Err(ReferenceEditError::NotJoined)
    );
    document.edit(1, 0, ReferenceEdit::Join).unwrap();
    // Two entries of one page, joined by hand: the second is still a row, and comes apart.
    document.edit(1, 1, ReferenceEdit::Join).unwrap();
    let found = document.references();
    assert_eq!(keys(&found), ["ba2001sahel", "diallo2019archives"]);
    assert_eq!(found[1].rows.len(), 3);
    assert!(found[1].doubts.contains(&Doubt::InTwo { part: Title }));
    document.edit(1, 1, ReferenceEdit::Separate).unwrap();
    assert_eq!(document.references().len(), 3);
    // Nothing comes before the first reference of the document.
    assert_eq!(
        document.edit(0, 0, ReferenceEdit::Join),
        Err(ReferenceEditError::NothingBefore)
    );
}

#[test]
fn what_is_typed_is_the_references_value_and_its_key_stays() {
    let mut document = over_a_page_break();
    let set = |key: &str, value: &str| ReferenceEdit::Set {
        key: key.into(),
        value: value.into(),
    };
    document
        .edit(0, 1, set("title", "Mémoires et archives"))
        .unwrap();
    document
        .edit(0, 1, set("container", "Revue d’histoire"))
        .unwrap();
    document.edit(0, 1, set("kind", "book")).unwrap();
    let cut = document.references().swap_remove(1);
    assert_eq!(cut.key, "diallo2019archives");
    assert_eq!(cut.text(Title), "Mémoires et archives");
    // In place of what the next page gives, not after it.
    assert_eq!(cut.text(Container), "Revue d’histoire");
    assert_eq!(cut.text(Kind), "Book");
    assert!(cut.cell(Title).is_some_and(|c| c.typed));
    assert!(cut.corrected());
    // Typed by the researcher: the page need not print it.
    assert_eq!(doubts(&cut), Vec::<&Doubt>::new());

    document
        .edit(
            0,
            1,
            ReferenceEdit::PutBack {
                key: "container".into(),
            },
        )
        .unwrap();
    document
        .edit(
            0,
            1,
            ReferenceEdit::PutBack {
                key: "title".into(),
            },
        )
        .unwrap();
    let cut = document.references().swap_remove(1);
    assert_eq!(cut.text(Container), "Revue des études locales");
    assert_eq!(cut.text(Title), "Archives et mémoire");
    assert!(cut.cell(Title).is_some_and(|c| !c.typed));

    // A value typed as the model read it is the model's.
    document.edit(0, 0, set("date", "2002")).unwrap();
    document.edit(0, 0, set("date", "2001")).unwrap();
    assert!(!document.references()[0].corrected());
    assert_eq!(
        document.edit(0, 0, set("kind", "Film")),
        Err(ReferenceEditError::Row(crate::RowError::NotAChoice {
            value: "Film".into(),
            label: "My kind".into()
        }))
    );
    assert_eq!(
        document.edit(0, 0, set("colour", "red")),
        Err(ReferenceEditError::Row(crate::RowError::NoColumn(
            "colour".into()
        )))
    );
}

#[test]
fn a_reference_left_out_keeps_its_key_and_every_other_its_own() {
    let twice = || article("Diallo, A.", "2019", "Archives");
    let mut document = Document::of(vec![Some(answers(vec![twice(), twice(), twice()], false))]);
    let before = document.references();
    assert_eq!(
        keys(&before),
        [
            "diallo2019archives",
            "diallo2019archivesa",
            "diallo2019archivesb"
        ]
    );
    document
        .edit(0, 0, ReferenceEdit::LeaveOut { value: true })
        .unwrap();
    let after = document.references();
    assert_eq!(keys(&after), keys(&before));
    assert!(after[0].left_out && !after[0].to_check);
    let counts = ReferenceCounts::of(&document.schema, &document.pages(), &after);
    assert_eq!((counts.found, counts.included, counts.left_out), (3, 2, 1));
    document
        .edit(0, 0, ReferenceEdit::LeaveOut { value: false })
        .unwrap();
    assert_eq!(document.references(), before);
}

#[test]
fn two_references_read_as_one_are_cut_where_the_second_begins() {
    let joined = row(&[
        (
            Printed,
            "Diallo, A. (2019). Archives. Revue, 12. Koné, S. (2020). Sahel. Karthala.",
        ),
        (Kind, "Journal article"),
        (Authors, "Diallo, A.; Koné, S."),
        (Date, "2019"),
        (Title, "Archives"),
        (Container, "Revue"),
        (Volume, "12"),
    ]);
    let mut document = Document::of(vec![Some(answers(
        vec![joined, article("Ly, O.", "1999", "Fouta")],
        false,
    ))]);
    assert_eq!(doubts(&document.references()[0]), [&Doubt::Several]);
    document
        .edit(
            0,
            0,
            ReferenceEdit::Split {
                second: "Koné, S. (2020)".into(),
            },
        )
        .unwrap();
    let found = document.references();
    assert_eq!(
        keys(&found),
        ["diallo2019archives", "kone2020", "ly1999fouta"]
    );
    assert_eq!(
        found[0].printed(),
        "Diallo, A. (2019). Archives. Revue, 12."
    );
    assert_eq!(found[0].names(Authors), ["Diallo, A."]);
    assert_eq!(doubts(&found[0]), Vec::<&Doubt>::new());
    // The second has what its words print, and lacks the rest for the researcher to type.
    assert_eq!(found[1].printed(), "Koné, S. (2020). Sahel. Karthala.");
    assert_eq!(found[1].names(Authors), ["Koné, S."]);
    assert!(found[1].rows[0].added && found[1].to_check);
    assert!(found[1].doubts.contains(&Doubt::Missing { part: Title }));
    // The rows keep their numbers: the one after it is still the model's second.
    let numbers: Vec<u32> = found.iter().map(|r| r.rows[0].number).collect();
    assert_eq!(numbers, [1, 3, 2]);
    for words in ["", "Traoré", "Diallo, A. (2019). Archives. Revue, 12."] {
        assert_eq!(
            document.edit(
                0,
                0,
                ReferenceEdit::Split {
                    second: words.into()
                }
            ),
            Err(ReferenceEditError::WordsNotFound),
            "{words}"
        );
    }
}

#[test]
fn a_reference_the_model_missed_is_added_as_printed_and_only_such_a_one_removed() {
    let mut document = over_a_page_break();
    let add = |printed: &str| ReferenceEdit::Add {
        printed: printed.into(),
    };
    document
        .edit(0, 1, add("Koné, S. (2020). Le Sahel. Karthala."))
        .unwrap();
    let set = ReferenceEdit::Set {
        key: "title".into(),
        value: "Le Sahel".into(),
    };
    document.edit(0, 1, set).unwrap();
    let found = document.references();
    assert_eq!(
        keys(&found),
        [
            "ba2001sahel",
            "kone2020",
            "diallo2019archives",
            "ly1999fouta"
        ]
    );
    assert_eq!(found[1].text(Title), "Le Sahel");
    // What the page break cut is one reference still.
    assert_eq!(found[2].rows.len(), 2);
    assert_eq!(
        document.edit(0, 0, ReferenceEdit::Remove),
        Err(ReferenceEditError::NotAdded)
    );
    // Not between a reference and its rest.
    assert_eq!(
        document.edit(1, 0, add("Sow, F. (2021). Femmes.")),
        Err(ReferenceEditError::NoReference)
    );
    assert_eq!(
        document.edit(0, 1, add("  ")),
        Err(ReferenceEditError::NoWords)
    );
    document.edit(0, 1, ReferenceEdit::Remove).unwrap();
    assert_eq!(document.references(), over_a_page_break().references());

    // On a page the model found none on, and never on one it could not read.
    let mut empty = Document::of(vec![Some(answers(Vec::new(), false)), None]);
    empty.edit(0, 0, add("Koné, S. (2020). Le Sahel.")).unwrap();
    assert_eq!(keys(&empty.references()), ["kone2020"]);
    assert_eq!(
        empty.edit(1, 0, add("Koné, S. (2020). Le Sahel.")),
        Err(ReferenceEditError::NotRead)
    );
    assert_eq!(
        empty.edit(7, 0, add("Koné, S. (2020). Le Sahel.")),
        Err(ReferenceEditError::NoReference)
    );
}

#[test]
fn a_dash_takes_the_authors_of_the_reference_before_and_says_so() {
    let dashed = |title: &str| {
        let printed = format!("———. (2021). {title}. Revue, 12, 1–9.");
        let mut row = article("———", "2021", title);
        row[0].value = FieldValue::Text(printed);
        row
    };
    let mut document = Document::of(vec![
        Some(answers(
            vec![
                article("Diallo, A.; Koné, S.", "2019", "Archives"),
                dashed("Mémoire"),
            ],
            false,
        )),
        Some(answers(vec![dashed("Sahel")], false)),
        None,
        Some(answers(vec![dashed("Fouta")], false)),
    ]);
    let found = document.references();
    let second = &found[1];
    // What is printed stays; what it stands for is beside it, with where it comes from.
    assert_eq!(second.text(Authors), "———");
    assert_eq!(second.names(Authors), ["Diallo, A.", "Koné, S."]);
    assert_eq!(second.repeated[0].from, "diallo2019archives");
    assert_eq!(doubts(second), [&Doubt::Repeated { part: Authors }]);
    // Across a page, and from one dash to the next.
    assert_eq!(found[2].names(Authors), ["Diallo, A.", "Koné, S."]);
    // Never over a page that could not be read.
    assert_eq!(found[3].names(Authors), Vec::<String>::new());
    assert_eq!(
        doubts(&found[3]),
        [&Doubt::StartMissing, &Doubt::Unresolved { part: Authors }]
    );
    // Nor from pages read further on in the document, as when two lists of it are chosen.
    let mut apart = Document::of(vec![document.model[0].clone(), document.model[1].clone()]);
    apart.pieces[1] = PieceRef::page(90);
    assert_eq!(apart.references()[2].names(Authors), Vec::<String>::new());
    // A key takes a name from its own page alone, so a page read later changes none.
    assert_eq!(
        keys(&found),
        [
            "diallo2019archives",
            "diallo2021memoire",
            "ref2021sahel",
            "ref2021fouta"
        ]
    );
    // The name typed replaces the dash.
    let set = ReferenceEdit::Set {
        key: "authors".into(),
        value: "Ly, O.".into(),
    };
    document.edit(0, 1, set).unwrap();
    let found = document.references();
    assert_eq!(found[1].names(Authors), ["Ly, O."]);
    assert!(found[1].repeated.is_empty() && found[1].doubts.is_empty());
    // What follows it takes the new name.
    assert_eq!(found[2].names(Authors), ["Ly, O."]);
}

#[test]
fn doubts_come_from_what_the_page_does_not_print_and_go_once_checked() {
    let invented = {
        let mut row = article("Diallo, A.", "2019", "Archives");
        row[9].value = FieldValue::Text("10.1000/182".into());
        row[10].value = FieldValue::Text("The year may be 2010.".into());
        row
    };
    let bare = row(&[(Printed, "See Diallo, above."), (Kind, "Other")]);
    let mut document = Document::of(vec![Some(answers(vec![invented, bare], false)), None]);
    let found = document.references();
    assert_eq!(
        doubts(&found[0]),
        [
            &Doubt::Said {
                words: "The year may be 2010.".into()
            },
            &Doubt::NotPrinted { part: Doi }
        ]
    );
    assert_eq!(
        doubts(&found[1]),
        [
            // The page after it could not be read.
            &Doubt::EndMissing,
            &Doubt::Unclassified,
            &Doubt::Missing { part: Title },
            &Doubt::Missing { part: Date },
        ]
    );
    assert!(found.iter().all(|r| r.to_check));
    document
        .edit(0, 0, ReferenceEdit::Check { value: true })
        .unwrap();
    let found = document.references();
    assert!(found[0].checked && !found[0].to_check && !found[0].doubts.is_empty());
    assert!(found[1].to_check);
    // A page the researcher marked as reviewed has nothing left to check.
    document.reviewed[0] = true;
    assert!(document.references().iter().all(|r| !r.to_check));
    let counts = ReferenceCounts::of(&document.schema, &document.pages(), &document.references());
    assert_eq!((counts.to_check, counts.pages_not_read), (0, 1));
}

#[test]
fn a_numbered_list_that_skips_one_says_which() {
    let numbered = |n: u32| {
        let mut row = article("Diallo, A.", "2019", "Archives");
        let printed = row[0].value.joined();
        row[0].value = FieldValue::Text(format!("[{n}] {printed}"));
        row
    };
    let list = |numbers: &[u32]| {
        Document::of(vec![Some(answers(
            numbers.iter().map(|n| numbered(*n)).collect(),
            false,
        ))])
        .references()
    };
    let found = list(&[4, 5, 8, 9]);
    assert_eq!(doubts(&found[2]), [&Doubt::Gap { from: 6, to: 7 }]);
    assert!(found[0].doubts.is_empty() && found[3].doubts.is_empty());
    // A list that begins again, chapter by chapter, is not one that skips.
    assert!(list(&[1, 2, 3, 1, 2]).iter().all(|r| r.doubts.is_empty()));
}

#[test]
fn a_researchers_own_version_of_the_prompt_is_a_bibliography_and_a_register_is_not() {
    let ours = schema();
    assert!(is_bibliography(&ours));
    assert_eq!(
        column(&ours, Title).map(|c| c.label.as_str()),
        Some("My title")
    );
    let mut register = ours.clone();
    if let FieldKind::Entries { fields } = &mut register.fields[0].kind {
        fields.iter_mut().for_each(|f| f.part = None);
    }
    assert!(crate::records::is_records(&register) && !is_bibliography(&register));
    let mut document = over_a_page_break();
    document.schema = register;
    assert_eq!(
        document.edit(0, 0, ReferenceEdit::Join),
        Err(ReferenceEditError::NotABibliography)
    );
}

#[test]
fn a_works_kind_is_read_in_a_researchers_words() {
    for (words, kind) in [
        ("Journal article", WorkKind::JournalArticle),
        ("Article de revue", WorkKind::JournalArticle),
        ("Newspaper article", WorkKind::NewspaperArticle),
        ("Magazine article", WorkKind::MagazineArticle),
        ("Book chapter", WorkKind::Chapter),
        ("Chapitre d’ouvrage", WorkKind::Chapter),
        ("Livre", WorkKind::Book),
        ("Thèse", WorkKind::Thesis),
        ("Report", WorkKind::Report),
        ("Conference paper", WorkKind::ConferencePaper),
        ("Web page", WorkKind::WebPage),
        ("Other", WorkKind::Other),
        ("", WorkKind::Other),
    ] {
        assert_eq!(WorkKind::read(words), kind, "{words}");
    }
    for part in ReferencePart::ALL {
        let written = serde_json::to_value(part).ok();
        assert_eq!(written, Some(serde_json::json!(part.as_str())));
    }
}

#[test]
fn a_reference_read_badly_never_loses_the_others() {
    let schema = schema();
    let answer = serde_json::json!({ "references": [
        { "printed": "Diallo, A. (2019). Archives.", "kind": "Podcast", "authors": "Diallo, A.; Koné, S.",
          "date": 2019, "title": "Archives", "pages": null },
        "Koné, S. (2020). Sahel.",
        { "printed": "Ly, O. (1999). Fouta.", "kind": "Book", "authors": ["Ly, O."], "editors": [],
          "title": "Fouta", "container": "", "date": "1999", "volume": "", "pages": "", "doi": "",
          "doubt": "" },
    ] });
    let answers = schema.read_answer(&answer).unwrap();
    let document = Document::of(vec![Some(answers)]);
    let found = document.references();
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].names(Authors), ["Diallo, A.", "Koné, S."]);
    assert_eq!(found[0].text(Date), "2019");
    assert!(found[0].doubts.contains(&Doubt::Unclassified));
    assert_eq!(found[1].printed(), "Koné, S. (2020). Sahel.");
    assert!(found[1].to_check);
    assert!(!found[2].to_check);
    // Any other analysis still refuses an answer that breaks its fields.
    let mut register = schema;
    if let FieldKind::Entries { fields } = &mut register.fields[0].kind {
        fields.iter_mut().for_each(|f| f.part = None);
    }
    assert!(register.read_answer(&answer).is_err());
}

#[test]
fn an_answer_cut_off_keeps_the_references_written_whole() {
    let asked = crate::records::context::asked(&schema());
    let cut = r#"{"continues_page_before":"yes","references":[{"printed":"Diallo \"A\" [1] {x}","kind":"Book"},{"printed":"Koné","kind":"Book"},{"printed":"Ly, O"#;
    let output = |text: &str, truncated| crate::ProcessOutput {
        text: text.into(),
        truncated,
        ..crate::ProcessOutput::default()
    };
    let read = crate::structured::finish(output(cut, true), &asked).unwrap();
    assert!(read.truncated);
    let of = |key: &str| read.fields.iter().find(|a| a.key == key).map(|a| &a.value);
    assert_eq!(of("references").map(|v| v.entries().len()), Some(2));
    assert_eq!(
        of("continues_page_before").map(|v| v.joined()),
        Some("yes".into())
    );
    // Cut within the first, there is nothing to keep.
    let nothing = r#"{"continues_page_before":"no","references":[{"printed":"Dia"#;
    for refused in [output(nothing, true), output(cut, false)] {
        assert!(crate::structured::finish(refused, &asked).is_err());
    }
}

#[test]
fn two_columns_never_hold_the_same_part() {
    let mut twice = schema();
    if let FieldKind::Entries { fields } = &mut twice.fields[0].kind {
        fields[3].part = Some(Authors);
    }
    assert_eq!(
        twice.validate_analysis(),
        Err(crate::SchemaError::TwoParts("My editors".into()))
    );
    assert_eq!(schema().validate_analysis(), Ok(()));
}
