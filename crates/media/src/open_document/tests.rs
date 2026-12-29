#![allow(clippy::unwrap_used)]

use kalamu_core::draft::Draft;

use super::*;

/// A chapter written in LibreOffice 24.2 and saved by it: notes of both kinds, a quotation in its
/// style and one set in by hand, a list by its style, a table with a cell of two paragraphs, an
/// empty one and two merged, a comment, a text box, a picture with its description, words deleted
/// and words added with changes tracked, and an entry of a bibliography.
const CHAPTER: &[u8] = include_bytes!("../../tests/fixtures/written/chapter.odt");
/// The same chapter, saved by LibreOffice for Word.
const CHAPTER_FOR_WORD: &[u8] = include_bytes!("../../tests/fixtures/written/chapter.docx");

fn packed(parts: &[(&str, &str)]) -> Vec<u8> {
    let parts: Vec<_> = parts.iter().map(|(n, x)| (*n, x.to_string())).collect();
    zipped(&parts).unwrap()
}

/// The part `name` of a file, its vocabularies given their usual names.
fn part(name: &str, xml: &str) -> String {
    let names = [
        ("office", "office"),
        ("style", "style"),
        ("text", "text"),
        ("table", "table"),
        ("draw", "drawing"),
        ("svg", "svg-compatible"),
        ("fo", "xsl-fo-compatible"),
    ];
    let names: String = names
        .iter()
        .map(|(short, name)| {
            format!(r#" xmlns:{short}="urn:oasis:names:tc:opendocument:xmlns:{name}:1.0""#)
        })
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:{name}{names} xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0">{xml}</office:{name}>"#
    )
}

fn content(styles: &str, body: &str) -> String {
    part(
        "document-content",
        &format!(
            "<office:automatic-styles>{styles}</office:automatic-styles>\
             <office:body><office:text>{body}</office:text></office:body>"
        ),
    )
}

/// What a file with this text says.
fn said(body: &str) -> Written {
    read(&packed(&[("content.xml", &content("", body))])).unwrap()
}

fn text(body: &str) -> String {
    said(body).text()
}

#[test]
fn a_chapter_of_libreoffice_is_read_in_full() {
    let read = read(CHAPTER).unwrap();
    assert_eq!(
        read.text(),
        "Le pèlerinage vu de Kankan\n\
         Les pèlerins partaient à pied, dit-on, jusqu’à Khartoum[^1] ; d’autres, plus tard, en camion[^3].\n\
         Nous avons marché onze mois, et les enfants sont nés en route.\n\
         Un second paragraphe, avec une tabulation\tet     cinq espaces[^2].\nPuis une ligne à part.\n\
         Le départ\nLe retour\n\
         Nom\tÂge\tVillage\nMoussa dit Papa\t\tKankan\nAwa\t\t\n\
         Les prix montent en 1957.\n\
         Encadré : le camion de Dakar\nLe texte autour de l’encadré.\n\
         La photographie  du port.\n\
         On ne vend pas la terre, on la garde pour ceux qui viennent.\n\
         Le chef du village refusa de payer cet impôt.\n\
         Triaud, Jean-Louis. La légende noire de la Sanûsiyya. 1995.\n\n\
         [^1]: Triaud, p. 23.\n[^2]: Launay 1992, p. 104.\nVoir aussi Hanretta.\n\
         [^3]: Entretien avec Awa, Kankan, 1987."
    );
    assert_eq!((read.unread.pictures, read.unread.comments), (1, 1));
    let Draft { paragraphs, notes } = read.draft();
    let of = |start: &str| {
        paragraphs
            .iter()
            .find(|p| p.text.starts_with(start))
            .unwrap()
    };
    assert!(of("Le pèlerinage").heading);
    assert!(of("Nous avons marché").quotation);
    assert!(of("Le départ").list);
    // Set in by hand, and no list: a quotation.
    let by_hand = of("On ne vend pas");
    assert!(by_hand.indented && !by_hand.list && !by_hand.quotation);
    assert!(of("Triaud, Jean-Louis").bibliography);
    let plain = of("Les pèlerins");
    assert!(!plain.indented && !plain.quotation && !plain.heading && !plain.bibliography);
    assert_eq!(plain.calls, [(55, 0), (88, 2)]);
    let numbers: Vec<_> = notes.iter().map(|n| (n.number, n.endnote)).collect();
    assert_eq!(numbers, [(1, false), (2, false), (1, true)]);
}

