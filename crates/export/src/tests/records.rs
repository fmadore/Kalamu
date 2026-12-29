//! Records (#171): one row per entry with its file, page and place on the page, from the
//! corrected rows; a page not read marked in its place; cells a spreadsheet would compute
//! written as text in the CSV and exactly in the JSON.

#![allow(clippy::unwrap_used)]

use kalamu_core::{PieceRef, records};

use super::*;

fn column(label: &str, kind: FieldKind) -> Field {
    Field {
        key: String::new(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    }
}

fn schema(columns: Vec<Field>) -> AnalysisSchema {
    let mut schema = AnalysisSchema {
        fields: vec![column("Entries", FieldKind::Entries { fields: columns })],
    };
    schema.assign_keys();
    schema
}

fn row(schema: &AnalysisSchema, cells: &[FieldValue]) -> Vec<FieldAnswer> {
    records::columns(schema)
        .iter()
        .zip(cells)
        .map(|(c, v)| FieldAnswer {
            key: c.key.clone(),
            value: v.clone(),
            reason: None,
            inferred: None,
            context: None,
        })
        .collect()
}

fn t(s: &str) -> FieldValue {
    FieldValue::Text(s.into())
}

fn page(
    schema: &AnalysisSchema,
    number: u32,
    rows: Vec<Vec<FieldAnswer>>,
    corrected: bool,
) -> ExportPart {
    let fields = vec![FieldAnswer {
        key: "entries".into(),
        value: FieldValue::Entries(rows),
        reason: None,
        inferred: None,
        context: None,
    }];
    ExportPart {
        decisions: Vec::new(),
        piece: PieceRef::page(number),
        text: schema.render(&fields),
        segments: vec![],
        corrected,
        reviewed: corrected,
        rows_corrected: Vec::new(),
        fields,
        regions: vec![],
        failed: None,
        drawn_dpi: None,
        read_at: None,
        corrected_at: None,
        researcher: Default::default(),
    }
}

fn records_document(name: &str, schema: AnalysisSchema, parts: Vec<ExportPart>) -> ExportDocument {
    let mut doc = document(Task::Analysis, source(name, InputKind::Pdf), parts);
    doc.setup.prompt.schema = Some(schema.clone());
    doc.provenance.prompt.schema = Some(schema);
    doc.provenance.corrected = vec![3];
    doc.provenance.reviewed = vec![3];
    doc.provenance.failed = vec![2];
    doc
}

/// A two-column directory page read down the left column, then the right; a page cut off at
/// the model's limit; a page the researcher corrected, a row added and one removed, with cells
/// a spreadsheet would compute.
fn directory() -> ExportDocument {
    let schema = schema(vec![
        column("Name", FieldKind::Text),
        column("Occupation", FieldKind::Text),
        column("Address", FieldKind::Text),
    ]);
    let r = |cells: [&str; 3]| row(&schema, &cells.map(t));
    let first = page(
        &schema,
        1,
        vec![
            // Left column.
            r(["Abadie (J.)", "boulanger", "12, r. Carnot"]),
            r(["Achard (Vve)", "modiste", "3, pl. du Marché"]),
            // Right column.
            r(["Bonnet (L.)", "cordonnier", "\""]),
            r(["Bouvier frères", "négociants", "do."]),
        ],
        false,
    );
    let mut cut = page(&schema, 2, vec![], false);
    cut.fields = vec![];
    cut.text = String::new();
    cut.failed = Some("The answer was cut off at the model's output limit".into());
    let mut corrected = page(
        &schema,
        3,
        vec![
            r(["=Durand", "-", "+33 4 75 00 00"]),
            r(["@Dupont", "tailleur", "8, r. Neuve"]),
        ],
        true,
    );
    // The first row is the one the researcher added; the second is the model's.
    corrected.rows_corrected = vec![true, false];
    records_document(
        "annuaire-1902.pdf",
        schema.clone(),
        vec![first, cut, corrected],
    )
}

/// A register page with ditto marks, a choice and a list of the people each entry names.
fn register() -> ExportDocument {
    let schema = schema(vec![
        column("Date", FieldKind::Text),
        column(
            "Kind of entry",
            FieldKind::Choice {
                values: vec!["Baptism".into(), "Burial".into()],
            },
        ),
        column("Name", FieldKind::Text),
        column("People named", FieldKind::List { max: None }),
    ]);
    let names = |n: &[&str]| FieldValue::List(n.iter().map(|s| (*s).to_string()).collect());
    let rows = vec![
        row(
            &schema,
            &[
                t("3 mai 1857"),
                t("Baptism"),
                t("Marie Coulibaly"),
                names(&["Jean Coulibaly", "Awa Keïta"]),
            ],
        ),
        row(
            &schema,
            &[t("〃"), t("Burial"), t("Pierre Sow"), names(&["le curé"])],
        ),
        row(&schema, &[t("do."), t("Baptism"), t("Anne"), names(&[])]),
    ];
    let mut doc = records_document(
        "registre.pdf",
        schema.clone(),
        vec![page(&schema, 1, rows, false)],
    );
    doc.provenance.failed = vec![];
    doc.provenance.corrected = vec![];
    doc.provenance.reviewed = vec![];
    doc
}

#[test]
fn records_are_written_one_row_per_entry_as_golden_files() {
    check(
        "records-directory.csv",
        &run(ExportFormat::Csv, &directory()),
    );
    check(
        "records-directory.json",
        &run(ExportFormat::Json, &directory()),
    );
    check("records-register.csv", &run(ExportFormat::Csv, &register()));
    check(
        "records-register.json",
        &run(ExportFormat::Json, &register()),
    );
    super::check_workbook(
        "records-directory.xlsx.json",
        &run(ExportFormat::Xlsx, &directory()),
    );
    super::check_workbook(
        "records-register.xlsx.json",
        &run(ExportFormat::Xlsx, &register()),
    );
}

/// Two pages of a register read with the page before (#54): an entry cut by the page break,
/// and dates written "the 3rd" and "the 14th of the said month" completed beside what is
/// written, one from this page's entry above it, one from the page before.
fn register_read_with_the_page_before() -> ExportDocument {
    use kalamu_core::records::context::{Before, Inferred, InferredFrom, PageContext};

    let schema = schema(vec![
        column("Date", FieldKind::Text),
        column(
            "Kind of entry",
            FieldKind::Choice {
                values: vec!["Baptism".into(), "Burial".into()],
            },
        ),
        column("Name", FieldKind::Text),
    ]);
    let completed = |mut row: Vec<FieldAnswer>, value: &str, from, words: &str| {
        row[0].inferred = Some(Inferred {
            value: value.into(),
            from,
            words: words.into(),
        });
        row
    };
    let read_with = |mut part: ExportPart, before, continues| {
        part.fields[0].context = Some(Box::new(PageContext {
            before,
            continues,
            left_out: 0,
            rows: Vec::new(),
            only_checked: false,
        }));
        part
    };
    let first = page(
        &schema,
        1,
        vec![
            row(&schema, &[t("2 March 1897"), t("Baptism"), t("Paul Roux")]),
            completed(
                row(
                    &schema,
                    &[t("the 3rd"), t("Baptism"), t("Jeanne, daughter of")],
                ),
                "3 March 1897",
                InferredFrom::ThisPage,
                "March 1897",
            ),
        ],
        false,
    );
    let second = page(
        &schema,
        2,
        vec![
            row(
                &schema,
                &[t(""), t("Baptism"), t("Pierre Martin and of Anne")],
            ),
            completed(
                row(
                    &schema,
                    &[
                        t("the 14th of the said month"),
                        t("Burial"),
                        t("=Marie Dubois"),
                    ],
                ),
                "14 March 1897",
                InferredFrom::PageBefore,
                "3 March 1897",
            ),
        ],
        false,
    );
    let mut doc = records_document(
        "registre-1897.pdf",
        schema.clone(),
        vec![
            read_with(first, Before::First, false),
            read_with(second, Before::Read, true),
        ],
    );
    doc.setup.options.page_before = true;
    doc.provenance.options.page_before = true;
    doc.provenance.failed = vec![];
    doc.provenance.corrected = vec![];
    doc.provenance.reviewed = vec![];
    doc
}

#[test]
fn records_read_with_the_page_before_add_what_was_inferred_as_golden_files() {
    let doc = register_read_with_the_page_before();
    check("records-page-before.csv", &run(ExportFormat::Csv, &doc));
    check("records-page-before.json", &run(ExportFormat::Json, &doc));
    super::check_workbook(
        "records-page-before.xlsx.json",
        &run(ExportFormat::Xlsx, &doc),
    );
    let csv = String::from_utf8(run(ExportFormat::Csv, &doc)).unwrap_or_default();
    let lines: Vec<&str> = csv.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(
        lines[0],
        "file,page,position,Date,Kind of entry,Name,Date (inferred),Name (inferred),\
         inferred_from,continues,corrected,reviewed,not_read"
    );
    // What is written stays in its column; what is inferred sits beside it, with its words.
    assert!(
        lines[4].contains("the 14th of the said month,Burial,'=Marie Dubois,14 March 1897,"),
        "{csv}"
    );
    assert!(
        lines[4].contains("\"Date: page 1, “3 March 1897”\""),
        "{csv}"
    );
    assert!(lines[2].contains("Date: page 1, “March 1897”"), "{csv}");
    assert!(
        lines[3].ends_with(",,1,false,false,"),
        "continues page 1: {csv}"
    );

    // The same register read alone is written as it always was.
    let mut alone = doc.clone();
    alone.setup.options.page_before = false;
    let plain = String::from_utf8(run(ExportFormat::Csv, &alone)).unwrap_or_default();
    assert!(
        plain.trim_start_matches('\u{feff}').starts_with(
            "file,page,position,Date,Kind of entry,Name,corrected,reviewed,not_read\n"
        ),
        "{plain}"
    );
}

/// A page with one corrected row exports one `corrected` row, in the CSV, the workbook and the
/// JSON; `reviewed` stays the page's.
#[test]
fn a_page_with_one_corrected_row_exports_one_corrected_row() {
    let schema = schema(vec![
        column("Name", FieldKind::Text),
        column("Town", FieldKind::Text),
    ]);
    let r = |cells: [&str; 2]| row(&schema, &cells.map(t));
    let mut corrected = page(
        &schema,
        1,
        vec![
            r(["Diallo", "Ségou"]),
            r(["Traoré", "Kayes"]),
            r(["Sow", "Mopti"]),
        ],
        true,
    );
    corrected.rows_corrected = vec![false, true, false];
    let doc = records_document("liste.pdf", schema.clone(), vec![corrected]);

    let csv = String::from_utf8(run(ExportFormat::Csv, &doc)).unwrap_or_default();
    let lines: Vec<&str> = csv.lines().skip(1).collect();
    assert_eq!(
        lines,
        [
            "liste.pdf,1,1,Diallo,Ségou,false,true,",
            "liste.pdf,1,2,Traoré,Kayes,true,true,",
            "liste.pdf,1,3,Sow,Mopti,false,true,",
        ]
    );

    let cells = crate::table::tests::workbook_cells(&run(ExportFormat::Xlsx, &doc));
    let marks: Vec<&str> = cells[1..].iter().map(|r| r[5].as_str()).collect();
    assert_eq!(marks, ["false", "true", "false"]);

    let json: serde_json::Value =
        serde_json::from_slice(&run(ExportFormat::Json, &doc)).unwrap_or_default();
    let rows = json["rows"].as_array().cloned().unwrap_or_default();
    let marks: Vec<bool> = rows
        .iter()
        .filter_map(|r| r["corrected"].as_bool())
        .collect();
    assert_eq!(marks, [false, true, false]);
    assert!(rows.iter().all(|r| r["reviewed"] == true));
}

#[test]
fn a_records_cell_a_spreadsheet_would_compute_is_text_in_the_csv_exact_in_the_json() {
    let csv = String::from_utf8(run(ExportFormat::Csv, &directory())).unwrap_or_default();
    for guarded in ["'=Durand", "'-", "'+33 4 75 00 00", "'@Dupont"] {
        assert!(csv.contains(guarded), "{guarded}: {csv}");
    }
    let json = String::from_utf8(run(ExportFormat::Json, &directory())).unwrap_or_default();
    assert!(json.contains("\"=Durand\""), "{json}");
    // The page cut off is marked, never a page with no entries.
    assert!(csv.contains("annuaire-1902.pdf,2,,,,,false,false,[Not read: The answer was cut off"));
}

/// A list in a right-to-left script: its cells as written, in the order read.
#[test]
fn a_right_to_left_list_is_written_as_read() {
    let schema = schema(vec![
        column("Name", FieldKind::Text),
        column("Town", FieldKind::Text),
    ]);
    let rows = vec![
        row(&schema, &[t("عبد الله بن محمد"), t("تمبكتو")]),
        row(&schema, &[t("أحمد بابا"), t("جني")]),
    ];
    let doc = records_document(
        "liste.pdf",
        schema.clone(),
        vec![page(&schema, 1, rows, false)],
    );
    let csv = String::from_utf8(run(ExportFormat::Csv, &doc)).unwrap_or_default();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(
        lines[1],
        "liste.pdf,1,1,عبد الله بن محمد,تمبكتو,false,false,"
    );
    assert_eq!(lines[2], "liste.pdf,1,2,أحمد بابا,جني,false,false,");
}

/// A directory photographed page by page, its pages labelled by the researcher (#52): the
/// label in a column of its own beside the number, which stays what a program joins on.
#[test]
fn records_of_labelled_pages_add_the_label_beside_the_page() {
    let mut doc = directory();
    let page = |name: &str, label: Option<&str>| kalamu_core::PageFile {
        id: name.into(),
        path: format!(r"C:\archive\{name}"),
        file_name: name.into(),
        sha256: name.repeat(4),
        size_bytes: 1,
        modified_ms: None,
        frames: 1,
        label: label.map(str::to_string),
        origin: None,
    };
    doc.source = SourceFile::image_document(
        "Annuaire 1902",
        vec![
            page("p1.jpg", Some("p. 41")),
            page("p2.jpg", Some("p. 42")),
            page("p3.jpg", None),
        ],
    );
    check(
        "records-directory-labelled.csv",
        &run(ExportFormat::Csv, &doc),
    );
    let json = String::from_utf8(run(ExportFormat::Json, &doc)).unwrap_or_default();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let rows = value["rows"].as_array().cloned().unwrap_or_default();
    assert_eq!(rows[0]["page"], "1");
    assert_eq!(rows[0]["page_label"], "p. 41");
    assert!(rows.last().is_some_and(|r| r.get("page_label").is_none()));
}

/// The joined table's rows of a document read with the page before.
fn joined(doc: &ExportDocument) -> Vec<Vec<String>> {
    let columns = records::columns(doc.setup.prompt.schema.as_ref().unwrap());
    crate::records::joined::table(doc, columns).rows
}

/// An entry a page break cut is one row of the table beside, both pages named; the table kept
/// page by page has its two rows as before.
#[test]
fn an_entry_cut_by_the_page_break_is_one_row_of_the_joined_table() {
    let doc = register_read_with_the_page_before();
    let files = crate::exporter(ExportFormat::Csv)
        .unwrap()
        .export_files(&doc)
        .unwrap();
    let names: Vec<&str> = files.iter().map(|f| f.suffix.as_str()).collect();
    assert_eq!(names, ["csv", "joined.csv"]);
    check("records-joined.csv", &files[1].bytes);
    let rows = joined(&doc);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[1][..6],
        [
            "registre-1897.pdf",
            "1; 2",
            "2; 1",
            "the 3rd",
            "Baptism",
            "Jeanne, daughter of Pierre Martin and of Anne"
        ]
    );
    // Read alone, there is one table.
    let mut alone = doc;
    alone.setup.options.page_before = false;
    let files = crate::exporter(ExportFormat::Csv)
        .unwrap()
        .export_files(&alone)
        .unwrap();
    assert_eq!(files.len(), 1);
}

