#![allow(clippy::unwrap_used)]

use std::io::{Cursor, Write};

use kalamu_core::draft::Draft;

use super::*;

fn draft(bytes: &[u8]) -> Result<Draft, String> {
    Ok(read(bytes)?.draft())
}

fn text(bytes: &[u8]) -> Result<String, String> {
    Ok(read(bytes)?.text())
}

/// A Word file of these parts, as Word writes them.
fn file(parts: &[(&str, &str)]) -> Vec<u8> {
    let whole = |xml| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><w:x xmlns:w="w" xmlns:mc="mc">{xml}</w:x>"#
        )
    };
    packed(
        &parts
            .iter()
            .map(|(n, x)| (*n, whole(x)))
            .collect::<Vec<_>>(),
    )
}

fn packed(parts: &[(&str, String)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, xml) in parts {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// The text of a Word file with this body and no notes.
fn body(xml: &str) -> String {
    text(&file(&[("word/document.xml", xml)])).unwrap()
}

const STYLES: &str = r#"
    <w:style w:styleId="Citation"><w:name w:val="Quote"/><w:pPr><w:ind w:left="720"/></w:pPr></w:style>
    <w:style w:styleId="Mine"><w:name w:val="Mine"/><w:basedOn w:val="Citation"/></w:style>
    <w:style w:styleId="Titre1"><w:name w:val="heading 1"/></w:style>"#;

#[test]
fn paragraphs_notes_and_what_marks_a_quotation_are_read() {
    let bytes = file(&[
        ("word/styles.xml", STYLES),
        (
            "word/document.xml",
            r#"<w:p><w:pPr><w:pStyle w:val="Titre1"/></w:pPr><w:r><w:t>Intro</w:t></w:r></w:p>
            <w:p><w:r><w:t xml:space="preserve">Il dit « oui &amp; non » </w:t></w:r>
              <w:r><w:footnoteReference w:id="7"/></w:r><w:del><w:r><w:t>retiré</w:t></w:r></w:del>
              <w:r><w:t>.</w:t></w:r></w:p>
            <w:p><w:pPr><w:pStyle w:val="Mine"/></w:pPr><w:r><w:t>Un bloc</w:t></w:r></w:p>
            <w:p><w:pPr><w:numPr/><w:ind w:left="900"/></w:pPr><w:r><w:t>Point</w:t></w:r></w:p>"#,
        ),
        (
            "word/footnotes.xml",
            r#"<w:footnote w:id="0" w:type="separator"><w:p><w:r><w:t>x</w:t></w:r></w:p></w:footnote>
            <w:footnote w:id="7"><w:p><w:r><w:t>Triaud, p. 23.</w:t></w:r></w:p></w:footnote>"#,
        ),
    ]);
    let draft = draft(&bytes).unwrap();
    let p = &draft.paragraphs;
    assert_eq!(p.len(), 4);
    assert!(p[0].heading);
    assert_eq!(p[1].text, "Il dit « oui & non » .");
    assert_eq!(p[1].calls, [(21, 0)]);
    assert!(p[2].quotation && p[2].indented);
    assert!(p[3].list && p[3].indented && !p[3].quotation);
    assert_eq!(draft.notes.len(), 1);
    assert_eq!(draft.notes[0].number, 1);
    assert_eq!(draft.notes[0].paragraphs[0].text, "Triaud, p. 23.");
}

#[test]
fn a_file_that_is_not_word_is_refused() {
    for bytes in [&b"not a zip"[..], &file(&[("other.xml", "")])] {
        assert!(draft(bytes).is_err());
        assert!(text(bytes).is_err());
        assert!(reading(bytes).is_err());
    }
}

/// Word itself names the main part `document2.xml` in some files, and its notes as it likes.
#[test]
fn the_parts_are_found_by_what_the_file_says_of_them() {
    const KIND: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let bytes = file(&[
        (
            "_rels/.rels",
            &format!(
                r#"<Relationship Id="rId2" Type="{KIND}/extended-properties" Target="docProps/app.xml"/>
                <Relationship Id="rId1" Type="{KIND}/officeDocument" Target="/word/document2.xml"/>"#
            ),
        ),
        (
            "word/_rels/document2.xml.rels",
            &format!(
                r#"<Relationship Id="rId1" Type="{KIND}/footnotes" Target="./notes/footnotes1.xml"/>
                <Relationship Id="rId2" Type="{KIND}/styles" Target="../Styles.xml"/>"#
            ),
        ),
        (
            "word/document2.xml",
            r#"<w:p><w:pPr><w:pStyle w:val="Citation"/></w:pPr><w:r><w:t>Né à Ségou</w:t></w:r>
              <w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#,
        ),
        (
            "word/notes/footnotes1.xml",
            r#"<w:footnote w:id="1"><w:p><w:r><w:t>Triaud.</w:t></w:r></w:p></w:footnote>"#,
        ),
        ("styles.xml", STYLES),
    ]);
    assert_eq!(text(&bytes).unwrap(), "Né à Ségou[^1]\n\n[^1]: Triaud.");
    assert_eq!(earlier_text(&bytes).unwrap(), "Né à Ségou");
    assert!(draft(&bytes).unwrap().paragraphs[0].quotation);
}

#[test]
fn a_file_cut_short_is_refused() {
    for body in ["", "<w:p>", "<w:p><w:r><w:t>Né à"] {
        let bytes = packed(&[("word/document.xml", format!("<w:document>{body}"))]);
        assert!(text(&bytes).is_err(), "{body}");
        assert!(reading(&bytes).is_err(), "{body}");
        // `docx-rs` would wait for the rest for ever.
        assert!(earlier_text(&bytes).is_err(), "{body}");
    }
}

#[test]
fn a_file_is_read_in_full_when_the_text_says_more_than_it_did() {
    let read_as = |xml: &str| reading(&file(&[("word/document.xml", xml)])).unwrap();
    let a = "<w:r><w:t>Awa</w:t></w:r>";
    for same in [
        format!("<w:p>{a}</w:p>"),
        format!(r#"<w:p><w:fldSimple w:instr="AUTHOR">{a}</w:fldSimple></w:p>"#),
        format!("<w:p><w:sdt><w:sdtContent>{a}</w:sdtContent></w:sdt></w:p>"),
        // A table's width in points, as a *Strict Open XML* file gives it.
        format!(
            r#"<w:tbl><w:tblPr><w:tblW w:w="120.5pt" w:type="dxa"/></w:tblPr>
              <w:tr><w:tc><w:tcPr><w:tcW w:w="2cm"/></w:tcPr><w:p>{a}</w:p></w:tc></w:tr></w:tbl>"#
        ),
    ] {
        assert_eq!(read_as(&same), TextReading::Word, "{same}");
    }
    for more in [
        format!("<w:sdt><w:sdtContent><w:p>{a}</w:p></w:sdtContent></w:sdt>"),
        format!("<w:p><w:moveTo>{a}</w:moveTo></w:p>"),
        format!(
            "<w:tbl><w:tr><w:tc><w:tbl><w:tr><w:tc><w:p>{a}</w:p></w:tc></w:tr></w:tbl></w:tc></w:tr></w:tbl>"
        ),
        "<w:p><w:r><w:t>Bobo</w:t><w:noBreakHyphen/><w:t>Dioulasso</w:t></w:r></w:p>".to_string(),
        // Tables in one another past what `docx-rs` has room for.
        format!(
            "{}<w:p>{a}</w:p>{}",
            "<w:tbl><w:tr><w:tc>".repeat(2_000),
            "</w:tc></w:tr></w:tbl>".repeat(2_000)
        ),
    ] {
        assert_eq!(read_as(&more), TextReading::WordInFull, "{more:.200}");
    }
}

#[test]
fn notes_are_called_where_they_stand_and_follow_the_text() {
    let bytes = file(&[
        (
            "word/document.xml",
            r#"<w:p><w:r><w:t>Le tissu</w:t></w:r><w:r><w:endnoteReference w:id="2"/></w:r>
              <w:r><w:t xml:space="preserve"> vient de Kita</w:t></w:r>
              <w:r><w:footnoteReference w:id="3"/></w:r><w:r><w:t>.</w:t></w:r></w:p>
            <w:p><w:r><w:t>Fin</w:t></w:r><w:r><w:footnoteReference w:id="2"/></w:r></w:p>"#,
        ),
        (
            "word/footnotes.xml",
            r#"<w:footnote w:id="2"><w:p><w:r><w:t xml:space="preserve"> Ibid.</w:t></w:r></w:p></w:footnote>
            <w:footnote w:id="3"><w:p><w:r><w:t>Triaud, p. 23.</w:t></w:r></w:p>
              <w:p><w:r><w:t>Voir aussi Launay.</w:t></w:r></w:p></w:footnote>
            <w:footnote w:id="9"><w:p><w:r><w:t>Nowhere called</w:t></w:r></w:p></w:footnote>"#,
        ),
        (
            "word/endnotes.xml",
            r#"<w:endnote w:id="2"><w:p><w:r><w:t>Entretien, 1987.</w:t></w:r></w:p></w:endnote>"#,
        ),
    ]);
    assert_eq!(
        text(&bytes).unwrap(),
        "Le tissu[^3] vient de Kita[^1].\nFin[^2]\n\n\
         [^1]: Triaud, p. 23.\nVoir aussi Launay.\n[^2]: Ibid.\n[^3]: Entretien, 1987."
    );
    assert_eq!(reading(&bytes).unwrap(), TextReading::WordInFull);
}

#[test]
fn what_a_paragraph_holds_beside_plain_runs_is_read() {
    assert_eq!(
        body(
            r#"<w:p><w:r><w:t>Bobo</w:t><w:noBreakHyphen/><w:t>Dioulasso</w:t></w:r></w:p>
            <w:p><w:fldSimple w:instr="AUTHOR"><w:r><w:t>Awa</w:t></w:r></w:fldSimple>
              <w:smartTag><w:r><w:t xml:space="preserve"> à </w:t></w:r></w:smartTag>
              <w:sdt><w:sdtPr/><w:sdtContent><w:r><w:t>Kita</w:t></w:r></w:sdtContent></w:sdt></w:p>
            <w:sdt><w:sdtContent><w:p><w:r><w:t>Un formulaire</w:t></w:r></w:p></w:sdtContent></w:sdt>
            <w:p><w:moveFrom><w:r><w:t>déplacé</w:t></w:r></w:moveFrom>
              <w:moveTo><w:r><w:t>déplacé</w:t></w:r></w:moveTo></w:p>"#
        ),
        "Bobo-Dioulasso\nAwa à Kita\nUn formulaire\ndéplacé"
    );
}

#[test]
fn a_text_box_is_read_once_and_a_table_in_a_cell_with_the_cell() {
    assert_eq!(
        body(
            r#"<w:p><w:r><mc:AlternateContent>
                <mc:Choice><w:txbxContent><w:p><w:r><w:t>Encadré</w:t></w:r></w:p></w:txbxContent></mc:Choice>
                <mc:Fallback><w:txbxContent><w:p><w:r><w:t>Encadré</w:t></w:r></w:p></w:txbxContent></mc:Fallback>
              </mc:AlternateContent></w:r><w:r><w:t>Le corps</w:t></w:r></w:p>
            <w:tbl><w:tr>
              <w:tc><w:p><w:r><w:t>Imam</w:t></w:r></w:p></w:tc>
              <w:tc><w:tbl><w:tr><w:tc><w:p><w:r><w:t>né</w:t></w:r></w:p></w:tc>
                <w:tc><w:p><w:r><w:t>1901</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/></w:tc>
              <w:tc><w:p><w:r><w:t>Kita</w:t></w:r></w:p></w:tc>
            </w:tr></w:tbl>"#
        ),
        "Encadré\nLe corps\nImam\tné 1901 \tKita"
    );
}

#[test]
fn what_is_given_in_several_forms_is_read_in_the_first() {
    let form =
        |name: &str, said: &str| format!("<mc:{name}><w:r><w:t>{said}</w:t></w:r></mc:{name}>");
    let forms = |forms: &str| {
        body(&format!(
            r#"<w:p><mc:AlternateContent>{forms}</mc:AlternateContent>
              <w:r><w:t><![CDATA[ <fin>]]></w:t></w:r></w:p>"#
        ))
    };
    let (new, newer) = (form("Choice", "Encadré"), form("Choice", "Autre"));
    let old = form("Fallback", "Ancien");
    assert_eq!(forms(&format!("{new}{newer}{old}")), "Encadré <fin>");
    assert_eq!(forms(&old), "Ancien <fin>");
}

#[test]
fn a_prompt_nobody_answered_and_a_tab_stop_are_not_words() {
    assert_eq!(
        body(
            r#"<w:p><w:pPr><w:tabs><w:tab w:val="left" w:pos="720"/></w:tabs></w:pPr>
              <w:r><w:t>Nom</w:t><w:tab/><w:t>:</w:t></w:r>
              <w:sdt><w:sdtPr><w:showingPlcHdr/></w:sdtPr>
                <w:sdtContent><w:r><w:t>Click here to enter text</w:t></w:r></w:sdtContent></w:sdt>
              <w:sdt><w:sdtPr><w:showingPlcHdr w:val="0"/></w:sdtPr>
                <w:sdtContent><w:r><w:t xml:space="preserve"> Awa</w:t></w:r></w:sdtContent></w:sdt></w:p>"#
        ),
        "Nom\t: Awa"
    );
}

/// The text of a file with nothing earlier versions left out is the same to the character, so
/// that what a model already answered to it is not asked, nor paid for, again.
#[test]
fn a_plain_file_is_read_as_it_always_was() {
    use docx_rs::{
        BreakType, Docx, Hyperlink, HyperlinkType, Insert, Paragraph, Run, Tab, Table, TableCell,
        TableRow,
    };
    let said = |text: &str| Paragraph::new().add_run(Run::new().add_text(text));
    let cell = |texts: &[&str]| {
        texts.iter().fold(TableCell::new(), |cell, text| {
            cell.add_paragraph(said(text))
        })
    };
    let mut bytes = Cursor::new(Vec::new());
    Docx::new()
        .add_paragraph(said("").add_run(Run::new().add_text("  Bamako, le 3 mai <1957> & après")))
        .add_paragraph(Paragraph::new())
        .add_paragraph(
            said("Né")
                .add_tab(Tab::new().pos(720))
                .add_run(Run::new().add_tab().add_text("à Ségou"))
                .add_run(
                    Run::new()
                        .add_break(BreakType::TextWrapping)
                        .add_text("puis"),
                )
                .add_insert(Insert::new(Run::new().add_text(" Kita")))
                .add_hyperlink(
                    Hyperlink::new("https://example.org", HyperlinkType::External)
                        .add_run(Run::new().add_text(" (lien)")),
                ),
        )
        .add_table(Table::new(vec![
            TableRow::new(vec![cell(&["Nom"]), cell(&["Titre"]), cell(&[""])]),
            TableRow::new(vec![
                cell(&["Moussa", "dit Papa"]),
                cell(&[""]),
                cell(&["Imam"]),
            ]),
        ]))
        .add_table(Table::new(vec![TableRow::new(vec![cell(&["Seul"])])]))
        .add_paragraph(said("Fin."))
        .add_paragraph(Paragraph::new())
        .build()
        .pack(&mut bytes)
        .unwrap();
    let bytes = bytes.into_inner();
    assert_eq!(
        text(&bytes).unwrap(),
        "Bamako, le 3 mai <1957> & après\n\nNé\tà Ségou\npuis Kita (lien)\n\
         Nom\tTitre\t\nMoussa dit Papa\t\tImam\nSeul\nFin."
    );
    assert_eq!(text(&bytes).unwrap(), earlier_text(&bytes).unwrap());
    assert_eq!(reading(&bytes).unwrap(), TextReading::Word);
}