/// The same document gives a model the same words whichever program saved it. Word's file has one
/// cell for two merged, where this one keeps both, so that the cells after them stay in their
/// columns.
#[test]
fn a_chapter_is_read_the_same_saved_for_word() {
    let of_word = crate::word::read(CHAPTER_FOR_WORD).unwrap();
    assert_eq!(
        of_word.text().replace("Awa\t\n", "Awa\t\t\n"),
        read(CHAPTER).unwrap().text()
    );
    assert_eq!(of_word.unread, read(CHAPTER).unwrap().unread);
}

#[test]
fn spaces_are_one_unless_the_file_says_how_many() {
    for (xml, expected) in [
        ("\n  Né\n\t à  Ségou \n", "Né à Ségou"),
        (
            "Né <text:s/>à<text:s text:c=\"3\"/> Ségou",
            "Né  à    Ségou",
        ),
        ("<text:s/>Né", "Né"),
        ("Né<text:tab/> à<text:line-break/> Ségou", "Né\t à\n Ségou"),
        ("Né <text:span>à </text:span> Ségou", "Né à Ségou"),
        (
            "Né <text:note><text:note-body><text:p> 1957 </text:p></text:note-body></text:note> à Ségou",
            "Né [^1] à Ségou\n\n[^1]: 1957",
        ),
        // One that never breaks is a hyphen, one shown at a line's end alone is none.
        (
            "Bobo\u{2011}Dioulasso, anti\u{ad}colonial",
            "Bobo-Dioulasso, anticolonial",
        ),
        (
            "Un prix&#160;: 5&#xa0;&lt;francs&gt; &amp; plus",
            "Un prix\u{a0}: 5\u{a0}<francs> & plus",
        ),
    ] {
        assert_eq!(text(&format!("<text:p>{xml}</text:p>")), expected, "{xml}");
    }
    // A file may say any number.
    let many = r#"<text:p>a<text:s text:c="4000000000"/>b</text:p>"#;
    assert_eq!(text(many).len(), 2 + 1_000);
}

#[test]
fn what_is_not_of_the_text_as_it_reads_is_left_out() {
    let read = said(
        r#"<text:tracked-changes><text:changed-region><text:deletion><office:change-info/>
              <text:p>retiré</text:p></text:deletion></text:changed-region></text:tracked-changes>
        <text:h><text:number>1.</text:number>Le titre</text:h>
        <text:p>Awa<office:annotation><text:p>À vérifier</text:p></office:annotation> est née<office:annotation-end/>
          <text:change/><text:placeholder>&lt;Lieu&gt;</text:placeholder><loext:content-control
            loext:showing-place-holder="true">Choisir une date</loext:content-control><loext:content-control>en 1901</loext:content-control>.</text:p>"#,
    );
    assert_eq!(read.text(), "Le titre\nAwa est née en 1901.");
    assert_eq!(read.unread.comments, 1);
    assert!(read.draft().paragraphs[0].heading);
}

#[test]
fn a_drawing_is_counted_once_and_its_text_read_beside_the_paragraph_that_holds_it() {
    let read = said(
        r#"<text:p>Le port <draw:frame><draw:object/><draw:image/><svg:desc>Un graphique</svg:desc></draw:frame>de
          <draw:frame><draw:text-box><text:p><draw:frame><draw:image/><draw:image/></draw:frame>Figure 1</text:p>
            <text:p>Dakar en 1950</text:p></draw:text-box></draw:frame>Dakar
          <draw:custom-shape><text:p>Une bulle</text:p></draw:custom-shape></text:p>"#,
    );
    assert_eq!(
        read.text(),
        "Figure 1\nDakar en 1950\nUne bulle\nLe port de Dakar"
    );
    assert_eq!(read.unread.pictures, 2);
}

