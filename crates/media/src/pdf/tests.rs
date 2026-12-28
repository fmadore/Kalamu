//! The text of a page, on pages written as different programs write them.

use std::path::Path;

use kalamu_core::{PageHalf, TextReading};
use lopdf::{Dictionary, Document, Object, Stream, dictionary};

use super::PdfSource;

/// A page of 595 by 842 points that writes `content`: with `/F1`, Helvetica, or with `/F2`, whose
/// `codes` are drawn as Helvetica's, each half as wide as it is high, and read as they say.
#[derive(Default)]
struct Page<'a> {
    content: &'a str,
    /// What `/OCR` draws.
    form: &'a str,
    codes: &'a [(u8, &'a str)],
    crop: Option<[i64; 4]>,
}

impl Page<'_> {
    fn source(&self) -> PdfSource {
        let mut doc = Document::with_version("1.5");
        let helvetica = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });
        let names: String = self
            .codes
            .iter()
            .map(|(code, text)| {
                let units: String = text.encode_utf16().map(|u| format!("{u:04X}")).collect();
                format!("<{code:02X}> <{units}>\n")
            })
            .collect();
        let names = format!(
            "/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
             1 begincodespacerange <00> <FF> endcodespacerange\n\
             {} beginbfchar\n{names}endbfchar\nendcmap end end",
            self.codes.len()
        );
        let names = doc.add_object(Stream::new(dictionary! {}, names.into_bytes()));
        let named = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding", "ToUnicode" => names,
            "FirstChar" => 0, "LastChar" => 255, "Widths" => vec![Object::from(500); 256],
        });
        let unknown = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type9", "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });
        let fonts = dictionary! {
            "Font" => dictionary! { "F1" => helvetica, "F2" => named, "F9" => unknown },
        };
        let form = dictionary! {
            "Type" => "XObject", "Subtype" => "Form", "Resources" => fonts.clone(),
            "BBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        };
        let form = doc.add_object(Stream::new(form, self.form.as_bytes().to_vec()));
        let mut resources: Dictionary = fonts;
        resources.set("XObject", dictionary! { "OCR" => form });
        let content = Stream::new(dictionary! {}, self.content.as_bytes().to_vec());
        let content = doc.add_object(content);
        let pages = doc.new_object_id();
        let mut page = dictionary! {
            "Type" => "Page", "Parent" => pages, "Contents" => content, "Resources" => resources,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        };
        if let Some(crop) = self.crop {
            page.set("CropBox", crop.map(Object::from).to_vec());
        }
        let page = doc.add_object(page);
        doc.objects.insert(
            pages,
            dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 }.into(),
        );
        let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        doc.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap_or_default();
        PdfSource::from_bytes(&bytes).unwrap_or_else(|e| panic!("{e}"))
    }

    fn text(&self) -> String {
        let read = self.source().page_text(1, None);
        read.unwrap_or_else(|e| panic!("{e}"))
    }
}

fn written(content: &str) -> String {
    Page {
        content,
        ..Page::default()
    }
    .text()
}

/// The codes of `/F2` for a page's letters, and the page that places them, each at its number of
/// half letters from the left.
fn placed(letters: &[(f32, &str)]) -> String {
    let codes: Vec<(u8, &str)> = (b'a'..)
        .zip(letters.iter().map(|(_, text)| *text))
        .collect();
    let content: String = codes
        .iter()
        .zip(letters)
        .map(|((code, _), (at, _))| {
            let x = 100.0 + at * 6.0;
            format!("BT /F2 12 Tf {x} 700 Td ({}) Tj ET\n", char::from(*code))
        })
        .collect();
    Page {
        content: &content,
        codes: &codes,
        ..Page::default()
    }
    .text()
}

