//! The concordance over a real job database and index (#479).

use kalamu_core::DescriptionField;
use kalamu_core::dated::TimeStep;

use super::*;

fn asked(query: &str) -> ConcordanceRequest {
    ConcordanceRequest {
        query: query.into(),
        near: None,
        any_accent: false,
        case: false,
        old_spelling: false,
        context: 3,
        order: LineOrder::Document,
        scope: TextScope::default(),
    }
}

impl Fixture {
    fn lines(&self, request: &ConcordanceRequest) -> Concordance {
        self.search
            .concordance(self.project, request, Some(MAX_LINES), &never, &quiet)
            .unwrap()
    }

    fn dated(&self, document: &(DocumentId, SourceFile), date: &str) {
        let mut stored = self.store.document(document.0).unwrap();
        stored
            .source_description
            .insert(DescriptionField::Date, date.into());
        self.store.put_document(&stored).unwrap();
    }
}

/// Every line, as `title | place | before [words] after`.
fn said(c: &Concordance) -> Vec<String> {
    c.lines
        .iter()
        .map(|l| {
            format!(
                "{} | {} | {} [{}] {}",
                l.title,
                l.piece.label(),
                l.before,
                l.words,
                l.after
            )
        })
        .collect()
}

fn words(c: &Concordance) -> Vec<&str> {
    c.lines.iter().map(|l| l.words.as_str()).collect()
}

#[test]
fn every_occurrence_is_listed_once_with_the_words_around_it() {
    let f = Fixture::new();
    let a = f.document("Le Musulman 12", InputKind::Pdf);
    let b = f.document("Le Musulman 13", InputKind::Pdf);
    f.extraction(
        &a,
        &[
            "La laïcité de l'État, dit-il.\nUne laïcité ouverte.",
            "Rien ici.",
        ],
    );
    f.extraction(&b, &["Les laïcités, au pluriel; la Laïcité encore."]);
    let found = f.lines(&asked("laïcité"));
    assert_eq!(
        said(&found),
        [
            "Le Musulman 12 | 1 | La [laïcité] de l'État",
            "Le Musulman 12 | 1 | dit-il. Une [laïcité] ouverte.",
            "Le Musulman 13 | 1 | au pluriel; la [Laïcité] encore.",
        ]
    );
    assert_eq!(found.total, 3);
    // The second is the second the review finds.
    assert_eq!(
        found.lines.iter().map(|l| l.nth).collect::<Vec<_>>(),
        [0, 1, 1]
    );
    // A star, a phrase, and words near each other.
    assert_eq!(f.lines(&asked("laïcit*")).total, 4);
    assert_eq!(
        words(&f.lines(&asked("laïcité * l'État"))),
        ["laïcité de l'État"]
    );
    let near = ConcordanceRequest {
        near: Some(3),
        ..asked("une État")
    };
    assert_eq!(words(&f.lines(&near)), ["État, dit-il. Une"]);
    let far = ConcordanceRequest {
        near: Some(1),
        ..near
    };
    assert_eq!(f.lines(&far).total, 0);
    assert_eq!(f.lines(&asked("rien OR plur*")).total, 2);
    // Found as a word, never inside one, and words the search cannot look for are.
    assert_eq!(f.lines(&asked("cité")).total, 0);
    assert_eq!(words(&f.lines(&asked("l"))), ["l"]);
}

#[test]
fn accents_and_capitals_count_when_asked() {
    let f = Fixture::new();
    let a = f.document("Presse", InputKind::Pdf);
    f.extraction(
        &a,
        &[
            "L'élève et l'Élève, puis ELEVE.",
            "قال الشَّيْخُ إن الشيخ بالمسجد",
        ],
    );
    assert_eq!(words(&f.lines(&asked("élève"))), ["élève", "Élève"]);
    assert_eq!(words(&f.lines(&asked("eleve"))), ["ELEVE"]);
    let any = ConcordanceRequest {
        any_accent: true,
        ..asked("eleve")
    };
    assert_eq!(f.lines(&any).total, 3);
    let case = ConcordanceRequest {
        case: true,
        ..asked("Élève")
    };
    assert_eq!(words(&f.lines(&case)), ["Élève"]);
    // Vowel marks never tell two words apart, and a star finds a word behind its article.
    assert_eq!(words(&f.lines(&asked("الشيخ"))), ["الشَّيْخُ", "الشيخ"]);
    assert_eq!(f.lines(&asked("مسجد")).total, 0);
    assert_eq!(words(&f.lines(&asked("*مسجد"))), ["بالمسجد"]);
}

