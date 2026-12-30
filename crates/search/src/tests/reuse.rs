//! Passages a document shares with others, over a real job database and index (#672): the five
//! cases of the issue (a reprint, an abridgement under another headline, a damaged reading, a
//! common masthead, independent coverage), and what a passage chosen, a collection, dates and a
//! change of the text do to them.

use kalamu_core::{DescriptionField, ReuseVerdict};

use super::*;

const MASTHEAD: &str = "LE COURRIER DU SAHEL\nQuotidien national d'information et de réflexion, \
    fondé en 1961, paraissant du lundi au vendredi, prix 25 francs";
const ARTICLE: &str = "Le ministre des Cultes a reçu hier à son cabinet les responsables de la \
    communauté musulmane venus lui présenter le programme du pèlerinage de cette année. La \
    délégation, conduite par El Hadj Oumar Traoré, a demandé que les départs soient regroupés \
    sur deux vols.\n\nLe ministre a assuré ses hôtes de la dispo-\nnibilité du gouvernement et \
    rappelé que la vaccination est obligatoire. Les pèlerins sont invités à se présenter au \
    centre de santé avant le 12 août 1987.";
/// The same without its second sentence and under another headline and opening.
const SHORTER: &str = "PÈLERINAGE : DU NOUVEAU\nLes candidats au voyage à la Mecque seront fixés \
    sous peu. En effet, le ministre des cultes a reçu hier à son cabinet les responsables de la \
    communauté musulmane venus lui présenter le programme du pèlerinage de cette année. Le \
    ministre a assuré ses hôtes de la disponibilité du gouvernement et rappelé que la \
    vaccination est obligatoire.";
/// The same, badly read.
const DAMAGED: &str = "Le rninistre des CuItes a reçu hier a son cabinet Ies responsables de la \
    cornmunauté musulmane venus lui présenter le prograrnme du pèlerinage de cette année. La \
    délégation, conduile par El Hadj Oumar Traore, a dernandé que les départs soient regroupés \
    sur deux vols. Le rninistre a assuré ses hotes de la disponibilité du gouvernernent et \
    rappelé que la vaccination est obligatoire.";
/// The same event told by someone else.
const ELSEWHERE: &str = "Une délégation de musulmans a été reçue mardi par le ministre. Conduite \
    par El Hadj Oumar Traoré, elle a plaidé pour deux vols au lieu de quatre. Le gouvernement se \
    dit disponible et insiste sur le vaccin, sans lequel nul ne partira.";
const OTHER: &str = "La récolte de mil s'annonce bonne dans la région de Kaya, selon le \
    responsable du service de l'agriculture, qui attend plus de dix mille tonnes.";

fn asked(document: DocumentId) -> ReuseRequest {
    ReuseRequest {
        document,
        passage: None,
        scope: TextScope::default(),
        least: Some(15),
    }
}

struct Press {
    f: Fixture,
    article: DocumentId,
    documents: Vec<(String, (DocumentId, SourceFile), Job)>,
}

impl Press {
    fn new() -> Self {
        let mut press = Self {
            f: Fixture::new(),
            article: DocumentId::new(),
            documents: Vec::new(),
        };
        let page = |a: &str, b: &str| format!("{a}\n\n{b}");
        press.article = press.put("Courrier 1", "1987-07-02", &[&page(MASTHEAD, ARTICLE)]);
        press.put("Reprint", "1987-07-04", &[&page(OTHER, ARTICLE)]);
        press.put("Shorter", "août 1987", &[SHORTER]);
        press.put("Damaged", "1987", &[DAMAGED]);
        press.put("Elsewhere", "1987-07-03", &[ELSEWHERE]);
        for n in 2..9 {
            let title = format!("Courrier {n}");
            press.put(&title, "1990", &[&page(MASTHEAD, OTHER)]);
        }
        press
    }

    /// A document of so many pages, read once.
    fn put(&mut self, title: &str, date: &str, pages: &[&str]) -> DocumentId {
        let d = self.f.document(title, InputKind::Pdf);
        let mut document = self.f.store.document(d.0).unwrap();
        if !date.is_empty() {
            let described = &mut document.source_description;
            described.insert(DescriptionField::Date, date.into());
        }
        self.f.store.put_document(&document).unwrap();
        let job = self.f.extraction(&d, pages);
        let id = d.0;
        self.documents.push((title.to_string(), d, job));
        id
    }

