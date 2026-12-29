//! A bibliography's files (#664): the works of a small article's list, in every format that has
//! them. The list holds what makes such files go wrong: an entry a page break cuts, two works
//! with one key, a dash for the author before, an organisation whose name has a comma, letters
//! with accents, Arabic, characters LaTeX and spreadsheets give a meaning, dates in words, an
//! entry with no title, one left out and a page that could not be read.

#![allow(clippy::unwrap_used)]

use kalamu_core::bibliography::{
    DocumentReferences, PageRows, ProvenanceReferences, ReferenceLosses, UnreadPage, gathered,
};
use kalamu_core::records::context::{Before, RowNote};
use kalamu_core::{PieceRef, ReferenceCounts, ReferencePart, records};

use super::*;
use crate::references::{table, write};

/// The columns, each with the part it holds but the last, a column of the researcher's own.
const COLUMNS: [(&str, Option<ReferencePart>); 23] = [
    ("Reference as printed", Some(ReferencePart::Printed)),
    ("Kind of work", Some(ReferencePart::Kind)),
    ("Authors", Some(ReferencePart::Authors)),
    ("Date", Some(ReferencePart::Date)),
    ("Title", Some(ReferencePart::Title)),
    ("Published in", Some(ReferencePart::Container)),
    ("Editors", Some(ReferencePart::Editors)),
    ("Translators", Some(ReferencePart::Translators)),
    ("Volume", Some(ReferencePart::Volume)),
    ("Issue", Some(ReferencePart::Issue)),
    ("Pages", Some(ReferencePart::Pages)),
    ("Edition", Some(ReferencePart::Edition)),
    ("Series", Some(ReferencePart::Series)),
    ("Place", Some(ReferencePart::Place)),
    ("Publisher or institution", Some(ReferencePart::Publisher)),
    ("DOI", Some(ReferencePart::Doi)),
    ("ISBN", Some(ReferencePart::Isbn)),
    ("ISSN", Some(ReferencePart::Issn)),
    ("Web address", Some(ReferencePart::Url)),
    ("Consulted on", Some(ReferencePart::Accessed)),
    ("Language", Some(ReferencePart::Language)),
    ("To check", Some(ReferencePart::Doubt)),
    ("My theme", None),
];