/// An entry that fills a whole page runs over three; one whose page before could not be read, or
/// has no row left, stands on its own, and a page not read keeps its place.
#[test]
fn an_entry_is_joined_only_to_a_page_that_was_read() {
    let doc = register_read_with_the_page_before();
    let schema = doc.setup.prompt.schema.clone().unwrap();
    let only = |doc: &mut ExportDocument, at: usize, keep: usize| {
        if let FieldValue::Entries(rows) = &mut doc.parts[at].fields[0].value {
            rows.truncate(keep);
        }
    };
    let mut three = doc.clone();
    only(&mut three, 1, 1);
    let mut last = three.parts[1].clone();
    last.piece = PieceRef::page(3);
    last.fields[0].value =
        FieldValue::Entries(vec![row(&schema, &[t(""), t("Burial"), t("his wife.")])]);
    three.parts.push(last);
    let rows = joined(&three);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1][1], "1; 2; 3");
    assert_eq!(rows[1][4], "Baptism; Burial", "two choices are both given");
    assert!(rows[1][5].ends_with("and of Anne his wife."));

    let mut unread = doc.clone();
    unread.parts[0].failed = Some("cut off".into());
    let rows = joined(&unread);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].last().unwrap(), "[Not read: cut off]");
    assert_eq!(rows[1][1], "2");

    let mut emptied = doc;
    only(&mut emptied, 0, 0);
    assert_eq!(joined(&emptied)[0][1], "2");
}
