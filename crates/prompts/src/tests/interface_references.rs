//! Two publications and the works they cite, as the ready-made prompt's rows would hold them and
//! `kalamu_core::bibliography` gathers them: a reference cut by a page break, a dash for the
//! authors before, two read as one, a running head taken for one, a page that could not be read,
//! and a work both cite. `cargo test` keeps `src/lib/dev/bibliography.json` current; the
//! interface's sample data (`?mock`) shows it, so its screens are tried on what the app gives.
//! Every work, author and publication is invented.

use kalamu_core::analysis::PageContext;
use kalamu_core::bibliography::{
    DocumentReferences, PageRows, ReferenceCounts, ReferencePart, UnreadPage, gathered,
};
use kalamu_core::records::context::Before;
use kalamu_core::{
    AnalysisSchema, FieldAnswer, FieldValue, InputKind, PieceRef, SourceFile, records,
};
use serde::Serialize;

use super::*;

/// A row as a model writes it: the words printed, and what each column holds of them.
type Written = (&'static str, &'static [(ReferencePart, &'static str)]);

use ReferencePart::*;

const PAGE_22: &[Written] = &[
    (
        "Ba, M. (2019). Financer la mosquée de quartier : une enquête à Pikine. Dakar: Éditions du Fleuve.",
        &[
            (Kind, "Book"),
            (Authors, "Ba, M."),
            (Date, "2019"),
            (
                Title,
                "Financer la mosquée de quartier : une enquête à Pikine",
            ),
            (Place, "Dakar"),
            (Publisher, "Éditions du Fleuve"),
        ],
    ),
    (
        "Cissé, A., & Barry, F. (2016). Femmes et cotisations : une histoire des tontines de mosquée. In M. Ndiaye (Ed.), L’argent du culte (pp. 88–112). Dakar: Presses de la Corniche.",
        &[
            (Kind, "Book chapter"),
            (Authors, "Cissé, A.; Barry, F."),
            (Date, "2016"),
            (
                Title,
                "Femmes et cotisations : une histoire des tontines de mosquée",
            ),
            (Container, "L’argent du culte"),
            (Editors, "Ndiaye, M."),
            (Pages, "88–112"),
            (Place, "Dakar"),
            (Publisher, "Presses de la Corniche"),
        ],
    ),
    (
        "Diallo, A., & Koné, S. (2019). Archives et mémoire.",
        &[
            (Kind, "Journal article"),
            (Authors, "Diallo, A.; Koné, S."),
            (Date, "2019"),
            (Title, "Archives et mémoire"),
        ],
    ),
];

const PAGE_23: &[Written] = &[
    (
        "Revue des études locales, 12(2), 41–58.",
        &[
            (Kind, "Journal article"),
            (Container, "Revue des études locales"),
            (Volume, "12"),
            (Issue, "2"),
            (Pages, "41–58"),
        ],
    ),
    (
        "———. (2020). The mosque’s account books (Report no. 14). Abidjan: Centre for Local History.",
        &[
            (Kind, "Report"),
            (Authors, "———"),
            (Date, "2020"),
            (Title, "The mosque’s account books"),
            (Issue, "14"),
            (Place, "Abidjan"),
            (Publisher, "Centre for Local History"),
        ],
    ),
    (
        "Fall, I. (2012). Les chantiers de mosquée dans la presse sénégalaise, 1975–1990 [Doctoral thesis, Université de la Corniche].",
        &[
            (Kind, "Thesis"),
            (Authors, "Fall, I."),
            (Date, "2012"),
            (
                Title,
                "Les chantiers de mosquée dans la presse sénégalaise, 1975–1990",
            ),
            (Publisher, "Université de la Corniche"),
        ],
    ),
    (
        "Kaboré, S. (2020). L’école franco-arabe au Burkina Faso, 1960–2000. Ouagadougou: Éditions du Faso. Keita, B. (2010). Architecture de terre au Mali : un guide. Bamako: Imprimerie du Niger.",
        &[
            (Kind, "Book"),
            (Authors, "Kaboré, S.; Keita, B."),
            (Date, "2020"),
            (Title, "L’école franco-arabe au Burkina Faso, 1960–2000"),
            (Place, "Ouagadougou"),
            (Publisher, "Éditions du Faso"),
        ],
    ),
];

const PAGE_24: &[Written] = &[
    (
        "COUNTING THE FAITHFUL 24",
        &[
            (Kind, "Other"),
            (Title, "COUNTING THE FAITHFUL"),
            (Doubt, "Perhaps the running head of the page"),
        ],
    ),
    (
        "Ndiaye, M. (2018). Friday’s accounts: how mosque committees answer for money. African Ledger, 3(1), 5–19. https://doi.org/10.9999/al.2018.0301",
        &[
            (Kind, "Journal article"),
            (Authors, "Ndiaye, M."),
            (Date, "2018"),
            (
                Title,
                "Friday’s accounts: how mosque committees answer for money",
            ),
            (Container, "African Ledger"),
            (Volume, "3"),
            (Issue, "1"),
            (Pages, "5–19"),
            (Doi, "10.9999/al.2018.0301"),
        ],
    ),
    (
        "Office of Religious Affairs. (n.d.). Register of mosques. Retrieved 4 May 2020, from https://registers.example.org/mosques",
        &[
            (Kind, "Web page"),
            (Authors, "Office of Religious Affairs"),
            (Date, "n.d."),
            (Title, "Register of mosques"),
            (Url, "https://registers.example.org/mosques"),
            (Accessed, "4 May 2020"),
        ],
    ),
    (
        "Ouverture de la grande mosquée. (1984, 12 March). Le Fleuve, p. 3.",
        &[
            (Kind, "Newspaper article"),
            (Date, "1984, 12 March"),
            (Title, "Ouverture de la grande mosquée"),
            (Container, "Le Fleuve"),
            (Pages, "3"),
        ],
    ),
    (
        "Sow, R. (2015). Radio, sermons et publics féminins à Saint-Louis. Cahiers du Littoral, 7,",
        &[
            (Kind, "Journal article"),
            (Authors, "Sow, R."),
            (Date, "2015"),
            (Title, "Radio, sermons et publics féminins à Saint-Louis"),
            (Container, "Cahiers du Littoral"),
            (Volume, "7"),
        ],
    ),
];

const PASSAGE_9: &[Written] = &[
    (
        "Diallo, A. et S. Koné (2019), « Archives et mémoire », Revue des études locales, vol. 12, n° 2, p. 41-58.",
        &[
            (Kind, "Journal article"),
            (Authors, "Diallo, A.; Koné, S."),
            (Date, "2019"),
            (Title, "Archives et mémoire"),
            (Container, "Revue des études locales"),
            (Volume, "12"),
            (Issue, "2"),
            (Pages, "41-58"),
        ],
    ),
    (
        "Touré, A. (2019), Le hajj et l’État : une correspondance administrative, 1952–1958, Bamako, Imprimerie du Niger.",
        &[
            (Kind, "Book"),
            (Authors, "Touré, A."),
            (Date, "2019"),
            (
                Title,
                "Le hajj et l’État : une correspondance administrative, 1952–1958",
            ),
            (Place, "Bamako"),
            (Publisher, "Imprimerie du Niger"),
        ],
    ),
    (
        "Traoré, M. (2017), « Les associations de jeunes musulmans à Bobo-Dioulasso », Annales de Bobo, n° 21, p. 201-219.",
        &[
            (Kind, "Journal article"),
            (Authors, "Traoré, M."),
            (Date, "2017"),
            (
                Title,
                "Les associations de jeunes musulmans à Bobo-Dioulasso",
            ),
            (Container, "Annales de Bobo"),
            (Issue, "21"),
            (Pages, "201-219"),
        ],
    ),
];

fn answers(schema: &AnalysisSchema, rows: &[Written], continues: bool) -> Vec<FieldAnswer> {
    let row = |(printed, parts): &Written| {
        let columns = records::columns(schema).iter();
        let cell = columns.map(|column| {
            let text = match column.part {
                Some(Printed) => printed,
                part => parts
                    .iter()
                    .find(|(p, _)| Some(*p) == part)
                    .map_or("", |(_, text)| text),
            };
            let value = match column.kind {
                FieldKind::List { .. } => FieldValue::List(
                    text.split(';')
                        .map(|name| name.trim().to_string())
                        .filter(|name| !name.is_empty())
                        .collect(),
                ),
                _ => FieldValue::Text(text.to_string()),
            };
            FieldAnswer::new(&column.key, value)
        });
        cell.collect()
    };
    let key = records::group(schema).map_or("", |group| group.key.as_str());
    let mut answer = FieldAnswer::new(key, FieldValue::Entries(rows.iter().map(row).collect()));
    answer.context = Some(Box::new(PageContext {
        before: Before::Read,
        continues,
        left_out: 0,
        rows: Vec::new(),
        only_checked: false,
    }));
    vec![answer]
}

/// A publication: its pages read, and why the others were not.
fn document(
    schema: &AnalysisSchema,
    source: SourceFile,
    pages: &[(PieceRef, Option<Vec<FieldAnswer>>)],
    number: u32,
) -> DocumentReferences {
    let rows: Vec<PageRows> = pages
        .iter()
        .zip(0..)
        .map(|((piece, answers), index)| PageRows {
            index,
            piece,
            answers: answers.as_deref(),
            read_at: Some(kalamu_core::Timestamp(i64::from(index))),
            reviewed: false,
            cut_off: false,
        })
        .collect();
    let mut references = gathered(schema, &rows, Some(number));
    let counts = ReferenceCounts::of(schema, &rows, &references);
    // A column left empty is not written here: the sample data gives it back.
    for reference in &mut references {
        reference.cells.retain(|c| !c.value.joined().is_empty());
    }
    let unread = rows.iter().filter(|page| page.answers.is_none());
    DocumentReferences {
        source,
        key: None,
        references,
        unread: unread
            .map(|page| UnreadPage {
                index: page.index,
                piece: page.piece.clone(),
                reason: Some("The provider is overloaded".into()),
            })
            .collect(),
        counts,
    }
}

/// A file read on some of its pages, or some of its passages when it has no pages.
fn source(
    name: &str,
    kind: InputKind,
    count: Option<u32>,
    read: [u32; 2],
) -> Result<SourceFile, serde_json::Error> {
    let number = if kind == InputKind::Pdf { 1 } else { 2 };
    serde_json::from_value(serde_json::json!({
        "id": format!("00000000-0000-0000-0000-00000000700{number}"),
        "path": format!("C:\\Archives\\Publications\\{name}"),
        "file_name": name,
        "sha256": format!("7{number}").repeat(32),
        "size_bytes": 1_800_000,
        "kind": kind,
        "page_count": count,
        "duration_ms": null,
        "split_spreads": false,
        "even_out_volume": false,
        "chosen_pages": [{ "first": read[0], "last": read[1] }],
    }))
}

#[test]
fn export_a_sample_bibliography_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
    #[derive(Serialize)]
    struct Sample {
        documents: Vec<DocumentReferences>,
    }
    let schema = PromptLibrary::in_memory()
        .get("analysis.references")?
        .schema;
    let schema = schema.ok_or("the ready-made prompt has its columns")?;
    let read = |rows: &[Written], continues| Some(answers(&schema, rows, continues));
    let article = document(
        &schema,
        source("diallo-kone-2021.pdf", InputKind::Pdf, Some(25), [22, 25])?,
        &[
            (PieceRef::page(22), read(PAGE_22, false)),
            (PieceRef::page(23), read(PAGE_23, true)),
            (PieceRef::page(24), read(PAGE_24, false)),
            (PieceRef::page(25), None),
        ],
        1,
    );
    let chapter = document(
        &schema,
        source("chapitre-3.docx", InputKind::Text, None, [9, 9])?,
        &[(PieceRef::Passage { number: 9 }, read(PASSAGE_9, false))],
        2,
    );
    // What the screens are tried on is there: each kind of doubt, a reference over two pages, and
    // the same work in both under a key of its own.
    let to_check = |document: &DocumentReferences| -> Vec<String> {
        let doubted = document.references.iter().filter(|r| r.to_check);
        doubted.map(|r| r.key.clone()).collect()
    };
    assert_eq!(
        to_check(&article),
        [
            "ref2020mosque.1",
            "kabore2020ecole.1",
            "counting.1",
            "sow2015radio.1"
        ]
    );
    assert_eq!(article.references[2].rows.len(), 2);
    assert_eq!(article.references[2].key, "diallo2019archives.1");
    assert_eq!(chapter.references[0].key, "diallo2019archives.2");
    assert!(to_check(&chapter).is_empty());
    kalamu_core::test_support::write_interface_json(
        "src/lib/dev/bibliography.json",
        &Sample {
            documents: vec![article, chapter],
        },
    )
}