fn schema() -> AnalysisSchema {
    let field = |label: &str, kind, part| Field {
        key: String::new(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part,
    };
    let columns = COLUMNS
        .iter()
        .map(|(label, part)| {
            let kind = match part {
                Some(part) if part.is_names() => FieldKind::List { max: None },
                _ => FieldKind::Text,
            };
            field(label, kind, *part)
        })
        .collect();
    let group = FieldKind::Entries { fields: columns };
    let mut schema = AnalysisSchema {
        fields: vec![field("References", group, None)],
    };
    schema.assign_keys();
    schema
}

/// A page's entries, each as its columns' names and values; names separated by semicolons.
fn answers(entries: &[&[(&str, &str)]], continues: bool, left_out: Option<usize>) -> FieldAnswer {
    let schema = schema();
    let columns = records::columns(&schema);
    let rows: Vec<Vec<FieldAnswer>> = entries
        .iter()
        .map(|entry| {
            columns
                .iter()
                .map(|column| {
                    let value = entry.iter().find(|(label, _)| *label == column.label);
                    let value = value.map_or("", |(_, v)| *v);
                    let items = value.split("; ").filter(|v| !v.is_empty());
                    FieldAnswer {
                        key: column.key.clone(),
                        value: match column.kind {
                            FieldKind::List { .. } => {
                                FieldValue::List(items.map(String::from).collect())
                            }
                            _ => FieldValue::Text(value.into()),
                        },
                        reason: None,
                        inferred: None,
                        context: None,
                    }
                })
                .collect()
        })
        .collect();
    // What the researcher did to the page: here, one entry left out.
    let notes = left_out.map(|out| {
        kalamu_core::bibliography::keys::bases(&schema, &rows)
            .into_iter()
            .zip(0..)
            .map(|(key, at)| RowNote {
                number: at as u32 + 1,
                key,
                left_out: at == out,
                ..RowNote::default()
            })
            .collect()
    });
    FieldAnswer {
        key: "references".into(),
        value: FieldValue::Entries(rows),
        reason: None,
        inferred: None,
        context: Some(Box::new(kalamu_core::analysis::PageContext {
            before: Before::Read,
            continues,
            left_out: 0,
            rows: notes.unwrap_or_default(),
            only_checked: false,
        })),
    }
}

/// The list of an article that ends on pages 24 to 28, the fourth of which could not be read.
fn pages() -> Vec<Option<FieldAnswer>> {
    vec![
        Some(answers(
            &[
                &[
                    (
                        "Reference as printed",
                        "Bâ, M. (dir.) 2001. L’État & l’islam {essai} : 50 % de foi_pratique. 2e éd. Dakar : Éd. du Fleuve & Fils (Études, 3). ISBN 978-2-07-036002-4.",
                    ),
                    ("Kind of work", "Book"),
                    ("Editors", "Bâ, M."),
                    ("Date", "2001"),
                    ("Title", "L’État & l’islam {essai} : 50 % de foi_pratique"),
                    ("Edition", "2e éd."),
                    ("Series", "Études"),
                    ("Volume", "3"),
                    ("Place", "Dakar"),
                    ("Publisher or institution", "Éd. du Fleuve & Fils"),
                    ("ISBN", "978-2-07-036002-4"),
                    ("My theme", "=islam"),
                ],
                &[
                    (
                        "Reference as printed",
                        "Diallo, A. & S. Koné (2019). Archives et mémoire.",
                    ),
                    ("Kind of work", "Journal article"),
                    ("Authors", "Diallo, A.; Koné, S."),
                    ("Date", "2019"),
                    ("Title", "Archives et mémoire"),
                ],
            ],
            false,
            None,
        )),
        Some(answers(
            &[
                &[
                    (
                        "Reference as printed",
                        "Revue des études locales, 12(2), 41–58.",
                    ),
                    ("Kind of work", "Journal article"),
                    ("Published in", "Revue des études locales"),
                    ("Volume", "12"),
                    ("Issue", "2"),
                    ("Pages", "41–58"),
                ],
                &[
                    (
                        "Reference as printed",
                        "Diallo, A. 2019a. « Archives du Sahel. » In Histoire et mémoire au Burkina Faso, edited by M. Bâ and Jean King, Jr., translated by F. Müller, 7. Paris. https://doi.org/10.1000/ab_12",
                    ),
                    ("Kind of work", "Book chapter"),
                    ("Authors", "Diallo, A."),
                    ("Date", "2019a"),
                    ("Title", "Archives du Sahel"),
                    ("Published in", "Histoire et mémoire au Burkina Faso"),
                    ("Editors", "Bâ, M.; King, Jean, Jr."),
                    ("Translators", "Müller, F."),
                    ("Pages", "7"),
                    ("Place", "Paris"),
                    ("DOI", "https://doi.org/10.1000/ab_12"),
                ],
                &[
                    (
                        "Reference as printed",
                        "———. n.d. Carnets. Thèse de doctorat, Université de Ouagadougou.",
                    ),
                    ("Kind of work", "Thesis"),
                    ("Authors", "———"),
                    ("Date", "n.d."),
                    ("Title", "Carnets"),
                    ("Publisher or institution", "Université de Ouagadougou"),
                ],
            ],
            true,
            None,
        )),
        Some(answers(
            &[
                &[
                    (
                        "Reference as printed",
                        "Ministère de la Culture, Burkina Faso, et al. Rapport annuel. Ouagadougou, 12 mars 1957.",
                    ),
                    ("Kind of work", "Report"),
                    ("Authors", "{Ministère de la Culture, Burkina Faso}; et al."),
                    ("Date", "12 mars 1957"),
                    ("Title", "Rapport annuel"),
                    ("Place", "Ouagadougou"),
                ],
                &[
                    (
                        "Reference as printed",
                        "3 The committee met twice that year.",
                    ),
                    ("Kind of work", "Other"),
                ],
                &[
                    (
                        "Reference as printed",
                        "The UNESCO General History. The Times, March 1981.",
                    ),
                    ("Kind of work", "Newspaper article"),
                    ("Date", "March 1981"),
                    ("Title", "The UNESCO General History"),
                    ("Published in", "The Times"),
                ],
            ],
            false,
            Some(1),
        )),
        None,
        Some(answers(
            &[
                &[
                    (
                        "Reference as printed",
                        "أحمد، محمد. تاريخ الإسلام. القاهرة، 1998.",
                    ),
                    ("Kind of work", "Book"),
                    ("Authors", "أحمد, محمد"),
                    ("Date", "1998"),
                    ("Title", "تاريخ الإسلام"),
                    ("Place", "القاهرة"),
                ],
                &[
                    (
                        "Reference as printed",
                        "———. https://example.org/a_b?q={x}, consulted 3 May 2020.",
                    ),
                    ("Kind of work", "Web page"),
                    ("Authors", "———"),
                    ("Web address", "https://example.org/a_b?q={x}"),
                    ("Consulted on", "3 May 2020"),
                ],
                &[
                    (
                        "Reference as printed",
                        "—; —. Lettre. ANOM, 14 MIOM 2288. s.d., vu au printemps.",
                    ),
                    ("Kind of work", "Archives"),
                    ("Authors", "—; —"),
                    ("Date", "1919–1921"),
                    ("Title", "Lettre"),
                    ("Published in", "ANOM"),
                    ("Consulted on", "au printemps"),
                    ("To check", "la date"),
                ],
            ],
            false,
            None,
        )),
    ]
}

/// The article's references as the engine hands them to the exporters.
fn article(name: &str, document: Option<u32>) -> DocumentReferences {
    let schema = schema();
    let left: Vec<Option<Vec<FieldAnswer>>> =
        pages().into_iter().map(|p| p.map(|p| vec![p])).collect();
    let pieces: Vec<PieceRef> = (24..29).map(PieceRef::page).collect();
    let rows: Vec<PageRows> = pieces
        .iter()
        .zip(&left)
        .zip(0..)
        .map(|((piece, answers), index)| PageRows {
            index,
            piece,
            answers: answers.as_deref(),
            read_at: Some(Timestamp(100 + i64::from(index))),
            reviewed: false,
            cut_off: false,
        })
        .collect();
    let references = gathered(&schema, &rows, document);
    DocumentReferences {
        source: source(name, InputKind::Pdf),
        key: None,
        counts: ReferenceCounts::of(&schema, &rows, &references),
        references,
        unread: vec![UnreadPage {
            index: 3,
            piece: PieceRef::page(27),
            reason: Some("The page could not be read".into()),
        }],
    }
}

fn bibliography() -> ExportDocument {
    let schema = schema();
    let parts = pages()
        .into_iter()
        .zip(24..)
        .map(|(answers, number)| ExportPart {
            decisions: Vec::new(),
            piece: PieceRef::page(number),
            text: String::new(),
            segments: vec![],
            corrected: false,
            reviewed: false,
            rows_corrected: Vec::new(),
            failed: answers
                .is_none()
                .then(|| "The page could not be read".to_string()),
            fields: answers.into_iter().collect(),
            regions: vec![],
            drawn_dpi: None,
            read_at: None,
            corrected_at: None,
            researcher: Default::default(),
        })
        .collect();
    let mut doc = document(Task::Analysis, source("sahel.pdf", InputKind::Pdf), parts);
    doc.setup.prompt.schema = Some(schema.clone());
    doc.setup.options.page_before = true;
    doc.provenance.prompt.schema = None;
    let read = article("sahel.pdf", None);
    doc.provenance.references = Some(ProvenanceReferences::of(&read));
    doc.references = Some(read);
    doc
}

#[test]
fn a_bibliographys_files_match_golden_files() {
    let doc = bibliography();
    for (format, name) in [
        (ExportFormat::Bibtex, "references.bib"),
        (ExportFormat::Ris, "references.ris"),
        (ExportFormat::CslJson, "references.csl.json"),
        (ExportFormat::Csv, "references.csv"),
        (ExportFormat::Json, "references.json"),
        (ExportFormat::Txt, "references.txt"),
        (ExportFormat::Markdown, "references.md"),
    ] {
        check(name, &run(format, &doc));
    }
}

#[test]
fn a_file_says_what_it_could_not_hold() {
    let read = article("sahel.pdf", None);
    let included = || read.references.iter().filter(|r| !r.left_out);
    let lost = |format| write(format, included()).unwrap().lost;
    let everywhere = ReferenceLosses {
        unknown_authors: 1,
        untitled: 1,
        own_columns: 1,
        ..Default::default()
    };
    assert_eq!(lost(ExportFormat::CslJson), everywhere);
    assert_eq!(
        lost(ExportFormat::Bibtex),
        ReferenceLosses {
            year_letters: 1,
            access_dates: 1,
            ..everywhere
        }
    );
    assert_eq!(
        lost(ExportFormat::Ris),
        ReferenceLosses {
            year_letters: 1,
            names_with_comma: 1,
            ..everywhere
        }
    );
    assert_eq!(write(ExportFormat::Ris, included()).unwrap().written, 9);
    assert_eq!(read.counts.found, 10);
    assert_eq!(read.counts.included, 9);
    assert_eq!(read.counts.pages_not_read, 1);
    assert!(write(ExportFormat::Txt, included()).is_err());
}

#[test]
fn what_is_written_is_read_again_the_same() {
    let doc = bibliography();
    let read = |format| {
        let bytes = run(format, &doc);
        kalamu_references::read(&bytes).unwrap().references
    };
    let bibtex = read(ExportFormat::Bibtex);
    let ris = read(ExportFormat::Ris);
    let csl = read(ExportFormat::CslJson);
    assert_eq!((bibtex.len(), ris.len(), csl.len()), (9, 9, 9));
    let plain = |r: &kalamu_references::Reference| {
        let names = |list: &[kalamu_core::reference::Name]| -> Vec<String> {
            list.iter().map(|n| n.written()).collect()
        };
        (
            r.key.clone(),
            r.title.clone(),
            names(&r.authors),
            names(&r.editors),
            r.pages.clone(),
            r.volume.clone(),
            r.issue.clone(),
            r.doi.clone(),
        )
    };
    let said: Vec<_> = csl.iter().map(plain).collect();
    assert_eq!(bibtex.iter().map(plain).collect::<Vec<_>>(), said);
    // *et al.* is a word like another in RIS, and the organisation's comma divides its name.
    let of_ris: Vec<_> = ris.iter().map(plain).collect();
    assert_eq!(of_ris, said);
    let year = |r: &kalamu_references::Reference| r.year();
    let years: Vec<_> = csl.iter().map(year).collect();
    assert_eq!(bibtex.iter().map(year).collect::<Vec<_>>(), years);
    assert_eq!(ris.iter().map(year).collect::<Vec<_>>(), years);
    // The day, where it is known.
    let report = |list: &[kalamu_references::Reference]| list[4].date.clone();
    assert_eq!(report(&csl).as_deref(), Some("1957-03-12"));
    assert_eq!(report(&bibtex), report(&csl));
    assert_eq!(report(&ris), report(&csl));
}

#[test]
fn a_whole_jobs_table_names_each_document_and_no_folder() {
    let mut documents = [
        article("sahel.pdf", Some(1)),
        article("fleuve.pdf", Some(2)),
    ];
    documents[1].key = Some("traore2020".into());
    let table = table(&documents, &schema());
    assert_eq!(
        table.headings[..5],
        ["key", "file", "file_key", "pages", "positions"]
    );
    let cell = |row: &Vec<String>, name: &str| {
        let at = table.headings.iter().position(|h| h == name).unwrap();
        row[at].clone()
    };
    let named: Vec<(String, String)> = table
        .rows
        .iter()
        .filter(|r| cell(r, "Title") == "Archives et mémoire")
        .map(|r| (cell(r, "key"), cell(r, "file_key")))
        .collect();
    assert_eq!(
        named,
        [
            ("diallo2019archives.1".to_string(), String::new()),
            ("diallo2019archives.2".to_string(), "traore2020".to_string()),
        ]
    );
    // Eleven rows a document: ten references and the page that could not be read.
    assert_eq!(table.rows.len(), 22);
    let everything = format!("{:?}", table.rows);
    assert!(
        !everything.contains("archive\\"),
        "a folder is in the table"
    );
}

#[test]
fn only_an_analysis_that_reads_a_bibliography_has_these_files() {
    for format in [
        ExportFormat::Bibtex,
        ExportFormat::Ris,
        ExportFormat::CslJson,
    ] {
        assert!(format.needs_references());
        let refused = exporter(format).unwrap().export(&analysis());
        assert!(matches!(
            refused,
            Err(kalamu_core::ExportError::Unsupported(_))
        ));
    }
}
