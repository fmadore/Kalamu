//! A synthetic corpus the size of a large project, to measure indexing, query time and index
//! size: `cargo test -p kalamu-search --release -- --ignored --nocapture scale`.

use std::time::Instant;

use kalamu_core::draft::{Draft, DraftParagraph};

use super::*;

/// Words of a West African francophone newspaper page, mixed so that every page differs.
const WORDS: &[&str] = &[
    "la",
    "communauté",
    "musulmane",
    "de",
    "Ouagadougou",
    "a",
    "célébré",
    "Tabaski",
    "imam",
    "mosquée",
    "association",
    "des",
    "élèves",
    "et",
    "étudiants",
    "conférence",
    "prêche",
    "Bobo-Dioulasso",
    "zakat",
    "pèlerinage",
    "La Mecque",
    "jeunesse",
    "Coran",
    "école",
    "franco-arabe",
    "ministre",
    "cultes",
    "sermon",
    "fidèles",
    "vendredi",
    "الشيخ",
    "المسجد",
];

fn page_text(seed: usize, chars: usize) -> String {
    let mut out = String::new();
    let mut n = (seed as u64).wrapping_mul(2_654_435_761);
    while out.len() < chars {
        n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        out.push_str(WORDS[(n >> 33) as usize % WORDS.len()]);
        out.push(if n.is_multiple_of(11) { '\n' } else { ' ' });
    }
    out
}

#[test]
#[ignore = "measures a large synthetic corpus; run on demand"]
fn scale() {
    const DOCUMENTS: usize = 500;
    const PAGES: usize = 8;
    const CHARS: usize = 3_000;
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(SqliteStore::open(&dir.path().join("jobs.sqlite")).unwrap());
    let index = Arc::new(SqliteIndex::open(&dir.path().join("search.sqlite")).unwrap());
    let f = Fixture::on(store, index);
    for d in 0..DOCUMENTS {
        let doc = f.document(&format!("Issue {d}"), InputKind::Pdf);
        let mut pages: Vec<String> = (0..PAGES)
            .map(|p| page_text(d * PAGES + p, CHARS))
            .collect();
        if d % 50 == 0 {
            pages[3].push_str(" Union culturelle musulmane ");
        }
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();
        f.extraction(&doc, &pages);
    }
    let text_mb = (DOCUMENTS * PAGES * CHARS) as f64 / 1e6;

    let t = Instant::now();
    let first = f.find(&request("union culturelle musulmane"));
    let indexing = t.elapsed();
    let t = Instant::now();
    let again = f.find(&request("union culturelle musulmane"));
    let query = t.elapsed();
    let t = Instant::now();
    let common = f.find(&request("mosquée"));
    let common_query = t.elapsed();
    let t = Instant::now();
    let two = f.find(&request("de"));
    let two_query = t.elapsed();
    let t = Instant::now();
    let either = f.find(&request("union culturelle musulmane OR La Mecque"));
    let either_query = t.elapsed();
    let mut rare = request("Tabaski OR zakat Ouagadougou");
    rare.mode = MatchMode::AllWords;
    let t = Instant::now();
    let rare = f.find(&rare);
    let rare_query = t.elapsed();
    let size = f.index.size().unwrap();
    assert_eq!(first.matches as usize, DOCUMENTS / 50);
    assert_eq!(again.matches, first.matches);
    // "de" on its own, never inside "des" or "étudiants".
    assert!(two.matches > 0 && two.matches < common.matches * 2);
    assert!(either.matches > first.matches);
    println!(
        "{DOCUMENTS} documents, {} pages, {text_mb:.1} MB of text: first search (indexing) {:.2?}, \
         then {:.2?}; a common word ({} matches, {} listed) {:.2?}; a common word of two letters \
         ({} matches) {:.2?}; a phrase or another ({} matches) {:.2?}; one word or another and a \
         third ({} matches) {:.2?}; index {} passages, {:.1} MB",
        DOCUMENTS * PAGES,
        indexing,
        query,
        common.matches,
        common.listed,
        common_query,
        two.matches,
        two_query,
        either.matches,
        either_query,
        rare.matches,
        rare_query,
        size.passages,
        size.bytes as f64 / 1e6
    );
}

/// 100,000 pages, a word on every one of them: the acceptance of #479.
#[test]
#[ignore = "measures a large synthetic corpus; run on demand"]
fn concordance_scale() {
    const DOCUMENTS: usize = 1_000;
    const PAGES: usize = 100;
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(SqliteStore::open(&dir.path().join("jobs.sqlite")).unwrap());
    let index = Arc::new(SqliteIndex::open(&dir.path().join("search.sqlite")).unwrap());
    let f = Fixture::on(store, index);
    // A few hundred pages, repeated: the texts are read and matched one by one all the same.
    let texts: Vec<String> = (0..400)
        .map(|p| format!("{} laïcité", page_text(p, 1_500)))
        .collect();
    let t = Instant::now();
    for d in 0..DOCUMENTS {
        let doc = f.document(&format!("Issue {d}"), InputKind::Pdf);
        let pages: Vec<&str> = (0..PAGES)
            .map(|p| texts[(d * PAGES + p) % texts.len()].as_str())
            .collect();
        f.extraction(&doc, &pages);
    }
    println!("made: {:?}", t.elapsed());
    let t = Instant::now();
    f.search.prepare(f.project, &never, &quiet).unwrap();
    println!("prepared: {:?}", t.elapsed());
    for (name, query, old_spelling) in [
        ("on every page", "laïcité", false),
        ("absent", "caravansérail", false),
        ("early print, every page read", "univers", true),
    ] {
        let t = Instant::now();
        let request = ConcordanceRequest {
            query: query.into(),
            near: None,
            any_accent: false,
            case: false,
            old_spelling,
            context: 8,
            order: LineOrder::After,
            scope: TextScope::default(),
        };
        let found = f
            .search
            .concordance(f.project, &request, Some(MAX_LINES), &never, &quiet)
            .unwrap();
        println!("{name}: {} in {:?}", found.total, t.elapsed());
    }
    // A chapter's hundred quotations, each of twelve words with one changed (#478). The corpus
    // has some thirty words in all, so every page shares some with every quotation: the worst case.
    let quoted: Vec<String> = (0..100)
        .map(|n| {
            let mut words: Vec<&str> = texts[n * 3].split_whitespace().skip(20).take(12).collect();
            words[6] = "autrement";
            format!("“{}”", words.join(" "))
        })
        .collect();
    let draft = Draft {
        paragraphs: quoted
            .into_iter()
            .map(|text| DraftParagraph {
                text,
                ..DraftParagraph::default()
            })
            .collect(),
        notes: Vec::new(),
    };
    let t = Instant::now();
    let report = f
        .search
        .check_draft(f.project, &draft, &TextScope::default(), &never, &quiet)
        .unwrap();
    println!(
        "a hundred quotations: {} exact, {} close, {} differ, {} not found in {:?}",
        report.exact,
        report.close,
        report.differs,
        report.not_found,
        t.elapsed()
    );
}