#[test]
fn a_table_keeps_its_columns_and_one_in_a_cell_is_read_with_the_cell() {
    let cell = |said: &str| format!("<table:table-cell>{said}</table:table-cell>");
    let row = |cells: &str| format!("<table:table-row>{cells}</table:table-row>");
    let p = |said: &str| format!("<text:p>{said}</text:p>");
    let inner = format!(
        "<table:table>{}</table:table>",
        row(&(cell(&p("né")) + &cell("") + &cell(&p("1901"))))
    );
    let table = format!(
        "<table:table><table:table-columns><table:table-column/></table:table-columns>\
         <table:table-header-rows>{}</table:table-header-rows>{}{}</table:table>{}",
        row(&(cell(&p("Nom")) + &cell(&p("Âge")) + &cell(&p("Lieu")))),
        row(&(cell(&(p("Imam") + &p("dit Papa")))
            + "<table:covered-table-cell/>"
            + &cell(&p("Kita")))),
        row(&(cell("") + &cell(&inner) + &cell(&p("Kankan")))),
        p("Après"),
    );
    assert_eq!(
        text(&table),
        "Nom\tÂge\tLieu\nImam dit Papa\t\tKita\n\tné 1901\tKankan\nAprès"
    );
}

#[test]
fn notes_are_told_by_where_the_text_calls_them() {
    let note = |class: &str, said: &str| {
        format!(
            r#"<text:note text:id="ftn1" text:note-class="{class}"><text:note-citation>9</text:note-citation>
               <text:note-body>{said}</text:note-body></text:note>"#
        )
    };
    let read = said(&format!(
        "<text:p>Le tissu{} vient de Kita{}.</text:p><text:p>Fin{}</text:p>",
        note("endnote", "<text:p>Entretien, 1987.</text:p>"),
        note(
            "footnote",
            "<text:p>Triaud, p. 23.</text:p><text:p>Voir aussi Launay.</text:p>"
        ),
        note("footnote", "<text:p>Ibid.</text:p>"),
    ));
    assert_eq!(
        read.text(),
        "Le tissu[^3] vient de Kita[^1].\nFin[^2]\n\n\
         [^1]: Triaud, p. 23.\nVoir aussi Launay.\n[^2]: Ibid.\n[^3]: Entretien, 1987."
    );
}

