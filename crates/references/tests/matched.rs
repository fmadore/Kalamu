//! References matched to a project's documents: by an attachment's file name first, then by
//! title, folded alike on both systems; several references for one document, and the documents
//! and references left alone, are said rather than guessed.

#![allow(clippy::unwrap_used)]

use kalamu_core::{Document, DocumentId, InputKind, ProjectId, SourceFile, SourceId, Timestamp};
use kalamu_references::{MatchedBy, Reference, matched, read};

const BIBTEX: &[u8] = include_bytes!("../fixtures/zotero.bib");
const CSL: &[u8] = include_bytes!("../fixtures/zotero.json");
const RIS: &[u8] = include_bytes!("../fixtures/zotero.ris");
const ENDNOTE_RIS: &[u8] = include_bytes!("../fixtures/endnote.ris");

fn document(title: &str, file_name: &str) -> Document {
    Document {
        id: DocumentId::new(),
        project_id: ProjectId::new(),
        title: title.into(),
        source: SourceFile {
            id: SourceId::new(),
            path: format!("C:\\Sources\\{file_name}"),
            file_name: file_name.into(),
            sha256: "x".into(),
            size_bytes: 1,
            modified_ms: None,
            kind: InputKind::Pdf,
            page_count: Some(1),
            duration_ms: None,
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            title: None,
            derived_from: None,
            pages: Vec::new(),
            prepared: Vec::new(),
            origin_sha256: None,
            origin_path: None,
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
            read_as: None,
        },
        created_at: Timestamp(0),
        tags: Vec::new(),
        source_description: Default::default(),
        reference: None,
    }
}

fn reference(title: &str, files: &[&str]) -> Reference {
    Reference {
        title: Some(title.into()),
        files: files.iter().map(|f| (*f).to_string()).collect(),
        ..Reference::default()
    }
}

#[test]
fn bibtex_matches_by_the_attachment_s_file_name() {
    let references = read(BIBTEX).unwrap().references;
    // The PDF named as Zotero renamed it, its accent decomposed as a Mac keeps it.
    let article = document(
        "Traore et Diallo - 2019",
        "Traore\u{301} et Diallo - 2019 - Islam and the State in colonial Mali.pdf",
    );
    let report = document("rapport", "RAPPORT-HYGIENE-2021.pdf");
    let unknown = document("Notes de terrain", "notes.pdf");
    let documents = [article.clone(), report.clone(), unknown.clone()];

    let found = matched(&references, &documents);
    let fits: Vec<_> = found
        .fits
        .iter()
        .map(|f| (f.document, f.reference, f.by))
        .collect();
    assert_eq!(
        fits,
        [
            (article.id, 0, MatchedBy::FileName),
            (report.id, 1, MatchedBy::FileName)
        ]
    );
    assert!(found.several.is_empty());
    assert_eq!(found.documents_alone, [unknown.id]);
    // The memoirs, which have no attachment, fit no document.
    assert_eq!(found.references_alone, [2]);
}

#[test]
fn ris_matches_by_the_attachment_s_file_name_then_by_title() {
    let references = read(RIS).unwrap().references;
    // Zotero's renamed PDF, its accent decomposed as a Mac keeps it.
    let article = document(
        "Traore et Diallo - 2019",
        "Traore\u{301} et Diallo - 2019 - Islam and the State in colonial Mali.pdf",
    );
    let report = document("rapport", "rapport-hygiene-2021.pdf");
    // The second of a reference's two attachments.
    let annex = document("Annexe de la thèse", "Annexe.pdf");
    // No attachment: by its title.
    let chapter = document("Un chapitre sans auteur", "scan-0007.pdf");
    let unknown = document("Notes de terrain", "notes.pdf");
    let documents = [
        article.clone(),
        report.clone(),
        annex.clone(),
        chapter.clone(),
        unknown.clone(),
    ];
    let found = matched(&references, &documents);
    let fits: Vec<_> = found
        .fits
        .iter()
        .map(|f| (f.document, f.reference, f.by))
        .collect();
    assert_eq!(
        fits,
        [
            (article.id, 0, MatchedBy::FileName),
            (report.id, 1, MatchedBy::FileName),
            (annex.id, 3, MatchedBy::FileName),
            (chapter.id, 2, MatchedBy::Title),
        ]
    );
    assert_eq!(found.documents_alone, [unknown.id]);
    assert!(found.references_alone.is_empty());

    // EndNote's `internal-pdf://` address names its file as Zotero's path does.
    let endnote = read(ENDNOTE_RIS).unwrap().references;
    let pdf = document("Confréries", "Ndiaye-1998-Confreries.pdf");
    let found = matched(&endnote, std::slice::from_ref(&pdf));
    assert_eq!(found.fits.len(), 1);
    assert_eq!(found.fits[0].reference, 0);
    assert_eq!(found.fits[0].by, MatchedBy::FileName);
}

