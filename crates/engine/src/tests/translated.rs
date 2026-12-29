//! Where a translation is worth reading against its original (#679): told from the text the
//! researcher left beside the one it was made from, until it is corrected, found right or marked
//! reviewed; never from a file that has changed since; and neither an answer nor a time touched.

use kalamu_core::{
    AcceptedDoubt, Correction, DocumentId, QueueItem, ReviewScope, ReviewTarget, Signal,
    TranslationDoubt, TranslationDoubtAbout,
};

use super::subtitles::{Subtitles, subtitles};
use super::*;
use crate::Warned;

const SCHOOL: &str = "La médersa de Bobo-Dioulasso fut fondée en 1957 par des commerçants revenus \
                      du pèlerinage.";
const IMAM: &str = "L'imam de la grande mosquée y enseignait le matin, et ses élèves payaient en \
                    mil ou en travail.";
const FEES: &str = "En 1962, elle comptait 214 élèves, dont une trentaine de filles, sans aucune \
                    aide de l'État.";

/// `text` as a file added to a job.
fn added(t: &Subtitles, name: &str, text: &str) -> SourceFile {
    let path = t.dir.path().join(name);
    std::fs::write(&path, text).unwrap_or_else(|e| panic!("{e}"));
    kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
}

fn pages(texts: &[String]) -> String {
    let numbered = texts.iter().enumerate();
    numbered
        .map(|(i, text)| format!("--- Page {} ---\n\n{text}\n\n", i + 1))
        .collect()
}

/// Every doubt on a page of the job's document `source`, as the review shows it.
fn shown(t: &Subtitles, job: &Job, source: usize, index: u32) -> Vec<TranslationDoubt> {
    let views = t.engine.source_pieces(job.id, job.sources[source].id);
    let views = views.unwrap_or_else(|e| panic!("{e}"));
    let view = views.into_iter().find(|v| v.index == index);
    view.unwrap_or_else(|| panic!("no page {index}"))
        .translation_doubts
}

fn about(doubts: &[TranslationDoubt]) -> Vec<TranslationDoubtAbout> {
    doubts.iter().map(|d| d.about.clone()).collect()
}

fn number(written: &str, instead: &[&str]) -> TranslationDoubtAbout {
    TranslationDoubtAbout::Number {
        written: written.into(),
        instead: instead.iter().map(|s| s.to_string()).collect(),
    }
}

/// Leaves a page as `text`, and gives what the review is told of it at once.
fn leave(
    t: &Subtitles,
    job: &Job,
    source: usize,
    index: u32,
    text: Option<&str>,
    reviewed: bool,
) -> Vec<TranslationDoubt> {
    let kept = t.engine.save_correction_shown(Correction {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[source].id,
        index,
        text: text.map(str::to_string),
        fields: None,
        reviewed,
        updated_at: Timestamp::now(),
    });
    let kept = kept.unwrap_or_else(|e| panic!("{e}")).translation_doubts;
    assert_eq!(kept, shown(t, job, source, index), "as the review reads it");
    kept
}

/// What there is to check in the job's documents.
fn queued(t: &Subtitles, job: &Job) -> Vec<QueueItem> {
    let target = |source: &SourceFile| ReviewTarget {
        document_id: DocumentId::new(),
        document: source.file_name.clone(),
        job_id: job.id,
        source_id: source.id,
        setup_id: job.setups[0].id,
        preferred: false,
    };
    let calls = t.translator.calls();
    let queue = t.engine.review_queue(&ReviewScope {
        documents: job.sources.len() as u32,
        targets: job.sources.iter().map(target).collect(),
        ..ReviewScope::default()
    });
    assert_eq!(t.translator.calls(), calls, "no model is asked");
    queue.unwrap_or_else(|e| panic!("{e}")).items
}

/// The signal of a translation to read against its original, on each page that has one.
fn signals(t: &Subtitles, job: &Job) -> Vec<(u32, Signal)> {
    let of_translation = |s: &Signal| matches!(s, Signal::Translation { .. });
    let items = queued(t, job).into_iter();
    let told = items.filter_map(|item| {
        let signal = item.signals.into_iter().find(of_translation)?;
        Some((item.index?, signal))
    });
    told.collect()
}