#[test]
fn a_word_is_counted_however_its_letters_are_drawn() {
    let f = Fixture::new();
    let a = f.document("Presse", InputKind::Pdf);
    f.extraction(
        &a,
        &[
            "الشيخ ﻣﺤﻤﺪ ومحمد ومـحـمـد",
            "محمد في الإســلام؛ au XIXᵉ siècle",
        ],
    );
    assert_eq!(words(&f.lines(&asked("محمد"))), ["ﻣﺤﻤﺪ", "محمد"]);
    assert_eq!(
        words(&f.lines(&asked("*محمد"))),
        ["ﻣﺤﻤﺪ", "ومحمد", "ومـحـمـد", "محمد"]
    );
    assert_eq!(words(&f.lines(&asked("الإسلام"))), ["الإســلام"]);
    assert_eq!(words(&f.lines(&asked("XIXe siècle"))), ["XIXᵉ siècle"]);
}

#[test]
fn early_print_and_broken_words_are_read_as_one_when_asked() {
    let f = Fixture::new();
    let a = f.document("Relation", InputKind::Pdf);
    f.extraction(&a, &["Le Roy de l'vniuers; vn vni-\nuers de iustice."]);
    assert_eq!(f.lines(&asked("univers")).total, 0);
    let old = ConcordanceRequest {
        old_spelling: true,
        ..asked("univers")
    };
    assert_eq!(words(&f.lines(&old)), ["vniuers", "vni- uers"]);
}

#[test]
fn rates_follow_a_correction_and_the_documents_dates() {
    let f = Fixture::new();
    let a = f.document("A", InputKind::Pdf);
    let b = f.document("B", InputKind::Pdf);
    let c = f.document("C", InputKind::Pdf);
    let job = f.extraction(&a, &["un imam parle ici"]);
    f.extraction(&b, &["imam imam"]);
    f.extraction(&c, &["sans rien d'autre"]);
    f.dated(&a, "5 mars 1957");
    f.dated(&b, "1951-1955");
    let found = f.lines(&asked("imam"));
    assert_eq!((found.total, found.words), (3, 10));
    let rates = |c: &Concordance| -> Vec<(String, u32, f64)> {
        c.documents
            .iter()
            .map(|d| (d.title.clone(), d.count, d.rate))
            .collect()
    };
    assert_eq!(
        rates(&found),
        [("B".into(), 2, 10_000.0), ("A".into(), 1, 2_500.0)]
    );
    // The range is in no year, and in one decade; a document with no date is counted apart.
    let bars = |c: &TermChart| -> Vec<(i32, u32, u64)> {
        c.bars
            .iter()
            .map(|b| (b.start, b.count.count, b.count.words))
            .collect()
    };
    assert_eq!(bars(&found.by_year), [(1957, 1, 4)]);
    assert_eq!(found.by_year.outside.documents, 2);
    assert_eq!(bars(&found.by_decade), [(1950, 3, 6)]);
    assert_eq!(found.by_decade.outside.count, 0);
    assert_eq!(TimeStep::Decade.start(1957), 1950);

    f.correct(&job, 0, 0, Some("un imam"), true);
    let found = f.lines(&asked("imam"));
    assert_eq!(rates(&found)[1], ("A".into(), 1, 5_000.0));
    let reviewed = ConcordanceRequest {
        scope: TextScope {
            review: ReviewFilter::Reviewed,
            ..TextScope::default()
        },
        ..asked("imam")
    };
    let found = f.lines(&reviewed);
    assert_eq!((found.total, found.words), (1, 2));
}

#[test]
fn one_reading_is_counted_and_none_is_chosen_for_the_researcher() {
    let f = Fixture::new();
    let a = f.document("A", InputKind::Pdf);
    let job = f.job(
        Task::TextExtraction,
        &a,
        &[
            ("one", vec![page("un imam")]),
            ("two", vec![page("deux imam imam")]),
        ],
        None,
    );
    let found = f.lines(&asked("imam"));
    assert_eq!(found.total, 0);
    assert_eq!(found.coverage.undecided[0].title, "A");
    f.store
        .set_preferred(a.0, Task::TextExtraction, Some((job.id, job.setups[1].id)))
        .unwrap();
    let found = f.lines(&asked("imam"));
    assert_eq!((found.total, found.coverage.read), (2, 1));
    // The correction of a page stands for it, its translation only when asked for.
    f.job(
        Task::Translation,
        &a,
        &[("en", vec![page("an imam")])],
        None,
    );
    assert_eq!(f.lines(&asked("imam")).total, 2);
    let translated = ConcordanceRequest {
        scope: TextScope {
            task: Some(Task::Translation),
            ..TextScope::default()
        },
        ..asked("imam")
    };
    assert_eq!(f.lines(&translated).total, 1);
}

#[test]
fn a_long_document_does_not_fill_the_list_and_is_counted_whole() {
    let f = Fixture::new();
    let long = f.document("A long", InputKind::Pdf);
    let short = f.document("B short", InputKind::Pdf);
    f.extraction(
        &long,
        &["imam un", "imam deux", "imam trois", "imam quatre"],
    );
    f.extraction(&short, &["imam cinq", "imam six"]);
    let found = f
        .search
        .concordance(f.project, &asked("imam"), Some(4), &never, &quiet)
        .unwrap();
    assert_eq!(found.total, 6);
    let after: Vec<&str> = found.lines.iter().map(|l| l.after.as_str()).collect();
    assert_eq!(after, ["un", "deux", "cinq", "six"]);
    let ordered = ConcordanceRequest {
        order: LineOrder::After,
        ..asked("imam")
    };
    let after: Vec<String> = f
        .lines(&ordered)
        .lines
        .into_iter()
        .map(|l| l.after)
        .collect();
    assert_eq!(after, ["cinq", "deux", "quatre", "six", "trois", "un"]);
}