#[test]
fn words_placed_apart_are_words_though_no_space_is_written() {
    // As the text of a digitised newspaper: each word at its place, or each letter.
    let words = "BT /F1 12 Tf 72 700 Td (The) Tj 24 0 Td (Daily) Tj 32 0 Td (Nebraskan) Tj ET";
    assert_eq!(written(words), "The Daily Nebraskan");
    let kerned = "BT /F1 12 Tf 72 700 Td [(T)80(o)-280(W)40(aw)10(e)]TJ ET";
    assert_eq!(written(kerned), "To Wawe");
    // A space the file writes is one, whatever it measures, and one alone.
    let justified = "BT /F1 12 Tf 9 Tw 72 700 Td (le petit) Tj ( journal) Tj ET";
    assert_eq!(written(justified), "le petit journal");
    // Letters made half as wide have spaces half as wide.
    let narrow = "BT /F1 12 Tf 50 Tz 72 700 Td (newly) Tj 16.9 0 Td (found) Tj ET";
    assert_eq!(written(narrow), "newly found");
}

#[test]
fn letters_set_apart_are_those_of_one_word() {
    let title = "BT /F1 12 Tf 4 Tc 72 700 Td (BULLETIN) Tj ET \
                 BT /F1 12 Tf 4 Tc 178 700 Td (DAKAR) Tj ET";
    assert_eq!(written(title), "BULLETIN DAKAR");
    // One word of the line stressed so, as in a German text.
    let stressed = "BT /F1 12 Tf 72 700 Td (das ist) Tj 3 Tc 40 0 Td (nicht) Tj 0 Tc 45 0 Td \
                    (alles) Tj ET";
    assert_eq!(written(stressed), "das ist nicht alles");
}

#[test]
fn a_line_ends_where_the_next_is_written_lower() {
    // As LaTeX writes a page: one block of text, each line placed from the last.
    let content = "BT /F1 12 Tf 72 700 Td [(the)-333(petition)]TJ 0 -24 Td (References) Tj \
                   0 -24 Td (Diallo, A.) Tj 60 0 Td ( 2019) Tj 28 4 Td /F1 7 Tf (a) Tj ET";
    assert_eq!(
        written(content),
        "the petition\nReferences\nDiallo, A. 2019a"
    );
    // As a word processor does: each run placed on the page, and what turns the page over.
    let content = "q 1 0 0 -1 0 842 cm BT /F1 1 Tf 12 0 0 -12 72 100 Tm (Works) Tj ET \
                   BT /F1 1 Tf 12 0 0 -12 108 100 Tm (cited) Tj ET \
                   BT /F1 1 Tf 12 0 0 -12 72 130 Tm (Kon\\351, S.) Tj ET Q";
    assert_eq!(written(content), "Works cited\nKoné, S.");
}

#[test]
fn what_is_drawn_otherwise_than_it_reads_is_read() {
    // Drawn twice, for a bold the font has not.
    let bold = "BT /F1 12 Tf 72 700 Td (Titre) Tj ET BT /F1 12 Tf 72.3 700 Td (Titre) Tj ET";
    assert_eq!(written(bold), "Titre");
    // The same letter twice in a word is not.
    assert_eq!(
        written("BT /F1 12 Tf 72 700 Td (illisible) Tj ET"),
        "illisible"
    );
    // An accent drawn over its letter, as TeX does with some fonts, and a cedilla under it.
    let accents = "BT /F1 12 Tf 72 700 Td [(S)-20(\\264)333(egou, )(c)500(\\270)-30(a)]TJ ET";
    assert_eq!(written(accents), "Ségou, ça");
    // A mark no letter is written with as one: Yoruba's, after its letter though drawn first.
    let mark = Page {
        content: "BT /F2 12 Tf 72 700 Td (g) Tj 0 0 Td (e) Tj ET",
        codes: &[(b'g', "\u{300}"), (b'e', "ẹ")],
        ..Page::default()
    };
    assert_eq!(mark.text(), "ẹ\u{300}");
    // Two letters drawn as one, over a space the file then writes.
    let joined = Page {
        content: "BT /F2 12 Tf 72 700 Td (c) Tj 6 0 Td (f) Tj 3 0 Td (s) Tj 3 0 Td (a) Tj ET",
        codes: &[(b'c', "í"), (b'f', "ﬁ"), (b's', " "), (b'a', "c")],
        ..Page::default()
    };
    assert_eq!(joined.text(), "ífic");
    // The words the file gives for what it draws.
    let said = "BT /F1 12 Tf 72 700 Td (l) Tj /Span << /ActualText <FEFF0027> >> BDC (;) Tj EMC \
                (an 1911) Tj ET";
    assert_eq!(written(said), "l'an 1911");
}