fn warned(t: &Subtitles, job: &Job) -> Vec<(u32, Vec<TranslationDoubtAbout>)> {
    let warnings = t.engine.job_warnings(job.id).unwrap_or_default();
    let told = warnings.into_iter().filter_map(|w| match w.warning {
        Warned::Translation(doubts) => Some((w.index, about(&doubts))),
        _ => None,
    });
    told.collect()
}

#[tokio::test]
async fn a_changed_year_is_told_until_it_is_corrected_found_right_or_the_page_reviewed() {
    let t = subtitles();
    let page = format!("{SCHOOL}\n\n{IMAM}\n\n{FEES}");
    let source = added(&t, "ecole.txt", &pages(&[page.clone(), page.clone()]));
    let job = t.translation(vec![source]);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    // The stand-in keeps every paragraph and number.
    assert_eq!(shown(&t, &job, 0, 0), []);
    assert_eq!((signals(&t, &job), warned(&t, &job)), (vec![], vec![]));

    let wrong = page.replace("1957", "1975").replace("214", "241");
    let told = leave(&t, &job, 0, 0, Some(&wrong), false);
    let year = number("1957", &["1975"]);
    assert_eq!(about(&told), [year.clone(), number("214", &["241"])]);
    let signal = |numbers| Signal::Translation {
        paragraphs: 0,
        numbers,
        terms: 0,
        length: None,
    };
    assert_eq!(signals(&t, &job), [(0, signal(2))]);
    assert_eq!(
        warned(&t, &job),
        [(0, vec![year.clone(), number("214", &["241"])])]
    );

    // One found right stays shown, as such, and asks for nothing.
    let accept = |key: &str, accepted: bool| {
        let (setup, source) = (job.setups[0].id, job.sources[0].id);
        let kept = t
            .engine
            .accept_translation_doubt(job.id, setup, source, 0, key, accepted);
        kept.unwrap_or_else(|e| panic!("{e}"));
    };
    accept(&told[0].key, true);
    let now = shown(&t, &job, 0, 0);
    assert_eq!(
        now.iter().map(|d| d.accepted).collect::<Vec<_>>(),
        [true, false]
    );
    assert_eq!(signals(&t, &job), [(0, signal(1))]);
    assert_eq!(warned(&t, &job).len(), 1);
    // Another paragraph corrected changes nothing of it; its own passage does.
    let other = wrong.replace("en travail", "en jours de travail");
    assert!(leave(&t, &job, 0, 0, Some(&other), false)[0].accepted);
    let own = wrong.replace("par des commerçants", "par des marchands");
    assert!(!leave(&t, &job, 0, 0, Some(&own), false)[0].accepted);
    assert!(leave(&t, &job, 0, 0, Some(&wrong), false)[0].accepted);
    accept(&told[0].key, false);
    assert!(!shown(&t, &job, 0, 0)[0].accepted);

    // A page marked reviewed was read: the review says no more of it, and the queue keeps it
    // among what is done, for what it was listed for.
    assert_eq!(leave(&t, &job, 0, 0, Some(&wrong), true), []);
    assert_eq!(warned(&t, &job), []);
    let item = queued(&t, &job).into_iter().find(|i| i.index == Some(0));
    let item = item.unwrap_or_else(|| panic!("still listed"));
    assert_eq!((item.signals, item.open), (vec![signal(2)], false));

    // Corrected, nothing is left to look at; taken back, the model's text is as it was.
    assert_eq!(leave(&t, &job, 0, 0, Some(&page), false), []);
    assert_eq!(signals(&t, &job), []);
    assert_eq!(leave(&t, &job, 0, 0, None, false), []);
    let pieces = t.engine.store.pieces(job.id).unwrap_or_default();
    let answer = t.engine.store.finished_result(&pieces[0]).ok().flatten();
    assert_eq!(
        answer.map(|r| r.output.text),
        Some(format!("EN: {page}")),
        "the model's answer is not touched"
    );
}

