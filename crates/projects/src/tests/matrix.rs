//! The comparison table (#675) over the publications of a literature review ([`review`]). Every
//! count is of the documents selected, nothing absent is taken for an answer, and the two files
//! join by the document whatever its citation key.

use std::collections::{BTreeMap, HashSet};

use kalamu_core::Table;

use super::*;
use crate::{
    AnswerMatrix, MatrixAnswer, MatrixAsk, MatrixCell, MatrixColumns, MatrixDecision, MatrixFilter,
    MatrixOrder, MatrixReading, MatrixRow, MatrixState,
};

pub(super) mod review;

use review::{FILES, FLASH, PRO, Review, cited, review, says, source_named, words};

fn row<'a>(matrix: &'a AnswerMatrix, title: &str) -> &'a MatrixRow {
    let row = matrix.rows.iter().find(|r| r.title == title);
    row.unwrap_or_else(|| panic!("no row for {title}"))
}

fn reading<'a>(matrix: &'a AnswerMatrix, title: &str) -> &'a MatrixReading {
    &row(matrix, title).readings[0]
}

fn titles(matrix: &AnswerMatrix) -> Vec<&str> {
    matrix.rows.iter().map(|r| r.title.as_str()).collect()
}

#[test]
fn every_document_kept_has_its_row_and_the_counts_are_theirs() {
    let review = review();
    let matrix = review.shown(&review.ask());
    assert_eq!(
        matrix.decision,
        MatrixDecision::Kept,
        "those kept, when any is"
    );
    let decisions = matrix.decisions;
    assert_eq!(
        (
            decisions.all,
            decisions.kept,
            decisions.set_aside,
            decisions.undecided
        ),
        (14, 12, 1, 1)
    );
    assert_eq!(matrix.selected, 12);
    assert_eq!(matrix.rows.len(), 12);
    assert_eq!(
        matrix.analyses.len(),
        1,
        "two versions of one prompt are one analysis"
    );

    let analysis = &matrix.analyses[0];
    assert_eq!(analysis.name, "Evidence for the review");
    assert_eq!(
        Some(&analysis.job_id),
        review.jobs.last(),
        "the newest job that asked it"
    );
    let c = analysis.counts;
    assert_eq!(matrix.states, c, "the one analysis shown says them all");
    assert_eq!(c.documents, 12);
    assert_eq!(
        (c.read, c.to_choose, c.waiting, c.failed, c.not_read),
        (8, 1, 1, 1, 1)
    );
    assert_eq!(
        c.read + c.to_choose + c.waiting + c.failed + c.not_read,
        c.documents
    );
    assert_eq!((c.incomplete, c.earlier_version, c.changed), (1, 1, 0));
    assert_eq!((c.to_review, c.reviewed), (8, 0));
    // The versions stay apart, the newest first, each with the documents that stand under it.
    let versions: Vec<u32> = analysis.versions.iter().map(|v| v.documents).collect();
    assert_eq!(versions, [7, 1]);
    assert_eq!(analysis.versions[1].first_asked, Timestamp(1_000));
    assert_ne!(
        analysis.versions[0].fingerprint,
        analysis.versions[1].fingerprint
    );
    let kinds: Vec<(&str, bool, u32)> = analysis
        .kinds
        .iter()
        .map(|k| {
            (
                k.model.as_str(),
                k.version == analysis.versions[0].fingerprint,
                k.documents,
            )
        })
        .collect();
    assert_eq!(kinds, [(FLASH, true, 8), (PRO, true, 1), (FLASH, false, 2)]);

    // What reading them now would complete, and what an earlier version of the prompt read.
    assert_eq!(
        analysis.lacking,
        ["ly", "cisse"].map(|name| review.doc(name))
    );
    assert_eq!(analysis.outdated, [review.doc("kane")]);

    let labels: Vec<(&str, bool, u32)> = analysis
        .columns
        .iter()
        .map(|c| (c.field.label.as_str(), c.differs, c.answered))
        .collect();
    assert_eq!(
        labels,
        [
            ("Argument", true, 8),
            ("Sources", false, 8),
            ("Limits stated by the authors", false, 2),
        ],
        "the argument is worded otherwise in the two versions"
    );

    // Those set aside, those not decided on, and all of them.
    let of = |decision| {
        let ask = MatrixAsk {
            decision: Some(decision),
            ..review.ask()
        };
        review.shown(&ask).rows.len()
    };
    assert_eq!(of(MatrixDecision::SetAside), 1);
    assert_eq!(of(MatrixDecision::Undecided), 1);
    assert_eq!(of(MatrixDecision::All), 14);
}

