//! A draft's quotations checked over a real job database and index (#478).

use kalamu_core::DescriptionField;
use kalamu_core::draft::{Draft, DraftParagraph};

use super::*;

impl Fixture {
    fn checked(&self, text: &str) -> CheckedQuotation {
        self.search
            .check_quotation(self.project, text, &TextScope::default(), &never, &quiet)
            .unwrap()
            .quotations
            .remove(0)
    }

    fn draft(&self, paragraphs: &[&str]) -> QuotationReport {
        let draft = Draft {
            paragraphs: paragraphs
                .iter()
                .map(|text| DraftParagraph {
                    text: (*text).into(),
                    ..DraftParagraph::default()
                })
                .collect(),
            notes: Vec::new(),
        };
        self.search
            .check_draft(self.project, &draft, &TextScope::default(), &never, &quiet)
            .unwrap()
    }
}

/// A verdict and where, as `Close | title | place | differing`.
fn said(q: &CheckedQuotation) -> String {
    let found = q.found.as_ref().map_or(String::new(), |f| {
        format!(" | {} | {} | {}", f.title, f.place(), f.differing)
    });
    format!("{:?}{found}", q.verdict)
}

const PAGE: &str = "Bobo-Dioulasso. La communauté musulmane de la ville a célébré la Tabaski \
    dans la joie et le recueille-\nment. L'imam a appelé à la paix sociale";
const NEXT: &str = "12 LE MUSULMAN\nentre les fidèles de toutes les confessions du pays. \
    Le préfet « salue la sagesse des chefs religieux de la région » dit-on.";

fn fixture() -> Fixture {
    let f = Fixture::new();
    let a = f.document("Le Musulman 12", InputKind::Pdf);
    let b = f.document("Sidwaya 1985", InputKind::Pdf);
    f.extraction(&a, &["Rien ici.", PAGE, NEXT]);
    f.extraction(
        &b,
        &["Le préfet salue la sagesse des chefs religieux de la région. Il part."],
    );
    f
}

#[test]
fn a_quotation_is_found_word_for_word_or_with_what_differs() {
    let f = fixture();
    let q = f.checked("« la communauté musulmane de la ville a célébré la Tabaski dans la joie et le recueillement »");
    assert_eq!(said(&q), "Exact | Le Musulman 12 | 2 | 0");
    let q = f.checked("la communauté musulmane de la ville a fêté la Tabaski dans la joie");
    assert_eq!(said(&q), "Close | Le Musulman 12 | 2 | 1");
    let found = q.found.unwrap();
    assert_eq!(found.stretches[1].source, "célébré");
    assert_eq!((found.index, found.nth), (1, 0));
    assert_eq!(found.words, "La communauté musulmane de la ville a célébré");
    let q = f.checked("la mosquée fut construite par les anciens du quartier");
    assert_eq!(said(&q), "NotFound");
}

#[test]
fn a_quotation_over_two_pages_and_one_cut_by_an_ellipsis_are_found() {
    let f = fixture();
    // The page number and the running title between the pages do not count.
    let q = f.checked("a appelé à la paix sociale entre les fidèles de toutes les confessions");
    assert_eq!(said(&q), "Exact | Le Musulman 12 | 2 | 0");
    let q = f.checked("[l]a communauté musulmane [...] a célébré la Tabaski […] fidèles de toutes les confessions");
    assert_eq!(said(&q), "Exact | Le Musulman 12 | 2 | 0");
}

/// A quotation with more of its words before the page ends than are read with a page by default
/// (#581): it was reported as changed, though it is exact.
#[test]
fn a_long_quotation_over_two_pages_is_found_whole() {
    let f = Fixture::new();
    let a = f.document("Le Musulman 14", InputKind::Pdf);
    let words = |from: u32, to: u32| {
        (from..to)
            .map(|n| format!("mot{n}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    f.extraction(&a, &[&words(0, 300), &words(300, 600)]);
    for (from, to) in [(180, 320), (290, 420), (10, 290)] {
        let q = f.checked(&words(from, to));
        let page = if from < 300 { 1 } else { 2 };
        assert_eq!(
            said(&q),
            format!("Exact | Le Musulman 14 | {page} | 0"),
            "{from} to {to}"
        );
    }
    let q = f.checked(&words(180, 320).replace("mot250", "autre"));
    assert_eq!(said(&q), "Close | Le Musulman 14 | 1 | 1");
}

#[test]
fn the_document_that_wrote_it_comes_before_one_that_quotes_it() {
    let f = fixture();
    let q = f.checked("salue la sagesse des chefs religieux de la région");
    assert_eq!(said(&q), "Exact | Sidwaya 1985 | 1 | 0");
    assert_eq!(q.others.len(), 1);
    assert!(q.others[0].quoted_there);
    // Unless the draft names the other.
    let report =
        f.draft(&["Il « salue la sagesse des chefs religieux de la région » (Le Musulman, p. 3)."]);
    let found = report.quotations[0].found.as_ref().unwrap();
    assert_eq!(found.title, "Le Musulman 12");
    assert_eq!(found.page, Some(PageCheck::Agrees));
}

#[test]
fn a_drafts_quotations_are_counted_and_its_pages_compared() {
    let f = fixture();
    let mut sidwaya = f.store.documents(f.project).unwrap();
    let mut sidwaya = sidwaya.remove(
        sidwaya
            .iter()
            .position(|d| d.title.starts_with('S'))
            .unwrap(),
    );
    sidwaya
        .source_description
        .insert(DescriptionField::Creator, "Traoré, Issa".into());
    f.store.put_document(&sidwaya).unwrap();
    let report = f.draft(&[
        "On lit « a célébré la Tabaski dans la joie » (Le Musulman, p. 46).",
        "Puis « de toutes les confessions du pays » (Le Musulman, p. 47).",
        "Et « l'imam a appelé à la paix » (Le Musulman, p. 12).",
        "Enfin « nul ne sait ce que le vent emporta » (Traoré 1985).",
    ]);
    assert_eq!(
        (report.exact, report.close, report.differs, report.not_found),
        (3, 0, 0, 1)
    );
    let pages: Vec<_> = report
        .quotations
        .iter()
        .map(|q| q.found.as_ref().and_then(|f| f.page))
        .collect();
    assert_eq!(
        pages,
        [
            Some(PageCheck::Shifted),
            Some(PageCheck::Shifted),
            Some(PageCheck::Differs),
            None
        ]
    );
    let table = report.table();
    assert!(table.rows.iter().all(|r| r.len() == table.headings.len()));
    assert_eq!(table.rows[3][4], "not found");
}

#[test]
fn an_arabic_quotation_is_found_whatever_its_vowel_marks() {
    let f = Fixture::new();
    let a = f.document("الفتح", InputKind::Pdf);
    f.extraction(&a, &["وَقَالَ الشَّيْخُ فِي المَسْجِدِ إِنَّ العِلْمَ نُورٌ لِلْقُلُوبِ"]);
    let q = f.checked("قال الشيخ في المسجد إن العلم نور للقلوب");
    assert_eq!(q.verdict, Verdict::Close);
    let q = f.checked("الشيخ في المسجد إن العلم نور للقلوب");
    assert_eq!(q.verdict, Verdict::Exact);
}