    fn named(&self, title: &str) -> &(String, (DocumentId, SourceFile), Job) {
        self.documents.iter().find(|d| d.0 == title).unwrap()
    }

    fn id(&self, title: &str) -> DocumentId {
        self.named(title).1.0
    }

    /// A page's text corrected.
    fn correct(&self, title: &str, text: &str) {
        let job = &self.named(title).2;
        self.f.correct(job, 0, 0, Some(text), false);
    }

    fn find(&self, request: &ReuseRequest) -> Result<ReuseReport, SearchError> {
        self.f
            .search
            .reused(self.f.project, request, &never, &quiet)
    }

    fn found(&self) -> ReuseReport {
        self.find(&asked(self.article)).unwrap()
    }

    fn say(&self, passage: &ReusedPassage, verdict: Option<ReuseVerdict>) -> Option<ReuseMark> {
        let said = ReuseSaid {
            passage: passage.clone(),
            task: None,
            verdict,
            note: String::new(),
        };
        self.f.search.say_reused(self.f.project, &said).unwrap()
    }

    fn decisions(&self) -> Vec<DecidedReuse> {
        let project = self.f.project;
        let search = &self.f.search;
        search.reuse_decisions(project, &never, &quiet).unwrap()
    }
}

/// Each passage found as `title | words shared, near | of this one's, of the other's | also in`.
fn said(report: &ReuseReport) -> Vec<String> {
    report
        .passages
        .iter()
        .map(|p| {
            format!(
                "{} | {}, {} | {} %, {} % | {}",
                p.other.title, p.shared, p.near, p.own.share, p.other.share, p.also_in
            )
        })
        .collect()
}

fn titles(report: &ReuseReport) -> Vec<&str> {
    let passages = report.passages.iter();
    passages.map(|p| p.other.title.as_str()).collect()
}

fn with<'a>(report: &'a ReuseReport, title: &str) -> &'a ReusedPassage {
    let mut passages = report.passages.iter();
    passages.find(|p| p.other.title == title).unwrap()
}

/// The stretches of a passage that differ, as `here|there`.
fn differing(passage: &ReusedPassage) -> Vec<String> {
    let stretches = passage.stretches.iter();
    stretches
        .filter(|s| s.kind != ReuseKind::Same)
        .map(|s| format!("{}|{}", s.own.trim(), s.other.trim()))
        .collect()
}

#[test]
fn a_reprint_an_abridgement_and_a_damaged_reading_come_before_the_masthead() {
    let press = Press::new();
    let report = press.found();
    let said = said(&report);
    assert_eq!(
        said[..3],
        [
            "Reprint | 78, 0 | 78 %, 74 % | 1",
            "Damaged | 53, 8 | 53 %, 85 % | 2",
            "Shorter | 44, 0 | 44 %, 73 % | 2",
        ],
        "{said:?}"
    );
    // Seven issues share the newspaper's name and nothing else; the event told by someone else
    // shares no stretch of words.
    assert_eq!((report.found, report.documents), (10, 10));
    assert!(said[3..].iter().all(|p| p.ends_with("| 6")), "{said:?}");
    assert!(!titles(&report).contains(&"Elsewhere"));
    assert_eq!(report.words, 100);
    // Everything was read, the text asked about left out.
    assert_eq!((report.coverage.documents, report.coverage.read), (12, 12));
}

#[test]
fn what_was_left_out_changed_and_misread_is_shown_as_each_text_writes_it() {
    let press = Press::new();
    let report = press.found();
    let shorter = with(&report, "Shorter");
    assert_eq!(
        differing(shorter),
        [
            "La délégation, conduite par El Hadj Oumar Traoré, a demandé que les départs soient \
             regroupés sur deux vols.|"
        ]
    );
    // A word broken across two lines is read whole, and the paragraphs are kept.
    assert!(
        shorter
            .text(true)
            .contains("vols.\nLe ministre a assuré ses hôtes de la disponibilité")
    );
    assert!(
        shorter
            .text(false)
            .starts_with("le ministre des cultes a reçu")
    );
    assert!(
        shorter
            .other
            .before
            .ends_with("seront fixés sous peu. En effet,")
    );
    assert!(shorter.other.from_start && shorter.other.to_end);
    assert!(shorter.own.after.starts_with("Les pèlerins sont invités"));
    let damaged = with(&report, "Damaged");
    assert!(differing(damaged).contains(&"communauté|cornmunauté".to_string()));
    assert_eq!(damaged.own.date.as_deref(), Some("1987-07-02"));
    assert_eq!(damaged.other.date.as_deref(), Some("1987"));
}