#[test]
fn what_is_set_aside_is_never_to_be_read() {
    let review = review();
    let all = MatrixAsk {
        decision: Some(MatrixDecision::All),
        ..review.ask()
    };
    let lacks = || {
        let matrix = review.shown(&all);
        let analysis = matrix.analyses_shown().next().unwrap();
        (analysis.counts.not_read, analysis.lacking.clone())
    };
    let (not_read, before) = lacks();
    let unread = review.doc("cisse");
    assert!(before.contains(&unread));
    review
        .f
        .projects
        .decide(review.project, &[unread], Decide::SetAside, &words())
        .unwrap();
    let (still, after) = lacks();
    assert_eq!(still, not_read, "not read, as before");
    assert_eq!(after.len(), before.len() - 1);
    assert!(!after.contains(&unread), "and no longer to be");
}

#[test]
fn nothing_absent_is_taken_for_an_answer() {
    let review = review();
    let matrix = review.shown(&review.ask());
    let limits = |title: &str| reading(&matrix, title).cells.get(2).cloned();
    assert!(matches!(limits("diallo"), Some(MatrixCell::Answer { .. })));
    assert_eq!(
        limits("ba"),
        Some(MatrixCell::NoAnswer),
        "asked, with no answer"
    );
    assert_eq!(
        limits("kane"),
        Some(MatrixCell::NotAsked),
        "that version never asked it"
    );

    let states = |title: &str| reading(&matrix, title).states.clone();
    assert_eq!(states("ndiaye"), [MatrixState::Waiting]);
    assert_eq!(states("ly"), [MatrixState::Failed]);
    assert_eq!(states("cisse"), [MatrixState::NotRead]);
    for title in ["ndiaye", "ly", "cisse", "traore"] {
        assert!(limits(title).is_none(), "nothing stands for {title}");
    }
    assert_eq!(
        states("kane"),
        [
            MatrixState::Read,
            MatrixState::EarlierVersion,
            MatrixState::ToReview
        ]
    );
    // The scan's text lacks a page, and its one source is shown by no passage: said, not hidden.
    let scan = reading(&matrix, "scan");
    assert!(scan.is(MatrixState::Incomplete));
    assert_eq!(scan.missing, [3]);
    let MatrixCell::Answer { answer, .. } = &scan.cells[1] else {
        panic!("an answer with no passage is one the researcher must see");
    };
    assert_eq!(answer.value.cited().unwrap().unsupported.len(), 1);
}

#[test]
fn two_readings_are_never_mixed() {
    let review = review();
    let matrix = review.shown(&review.ask());
    // The one preferred stands; the other is there to be opened.
    let sow = reading(&matrix, "sow");
    let of = sow.of.as_ref().unwrap();
    assert_eq!((of.model.as_str(), of.preferred), (PRO, true));
    assert_eq!(sow.others.len(), 1);
    // Read twice alike, the newest stands.
    let barry = reading(&matrix, "barry");
    assert_eq!(barry.of.as_ref().unwrap().made_at, Timestamp(4_000));
    assert_eq!(barry.others[0].made_at, Timestamp(2_000));
    // Read under two versions and none preferred: the researcher is asked.
    let traore = reading(&matrix, "traore");
    assert_eq!(traore.states, [MatrixState::ToChoose]);
    assert!(traore.of.is_none() && traore.cells.is_empty());
    let versions: HashSet<&str> = traore.others.iter().map(|o| o.version.as_str()).collect();
    assert_eq!(versions.len(), 2);

    // Said once for the whole table, a kind of reading stands where none is preferred.
    let older = matrix.analyses[0].kinds[2].id.clone();
    let matrix = review.shown(&MatrixAsk {
        stands: vec![older],
        ..review.ask()
    });
    let traore = reading(&matrix, "traore");
    assert_eq!(traore.of.as_ref().unwrap().made_at, Timestamp(1_000));
    assert!(traore.is(MatrixState::EarlierVersion));
    assert_eq!(reading(&matrix, "sow").of.as_ref().unwrap().model, PRO);
    assert_eq!(
        reading(&matrix, "barry").of.as_ref().unwrap().made_at,
        Timestamp(4_000)
    );
    let c = matrix.analyses[0].counts;
    assert_eq!((c.read, c.to_choose), (9, 0));
}