#[tokio::test]
async fn a_lost_paragraph_and_a_term_are_told_where_they_stand() {
    let t = subtitles();
    let page = format!("{SCHOOL}\n\n{IMAM}\n\n{FEES}");
    let source = added(&t, "ecole.txt", &pages(std::slice::from_ref(&page)));
    let job = t.translation_with(vec![source], Some("medersa = madrasa\nhajj = pilgrimage"));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    // Only a term the page was sent with: the other is not in it.
    let term = TranslationDoubtAbout::Term {
        written: "médersa".into(),
        translation: "madrasa".into(),
    };
    assert_eq!(about(&shown(&t, &job, 0, 0)), std::slice::from_ref(&term));

    let left = format!("{SCHOOL}\n\n{FEES}").replace("La médersa", "The madrasas");
    let told = leave(&t, &job, 0, 0, Some(&left), false);
    assert_eq!(
        about(&told),
        [TranslationDoubtAbout::Paragraphs { count: 1 }]
    );
    let units: Vec<u16> = page.encode_utf16().collect();
    let span = told[0].original;
    let passage = String::from_utf16_lossy(&units[span.start as usize..span.end as usize]);
    assert_eq!(passage, IMAM);
    assert_eq!(
        signals(&t, &job),
        [(
            0,
            Signal::Translation {
                paragraphs: 1,
                numbers: 0,
                terms: 0,
                length: None,
            }
        )]
    );

    // The same page translated by a job without a glossary has no term to look at.
    let plain = t.translation(vec![job.sources[0].clone()]);
    assert_eq!(t.run(plain.id).await, JobStatus::Completed);
    assert_eq!(shown(&t, &plain, 0, 0), []);
}

/// One paragraph, longer than a page has to be for its length to say something.
fn long(n: usize) -> String {
    format!("Lettre {n} : {IMAM} {SCHOOL} {IMAM} {FEES} {IMAM}")
}

#[tokio::test]
async fn a_page_is_measured_by_its_document_or_by_the_job_s_others() {
    let t = subtitles();
    let book: Vec<String> = (20..27).map(long).collect();
    let letters = (30..36).map(|n| added(&t, &format!("{n}.txt"), &long(n)));
    let mut sources: Vec<SourceFile> = letters.collect();
    sources.push(added(&t, "livre.txt", &pages(&book)));
    let job = t.translation(sources);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(signals(&t, &job), []);

    let short = |n: usize| long(n).chars().take(250).collect::<String>();
    let of_length = |doubts: &[TranslationDoubt]| match doubts {
        [
            TranslationDoubt {
                about: TranslationDoubtAbout::Length { percent },
                ..
            },
            rest @ ..,
        ] => Some((*percent, rest.len())),
        _ => None,
    };
    // A page of the book, by the others of the book; a letter of one page, by the other letters.
    for (source, index, n) in [(6, 3, 23), (2, 0, 32)] {
        let told = leave(&t, &job, source, index, Some(&short(n)), false);
        let (percent, others) = of_length(&told).unwrap_or_else(|| panic!("{told:?}"));
        assert!((40..60).contains(&percent), "{percent}");
        // What the end of the page held is told as well.
        assert!(others > 0, "{told:?}");
    }
    assert_eq!(signals(&t, &job).len(), 2);

    // Alone, a letter says nothing of how long its translation should be.
    let alone = t.translation(vec![job.sources[2].clone()]);
    assert_eq!(t.run(alone.id).await, JobStatus::Completed);
    let told = leave(&t, &alone, 0, 0, Some(&short(32)), false);
    assert_eq!(of_length(&told), None);
}