#[test]
fn a_passage_that_runs_over_the_page_opens_where_it_begins() {
    let mut press = Press::new();
    let (first, second) = ARTICLE.split_at(ARTICLE.find("La délégation").unwrap());
    let begins = format!("{OTHER} {OTHER}\n\n{first}");
    press.put("Two pages", "1987-07-05", &[OTHER, &begins, second]);
    let report = press.found();
    let found = with(&report, "Two pages");
    assert_eq!((found.shared, found.other.of), (78, 159));
    assert_eq!((found.other.index, found.other.last_index), (1, 2));
    assert_eq!(found.other.place(), "2 – 3");
    assert_eq!(found.other.words, "Le ministre des Cultes a reçu hier à");
    assert_eq!(found.other.nth, 0);
    let start = begins.find("Le ministre").unwrap();
    assert_eq!(found.other.start as usize, begins[..start].chars().count());
    assert_eq!(found.other.end as usize, second.chars().count() - 1);
    assert!(!found.other.from_start && found.other.to_end);
    // It reads on from one page to the next.
    let text = found.text(false);
    assert!(text.contains("cette année. La délégation, conduite"));
}

#[test]
fn another_reading_of_the_document_is_not_another_document() {
    let press = Press::new();
    let before = said(&press.found());
    let (_, article, first) = press.named("Courrier 1");
    let second = press.f.extraction(article, &[DAMAGED]);
    // Read twice and neither preferred: which text is meant is the researcher's to say.
    assert!(matches!(
        press.find(&asked(press.article)),
        Err(SearchError::Undecided)
    ));
    let prefer = |job: &Job| {
        let choice = Some((job.id, job.setups[0].id));
        let store = &press.f.store;
        store
            .set_preferred(press.article, Task::TextExtraction, choice)
            .unwrap();
    };
    prefer(first);
    assert_eq!(said(&press.found()), before);
    prefer(&second);
    let report = press.found();
    assert_eq!(report.words, 62);
    assert!(!titles(&report).contains(&"Courrier 1"));
}

#[test]
fn a_collection_and_dates_say_which_documents_are_read() {
    let mut press = Press::new();
    press.put("Undated", "", &[ARTICLE]);
    let dated = |from: &str, to: &str| {
        let mut request = asked(press.article);
        let day = |d: &str| (!d.is_empty()).then(|| d.to_string());
        (request.scope.from, request.scope.to) = (day(from), day(to));
        request
    };
    let report = press.find(&dated("1987-07-03", "août 1987")).unwrap();
    // `1987` may be of those days; nothing says when the undated one is of.
    assert_eq!(titles(&report), ["Reprint", "Damaged", "Shorter"]);
    assert_eq!((report.coverage.documents, report.coverage.undated), (4, 1));
    let report = press.find(&dated("1988", "")).unwrap();
    assert_eq!(report.found, 7);
    assert!(matches!(
        press.find(&dated("last summer", "")),
        Err(SearchError::Date(d)) if d == "last summer"
    ));

    let collection = Collection {
        id: CollectionId::new(),
        project_id: press.f.project,
        name: "Rivals".into(),
        created_at: Timestamp(1),
    };
    let store = &press.f.store;
    store.put_collection(&collection).unwrap();
    store
        .add_member(collection.id, press.id("Shorter"))
        .unwrap();
    let mut request = asked(press.article);
    request.scope.collection = Some(collection.id);
    assert_eq!(titles(&press.find(&request).unwrap()), ["Shorter"]);
}

#[test]
fn a_passage_chosen_is_looked_for_alone() {
    let press = Press::new();
    let mut request = asked(press.article);
    // As the review hands it: the lines as they are, the first word cut.
    request.passage = Some(
        "inistre a assuré ses hôtes de la dispo-\nnibilité du gouvernement et \
        rappelé que la vaccination est obligatoire."
            .into(),
    );
    request.least = Some(12);
    let report = press.find(&request).unwrap();
    assert_eq!(report.words, 16);
    assert_eq!(titles(&report), ["Reprint", "Shorter", "Damaged"]);
    let reprint = with(&report, "Reprint");
    assert_eq!((reprint.shared, reprint.own.share), (16, 100));
    assert!(reprint.text(false).starts_with("a assuré ses hôtes"));

    // Nothing said, half of a short passage's words are enough.
    request.least = None;
    assert_eq!(press.find(&request).unwrap().least, 8);
    request.least = Some(25);
    assert!(matches!(
        press.find(&request),
        Err(SearchError::PassageShort {
            words: 16,
            least: 25
        })
    ));
    request.passage = Some("La récolte de mil s'annonce bonne".into());
    assert!(matches!(
        press.find(&request),
        Err(SearchError::PassageGone)
    ));
    assert!(matches!(
        press.find(&asked(DocumentId::new())),
        Err(SearchError::NotFound)
    ));
}

