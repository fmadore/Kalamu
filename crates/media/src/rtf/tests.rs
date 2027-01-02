#![allow(clippy::unwrap_used)]

use kalamu_core::{SourceId, WarningKind};

use super::*;

#[test]
fn an_rtf_document_reads_paragraphs_accents_unicode_tables_footnotes_and_counts_unread() {
    let raw = br#"{\rtf1\ansi\ansicpg1252\uc1
{\fonttbl{\f0 Times New Roman;}}
{\colortbl;\red0\green0\blue0;}
{\info{\title Ignored Metadata}}
{\header\pard En-t\'eate ignor\'e9\par}
\pard Le p\'e8lerinage de Kankan\par
\pard Les p\'e8lerins partaient jusqu\rquote \'e0 Khartoum{\footnote\pard\plain Triaud, p. 23.} \emdash  d\rquote autres en camion{\footnote\ftnalt\pard\plain Entretien avec Awa, 1987.}.\par
\pard\li720 On ne vend pas la terre, on la garde pour ceux qui viennent.\par
\pard\intbl Nom\cell Ville\cell\row
\pard\intbl Moussa\cell S\'e9gou\cell\row
\pard{\shppict{\pict\pngblip 89504e47}}{\nonshppict{\pict\wmetafile8 0001}}
{\*\annotation\pard\plain V\'e9rifier la date.}
\pard Arabic: \u1575?\u1604?\u1581?\u1580?\par
}"#;

    let read = read(raw).unwrap();
    let text = read.text();
    assert!(text.contains("Le pèlerinage de Kankan"));
    assert!(text.contains("Les pèlerins partaient jusqu’à Khartoum[^1] — d’autres en camion[^2]."));
    assert!(text.contains("On ne vend pas la terre, on la garde pour ceux qui viennent."));
    assert!(text.contains("Nom\tVille\nMoussa\tSégou"));
    assert!(text.contains("Arabic: الحج"));
    assert!(text.contains("[^1]: Triaud, p. 23."));
    assert!(text.contains("[^2]: Entretien avec Awa, 1987."));
    assert!(!text.contains("Times New Roman"));
    assert!(!text.contains("Ignored Metadata"));
    assert!(!text.contains("En-tête ignoré"));
    // shppict + nonshppict counted as 1 picture, plus 1 annotation comment.
    assert_eq!((read.unread.pictures, read.unread.comments), (1, 1));

    // Indented block paragraph is flagged for draft quotation checking.
    let draft = read.draft();
    let quote = draft
        .paragraphs
        .iter()
        .find(|p| p.text.starts_with("On ne vend pas"))
        .unwrap();
    assert!(quote.indented);
    assert_eq!(draft.notes.len(), 2);
    assert!(!draft.notes[0].endnote);
    assert!(draft.notes[1].endnote);
}

#[test]
fn arabic_codepage_1256_and_inspect_warning_work_for_rtf() {
    // "الحج" in Windows-1256: 0xC7 0xE1 0xCD 0xCC
    let cp1256 = br"{\rtf1\ansi\ansicpg1256\pard \'c7\'e1\'cd\'cc\par}";
    assert_eq!(read(cp1256).unwrap().text(), "الحج");

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("entretien.rtf");
    std::fs::write(&path, sample_rtf("Né à Ségou", "Triaud")).unwrap();
    let source = crate::inspect(&path, None).unwrap();
    assert_eq!(source.read_as, Some(kalamu_core::TextReading::Rtf));
    let warnings = crate::OpenSource::open(&source, None)
        .unwrap()
        .warnings(SourceId::new());
    assert_eq!(
        warnings.into_iter().map(|w| w.kind).collect::<Vec<_>>(),
        [WarningKind::OnlyWords {
            pictures: 1,
            comments: 1
        }]
    );
    let draft = crate::read_draft(&path).unwrap();
    assert_eq!(draft.paragraphs[0].text, "Né à Ségou");
    assert_eq!(draft.notes[0].paragraphs[0].text, "Triaud");
}

#[test]
fn non_rtf_or_truncated_files_are_refused() {
    assert!(read(b"plain text").is_err());
    assert!(read(b"{\\rtf1 unclosed").is_err());
}