#[tokio::test]
async fn nothing_is_told_from_a_file_that_is_no_longer_the_one_read() {
    let t = subtitles();
    let page = format!("{SCHOOL}\n\n{IMAM}\n\n{FEES}");
    let source = added(&t, "ecole.txt", &page);
    let path = t.dir.path().join("ecole.txt");
    let job = t.translation(vec![source]);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    let wrong = page.replace("1957", "1975");
    assert_eq!(leave(&t, &job, 0, 0, Some(&wrong), false).len(), 1);

    let report = |t: &Subtitles| {
        let report = t.engine.translation_report(job.id, None, None);
        let report = report.unwrap_or_else(|e| panic!("{e}"));
        report.unwrap_or_else(|| panic!("a translation")).counts
    };
    assert_eq!(signals(&t, &job).len(), 1);
    assert_eq!((report(&t).to_look_at, report(&t).not_compared), (1, 0));

    // What to check goes on counting what was told; nothing is shown beside another text.
    for changed in [true, false] {
        match changed {
            true => std::fs::write(&path, page.replace("1957", "19 58")),
            false => std::fs::remove_file(&path),
        }
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(shown(&t, &job, 0, 0), []);
        assert_eq!(signals(&t, &job).len(), 1);
        assert_eq!((report(&t).to_look_at, report(&t).not_compared), (0, 1));
    }
    // A text not looked at yet needs the one that was read.
    let other = page.replace("1957", "1976");
    assert_eq!(leave(&t, &job, 0, 0, Some(&other), false), []);
    assert_eq!(signals(&t, &job), []);
    std::fs::write(&path, &page).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(shown(&t, &job, 0, 0).len(), 1);
    assert_eq!(signals(&t, &job).len(), 1);
}