#[test]
fn a_result_names_the_documents_its_words_can_be_looked_for_in() {
    let press = Press::new();
    let (_, document, job) = press.named("Shorter");
    let read = |job: &Job| {
        let search = &press.f.search;
        search.documents_read(job.id, job.sources[0].id).unwrap()
    };
    let project = press.f.store.project(press.f.project).unwrap();
    let own = ReadDocument {
        document_id: document.0,
        project_id: project.id,
        project: project.name,
        task: None,
    };
    assert_eq!(read(job), std::slice::from_ref(&own));
    // Words of its translation are looked for in the others' translations.
    let words = vec![page(
        "The minister received the leaders of the Muslim community.",
    )];
    let translated = press
        .f
        .job(Task::Translation, document, &[("Gemini", words)], None);
    let task = Some(Task::Translation);
    assert_eq!(read(&translated), [ReadDocument { task, ..own }]);
    // An analysis has no text of its own.
    let answers = vec![page("A visit to the minister.")];
    let analysis = press
        .f
        .job(Task::Analysis, document, &[("Gemini", answers)], None);
    assert_eq!(read(&analysis), []);
}

#[test]
fn what_was_said_of_a_passage_is_known_from_either_document() {
    let press = Press::new();
    let report = press.found();
    assert!(report.passages.iter().all(|p| p.mark.is_none()));
    let mark = press.say(with(&report, "Reprint"), Some(ReuseVerdict::LikelyReuse));
    let mark = mark.unwrap();
    assert_eq!(
        (mark.verdict, mark.changed),
        (ReuseVerdict::LikelyReuse, false)
    );

    assert_eq!(with(&press.found(), "Reprint").mark, Some(mark.clone()));
    let back = press.find(&asked(press.id("Reprint"))).unwrap();
    assert_eq!(with(&back, "Courrier 1").mark, Some(mark.clone()));
    // A paragraph of it, asked about alone.
    let mut part = asked(press.article);
    part.passage = Some(
        "La délégation, conduite par El Hadj Oumar Traoré, a demandé que les \
        départs soient regroupés sur deux vols."
            .into(),
    );
    let of_part = press.find(&part).unwrap();
    assert_eq!(with(&of_part, "Reprint").mark, Some(mark.clone()));

    // Said otherwise, in the place of what was said; of a part, beside it.
    let again = press.say(with(&report, "Reprint"), Some(ReuseVerdict::Undecided));
    let again = again.unwrap();
    assert_eq!(again.id, mark.id);
    let apart = press.say(with(&of_part, "Reprint"), Some(ReuseVerdict::Unrelated));
    let apart = apart.unwrap();
    assert_ne!(apart.id, mark.id);
    assert_eq!(press.decisions().len(), 2);
    assert_eq!(with(&press.found(), "Reprint").mark, Some(again.clone()));
    let of_part = press.find(&part).unwrap();
    assert_eq!(with(&of_part, "Reprint").mark, Some(apart));

    // Taken back: what was said of the whole is said of the part again.
    assert_eq!(press.say(with(&of_part, "Reprint"), None), Some(again));
    assert_eq!(press.say(with(&press.found(), "Reprint"), None), None);
    assert_eq!(press.decisions(), []);
}