#[test]
fn arabic_is_read_from_its_first_letter() {
    // الحج 1957، سنة from the left, each letter where it is seen.
    let seen = [
        (0.0, "ة"),
        (1.0, "ن"),
        (2.0, "س"),
        (3.5, "،"),
        (4.5, "1"),
        (5.5, "9"),
        (6.5, "5"),
        (7.5, "7"),
        (9.0, "ج"),
        (10.0, "ح"),
        (11.0, "ل"),
        (12.0, "ا"),
    ];
    assert_eq!(placed(&seen), "الحج 1957، سنة");
    // Written from the right, or in any order, it reads the same.
    let mut from_the_right = seen;
    from_the_right.reverse();
    assert_eq!(placed(&from_the_right), "الحج 1957، سنة");
    // Letters named by the shape they take in their word.
    let shapes = [
        (0.0, "\u{fe9e}"),
        (1.0, "\u{fea4}"),
        (2.0, "\u{fedf}"),
        (3.0, "\u{fe8d}"),
    ];
    assert_eq!(placed(&shapes), "الحج");
}

#[test]
fn vowels_and_strokes_go_with_their_letters() {
    // Each vowel drawn over its letter, wherever the file writes it, the two of one letter in
    // the order they are typed in.
    let vowels = [
        (3.0, "م"),
        (2.0, "ح"),
        (1.0, "م"),
        (0.0, "د"),
        (3.0, "\u{64f}"),
        (2.0, "\u{64e}"),
        (1.0, "\u{651}\u{64e}"),
    ];
    assert_eq!(placed(&vowels), "م\u{64f}ح\u{64e}م\u{651}\u{64e}د");
    // A stroke stretches a word to fill its line; at the end of one it is written on purpose.
    let stretched = [
        (0.0, "د"),
        (1.0, "\u{640}"),
        (2.0, "ي"),
        (3.5, "\u{640}"),
        (4.5, "ه"),
    ];
    assert_eq!(placed(&stretched), "هـ يد");
    // One the file does not name, a dash by its drawing.
    let unnamed = Page {
        content: "BT /F2 12 Tf 72 700 Td (d\\227y) Tj ET",
        codes: &[(b'd', "د"), (0o227, "\u{1}"), (b'y', "ي")],
        ..Page::default()
    };
    assert_eq!(unnamed.text(), "يد");
}

/// A font may name a bracket as it is typed or as it is seen: its drawing alone tells.
#[test]
fn a_bracket_of_an_arabic_line_is_the_one_it_shows() {
    for (left, right) in [("(", ")"), (")", "(")] {
        let year = Page {
            content: "BT /F2 12 Tf 72 700 Td (\\(1957\\)) Tj 42 0 Td (abc) Tj ET",
            codes: &[
                (b'(', left),
                (b'1', "1"),
                (b'9', "9"),
                (b'5', "5"),
                (b'7', "7"),
                (b')', right),
                (b'a', "ة"),
                (b'b', "ن"),
                (b'c', "س"),
            ],
            ..Page::default()
        };
        assert_eq!(year.text(), "سنة (1957)", "{left} {right}");
    }
}

/// A scan's words may be written as they are read, each letter after the one before from the
/// left: their places then say the contrary of what they are.
#[test]
fn arabic_that_a_scan_was_given_in_its_reading_order_is_left_so() {
    // مكتبة ثم مدرسة ثم حكومة, the words from the right and the letters of each from the left.
    let mut letters = Vec::new();
    for (at, word) in [
        (16.0, "مكتبة"),
        (12.0, "ثم"),
        (6.0, "مدرسة"),
        (0.0, "حكومة"),
    ] {
        for (i, letter) in word.char_indices() {
            letters.push((at + (i / 2) as f32, &word[i..i + letter.len_utf8()]));
        }
    }
    assert_eq!(placed(&letters), "مكتبة ثم مدرسة حكومة");
}