#[test]
fn the_word_before_orders_the_lines_from_the_nearest() {
    let f = Fixture::new();
    let a = f.document("A", InputKind::Pdf);
    f.extraction(&a, &["le grand imam. Un imam. Du petit imam"]);
    let ordered = ConcordanceRequest {
        order: LineOrder::Before,
        context: 1,
        ..asked("imam")
    };
    let before: Vec<String> = f
        .lines(&ordered)
        .lines
        .into_iter()
        .map(|l| l.before)
        .collect();
    assert_eq!(before, ["grand", "petit", "Un"]);
}

#[test]
fn a_recordings_line_gives_its_time() {
    let f = Fixture::new();
    let a = f.document("Entretien", InputKind::Audio);
    let line = |start_ms, text: &str| Segment {
        start_ms,
        end_ms: start_ms + 1000,
        text: text.into(),
        speaker: None,
        cue: None,
    };
    f.job(
        Task::AudioTranscription,
        &a,
        &[(
            "w",
            vec![Read {
                piece: Some(PieceRef::Segment {
                    index: 0,
                    start_ms: 60_000,
                    end_ms: 120_000,
                }),
                text: "Un imam.\nL'autre imam.".into(),
                segments: vec![line(0, "Un imam."), line(5_000, "L'autre imam.")],
                ..Read::default()
            }],
        )],
        None,
    );
    let found = f.lines(&asked("imam"));
    let at: Vec<Option<u64>> = found.lines.iter().map(|l| l.at_ms).collect();
    assert_eq!(at, [Some(60_000), Some(65_000)]);
    assert_eq!(found.lines_table().rows[1][2], "1:05");
}

/// A table a model wrote in HTML: its tags are not found, not counted and not shown, and the
/// words of two cells stand beside each other.
#[test]
fn the_tags_of_a_table_are_no_words() {
    let f = Fixture::new();
    let a = f.document("Registre", InputKind::Pdf);
    let page = "Table 2\n<table><tr><td>Kayes</td><td>12 écoles</td></tr>\n\
                <tr><td colspan=\"2\">Kayes et Ségou</td></tr></table>";
    f.extraction(&a, &[page, page]);
    let found = f.lines(&asked("kayes"));
    assert_eq!(
        said(&found)[..2],
        [
            "Registre | 1 | Table 2 [Kayes] 12 écoles Kayes",
            "Registre | 1 | Kayes 12 écoles [Kayes] et Ségou",
        ]
    );
    assert_eq!((found.lines[1].nth, found.words), (1, 16));
    assert!(found.company.iter().all(|c| c.word != "td"));
    assert_eq!(f.lines(&asked("table")).total, 2);
    assert_eq!(f.lines(&asked("td")).total, 0);
    let page = "<table><tr><td>Gao &amp; Ansongo</td><td>caf&#233;s</td></tr></table>";
    let b = f.document("Relevé", InputKind::Pdf);
    f.extraction(&b, &[page]);
    let found = f.lines(&asked("cafés"));
    assert_eq!(said(&found), ["Relevé | 1 | Gao & Ansongo [cafés] "]);
    assert_eq!(f.lines(&asked("amp")).total, 0);
    assert_eq!(
        listed(&f.find(&request("table"))),
        ["Registre | 1 | 0 | Table", "Registre | 2 | 0 | Table"]
    );
    assert!(listed(&f.find(&request("td"))).is_empty());
    let view = f.find(&request("12 ecoles kayes"));
    let hit = &view.documents[0].results[0].hits[0];
    assert_eq!(
        (hit.before.as_str(), hit.words.as_str(), hit.after.as_str()),
        ("Table 2 Kayes ", "12 écoles Kayes", " et Ségou")
    );
}

#[test]
fn the_words_that_keep_it_company_are_those_more_frequent_near_it() {
    let f = Fixture::new();
    let a = f.document("A", InputKind::Pdf);
    let filler = "de la ville et de la region ".repeat(8);
    let text = format!("{filler} le grand imam de la ville {filler}");
    f.extraction(&a, &[&text, &text, &text]);
    let company = f.lines(&asked("imam")).company;
    assert_eq!(company[0].word, "grand");
    assert_eq!((company[0].near, company[0].times), (3, None));
    assert!(company.iter().all(|c| c.word != "imam"));
}

#[test]
fn a_question_without_a_word_is_refused() {
    let f = Fixture::new();
    for query in ["", " , ", "*", "* *"] {
        let asked = f
            .search
            .concordance(f.project, &asked(query), None, &never, &quiet);
        assert!(matches!(asked, Err(SearchError::NoWord)), "{query}");
    }
}