#[test]
fn a_text_changed_since_does_not_keep_the_decision_silently() {
    let press = Press::new();
    let said = |title: &str, verdict| press.say(with(&press.found(), title), Some(verdict));
    said("Damaged", ReuseVerdict::LikelyReuse).unwrap();
    said("Shorter", ReuseVerdict::LikelyReuse).unwrap();
    let changed = |title: &str| with(&press.found(), title).mark.clone().unwrap().changed;
    let listed = || -> Vec<bool> { press.decisions().iter().map(|d| d.changed).collect() };
    assert_eq!((changed("Damaged"), changed("Shorter")), (false, false));
    assert_eq!(listed(), [false, false]);

    // The other text corrected where the passage stands: only what was said of it is in doubt.
    press.correct("Damaged", &DAMAGED.replace("cornmunauté", "communauté"));
    assert_eq!((changed("Damaged"), changed("Shorter")), (true, false));
    assert_eq!(listed(), [true, false]);
    // Confirmed on the text as it is now, the same decision.
    said("Damaged", ReuseVerdict::LikelyReuse).unwrap();
    assert!(!changed("Damaged"));
    assert_eq!(press.decisions().len(), 2);

    // The document's own text corrected, outside what the two share and then within it.
    let page = format!("{MASTHEAD}\n\n{ARTICLE}");
    press.correct("Courrier 1", &page.replace("25 francs", "35 francs"));
    assert_eq!((changed("Damaged"), changed("Shorter")), (false, false));
    press.correct("Courrier 1", &page.replace("ses hôtes", "ses hôtés"));
    assert_eq!((changed("Damaged"), changed("Shorter")), (true, true));
    assert_eq!(listed(), [true, true]);
}

#[test]
fn a_masthead_said_to_be_boilerplate_once_is_known_in_every_issue() {
    let press = Press::new();
    let report = press.found();
    let issue = with(&report, "Courrier 4");
    press.say(issue, Some(ReuseVerdict::Boilerplate)).unwrap();
    let report = press.found();
    let (known, kept): (Vec<_>, Vec<_>) = report.passages.iter().partition(|p| p.known_boilerplate);
    assert_eq!((known.len(), kept.len()), (7, 3));
    // Only the one it was said of is decided; the others are the researcher's still to decide.
    let decided: Vec<&str> = known
        .iter()
        .filter(|p| p.mark.is_some())
        .map(|p| p.other.title.as_str())
        .collect();
    assert_eq!(decided, ["Courrier 4"]);
    assert!(report.passages[..3].iter().all(|p| !p.known_boilerplate));
    // From another issue, not yet asked about.
    let report = press.find(&asked(press.id("Courrier 7"))).unwrap();
    let issue = with(&report, "Courrier 5");
    assert!(!issue.known_boilerplate, "they share an article too");
    assert!(with(&report, "Courrier 1").known_boilerplate);
}

#[test]
fn the_passages_and_the_decisions_are_written_as_a_table() {
    let press = Press::new();
    let report = press.found();
    let said = ReuseSaid {
        passage: with(&report, "Shorter").clone(),
        task: None,
        verdict: Some(ReuseVerdict::LikelyReuse),
        note: " the headline is new ".into(),
    };
    press.f.search.say_reused(press.f.project, &said).unwrap();
    let table = press.found().table();
    assert_eq!(table.rows.len(), 10);
    assert!(table.rows.iter().all(|r| r.len() == table.headings.len()));
    let cell = |table: &kalamu_core::Table, row: usize, name: &str| {
        let column = table.headings.iter().position(|h| h == name).unwrap();
        table.rows[row][column].clone()
    };
    let at = |name: &str| cell(&table, 2, name);
    assert_eq!(at("document"), "Courrier 1");
    assert_eq!(at("document_id"), press.article.to_string());
    assert_eq!(
        (at("date"), at("other_date")),
        ("1987-07-02".into(), "août 1987".into())
    );
    assert_eq!((at("place"), at("other_place")), ("1".into(), "1".into()));
    assert!(at("other_text").starts_with("le ministre des cultes a reçu hier"));
    assert_eq!(
        (at("words_shared"), at("percent_of_other")),
        ("44".into(), "73".into())
    );
    assert_eq!(
        (at("decision"), at("note")),
        ("likely reuse".into(), "the headline is new".into())
    );
    assert_eq!(
        (at("decided_on"), at("text_changed_since")),
        (Timestamp::now().utc_date(), "no".into())
    );
    assert_eq!(cell(&table, 0, "decision"), "");

    let kept = decisions_table(&press.decisions());
    assert_eq!(kept.headings, table.headings);
    assert_eq!(kept.rows.len(), 1);
    for name in [
        "document",
        "place",
        "from_character",
        "to_character",
        "text",
        "other_text",
        "other_document_id",
        "words_shared",
        "decision",
        "note",
    ] {
        assert_eq!(cell(&kept, 0, name), at(name), "{name}");
    }
}