#[test]
fn a_style_says_what_a_paragraph_is_by_itself_or_by_the_one_it_is_based_on() {
    let named = r#"<office:styles>
        <style:style style:name="Quotations" style:family="paragraph"/>
        <style:style style:name="Ma_20_citation" style:family="paragraph" style:parent-style-name="Quotations"/>
        <style:style style:name="Verbatim" style:display-name="Zitat" style:family="paragraph"/>
        <style:style style:name="Text_20_body_20_indent" style:family="paragraph">
          <style:paragraph-properties fo:margin-left="1.5cm"/></style:style>
        <style:style style:name="List_20_1" style:display-name="List 1" style:family="paragraph">
          <style:paragraph-properties fo:margin-left="0.635cm"/></style:style>
        <style:style style:name="Quotation" style:family="text"/>
        </office:styles><office:automatic-styles><style:style style:name="P1" style:family="paragraph"
          style:parent-style-name="Quotations"/></office:automatic-styles>"#;
    let automatic = r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Standard">
          <style:paragraph-properties fo:margin="0cm"/></style:style>
        <style:style style:name="P2" style:family="paragraph" style:parent-style-name="Text_20_body_20_indent"
          style:list-style-name="L1"/>"#;
    let body: String = [
        "Quotations",
        "Ma_20_citation",
        "Verbatim",
        "Text_20_body_20_indent",
        "List_20_1",
        "P1",
        "P2",
    ]
    .iter()
    .map(|style| format!(r#"<text:p text:style-name="{style}">x</text:p>"#))
    .collect();
    let file = packed(&[
        ("styles.xml", &part("document-styles", named)),
        ("content.xml", &content(automatic, &body)),
    ]);
    let said: Vec<_> = read(&file)
        .unwrap()
        .draft()
        .paragraphs
        .iter()
        .map(|p| (p.quotation, p.indented, p.list))
        .collect();
    assert_eq!(
        said,
        [
            (true, false, false),
            (true, false, false),
            (true, false, false),
            (false, true, false),
            (false, true, true),
            // The styles made for headers and footers, which may have the same names, are not its.
            (false, false, false),
            (false, true, true),
        ]
    );
}

#[test]
fn lists_and_what_the_program_gathers_are_told_from_the_text() {
    let draft = said(
        r#"<text:table-of-content><text:table-of-content-source><text:index-title-template>Table</text:index-title-template>
            </text:table-of-content-source><text:index-body><text:p>Le départ<text:tab/>3</text:p></text:index-body></text:table-of-content>
        <text:list><text:list-item><text:p>Un point</text:p></text:list-item></text:list>
        <text:p>Le texte</text:p>
        <text:bibliography><text:index-body><text:p>Triaud, 1995.</text:p></text:index-body></text:bibliography>"#,
    )
    .draft();
    let said: Vec<_> = draft
        .paragraphs
        .iter()
        .map(|p| (p.text.as_str(), p.heading, p.list, p.bibliography))
        .collect();
    assert_eq!(
        said,
        [
            ("Le départ\t3", true, false, false),
            ("Un point", false, true, false),
            ("Le texte", false, false, false),
            ("Triaud, 1995.", false, false, true),
        ]
    );
}

/// A file may give the standard's vocabularies other names than the usual ones.
#[test]
fn an_element_is_known_by_its_vocabulary_not_by_its_prefix() {
    let xml = r#"<o:document-content xmlns:o="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
        xmlns:t="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:text="urn:another"
        xmlns:d="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"><o:body><o:text>
        <t:p>Awa <d:frame><d:image/></d:frame>est <text:note>née</text:note></t:p></o:text></o:body></o:document-content>"#;
    let read = read(&packed(&[("content.xml", xml)])).unwrap();
    assert_eq!(read.text(), "Awa est née");
    assert_eq!(read.unread.pictures, 1);
}

#[test]
fn a_file_that_cannot_be_read_says_why() {
    let whole = content("", "<text:p>Né à Ségou</text:p>");
    let cut = &whole[..whole.find("Ségou").unwrap()];
    let sheet = part(
        "document-content",
        "<office:body><office:spreadsheet><table:table/></office:spreadsheet></office:body>",
    );
    let locked = r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0">
        <manifest:file-entry manifest:full-path="content.xml"><manifest:encryption-data/></manifest:file-entry></manifest:manifest>"#;
    let why = |parts: &[(&str, &str)]| read(&packed(parts)).err().unwrap();
    assert_eq!(why(&[("content.xml", cut)]), "it is cut short");
    assert_eq!(why(&[("content.xml", &sheet)]), "it holds no document");
    assert_eq!(why(&[("other.xml", "")]), "it holds no document");
    assert_eq!(
        why(&[
            ("META-INF/manifest.xml", locked),
            ("content.xml", "\u{1}\u{2}")
        ]),
        "it is protected by a password"
    );
    assert!(read(b"not a zip").is_err());
}

#[test]
fn a_sample_is_read_as_the_file_it_stands_for() {
    let read = read(&sample_odt("Né à Ségou\nFin <1957>", "Triaud & Launay")).unwrap();
    assert_eq!(
        read.text(),
        "Né à Ségou\nFin <1957>[^1]\n\n[^1]: Triaud & Launay"
    );
    assert_eq!((read.unread.pictures, read.unread.comments), (1, 1));
}
