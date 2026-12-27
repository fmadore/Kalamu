//! The REFI-QDA exchange file (#285): `project.qde` against its golden file, each document's
//! text in `sources/` under the name the project gives it, and every passage counted in code
//! points, so that what each selection covers is the words quoted.

use std::io::{Cursor, Read};

use kalamu_core::qda::{QdaDocument, QdaPassage, QdaProject};

use super::*;

/// Two interviews: one in Yoruba with marks above and below its letters, where code points and
/// bytes part ways, and one in French; a theme shared by both, and a passage that does not fit.
fn project() -> QdaProject {
    let yoruba = "Bàbá Àdìó: Ilẹ̀ yìí jẹ́ ti ìdílé wa.\nỌmọ: A ò ní tà á & a ò ní fi sílẹ̀.";
    let french = "Mme Diallo : la terre revient aux fils.\nM. Cissé : <non>, aux filles aussi.";
    let at = |text: &str, words: &str| {
        let byte = text.find(words).unwrap_or_else(|| panic!("{words}"));
        let start = text[..byte].chars().count();
        (start, start + words.chars().count())
    };
    let passage = |text: &str, words: &str, code: &[&str], checked: bool| {
        let (start, end) = at(text, words);
        QdaPassage {
            code: code.iter().map(|c| c.to_string()).collect(),
            code_about: Some("Who the land goes to, and why.".into()),
            start,
            end,
            quote: words.into(),
            about: if checked {
                "Proposed by Gemini 3.8 Flash; checked by the researcher.".into()
            } else {
                "Proposed by Gemini 3.8 Flash; not checked.".into()
            },
        }
    };
    let theme = [
        "Kalamu: Interview analysis",
        "Themes",
        "Land and inheritance",
    ];
    QdaProject {
        name: "Entretiens & récits".into(),
        made_at: Timestamp(1_796_126_400_000),
        origin: "Kalamu 1.12.0".into(),
        documents: vec![
            QdaDocument {
                name: "Bàbá Àdìó, 2024".into(),
                text: yoruba.into(),
                about: "Transcribed by Gemini 3.5 Transcribe; analysed by Gemini 3.8 Flash with Interview analysis on 1 December 2026.".into(),
                passages: vec![
                    passage(yoruba, "Ilẹ̀ yìí jẹ́ ti ìdílé wa.", &theme, true),
                    passage(
                        yoruba,
                        "A ò ní tà á & a ò ní fi sílẹ̀.",
                        &["Kalamu: Interview analysis", "Passages worth quoting"],
                        false,
                    ),
                    // Past the end of the text, and where it holds other words: left out, not
                    // written wrong.
                    QdaPassage {
                        start: 10,
                        end: 10_000,
                        ..passage(yoruba, "Ọmọ", &theme, false)
                    },
                    QdaPassage {
                        start: 0,
                        end: 3,
                        ..passage(yoruba, "Ọmọ", &theme, false)
                    },
                ],
            },
            QdaDocument {
                name: "Diallo et Cissé".into(),
                text: french.into(),
                about: String::new(),
                passages: vec![passage(
                    french,
                    "la terre revient aux fils.",
                    &theme,
                    false,
                )],
            },
        ],
        variables: Vec::new(),
        cases: Vec::new(),
        notes: Vec::new(),
        sets: Vec::new(),
        left_out: Vec::new(),
    }
}

fn entries(bytes: &[u8]) -> Vec<(String, String)> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap_or_else(|e| panic!("{e}"));
    (0..zip.len())
        .map(|i| {
            let mut file = zip.by_index(i).unwrap_or_else(|e| panic!("{e}"));
            let name = file.name().unwrap_or_else(|e| panic!("{e}")).into_owned();
            let mut text = String::new();
            file.read_to_string(&mut text)
                .unwrap_or_else(|e| panic!("{e}"));
            (name, text)
        })
        .collect()
}

#[test]
fn a_project_matches_its_golden_file_and_counts_in_code_points() {
    let project = project();
    let bytes = crate::qdpx(&project).unwrap_or_else(|e| panic!("{e}"));
    let files = entries(&bytes);
    let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names[0], "project.qde");
    assert_eq!(names.len(), 3, "{names:?}");
    let qde = &files[0].1;
    check("interviews.qde", qde.as_bytes());
    // The whole file too, as a file to import by hand into NVivo, MAXQDA and ATLAS.ti: the
    // same entries holding the same text. Not the same bytes: the compressor may choose
    // others on another processor (Windows ARM64 did), all reading back the same.
    check_archive("interviews.qdpx", &bytes);

    // Each source names its text file, which holds the document's text whole.
    for (document, (name, text)) in project.documents.iter().zip(&files[1..]) {
        let file = name.trim_start_matches("sources/");
        assert!(file.ends_with(".txt"));
        assert!(qde.contains(&format!("plainTextPath=\"internal://{file}\"")));
        assert_eq!(text, &document.text);
    }
    // Three passages fit, one shared theme: one code for it, three selections.
    assert_eq!(qde.matches("<PlainTextSelection ").count(), 3);
    assert_eq!(qde.matches("name=\"Land and inheritance\"").count(), 1);
    assert!(!qde.contains("endPosition=\"10000\""));
    // What each selection covers is the words quoted.
    let yoruba: Vec<char> = project.documents[0].text.chars().collect();
    let first = &project.documents[0].passages[0];
    let covered: String = yoruba[first.start..first.end].iter().collect();
    assert_eq!(covered, "Ilẹ̀ yìí jẹ́ ti ìdílé wa.");
    assert!(qde.contains(&format!(
        "startPosition=\"{}\" endPosition=\"{}\"",
        first.start, first.end
    )));
    // The same project gives the same file.
    assert_eq!(
        entries(&crate::qdpx(&project).unwrap_or_else(|e| panic!("{e}"))),
        files
    );
}