#[test]
fn an_archive_used_and_one_only_cited_are_told_apart() {
    let review = review();
    let whole = review.shown(&review.ask());
    let sources = whole.analyses[0].columns[1].clone();
    let kind = format!("{}.kind", sources.id);
    let how = format!("{}.use", sources.id);
    let count = |of: &str, value: &str| {
        let found = sources
            .values
            .iter()
            .find(|v| v.of == of && v.value == value);
        found.unwrap().documents
    };
    // Seven name archives; six of them used some.
    assert_eq!(count(&kind, "Archives"), 7);
    assert_eq!(count(&how, "Used by the authors"), 6);

    let looking = |answers: &[(&str, Option<&str>)]| {
        let ask = MatrixAsk {
            filter: MatrixFilter {
                answers: answers
                    .iter()
                    .map(|(of, value)| MatrixAnswer {
                        of: (*of).into(),
                        value: value.map(String::from),
                    })
                    .collect(),
                ..MatrixFilter::default()
            },
            ..review.ask()
        };
        let matrix = review.shown(&ask);
        // The filter shows fewer documents and counts the same ones.
        assert_eq!(matrix.analyses[0].counts, whole.analyses[0].counts);
        assert_eq!(matrix.selected, 12);
        titles(&matrix)
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let archives = looking(&[(&kind, Some("Archives"))]);
    assert!(archives.contains(&"ba".to_string()));
    let used = looking(&[
        (&kind, Some("Archives")),
        (&how, Some("Used by the authors")),
    ]);
    assert_eq!(used.len(), 6);
    assert!(
        !used.contains(&"ba".to_string()),
        "it only discusses the archive"
    );
    // Interviews are only ever discussed here: the archive used beside them is not theirs.
    let interviews = [
        (kind.as_str(), Some("Interviews")),
        (&how, Some("Used by the authors")),
    ];
    assert!(looking(&interviews).is_empty());

    // Asked and without an answer; the version that never asked it is not among them.
    let limits = whole.analyses[0].columns[2].id.clone();
    let silent = looking(&[(&limits, None)]);
    assert_eq!(silent, ["ba", "barry", "haan-a", "scan", "sow"]);
}

#[test]
fn words_states_and_orders_find_documents() {
    let review = review();
    let looking = |words: &str, states: &[MatrixState], order| {
        let filter = MatrixFilter {
            words: words.into(),
            states: states.to_vec(),
            answers: Vec::new(),
        };
        let matrix = review.matrix(&review.ask()).shown(&filter, order);
        titles(&matrix)
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let title = MatrixOrder::Title;
    assert_eq!(
        looking("TRAORE", &[], title),
        ["traore"],
        "accents and capitals aside"
    );
    assert_eq!(looking("aminata", &[], title), ["diallo"], "a given name");
    assert_eq!(looking("diallo2019", &[], title), ["diallo"]);
    assert_eq!(
        looking("islands page 4", &[], title),
        ["haan-a", "haan-b"],
        "a quotation"
    );
    assert!(
        looking("islands locusts", &[], title).is_empty(),
        "every word"
    );
    let absent = [
        MatrixState::NotRead,
        MatrixState::Failed,
        MatrixState::Waiting,
    ];
    assert_eq!(looking("", &absent, title), ["cisse", "ly", "ndiaye"]);
    assert_eq!(looking("", &[MatrixState::Incomplete], title), ["scan"]);
    // Those whose author or year is not known come last, by title.
    let by_year = looking("", &[], MatrixOrder::Year);
    assert_eq!(by_year[..5], ["haan-a", "haan-b", "traore", "ba", "diallo"]);
    assert_eq!(by_year[5..7], ["barry", "cisse"]);
    let by_author = looking("", &[], MatrixOrder::Author);
    assert_eq!(
        by_author[..5],
        ["ba", "haan-a", "haan-b", "diallo", "traore"]
    );

    // A word in a column taken out of the table finds nothing.
    let argument = review.matrix(&review.ask()).analyses[0].columns[0]
        .id
        .clone();
    let ask = MatrixAsk {
        columns: MatrixColumns::But {
            columns: vec![argument],
        },
        filter: MatrixFilter {
            words: "locusts".into(),
            ..MatrixFilter::default()
        },
        ..review.ask()
    };
    assert!(review.shown(&ask).rows.is_empty());
}

/// Two analyses side by side: what each says of a document stays its own, a state is counted
/// once however many say it, and asking for it keeps as many documents as it counts.
#[test]
fn a_state_counts_the_documents_that_asking_for_it_keeps() {
    let review = review();
    let mut grid = review.second.clone();
    grid.id = JobId::new();
    grid.created_at = Timestamp(5_000);
    grid.status = JobStatus::Paused;
    grid.setups[0].id = SetupId::new();
    grid.setups[0].prompt.preset_id = Some("mine.grid".into());
    grid.sources
        .retain(|s| ["ly.pdf", "diallo.pdf"].contains(&s.file_name.as_str()));
    review.f.store.create_job(&grid).unwrap();
    let link = |job| review.f.projects.link_job(review.project, job, None);
    link(grid.id).unwrap();

    let every = review.shown(&review.ask()).analyses;
    let both = |states: Vec<MatrixState>| {
        review.shown(&MatrixAsk {
            analyses: every.iter().map(|a| a.id.clone()).collect(),
            filter: MatrixFilter {
                states,
                ..MatrixFilter::default()
            },
            ..review.ask()
        })
    };
    let whole = both(Vec::new());
    assert_eq!(whole.analyses_shown().count(), 2);
    assert_eq!(whole.states.documents, 12);
    // Two documents wait for the second analysis, one more for the first.
    let waiting: Vec<u32> = whole.analyses.iter().map(|a| a.counts.waiting).collect();
    assert_eq!((waiting, whole.states.waiting), (vec![1, 2], 3));
    // Ten are not in the second, the one the first never read among them.
    let not_read: Vec<u32> = whole.analyses.iter().map(|a| a.counts.not_read).collect();
    assert_eq!((not_read, whole.states.not_read), (vec![1, 10], 10));
    assert_eq!(whole.states.read, 8);
    for state in MatrixState::ALL {
        let kept = both(vec![state]);
        assert_eq!(kept.states, whole.states, "counted whatever is shown");
        let mut states = whole.states;
        assert_eq!(kept.rows.len() as u32, *states.of(state), "{state:?}");
    }
}

#[test]
fn a_page_of_the_table_holds_the_columns_shown_alone() {
    let review = review();
    let limits = review.matrix(&review.ask()).analyses[0].columns[2]
        .id
        .clone();
    let ask = MatrixAsk {
        columns: MatrixColumns::Only {
            columns: vec![limits],
        },
        ..review.ask()
    };
    let page = review.shown(&ask).page(3, 4);
    assert_eq!((page.selected, page.kept), (12, 12));
    let shown: Vec<&str> = page.rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(shown, ["diallo", "haan-a", "haan-b", "kane"]);
    let cells: Vec<usize> = page
        .rows
        .iter()
        .map(|r| r.readings[0].cells.len())
        .collect();
    assert_eq!(cells, [1, 1, 1, 1]);
    assert_eq!(
        page.analyses[0].columns.iter().filter(|c| c.shown).count(),
        1
    );
}

/// A table's rows by document, each cell by its heading.
fn by_document(table: &Table) -> BTreeMap<String, BTreeMap<String, String>> {
    let rows = table.rows.iter().map(|row| {
        let cells = table.headings.iter().cloned().zip(row.iter().cloned());
        let cells: BTreeMap<String, String> = cells.collect();
        (cells["document_id"].clone(), cells)
    });
    rows.collect()
}

#[test]
fn a_correction_changes_its_own_result_and_no_other() {
    let review = review();
    let before = by_document(&review.shown(&review.ask()).comparison());
    let evidence_before = review.shown(&review.ask()).evidence();
    let diallo = &review.sources[Review::at("diallo")];
    let corrected = vec![
        says("argument", "Imams and their students shaped it."),
        cited(vec![source_named(
            "Archives",
            "Used by the authors",
            Some(4),
        )]),
        says("limits_stated_by_the_authors", "One city."),
    ];
    review.f.correct(&review.second, diallo.id, Some(corrected));

    let matrix = review.shown(&review.ask());
    let read = reading(&matrix, "diallo");
    assert!(read.is(MatrixState::Reviewed) && !read.is(MatrixState::ToReview));
    let corrected = |at: usize| {
        matches!(
            &read.cells[at],
            MatrixCell::Answer {
                corrected: true,
                ..
            }
        )
    };
    assert_eq!(
        [corrected(0), corrected(1), corrected(2)],
        [true, true, false]
    );

    let after = by_document(&matrix.comparison());
    let id = review.doc("diallo").to_string();
    for (document, row) in &after {
        assert_eq!(*document != id, *row == before[document], "{document}");
    }
    let cell = |heading: &str| after[&id][heading].as_str();
    assert_eq!(cell("Argument"), "Imams and their students shaped it.");
    assert_eq!(cell("review_status"), "reviewed");
    // The entry kept keeps its identifier, so a table made before still joins.
    let ids = |table: &Table| {
        let column = |name: &str| table.headings.iter().position(|h| h == name).unwrap();
        let (document, answer) = (column("document_id"), column("answer_id"));
        let own = table.rows.iter().filter(|r| r[document] == id);
        own.map(|r| r[answer].clone()).collect::<Vec<_>>()
    };
    assert_eq!(ids(&evidence_before).len(), 2);
    assert_eq!(ids(&matrix.evidence()), ids(&evidence_before)[..1]);
}

#[test]
fn the_two_files_join_by_document_whatever_the_citation_keys() {
    let review = review();
    let matrix = review.shown(&review.ask());
    let comparison = by_document(&matrix.comparison());
    assert_eq!(
        comparison.len(),
        12,
        "a row each, two of them under one key"
    );
    let keys: Vec<&str> = comparison
        .values()
        .map(|r| r["citation_key"].as_str())
        .collect();
    assert_eq!(keys.iter().filter(|k| **k == "haan1998").count(), 2);
    assert_eq!(
        comparison[&review.doc("traore").to_string()]["citation_key"],
        ""
    );

    let evidence = matrix.evidence();
    let column = |name: &str| evidence.headings.iter().position(|h| h == name).unwrap();
    let at = |row: &[String], name: &str| row[column(name)].clone();
    // Two sources for each of six, one discussed only, and one no passage shows.
    assert_eq!(evidence.rows.len(), 6 * 2 + 1 + 1);
    for row in &evidence.rows {
        let of = &comparison[&at(row, "document_id")];
        for shared in [
            "document",
            "file",
            "citation_key",
            "prompt_fingerprint",
            "model",
            "job_id",
        ] {
            assert_eq!(at(row, shared), of[shared]);
        }
    }
    let scan = review.doc("scan").to_string();
    let apart: Vec<&Vec<String>> = evidence
        .rows
        .iter()
        .filter(|row| at(row, "document_id") == scan)
        .collect();
    assert_eq!(apart.len(), 1);
    assert_eq!(at(apart[0], "problem"), "no_passage");
    assert_eq!(at(apart[0], "quotation"), "");

    // What a blank cell means is said beside it.
    let of =
        |title: &str, heading: &str| comparison[&review.doc(title).to_string()][heading].clone();
    assert_eq!(of("ba", "no_answer"), "Limits stated by the authors");
    assert_eq!(of("kane", "not_asked"), "Limits stated by the authors");
    assert_eq!(of("kane", "state"), "read; earlier_version");
    assert_eq!(of("scan", "state"), "read; incomplete");
    assert_eq!(of("scan", "missing"), "page 3");
    assert_eq!(of("scan", "without_passage"), "Sources");
    assert_eq!(of("cisse", "state"), "not_read");
    assert_eq!(of("traore", "state"), "to_choose");
    assert_eq!(of("diallo", "authors"), "Diallo, Aminata; Koné, Salif");
    assert_eq!(
        of("diallo", "Sources"),
        "Archives · Use: Used by the authors (page 4)\nInterviews · Use: Only discussed (page 9)"
    );
}

#[test]
fn private_notes_are_counted_beside_a_document_and_in_no_file() {
    let review = review();
    let target = MemoTarget::Document {
        document_id: review.doc("ba"),
    };
    let secret = "Ask Ba about this over dinner.";
    review
        .f
        .projects
        .save_memo(review.project, target, "", secret, None)
        .unwrap();
    let matrix = review.shown(&review.ask());
    assert_eq!(row(&matrix, "ba").notes, 1);
    assert_eq!(row(&matrix, "diallo").notes, 0);
    for table in [matrix.comparison(), matrix.evidence()] {
        assert!(!table.headings.iter().any(|h| h.contains("note")));
        assert!(!csv_body(table).contains("dinner"));
    }
    // Nor does a search in the table find it: what is private is not part of what is compared.
    let filter = MatrixFilter {
        words: "dinner".into(),
        ..MatrixFilter::default()
    };
    let found = review
        .matrix(&review.ask())
        .shown(&filter, MatrixOrder::Title);
    assert!(found.rows.is_empty());
}

/// The two files as they are written, the identifiers made anew at each run named.
#[test]
fn the_comparison_and_its_evidence_match_their_golden_files() {
    let review = review();
    let matrix = review.shown(&review.ask());
    let named = |table: Table| {
        let mut text = csv_body(table);
        for name in FILES {
            text = text.replace(&review.doc(name).to_string(), &format!("document-{name}"));
        }
        for (at, job) in review.jobs.iter().enumerate() {
            text = text.replace(&job.to_string(), &format!("job-{}", at + 1));
        }
        text
    };
    super::queue::golden("comparison-table.csv", &named(matrix.comparison()));
    super::queue::golden("comparison-evidence.csv", &named(matrix.evidence()));
}

/// A profile writes the documents the table shows, in its order and in the readings it shows:
/// alone, it has nothing to write of one read several times with none preferred.
#[test]
fn an_export_profile_writes_the_readings_the_table_shows() {
    let review = review();
    let column = |heading: &str, value| kalamu_core::ProfileColumn {
        heading: heading.into(),
        value,
    };
    let answer = |key: &str| kalamu_core::ProfileValue::Answer { key: key.into() };
    let profile = kalamu_core::ExportProfile {
        id: "review".into(),
        name: "Review".into(),
        columns: vec![
            column("Key", kalamu_core::ProfileValue::CitationKey),
            column("Thesis", answer("argument")),
        ],
        list_separator: "|".into(),
        missing: "—".into(),
        join_lines: false,
        updated_at: Timestamp(1),
    };
    let older = review.matrix(&review.ask()).analyses[0].kinds[2].id.clone();
    let ask = MatrixAsk {
        stands: vec![older],
        filter: MatrixFilter {
            words: "market".into(),
            ..MatrixFilter::default()
        },
        ..review.ask()
    };
    let matrix = review.shown(&ask);
    let labels = kalamu_core::Labels::default();
    let write = |of: crate::ProfiledOf<'_>| {
        let written = review
            .f
            .projects
            .profiled_table(review.project, of, &profile, &labels);
        written.unwrap().rows
    };
    assert_eq!(write((&matrix).into()), [["—", "Women held the market."]]);
    let alone = write(None.into());
    assert_eq!(alone.len(), FILES.len(), "every document of the project");
    assert_eq!(alone[Review::at("traore")], ["—", "—"]);
}
