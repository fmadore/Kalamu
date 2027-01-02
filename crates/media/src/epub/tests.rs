#![allow(clippy::unwrap_used)]

use std::io::Write;

use kalamu_core::{PieceRef, SourceId, WarningKind};

use super::*;

#[test]
fn an_epub3_book_is_read_chapter_by_chapter_with_toc_titles_footnotes_and_pictures() {
    let epub = sample_epub(&[
        (
            "Introduction : les réseaux marchands",
            r##"<p>Les marchands partaient à pied jusqu’à Khartoum<a epub:type="noteref" href="#fn1">1</a>.</p>
               <aside id="fn1" epub:type="footnote"><p>Triaud, p. 23.</p></aside>
               <figure><img src="carte.png" alt="Carte"/></figure>"##,
        ),
        (
            "Chapitre II — Le pèlerinage",
            r#"<p>Un registre de 1957 donne les départs.</p>
               <table><tr><th>Ville</th><th>Année</th></tr><tr><td>Kankan</td><td>1957</td></tr></table>
               <svg><rect width="10" height="10"/></svg>"#,
        ),
    ]);

    let book = read(&epub).unwrap();
    assert_eq!(book.chapters.len(), 2);
    assert_eq!(book.chapters[0].number, 1);
    assert_eq!(
        book.chapters[0].title.as_deref(),
        Some("Introduction : les réseaux marchands")
    );
    assert_eq!(
        book.chapters[0].text,
        "Introduction : les réseaux marchands\n\
         Les marchands partaient à pied jusqu’à Khartoum[^1].\n\n\
         [^1]: Triaud, p. 23."
    );
    assert_eq!(book.chapters[1].number, 2);
    assert_eq!(
        book.chapters[1].title.as_deref(),
        Some("Chapitre II — Le pèlerinage")
    );
    assert!(book.chapters[1].text.contains("Ville\tAnnée\nKankan\t1957"));
    assert_eq!(book.unread.pictures, 2);
    assert_eq!(book.unread.comments, 0);

    let full = book.text();
    assert!(full.contains("--- Chapter 1: Introduction : les réseaux marchands ---"));
    assert!(full.contains("--- Chapter 2: Chapitre II — Le pèlerinage ---"));

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reseaux.epub");
    std::fs::write(&path, &epub).unwrap();
    let source = crate::inspect(&path, None).unwrap();
    assert_eq!(source.read_as, Some(kalamu_core::TextReading::Epub));
    let warnings = crate::OpenSource::open(&source, None)
        .unwrap()
        .warnings(SourceId::new());
    assert_eq!(
        warnings.into_iter().map(|w| w.kind).collect::<Vec<_>>(),
        [WarningKind::OnlyWords {
            pictures: 2,
            comments: 0
        }]
    );
    let pieces = crate::TextSource::open(&path).unwrap().sections().unwrap();
    assert_eq!(pieces.len(), 2);
    assert_eq!(
        pieces[0].0,
        PieceRef::chapter(1, Some("Introduction : les réseaux marchands".into()))
    );
}

#[test]
fn an_epub2_ncx_and_font_obfuscation_read_cleanly_while_drm_is_refused() {
    let build = |encryption_alg: Option<&str>| -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let deflated = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let _ = zip.start_file("META-INF/container.xml", deflated);
        let _ = zip.write_all(
            br#"<container version="1.0"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        );
        if let Some(alg) = encryption_alg {
            let _ = zip.start_file("META-INF/encryption.xml", deflated);
            let _ = zip.write_all(
                format!(r#"<encryption><EncryptedData><EncryptionMethod Algorithm="{alg}"/></EncryptedData></encryption>"#)
                    .as_bytes(),
            );
        }
        let _ = zip.start_file("book.opf", deflated);
        let _ = zip.write_all(
            br#"<package version="2.0">
                <manifest>
                  <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
                  <item id="c1" href="text/chap%201.html" media-type="application/xhtml+xml"/>
                </manifest>
                <spine toc="ncx"><itemref idref="c1"/></spine>
            </package>"#,
        );
        let _ = zip.start_file("toc.ncx", deflated);
        let _ = zip.write_all(
            r#"<ncx><navMap><navPoint id="p1"><navLabel><text>Première partie</text></navLabel><content src="text/chap%201.html#top"/></navPoint></navMap></ncx>"#
                .as_bytes(),
        );
        let _ = zip.start_file("text/chap 1.html", deflated);
        let _ = zip.write_all(b"<html><body><p>Texte du premier chapitre.</p></body></html>");
        zip.finish().unwrap().into_inner()
    };

    // Font obfuscation is allowed.
    let obfuscated = build(Some("http://www.idpf.org/2008/embedding"));
    let book = read(&obfuscated).unwrap();
    assert_eq!(book.chapters.len(), 1);
    assert_eq!(book.chapters[0].title.as_deref(), Some("Première partie"));
    assert_eq!(book.chapters[0].text, "Texte du premier chapitre.");

    // Real DRM encryption is refused cleanly.
    let drm = build(Some("http://www.w3.org/2001/04/xmlenc#aes128-cbc"));
    assert!(read(&drm).is_err());
}