/// A text saved on Windows: its `\r\n` line breaks are written `\n`, and each selection is where
/// its words have gone. A `\r` alone is no line break of Windows's, and stays.
#[test]
fn the_selections_move_with_a_text_s_line_breaks() {
    let text = "Mme Diallo :\r\n\r\nla terre\r\nrevient aux fils.\r\nM. Cissé :\r<non>.\r\n";
    let words = ["Mme Diallo", "la terre\r\nrevient aux fils.", "<non>."];
    let mut project = project();
    project.documents.truncate(1);
    project.documents[0].text = text.into();
    project.documents[0].passages = words
        .iter()
        .map(|quote| {
            let start = text[..text.find(quote).unwrap_or_else(|| panic!("{quote}"))]
                .chars()
                .count();
            QdaPassage {
                code: vec!["Themes".into(), "Land".into()],
                code_about: None,
                start,
                end: start + quote.chars().count(),
                quote: (*quote).into(),
                about: String::new(),
            }
        })
        .collect();
    let files = entries(&crate::qdpx(&project).unwrap_or_else(|e| panic!("{e}")));
    let (qde, written) = (&files[0].1, &files[1].1);
    assert_eq!(
        written,
        "Mme Diallo :\n\nla terre\nrevient aux fils.\nM. Cissé :\r<non>.\n"
    );
    let chars: Vec<char> = written.chars().collect();
    let at = |tag: &str, name: &str| -> usize {
        let from = tag.find(name).unwrap_or_else(|| panic!("{name}")) + name.len() + 2;
        let number: String = tag[from..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        number.parse().unwrap_or_else(|_| panic!("{name}"))
    };
    let covered: Vec<String> = qde
        .split("<PlainTextSelection ")
        .skip(1)
        .map(|tag| {
            chars[at(tag, "startPosition")..at(tag, "endPosition")]
                .iter()
                .collect()
        })
        .collect();
    assert_eq!(covered, words.map(|w| w.replace("\r\n", "\n")));
}

#[test]
fn a_project_with_nothing_coded_has_no_codebook() {
    let mut project = project();
    for document in &mut project.documents {
        document.passages.clear();
    }
    let files = entries(&crate::qdpx(&project).unwrap_or_else(|e| panic!("{e}")));
    assert!(!files[0].1.contains("<CodeBook>"));
    assert!(files[0].1.contains("<Sources>"));
}

#[test]
fn whole_project_export_writes_variables_cases_notes_and_sets_in_schema_order() {
    use kalamu_core::qda::{QdaCase, QdaNote, QdaSet, QdaVariable};
    let mut proj = project();
    proj.variables = vec![QdaVariable {
        key: "site".into(),
        name: "Site".into(),
        about: Some("Fieldwork locality".into()),
    }];
    proj.cases = vec![QdaCase {
        name: "Bàbá Àdìó".into(),
        about: None,
        source_indices: vec![0],
        values: vec![("site".into(), "Kankan".into())],
    }];
    proj.notes = vec![QdaNote {
        key: "memo-1".into(),
        name: "Tenure pattern".into(),
        body: "Lineage chiefs mediate plot sales.".into(),
        created_at: Timestamp(1_796_126_400_000),
    }];
    proj.sets = vec![QdaSet {
        key: "box-1".into(),
        name: "Oral histories".into(),
        about: None,
        source_indices: vec![0, 1],
    }];
    let bytes = crate::qdpx(&proj).unwrap_or_else(|e| panic!("{e}"));
    let qde = &entries(&bytes)[0].1;
    let pos = |tag: &str| {
        qde.find(tag)
            .unwrap_or_else(|| panic!("missing {tag} in {qde}"))
    };
    let codebook = pos("<CodeBook>");
    let variables = pos("<Variables>");
    let cases = pos("<Cases>");
    let sources = pos("<Sources>");
    let notes = pos("<Notes>");
    let sets = pos("<Sets>");
    assert!(
        codebook < variables
            && variables < cases
            && cases < sources
            && sources < notes
            && notes < sets
    );
    assert!(qde.contains("<TextValue>Kankan</TextValue>"));
    assert!(
        qde.contains("<PlainTextContent>Lineage chiefs mediate plot sales.</PlainTextContent>")
    );
}

#[test]
fn duplicate_passages_on_same_span_and_code_never_emit_duplicate_guids() {
    let mut proj = project();
    let dup = proj.documents[0].passages[0].clone();
    proj.documents[0].passages.push(dup);
    let bytes = crate::qdpx(&proj).unwrap_or_else(|e| panic!("{e}"));
    let qde = &entries(&bytes)[0].1;
    let guids: Vec<&str> = qde
        .split("guid=\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .collect();
    let unique: std::collections::HashSet<&str> = guids.iter().copied().collect();
    assert_eq!(guids.len(), unique.len(), "duplicate guid in {qde}");
}

/// [`check`] for a zip: its entries and what each holds, compared with the golden file's.
fn check_archive(name: &str, actual: &[u8]) {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("golden")
        .join(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        let _ = std::fs::write(&path, actual);
        return;
    }
    let expected = std::fs::read(&path).unwrap_or_default();
    assert_eq!(
        entries(actual),
        entries(&expected),
        "{name} differs from its golden file; rerun with UPDATE_GOLDEN=1 if intended"
    );
}