#[test]
fn a_column_written_from_the_top_is_one_line() {
    let codes = [(b'a', "図"), (b'b', "書"), (b'c', "館")];
    let column = Page {
        content: "BT /F2 12 Tf 300 700 Td (a) Tj 0 -12 Td (b) Tj 0 -12 Td (c) Tj ET",
        codes: &codes,
        ..Page::default()
    };
    assert_eq!(column.text(), "図書館");
    // And a line set wide holds no space.
    let wide = Page {
        content: "BT /F2 12 Tf 3 Tc 72 700 Td (abc) Tj ET",
        codes: &codes,
        ..Page::default()
    };
    assert_eq!(wide.text(), "図書館");
}

#[test]
fn a_page_s_text_is_what_shows_of_it() {
    let content = "BT /F1 12 Tf 60 700 Td (Page de gauche) Tj ET \
                   BT /F1 12 Tf 360 700 Td (Page de droite) Tj ET";
    let spread = Page {
        content,
        ..Page::default()
    };
    assert_eq!(spread.text(), "Page de gauche Page de droite");
    // A spread read as two pages.
    let source = spread.source();
    let half = |half| {
        source
            .page_text(1, Some(half))
            .unwrap_or_else(|e| panic!("{e}"))
    };
    assert_eq!(half(PageHalf::Left), "Page de gauche");
    assert_eq!(half(PageHalf::Right), "Page de droite");
    // Words a scan was given in one line, longer than the page.
    let long = format!(
        "BT 3 Tr /F1 12 Tf 60 700 Td ({}) Tj ET",
        "Dakar 1957 ".repeat(40)
    );
    assert_eq!(written(&long).split_whitespace().count(), 80);
    // A file whose pages are each a part of the same sheet.
    let cropped = Page {
        content,
        crop: Some([297, 0, 595, 842]),
        ..Page::default()
    };
    assert_eq!(cropped.text(), "Page de droite");
}

#[test]
fn a_scan_made_searchable_has_its_text() {
    // OCRmyPDF lays the words it read in a drawing of its own, over the page's image.
    let scan = Page {
        content: "q 1 0 0 1 0 0 cm /OCR Do Q",
        form: "BT 3 Tr /F1 10 Tf 1 0 0 1 72 700 Tm (Bibliographie) Tj \
               1 0 0 1 72 680 Tm (Diallo, Archives et memoire, Dakar, 2019) Tj ET",
        ..Page::default()
    };
    assert_eq!(
        scan.text(),
        "Bibliographie\nDiallo, Archives et memoire, Dakar, 2019"
    );
    assert_eq!(written(""), "");
    // A drawing that draws itself says nothing more each time.
    let itself = Page {
        content: "/OCR Do",
        form: "/OCR Do",
        ..Page::default()
    };
    assert_eq!(itself.text(), "");
}

/// A job made before goes on with the text it was sent, its answers kept under it.
#[test]
fn a_job_made_before_reads_the_text_as_it_did() {
    let page = Page {
        content: "BT /F1 12 Tf 72 700 Td (The) Tj 24 0 Td (Daily) Tj ET",
        ..Page::default()
    };
    let read = |reading| {
        let source = page.source().read_as(reading);
        source.page_text(1, None).unwrap_or_else(|e| panic!("{e}"))
    };
    assert_eq!(read(None), "TheDaily");
    assert_eq!(read(Some(TextReading::PdfByPlace)), "The Daily");
    // In a font of a kind the reader does not know, that text is still better than none.
    assert_eq!(written("BT /F9 12 Tf 72 700 Td (Dakar) Tj ET"), "Dakar");
}

/// The newspaper given with the app as an example, whose file writes no space at all.
#[test]
fn a_digitised_newspaper_s_words_are_apart() {
    let sample =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/daily-nebraskan-1911.pdf");
    let pdf = PdfSource::open(&sample).unwrap_or_else(|e| panic!("{e}"));
    let text = pdf.page_text(1, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains("RETURN TO THE FARM\n"));
    assert!(text.contains("A recent inquiry by Dean Burnett\nof the agricultural college into"));
    assert!(pdf.dense_pages() == 1, "a page of small print in columns");
}