#[test]
fn csl_json_matches_by_title_with_zotero_s_renamed_file() {
    let references = read(CSL).unwrap().references;
    let renamed = document(
        "Traoré et Diallo - 2019 - Islam and the State in colonial Mali",
        "Traoré et Diallo - 2019 - Islam and the State in colonial Mali.pdf",
    );
    // A document the researcher titled as the reference is.
    let titled = document("Lettre du commandant de cercle", "scan-0042.pdf");
    let found = matched(&references, &[renamed.clone(), titled.clone()]);
    let fits: Vec<_> = found
        .fits
        .iter()
        .map(|f| (f.document, f.reference, f.by))
        .collect();
    assert_eq!(
        fits,
        [
            (renamed.id, 0, MatchedBy::Title),
            (titled.id, 1, MatchedBy::Title)
        ]
    );
    assert_eq!(found.references_alone, [2]);
}

#[test]
fn a_file_name_wins_over_a_title() {
    let references = [
        reference("Report", &[]),
        reference("Another report", &["report.pdf"]),
    ];
    let doc = document("Report", "report.pdf");
    let found = matched(&references, std::slice::from_ref(&doc));
    assert_eq!(found.fits.len(), 1);
    assert_eq!(found.fits[0].reference, 1);
    assert_eq!(found.fits[0].by, MatchedBy::FileName);
    assert_eq!(found.references_alone, [0]);
}

#[test]
fn several_references_for_one_document_are_left_to_the_researcher() {
    let references = [
        reference("Introduction", &[]),
        reference("Introduction", &[]),
        reference("Chapter", &["shared.pdf"]),
        reference("Other chapter", &["shared.pdf"]),
    ];
    let intro = document("Introduction", "intro.pdf");
    let shared = document("shared", "shared.pdf");
    let found = matched(&references, &[intro.clone(), shared.clone()]);
    assert!(found.fits.is_empty());
    let several: Vec<_> = found
        .several
        .iter()
        .map(|s| (s.document, s.references.clone(), s.by))
        .collect();
    assert_eq!(
        several,
        [
            (intro.id, vec![0, 1], MatchedBy::Title),
            (shared.id, vec![2, 3], MatchedBy::FileName)
        ]
    );
    assert!(found.references_alone.is_empty());
}

#[test]
fn one_reference_may_fit_two_copies_and_a_likeness_is_no_match() {
    let references = [reference("Islam and the state", &["copy.pdf"])];
    let a = document("a", "copy.pdf");
    let b = document("b", "COPY.PDF");
    let near = document("Islam and the states", "near.pdf");
    let found = matched(&references, &[a.clone(), b.clone(), near.clone()]);
    let documents: Vec<_> = found.fits.iter().map(|f| f.document).collect();
    assert_eq!(documents, [a.id, b.id]);
    assert_eq!(found.documents_alone, [near.id]);
}

#[test]
fn a_title_zotero_cut_at_100_characters_still_matches() {
    let long = "A very long title about the schools of the river valley and the many teachers who \
                kept them open through the dry seasons of the century";
    let cut: String = long.chars().take(100).collect();
    let references = [reference(long, &[])];
    let doc = document("x", &format!("Sow - 2020 - {cut}.pdf"));
    let found = matched(&references, std::slice::from_ref(&doc));
    assert_eq!(found.fits.len(), 1);
}

#[test]
fn a_document_named_after_the_title_without_its_subtitle_matches() {
    let mut subtitled = reference(
        "Étrangers, logeurs et patrons : l'improvisation sociale chez les commerçants",
        &[],
    );
    subtitled.short_title = Some("Étrangers, logeurs et patrons".into());
    let colon = reference("Muslims in Mango: writing and prayer", &[]);
    let agier = document(
        "Étrangers, logeurs et patrons",
        "Étrangers, logeurs et patrons.pdf",
    );
    let mango = document("Muslims in Mango", "Muslims in Mango.pdf");
    let found = matched(&[subtitled, colon], &[agier.clone(), mango.clone()]);
    let fits: Vec<_> = found
        .fits
        .iter()
        .map(|f| (f.document, f.reference, f.by))
        .collect();
    assert_eq!(
        fits,
        [
            (agier.id, 0, MatchedBy::Title),
            (mango.id, 1, MatchedBy::Title)
        ]
    );
}
