//! Bibliography files read as Zotero writes them (`fixtures/`, written by hand after Zotero's
//! export translators): accents in UTF-8 and in LaTeX, a corporate author, several
//! attachments, Windows and macOS paths, a reference with no attachment, and a malformed entry
//! that costs that entry alone.

#![allow(clippy::unwrap_used)]

use kalamu_core::DescriptionField as F;
use kalamu_references::{
    BibliographyFormat, Name, ReferenceError, SetAsideReason, citation, description, read,
};

const BIBTEX: &[u8] = include_bytes!("../fixtures/zotero.bib");
const BIBLATEX: &[u8] = include_bytes!("../fixtures/zotero-biblatex.bib");
const CSL: &[u8] = include_bytes!("../fixtures/zotero.json");

#[test]
fn a_list_of_authors_over_several_lines_is_read_name_by_name() {
    let file = b"@article{a, title = {T}, author = {Traor{\\'e}, Aminata and\n\t\tDiallo, Ousmane\r\n   and Awa\n  Ndiaye}}";
    assert_eq!(
        read(file).unwrap().references[0].authors,
        [
            Name::person("Traoré", "Aminata"),
            Name::person("Diallo", "Ousmane"),
            Name::person("Ndiaye", "Awa"),
        ]
    );
}

/// Four faults that said nothing (#581): an abbreviation left as it was or read as a month, the
/// authors a list leaves out taken for one of them, and the second of two entries on a line lost.
#[test]
fn abbreviations_others_and_entries_sharing_a_line_are_read() {
    let file = r#"
@string{mayfield = {Mayfield Publishing}}
@STRING( jsh = "Journal of " # {Sahelian History} )
@article{a, title = {T}, author = {Traoré, Aminata and others}, journal = JSH # ", new series",
  publisher = mayfield, month = mar, year = 2019} @book{b, title = {U, by "one" author},
  publisher = marabout, year = 1958}@misc(c, title = "V (reprint)", month = "April", year = 1960)
@book{d, title = {W}, editor = {Others, Ann and others}}
"#;
    let read = read(file.as_bytes()).unwrap();
    assert_eq!(read.set_aside, []);
    let keys: Vec<_> = read.references.iter().map(|r| r.key.as_deref()).collect();
    assert_eq!(keys, [Some("a"), Some("b"), Some("c"), Some("d")]);

    let [a, b, c, d] = read.references.as_slice() else {
        panic!("four references");
    };
    assert_eq!(
        a.container.as_deref(),
        Some("Journal of Sahelian History, new series")
    );
    assert_eq!(a.publisher.as_deref(), Some("Mayfield Publishing"));
    assert_eq!(a.date.as_deref(), Some("2019-03"));
    assert_eq!(
        description(a).get(&F::Creator).map(String::as_str),
        Some("Traoré, Aminata; et al.")
    );
    assert_eq!(
        citation(a),
        "Traoré, Aminata; et al. 2019. T. Journal of Sahelian History, new series. \
         Mayfield Publishing."
    );
    // As pandoc writes an item from BibTeX, whose readers turn that name into "et al.".
    assert_eq!(
        a.csl_item()["author"],
        serde_json::json!([{"family": "Traoré", "given": "Aminata"}, {"literal": "others"}])
    );

    // An abbreviation the file does not define is kept as written, not read as a month.
    assert_eq!(b.publisher.as_deref(), Some("marabout"));
    assert_eq!(c.title.as_deref(), Some("V (reprint)"));
    assert_eq!(c.date.as_deref(), Some("1960-04"));
    assert_eq!(
        description(d).get(&F::Creator).map(String::as_str),
        Some("Others, Ann; et al.")
    );
}

/// The line named for an entry that cannot be read is its own, whether or not it starts it.
#[test]
fn an_entry_set_aside_after_another_on_its_line_is_named_by_its_line() {
    let file = b"@book{a, title = {T},\n year = 1958} @book{b, title = {U} year}\n\
        @book{c, title = {V}} @book{d, title = {W}";
    let read = read(file).unwrap();
    let keys: Vec<_> = read.references.iter().map(|r| r.key.as_deref()).collect();
    assert_eq!(keys, [Some("a"), Some("c")]);
    let aside: Vec<_> = read
        .set_aside
        .iter()
        .map(|s| (s.place, s.line, s.key.as_deref(), s.reason.clone()))
        .collect();
    assert_eq!(
        aside,
        [
            (2, Some(2), Some("b"), SetAsideReason::Unreadable),
            (4, Some(3), Some("d"), SetAsideReason::Unclosed),
        ]
    );
}

/// A line of an abstract may start with `@`, as the name of an account does: the entry goes on
/// (#649), whatever its line endings.
#[test]
fn an_abstract_with_a_line_that_starts_with_an_at_sign_is_read_whole() {
    let file = "@article{sow_2021,\n\ttitle = {Annonces},\n\tabstract = {Une annonce relayée par\n\
        @rfi (Radio France Internationale) puis par\n  @lemonde, et par\n@ Dakar},\n\
        \tyear = {2021}\n}\n\n@book\n{ba_1980,\n\ttitle = {Les gens du fleuve}\n}\n";
    for file in [file.to_owned(), file.replace('\n', "\r\n")] {
        let read = read(file.as_bytes()).unwrap();
        assert_eq!(read.set_aside, []);
        let read: Vec<_> = read
            .references
            .iter()
            .map(|r| (r.key.as_deref(), r.title.as_deref(), r.date.as_deref()))
            .collect();
        assert_eq!(
            read,
            [
                (Some("sow_2021"), Some("Annonces"), Some("2021")),
                (Some("ba_1980"), Some("Les gens du fleuve"), None),
            ]
        );
    }
}

/// An entry that never closes still costs itself alone when a line of its abstract starts with
/// `@`; one in parentheses is told from prose by its first field.
#[test]
fn an_at_sign_in_an_entry_never_closed_costs_that_entry_alone() {
    let file = b"@article{open, title = {T}, abstract = {Said by\n@rfi (Paris)\n\
        @string(cod = {Codesria})\n@book (closed, title = {U}, publisher = cod)\n\
        @comment(left out)\n@misc{last, title = {V}}";
    let read = read(file).unwrap();
    let keys: Vec<_> = read
        .references
        .iter()
        .map(|r| (r.key.as_deref(), r.publisher.as_deref()))
        .collect();
    assert_eq!(
        keys,
        [(Some("closed"), Some("Codesria")), (Some("last"), None)]
    );
    let aside: Vec<_> = read
        .set_aside
        .iter()
        .map(|s| (s.place, s.line, s.key.as_deref(), s.reason.clone()))
        .collect();
    assert_eq!(
        aside,
        [(1, Some(1), Some("open"), SetAsideReason::Unclosed)]
    );
}

#[test]
fn bibtex_with_opening_brace_on_the_next_line_is_recognised() {
    let file = b"@article\n{key,\n  title = {T}\n}\n";
    let read = read(file).unwrap();
    assert_eq!(read.format, BibliographyFormat::Bibtex);
    assert_eq!(read.references.len(), 1);
    assert_eq!(read.references[0].key.as_deref(), Some("key"));
    assert_eq!(read.references[0].title.as_deref(), Some("T"));
}

#[test]
fn a_file_saved_by_an_older_program_keeps_its_accents() {
    // As EndNote and older Windows programs save it, in Windows-1252 and not in UTF-8.
    let file =
        b"TY  - JOUR\r\nAU  - Traor\xe9, Aminata\r\nTI  - L\x92\x9cuvre du ma\xeetre\r\nER  - \r\n";
    let read = read(file).unwrap();
    assert_eq!(
        read.references[0].authors,
        [Name::person("Traoré", "Aminata")]
    );
    assert_eq!(
        read.references[0].title.as_deref(),
        Some("L’œuvre du maître")
    );
}

#[test]
fn zotero_s_bibtex_is_read_entry_by_entry() {
    let read = read(BIBTEX).unwrap();
    assert_eq!(read.format, BibliographyFormat::Bibtex);
    let keys: Vec<_> = read.references.iter().map(|r| r.key.as_deref()).collect();
    assert_eq!(
        keys,
        [
            Some("traore_islam_2019"),
            Some("comite_rapport_2021"),
            Some("ndiaye_memoires_1998")
        ]
    );

    let article = &read.references[0];
    assert_eq!(article.place, 1);
    assert_eq!(article.kind, "article");
    // Braces that protect capitals are taken out.
    assert_eq!(
        article.title.as_deref(),
        Some("Islam and the State in colonial Mali")
    );
    assert_eq!(
        article.authors,
        [
            Name::person("Traoré", "Aminata"),
            Name::person("Diallo", "Ousmane")
        ]
    );
    // A bare month macro read as its number.
    assert_eq!(article.date.as_deref(), Some("2019-03"));
    assert_eq!(article.pages.as_deref(), Some("45\u{2013}67"));
    assert_eq!(article.doi.as_deref(), Some("10.5555/jwah.2019.003"));
    assert_eq!(
        article.container.as_deref(),
        Some("Journal of Sahelian History")
    );
    // Two attachments, from a Windows path with Zotero's escapes; only their names are kept.
    assert_eq!(
        article.files,
        [
            "Traoré et Diallo - 2019 - Islam and the State in colonial Mali.pdf",
            "islam-state.html"
        ]
    );

    // A corporate author, written whole in braces; a macOS path.
    let report = &read.references[1];
    assert_eq!(report.authors, [Name::whole("Comité régional d’hygiène")]);
    assert_eq!(report.files, ["rapport-hygiene-2021.pdf"]);
    assert_eq!(report.publisher_place.as_deref(), Some("Bamako"));

    // Accents in LaTeX, as another tool writes them; no attachment.
    let memoirs = &read.references[2];
    assert_eq!(
        memoirs.title.as_deref(),
        Some("Mémoires d'un instituteur de brousse")
    );
    assert_eq!(
        memoirs.authors,
        [
            Name::person("N'Diaye", "François"),
            Name::person("Ba", "Hampâté")
        ]
    );
    assert_eq!(memoirs.publisher.as_deref(), Some("Éditions du Fleuve"));
    assert!(memoirs.files.is_empty());
    // Places count the entries that are references, read or not.
    assert_eq!(memoirs.place, 4);
}

#[test]
fn a_malformed_bibtex_entry_costs_that_entry_alone() {
    let read = read(BIBTEX).unwrap();
    let aside: Vec<_> = read
        .set_aside
        .iter()
        .map(|s| (s.place, s.line, s.key.as_deref(), s.reason.clone()))
        .collect();
    assert_eq!(
        aside,
        [
            (
                3,
                Some(28),
                Some("kone_broken_2015"),
                SetAsideReason::Unclosed
            ),
            (5, Some(41), Some("empty_2000"), SetAsideReason::Empty),
        ]
    );
}

#[test]
fn windows_line_endings_read_alike() {
    let crlf = String::from_utf8(BIBTEX.to_vec())
        .unwrap()
        .replace('\n', "\r\n");
    let a = read(BIBTEX).unwrap();
    let b = read(crlf.as_bytes()).unwrap();
    assert_eq!(a.references, b.references);
}

#[test]
fn biblatex_s_fields_are_read_by_the_same_parser() {
    let read = read(BIBLATEX).unwrap();
    let article = &read.references[0];
    assert_eq!(article.date.as_deref(), Some("2020-06-15"));
    assert_eq!(
        article.container.as_deref(),
        Some("Revue des études sahéliennes")
    );
    assert_eq!(article.doi.as_deref(), Some("10.5555/res.2020.7"));
    assert_eq!(
        article.authors,
        [
            Name::person("Sow", "Abdoulaye"),
            Name::person("de la Fontaine", "Jean")
        ]
    );
    assert_eq!(
        article.files,
        [
            "Sow et de la Fontaine - 2020 - Les écoles coraniques de la vallée.pdf",
            "Annexe.pdf"
        ]
    );
    let chapter = &read.references[1];
    assert!(chapter.authors.is_empty());
    assert_eq!(chapter.editors, [Name::person("Camara", "Fatou")]);
    assert_eq!(chapter.publisher_place.as_deref(), Some("Abidjan"));
}

#[test]
fn zotero_s_csl_json_is_read_item_by_item() {
    let read = read(CSL).unwrap();
    assert_eq!(read.format, BibliographyFormat::CslJson);
    assert_eq!(read.references.len(), 3);

    let article = &read.references[0];
    assert_eq!(article.key.as_deref(), Some("traore_islam_2019"));
    assert_eq!(article.date.as_deref(), Some("2019-03"));
    assert_eq!(article.authors[0], Name::person("Traoré", "Aminata"));
    // CSL JSON from Zotero carries no attachment.
    assert!(article.files.is_empty());

    // A corporate author as a literal; a date given as text; the archive and its place.
    let letter = &read.references[1];
    assert_eq!(letter.key, None, "Zotero's address of an item is not a key");
    assert_eq!(letter.authors, [Name::whole("Cercle de Ségou")]);
    assert_eq!(letter.date.as_deref(), Some("printemps 1956"));
    assert_eq!(
        letter.archive.as_deref(),
        Some("Archives régionales de Ségou")
    );

    // An `id` that is not an address is the key; particles join the family name.
    let chapter = &read.references[2];
    assert_eq!(chapter.key.as_deref(), Some("fontaine_melanges_1998"));
    assert_eq!(chapter.place, 5);
    assert_eq!(chapter.editors, [Name::person("de la Fontaine", "Jean")]);
    assert_eq!(chapter.date.as_deref(), Some("1998"));
}

#[test]
fn a_malformed_csl_item_costs_that_item_alone() {
    let read = read(CSL).unwrap();
    let aside: Vec<_> = read
        .set_aside
        .iter()
        .map(|s| (s.place, s.reason.clone()))
        .collect();
    assert_eq!(
        aside,
        [
            (
                3,
                SetAsideReason::Field {
                    field: "author".into()
                }
            ),
            (4, SetAsideReason::NotAnItem),
            (6, SetAsideReason::Empty),
        ]
    );
}

#[test]
fn a_file_that_is_neither_is_refused_with_its_reason() {
    assert_eq!(read(b"").unwrap_err(), ReferenceError::Empty);
    assert_eq!(read(b"  \n").unwrap_err(), ReferenceError::Empty);
    assert_eq!(
        read(b"Notes de terrain\nBamako, 1956\n").unwrap_err(),
        ReferenceError::UnknownFormat
    );
    assert!(matches!(
        read(b"[{\"title\": \"cut").unwrap_err(),
        ReferenceError::NotJson(_)
    ));
    assert_eq!(
        read(b"{\"items\": []}").unwrap_err(),
        ReferenceError::NotCsl
    );
    assert_eq!(read(b"[1, 2]").unwrap_err(), ReferenceError::NoReference);
    // A byte-order mark is passed over.
    let bom = [b"\xef\xbb\xbf".as_slice(), CSL].concat();
    assert_eq!(read(&bom).unwrap().references.len(), 3);
    // One item alone, not in a list.
    let one = read(br#"{"type": "book", "title": "Alone"}"#).unwrap();
    assert_eq!(one.references[0].title.as_deref(), Some("Alone"));
}

#[test]
fn a_reference_offers_its_parts_of_the_description() {
    let read = read(BIBTEX).unwrap();
    let parts = description(&read.references[0]);
    assert_eq!(
        parts.get(&F::Creator).map(String::as_str),
        Some("Traoré, Aminata; Diallo, Ousmane")
    );
    assert_eq!(parts.get(&F::Date).map(String::as_str), Some("2019-03"));
    // The DOI's address before the URL.
    assert_eq!(
        parts.get(&F::Url).map(String::as_str),
        Some("https://doi.org/10.5555/jwah.2019.003")
    );
    assert_eq!(
        parts.get(&F::Citation).map(String::as_str),
        Some(
            "Traoré, Aminata; Diallo, Ousmane. 2019. Islam and the State in colonial Mali. \
             Journal of Sahelian History 12 (3): 45\u{2013}67. https://doi.org/10.5555/jwah.2019.003"
        )
    );
    assert!(!parts.contains_key(&F::Repository));

    let book = description(&read.references[2]);
    assert_eq!(
        book.get(&F::Citation).map(String::as_str),
        Some(
            "N'Diaye, François; Ba, Hampâté. 1998. Mémoires d'un instituteur de brousse. \
             Dakar: Éditions du Fleuve."
        )
    );
    assert!(!book.contains_key(&F::Url));

    let csl = read_csl();
    let letter = description(&csl[1]);
    assert_eq!(
        letter.get(&F::Repository).map(String::as_str),
        Some("Archives régionales de Ségou")
    );
    assert_eq!(
        letter.get(&F::Shelfmark).map(String::as_str),
        Some("Carton 14, dossier 3")
    );
    // Editors stand for the creator when there is no author.
    let chapter = description(&csl[2]);
    assert_eq!(
        chapter.get(&F::Creator).map(String::as_str),
        Some("de la Fontaine, Jean")
    );
    assert_eq!(
        citation(&csl[2]),
        "de la Fontaine, Jean. 1998. Un chapitre d’un ouvrage collectif. Mélanges offerts. \
         Abidjan: Presses du Golfe."
    );
}

fn read_csl() -> Vec<kalamu_references::Reference> {
    read(CSL).unwrap().references
}

#[test]
fn zotero_s_attachments_in_csl_json_are_not_references() {
    // Zotero's CSL JSON lists each PDF attachment as an item of its own.
    let text = r#"[
        {"id": "agier1981", "type": "article-journal",
         "title": "Étrangers, logeurs et patrons : l'improvisation sociale",
         "title-short": "Étrangers, logeurs et patrons",
         "author": [{"family": "Agier", "given": "Michel"}]},
        {"id": "http://zotero.org/users/1/items/QYQN5AXK", "type": "document",
         "title": "Agier - 1981 - Étrangers, logeurs et patrons  l'improvisation so.pdf"},
        {"id": "http://zotero.org/users/1/items/RYWITAWR", "type": "document", "title": "PDF"},
        {"id": "http://zotero.org/users/1/items/AAAA", "type": "document",
         "title": "A report", "author": [{"family": "Bureau"}]}
    ]"#;
    let read = read(text.as_bytes()).unwrap();
    assert_eq!(read.references.len(), 2, "the attachments are passed over");
    assert!(read.set_aside.is_empty());
    assert_eq!(
        read.references[0].short_title.as_deref(),
        Some("Étrangers, logeurs et patrons")
    );
    // A document with an author is a reference, whatever its id.
    assert_eq!(read.references[1].title.as_deref(), Some("A report"));
}
