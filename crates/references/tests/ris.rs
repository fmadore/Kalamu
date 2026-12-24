//! RIS files read as Zotero, EndNote and a library catalogue write them (`fixtures/`, written by
//! hand from the RIS specification and Zotero's export translator, no file from a real Zotero
//! being at hand): repeated tags, values on several lines, attachments in `L1` and `L2`, CRLF
//! and a byte-order mark, the separator's malformations, an entry without `ER` at the end of the
//! file, a type RIS does not name, and entries that cost themselves alone.

#![allow(clippy::unwrap_used)]

use kalamu_core::DescriptionField as F;
use kalamu_references::{BibliographyFormat, Name, SetAsideReason, citation, description, read};

const ZOTERO: &[u8] = include_bytes!("../fixtures/zotero.ris");
const ENDNOTE: &[u8] = include_bytes!("../fixtures/endnote.ris");

#[test]
fn zotero_s_ris_is_read_entry_by_entry() {
    let read = read(ZOTERO).unwrap();
    assert_eq!(read.format, BibliographyFormat::Ris);
    let titles: Vec<_> = read.references.iter().map(|r| r.title.as_deref()).collect();
    assert_eq!(
        titles,
        [
            Some("Islam and the State in colonial Mali"),
            Some("Rapport sur l’hygiène publique"),
            Some("Un chapitre sans auteur"),
            Some("Les écoles coraniques de la vallée du fleuve Sénégal"),
        ]
    );

    let article = &read.references[0];
    assert_eq!(article.place, 1);
    assert_eq!(article.kind, "JOUR");
    assert_eq!(article.key, None, "Zotero writes no key in RIS");
    // A tag repeated for each author.
    assert_eq!(
        article.authors,
        [
            Name::person("Traoré", "Aminata"),
            Name::person("Diallo", "Ousmane")
        ]
    );
    // The more precise of `DA` and `PY`.
    assert_eq!(article.date.as_deref(), Some("2019-03"));
    assert_eq!(
        article.container.as_deref(),
        Some("Journal of Sahelian History")
    );
    assert_eq!(article.short_title.as_deref(), Some("Islam and the State"));
    assert_eq!(article.volume.as_deref(), Some("12"));
    assert_eq!(article.issue.as_deref(), Some("3"));
    // `SP` and `EP` joined as BibTeX's `--` is.
    assert_eq!(article.pages.as_deref(), Some("45\u{2013}67"));
    assert_eq!(article.doi.as_deref(), Some("10.5555/jwah.2019.003"));
    assert_eq!(
        article.url.as_deref(),
        Some("https://example.org/articles/islam-state")
    );
    // The PDF's name from the path Zotero writes when *Export Files* is ticked; `L2`'s web
    // address is no file.
    assert_eq!(
        article.files,
        ["Traoré et Diallo - 2019 - Islam and the State in colonial Mali.pdf"]
    );

    // A corporate author without a comma, written whole.
    let report = &read.references[1];
    assert_eq!(report.kind, "BOOK");
    assert_eq!(report.authors, [Name::whole("Comité régional d’hygiène")]);
    assert_eq!(report.publisher_place.as_deref(), Some("Bamako"));
    assert_eq!(report.files, ["rapport-hygiene-2021.pdf"]);

    // `A2`, a chapter's editors.
    let chapter = &read.references[2];
    assert!(chapter.authors.is_empty());
    assert_eq!(chapter.editors, [Name::person("Camara", "Fatou")]);
    assert_eq!(chapter.container.as_deref(), Some("Mélanges offerts"));

    // Two attachments, each its own `L1`; places count every entry, read or not.
    let thesis = &read.references[3];
    assert_eq!(thesis.place, 5);
    assert_eq!(thesis.date.as_deref(), Some("2020-06-15"));
    assert_eq!(
        thesis.files,
        [
            "Sow - 2020 - Les écoles coraniques de la vallée du fleuve Sénégal.pdf",
            "Annexe.pdf"
        ]
    );

    let aside: Vec<_> = read
        .set_aside
        .iter()
        .map(|s| (s.place, s.line, s.reason.clone()))
        .collect();
    assert_eq!(aside, [(4, Some(49), SetAsideReason::Empty)]);
}