#[tokio::test]
async fn a_transcript_s_lines_are_looked_at_without_their_times_which_stay() {
    let t = subtitles();
    let transcript = t.transcript().await;
    t.correct(
        &transcript,
        0,
        "[00:00:05] Speaker 1: Je suis né en 1957.\n[00:01:10] Speaker 2: Merci, dit-il en bambara.",
    );
    let frozen = t.engine.snapshot(transcript.id, transcript.setups[0].id);
    let job = t.translation(frozen.unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    // The hour of a line is no number that its translation should hold.
    assert_eq!(shown(&t, &job, 0, 0), []);
    let left = "I was born in 1975.\n\nThank you, he said in Bambara.";
    let told = leave(&t, &job, 0, 0, Some(left), false);
    assert_eq!(about(&told), [number("1957", &["1975"])]);
    let views = t.engine.source_pieces(job.id, job.sources[0].id);
    let lines = &views.unwrap_or_default()[0].segments;
    let times: Vec<_> = lines
        .iter()
        .map(|l| (l.start_ms, l.speaker.as_deref()))
        .collect();
    assert_eq!(
        times,
        [(5_000, Some("Speaker 1")), (70_000, Some("Speaker 2"))]
    );
}

#[tokio::test]
async fn what_was_found_right_belongs_to_one_page_of_one_job() {
    let t = subtitles();
    let page = format!("{SCHOOL}\n\n{IMAM}");
    let source = added(&t, "ecole.txt", &pages(&[page.clone(), page.clone()]));
    let (job, other) = (
        t.translation(vec![source.clone()]),
        t.translation(vec![source]),
    );
    for job in [&job, &other] {
        assert_eq!(t.run(job.id).await, JobStatus::Completed);
        for index in [0, 1] {
            let wrong = page.replace("1957", "1975");
            assert_eq!(leave(&t, job, 0, index, Some(&wrong), false).len(), 1);
        }
    }
    let key = shown(&t, &job, 0, 0)[0].key.clone();
    let (setup, source) = (job.setups[0].id, job.sources[0].id);
    let kept = t
        .engine
        .accept_translation_doubt(job.id, setup, source, 0, &key, true);
    kept.unwrap_or_else(|e| panic!("{e}"));
    let accepted = |job: &Job, index| shown(&t, job, 0, index)[0].accepted;
    assert!(accepted(&job, 0));
    assert!(!accepted(&job, 1) && !accepted(&other, 0));
    let stored: Vec<AcceptedDoubt> = t.engine.store.accepted_doubts(job.id).unwrap_or_default();
    assert_eq!(stored.len(), 1);
}

#[tokio::test]
async fn the_report_gives_both_passages_what_was_found_right_and_what_was_not_looked_at() {
    let t = subtitles();
    let page = format!("{SCHOOL}\n\n{IMAM}\n\n{FEES}");
    let book = added(&t, "ecole.txt", &pages(&[page.clone(), page.clone()]));
    let letter = added(&t, "lettre.txt", &page);
    let job = t.translation(vec![book, letter]);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    let wrong = page.replace("1957", "1975");
    let told = leave(&t, &job, 0, 0, Some(&wrong), false);
    let (setup, source) = (job.setups[0].id, job.sources[0].id);
    let kept = t
        .engine
        .accept_translation_doubt(job.id, setup, source, 0, &told[0].key, true);
    kept.unwrap_or_else(|e| panic!("{e}"));
    leave(&t, &job, 0, 1, Some(&format!("{SCHOOL}\n\n{FEES}")), true);
    std::fs::remove_file(t.dir.path().join("lettre.txt")).unwrap_or_else(|e| panic!("{e}"));

    let report = |setup, source| {
        let report = t.engine.translation_report(job.id, setup, source);
        let report = report.unwrap_or_else(|e| panic!("{e}"));
        report.unwrap_or_else(|| panic!("a translation"))
    };
    let all = report(None, None);
    let counts = crate::TranslationCounts {
        pages: 3,
        not_compared: 1,
        reviewed: 1,
        pages_to_look_at: 0,
        to_look_at: 0,
        found_right: 1,
    };
    assert_eq!(
        (all.counts, all.checks),
        (counts, kalamu_core::translated::CHECKS)
    );
    let row = |cells: &[&str]| cells.iter().map(|c| c.to_string()).collect::<Vec<_>>();
    let table = all.table();
    let version = all.app_version.as_str();
    let today = Timestamp::now().utc_date();
    let label = job.setups[0].label.as_str();
    let keys: Vec<&str> = all.pages[..2]
        .iter()
        .map(|p| p.doubts[0].key.as_str())
        .collect();
    let looked = [version, "1"];
    let year = "a number that is not in the translation";
    let lost = "a paragraph that nothing seems to translate";
    let gone = "not compared: its original cannot be read or has changed";
    let first = [
        "ecole.txt",
        "1",
        label,
        "translator-1",
        year,
        "1957",
        "1975",
    ];
    let school = wrong.split("\n\n").next().unwrap_or_default();
    assert_eq!(
        table.rows,
        [
            row(&[
                &first[..],
                &[SCHOOL, school, &today, "yes", "", keys[0]],
                &looked
            ]
            .concat()),
            row(&[
                &["ecole.txt", "2", label, "translator-1", lost, "", ""][..],
                &[IMAM, "", "", "yes", "yes", keys[1]],
                &looked
            ]
            .concat()),
            row(&[
                &["lettre.txt", "§1", label, "translator-1", gone, "", ""][..],
                &["", "", "", "", "", ""],
                &looked
            ]
            .concat()),
        ]
    );
    assert!(table.rows.iter().all(|r| r.len() == table.headings.len()));

    // What is left, for the job's page: a page taken back, or no longer marked reviewed.
    assert_eq!(all.checks().next, None);
    leave(&t, &job, 0, 1, Some(&format!("{SCHOOL}\n\n{FEES}")), false);
    let checks = report(None, None).checks();
    let next = checks.next.unwrap_or_else(|| panic!("a page to look at"));
    assert_eq!(
        (next.setup_id, next.source_id, next.index),
        (setup, source, 1)
    );
    assert_eq!(
        (checks.counts.pages_to_look_at, checks.counts.to_look_at),
        (1, 1)
    );

    // One document alone, and a job that translates nothing.
    assert_eq!(report(Some(setup), Some(source)).counts.pages, 2);
    assert_eq!(report(Some(SetupId::new()), None).counts.pages, 0);
    let transcript = t.transcript().await;
    let none = t.engine.translation_report(transcript.id, None, None);
    assert!(none.is_ok_and(|report| report.is_none()));
}