#[test]
fn a_catalogue_s_ris_is_read_through_its_malformations() {
    // A byte-order mark, CRLF, a header before the first entry, `TY - ` with one space and
    // `TY  -MAP` with none, `ER  -` with no space after it.
    assert!(ENDNOTE.starts_with(b"\xef\xbb\xbf"));
    assert!(ENDNOTE.windows(2).any(|w| w == b"\r\n"));
    let read = read(ENDNOTE).unwrap();
    assert_eq!(read.format, BibliographyFormat::Ris);
    assert_eq!(read.references.len(), 3);

    // `T1`, `A1`, `JF`, `Y1`; pages in `SP` alone; EndNote's `internal-pdf://` address.
    let article = &read.references[0];
    assert_eq!(article.kind, "JOUR");
    assert_eq!(
        article.title.as_deref(),
        Some("Confréries et pouvoir colonial")
    );
    assert_eq!(
        article.authors,
        [
            Name::person("Ndiaye", "Fatou"),
            Name::person("Ba", "Amadou Hampâté")
        ]
    );
    assert_eq!(
        article.container.as_deref(),
        Some("Cahiers d'études africaines")
    );
    assert_eq!(article.date.as_deref(), Some("1998-11-02"));
    assert_eq!(article.pages.as_deref(), Some("101-130"));
    assert_eq!(article.files, ["Ndiaye-1998-Confreries.pdf"]);
    assert_eq!(article.doi.as_deref(), Some("10.5555/cea.1998.4"));

    let map = &read.references[1];
    assert_eq!(map.kind, "MAP");
    assert_eq!(map.date.as_deref(), Some("1925"));
    assert_eq!(map.call_number.as_deref(), Some("GE C-1234"));
    // A `file://` address, decoded.
    assert_eq!(map.files, ["Ségou 1925.pdf"]);
    assert_eq!(map.authors, [Name::whole("Service géographique de l'AOF")]);

    // A type RIS does not name read as its general one; a title on two lines joined; the last
    // entry read though no `ER` closes it.
    let report = &read.references[2];
    assert_eq!(report.kind, "GEN");
    assert_eq!(
        report.title.as_deref(),
        Some("A report of a kind RIS does not name, its title on two lines")
    );
    assert_eq!(report.date.as_deref(), Some("2005"));
    assert_eq!(report.place, 4);
    // A Windows path, on any system.
    assert_eq!(report.files, ["rapport-2005.pdf"]);

    // Tags whose `TY` line was lost: set aside alone, with their line.
    let aside: Vec<_> = read
        .set_aside
        .iter()
        .map(|s| (s.place, s.line, s.reason.clone()))
        .collect();
    assert_eq!(aside, [(3, Some(26), SetAsideReason::Unreadable)]);
}

#[test]
fn line_endings_and_a_byte_order_mark_read_alike() {
    let lf = read(ZOTERO).unwrap();
    let text = String::from_utf8(ZOTERO.to_vec()).unwrap();
    let crlf = [
        b"\xef\xbb\xbf".as_slice(),
        text.replace('\n', "\r\n").as_bytes(),
    ]
    .concat();
    assert_eq!(read(&crlf).unwrap(), lf);
}

#[test]
fn a_ris_reference_offers_its_parts_of_the_description() {
    let read = read(ZOTERO).unwrap();
    let parts = description(&read.references[0]);
    assert_eq!(
        parts.get(&F::Creator).map(String::as_str),
        Some("Traoré, Aminata; Diallo, Ousmane")
    );
    assert_eq!(parts.get(&F::Date).map(String::as_str), Some("2019-03"));
    assert_eq!(
        parts.get(&F::Url).map(String::as_str),
        Some("https://doi.org/10.5555/jwah.2019.003")
    );
    // The same citation as from Zotero's BibTeX of the same article.
    assert_eq!(
        citation(&read.references[0]),
        "Traoré, Aminata; Diallo, Ousmane. 2019. Islam and the State in colonial Mali. \
         Journal of Sahelian History 12 (3): 45\u{2013}67. https://doi.org/10.5555/jwah.2019.003"
    );
}

#[test]
fn ris_is_told_from_its_bytes_not_its_name() {
    // A BibTeX file whose abstract quotes a RIS line is still BibTeX, and the other way round.
    let bibtex = b"@article{a,\n  title = {T},\n  abstract = {TY  - JOUR}\n}\n";
    assert_eq!(read(bibtex).unwrap().format, BibliographyFormat::Bibtex);
    let ris = b"TY  - JOUR\nTI  - T\nAB  - It quotes\n@article{a,\nER  - \n";
    assert_eq!(read(ris).unwrap().format, BibliographyFormat::Ris);
}

/// RIS spells an unpublished work `UNPB`, and some tools `UNPD`: both are a manuscript (#581).
#[test]
fn an_unpublished_work_is_a_manuscript_however_its_code_is_spelt() {
    for code in ["UNPB", "UNPD"] {
        let file = format!("TY  - {code}\nTI  - Notes sur le canton de Kita\nER  - \n");
        let read = read(file.as_bytes()).unwrap();
        assert_eq!(read.references.len(), 1, "{code}");
        assert_eq!(
            read.references[0].csl_item()["type"],
            "manuscript",
            "{code}"
        );
    }
}
