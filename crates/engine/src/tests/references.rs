//! Bibliographies read (#664): a reference printed over two pages is one, with both pages and
//! its own words; only the pages chosen in each document are read; a text is read page by page
//! or passage by passage, its blank page unsent; a page that cites nothing is told from one that
//! could not be read; a stop and a retry neither double a reference nor lose one; and what the
//! researcher changes stays beside what the model read, in files written again without a call.

use kalamu_core::bibliography::{
    DocumentReferences, ReferenceAt, ReferenceCounts, ReferenceEdit, ReferenceEditError,
    ReferencePart,
};
use kalamu_core::{
    PageRange, PagesError, PieceRef, ReviewScope, ReviewTarget, Signal, page_ranges,
};

use super::*;

/// What a page is answered with: its references, each the columns it fills, and whether the
/// first is the rest of the page before's last.
#[derive(Clone, Default)]
struct Page {
    references: Vec<Vec<(&'static str, serde_json::Value)>>,
    continues: bool,
}

/// A page as it was asked for: its document, its number, and the request sent with it.
type Asked = (String, u32, String);

/// Publications whose pages are answered as a model with structured output answers. A page not
/// listed cites nothing. Records every request; can stop a page once, or fail pages.
struct Publications {
    pages: HashMap<(&'static str, u32), Page>,
    sent: Mutex<Vec<Asked>>,
    stop_once: Mutex<Vec<u32>>,
    failing: Mutex<Vec<u32>>,
}

#[async_trait]
impl Provider for Publications {
    fn id(&self) -> ProviderId {
        ProviderId::new("publications")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let schema = request.analysis.unwrap_or_else(|| panic!("fields"));
        let (PieceRef::Page { number, .. } | PieceRef::Passage { number }) = request.input.piece
        else {
            panic!("read in pages or passages: {:?}", request.input.piece);
        };
        let file = request.input.file_name.clone();
        let said = request.user_prompt.to_string();
        locked(&self.sent).push((file.clone(), number, said));
        {
            let mut stop = locked(&self.stop_once);
            if let Some(at) = stop.iter().position(|n| *n == number) {
                stop.remove(at);
                return Err(ProviderError::Interrupted);
            }
        }
        if locked(&self.failing).contains(&number) {
            return Err(ProviderError::InvalidRequest("refused".into()));
        }
        let listed = |of: &&(&'static str, u32)| of.1 == number && file.starts_with(of.0);
        let page = self.pages.keys().find(listed);
        let page = page.map(|of| self.pages[of].clone()).unwrap_or_default();
        let asked = schema.fields.iter();
        let (group, columns) = asked
            .clone()
            .find_map(|field| match &field.kind {
                FieldKind::Entries { fields } => Some((field, fields)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("one row per reference"));
        let row = |cells: &Vec<(&'static str, serde_json::Value)>| {
            let mut row = serde_json::Map::new();
            for column in columns {
                let given = cells.iter().find(|(key, _)| *key == column.key);
                let empty = match column.kind {
                    FieldKind::List { .. } => serde_json::json!([]),
                    _ => serde_json::json!(""),
                };
                row.insert(column.key.clone(), given.map_or(empty, |(_, v)| v.clone()));
            }
            serde_json::Value::Object(row)
        };
        let rows: Vec<serde_json::Value> = page.references.iter().map(row).collect();
        let mut answer = serde_json::json!({ group.key.clone(): rows });
        for field in asked.filter(|field| field.key != group.key) {
            answer[field.key.as_str()] = match field.kind {
                FieldKind::Choice { .. } => {
                    serde_json::json!(if page.continues { "yes" } else { "no" })
                }
                _ => serde_json::json!([]),
            };
        }
        kalamu_core::structured::finish(
            ProcessOutput {
                text: answer.to_string(),
                usage: Usage {
                    input_tokens: 900,
                    output_tokens: 150,
                    ..Usage::default()
                },
                ..ProcessOutput::default()
            },
            schema,
        )
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

fn locked<T>(of: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    of.lock().unwrap_or_else(|p| p.into_inner())
}

/// A reference's start, cut by the page break after its title.
fn begun() -> Vec<(&'static str, serde_json::Value)> {
    vec![
        (
            "reference_as_printed",
            "Diallo, A. & S. Koné (2019). Archives et mémoire.".into(),
        ),
        ("kind_of_work", "Journal article".into()),
        ("authors", serde_json::json!(["Diallo, A.", "Koné, S."])),
        ("date", "2019".into()),
        ("title", "Archives et mémoire".into()),
    ]
}

/// Its rest, at the top of the next page.
fn ended() -> Vec<(&'static str, serde_json::Value)> {
    vec![
        (
            "reference_as_printed",
            "Revue des études locales, 12(2), 41–58.".into(),
        ),
        ("published_in", "Revue des études locales".into()),
        ("volume", "12".into()),
        ("issue", "2".into()),
        ("pages", "41–58".into()),
    ]
}

fn book(
    printed: &'static str,
    author: &'static str,
    date: &'static str,
    title: &'static str,
) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("reference_as_printed", printed.into()),
        ("kind_of_work", "Book".into()),
        ("authors", serde_json::json!([author])),
        ("date", date.into()),
        ("title", title.into()),
        ("publisher_or_institution", "Karthala".into()),
    ]
}

fn sow() -> Vec<(&'static str, serde_json::Value)> {
    book(
        "Sow, F. (2021). Femmes et savoirs. Karthala.",
        "Sow, F.",
        "2021",
        "Femmes et savoirs",
    )
}

fn traore() -> Vec<(&'static str, serde_json::Value)> {
    book(
        "Traoré, M. (2004). Le fleuve. Karthala.",
        "Traoré, M.",
        "2004",
        "Le fleuve",
    )
}

/// An article whose bibliography ends its pages 3 and 4, and another that cites the same work.
fn cited() -> HashMap<(&'static str, u32), Page> {
    let page = |references, continues| Page {
        references,
        continues,
    };
    HashMap::from([
        (("article", 3), page(vec![traore(), begun()], false)),
        (("article", 4), page(vec![ended(), sow()], true)),
        (
            ("thesis", 2),
            page(vec![[begun(), ended()[1..].to_vec()].concat()], false),
        ),
        (("notes", 1), page(vec![traore(), begun()], false)),
        (("notes", 3), page(vec![sow()], false)),
        (("passages", 2), page(vec![sow()], false)),
    ])
}

struct Shelf {
    engine: Arc<Engine>,
    publications: Arc<Publications>,
    store: Arc<SqliteStore>,
    dir: tempfile::TempDir,
}

fn shelf() -> Shelf {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let publications = Arc::new(Publications {
        pages: cited(),
        sent: Mutex::default(),
        stop_once: Mutex::default(),
        failing: Mutex::default(),
    });
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![publications.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            max_attempts: 2,
            ..test_config(dir.path())
        },
    );
    Shelf {
        engine,
        publications,
        store,
        dir,
    }
}

impl Shelf {
    fn file(&self, name: &str, bytes: &[u8]) -> SourceFile {
        let path = self.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write {name}"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect {name}"))
    }

    fn pdf(&self, name: &str, pages: usize) -> SourceFile {
        let pages = vec![(595.0, 842.0); pages];
        self.file(name, &kalamu_media::sample_pdf(&pages, false))
    }

    fn asked(&self, sources: Vec<SourceFile>, preset: &str) -> NewJob {
        NewJob {
            name: "Bibliographies".into(),
            task: Task::Analysis,
            sources,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("publications"),
                model: "publications-1".into(),
                preset_id: Some(preset.into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Bibtex, ExportFormat::Csv, ExportFormat::Json],
                ..Default::default()
            },
        }
    }

    fn job(&self, sources: Vec<SourceFile>) -> Job {
        self.engine
            .create_job(self.asked(sources, "analysis.references"))
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    async fn run(&self, id: JobId) -> JobStatus {
        run_to_end(&self.engine, id).await
    }

    fn sent(&self) -> Vec<Asked> {
        locked(&self.publications.sent).clone()
    }

    /// The pages asked for, in the order they were.
    fn pages_sent(&self) -> Vec<u32> {
        self.sent().iter().map(|(_, number, _)| *number).collect()
    }

    fn references(&self, job: &Job, source: usize) -> DocumentReferences {
        self.engine
            .references(job.id, job.setups[0].id, job.sources[source].id)
            .unwrap_or_else(|e| panic!("{e}"))
    }

    fn edit(&self, job: &Job, index: u32, row: u32, change: ReferenceEdit) {
        self.change(job, index, row, change)
            .unwrap_or_else(|e| panic!("{e}"));
    }

    fn change(
        &self,
        job: &Job,
        index: u32,
        row: u32,
        change: ReferenceEdit,
    ) -> Result<(), EngineError> {
        let (setup, source) = (job.setups[0].id, job.sources[0].id);
        let at = ReferenceAt { index, row };
        self.engine
            .edit_reference(job.id, setup, source, at, &change)
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(name)).unwrap_or_default()
    }
}

fn chosen(mut source: SourceFile, pages: &str) -> SourceFile {
    source.chosen_pages = page_ranges::read(pages, source.page_count).unwrap_or_default();
    source
}

fn keys(references: &DocumentReferences) -> Vec<&str> {
    let references = references.references.iter();
    references.map(|r| r.key.as_str()).collect()
}

/// The worked example: a reference that starts on one page and ends on the next.
#[tokio::test]
async fn a_reference_printed_over_two_pages_is_one_with_both_pages_and_its_own_words() {
    let s = shelf();
    let article = chosen(s.pdf("article.pdf", 6), "3-4");
    let job = s.job(vec![article, s.pdf("thesis.pdf", 2)]);
    assert!(job.setups[0].options.page_before, "always read so, unasked");
    assert_eq!(s.run(job.id).await, JobStatus::Completed);

    let read = s.references(&job, 0);
    assert_eq!(read.references.len(), 3);
    let whole = &read.references[1];
    assert_eq!(
        whole.names(ReferencePart::Authors),
        ["Diallo, A.", "Koné, S."]
    );
    for (part, value) in [
        (ReferencePart::Date, "2019"),
        (ReferencePart::Title, "Archives et mémoire"),
        (ReferencePart::Container, "Revue des études locales"),
        (ReferencePart::Volume, "12"),
        (ReferencePart::Issue, "2"),
        (ReferencePart::Pages, "41–58"),
        (ReferencePart::Doi, ""),
    ] {
        assert_eq!(whole.text(part), value, "{part:?}");
    }
    assert_eq!(whole.pages(), ["3", "4"]);
    assert_eq!(whole.positions(), [2, 1]);
    assert_eq!(
        whole.printed(),
        "Diallo, A. & S. Koné (2019). Archives et mémoire. Revue des études locales, 12(2), 41–58."
    );
    assert_eq!(
        read.counts,
        ReferenceCounts {
            found: 3,
            included: 3,
            ..ReferenceCounts::default()
        }
    );

    // The first page read is not the document's first: it is told that a reference may begin on
    // the page before, and the next one what the reference cut was.
    let sent = s.sent();
    let of_page = |n: u32| {
        let asked = sent
            .iter()
            .find(|(f, p, _)| f.starts_with("article") && *p == n);
        asked.map(|(.., said)| said.clone()).unwrap_or_default()
    };
    assert!(
        !of_page(3).contains("This is the first page"),
        "{}",
        of_page(3)
    );
    assert!(
        of_page(4).contains("Diallo, A. & S. Koné (2019). Archives et mémoire."),
        "{}",
        of_page(4)
    );

    // The same article cited in another document is another occurrence, under a key of its own.
    let elsewhere = s.references(&job, 1);
    assert_eq!(elsewhere.references.len(), 1);
    assert_ne!(elsewhere.references[0].key, whole.key);
    assert_eq!(elsewhere.references[0].pages(), ["2"]);

    let bib = s.read("article.analysis.bib");
    assert_eq!(
        bib.matches("\n@").count() + usize::from(bib.starts_with('@')),
        3,
        "{bib}"
    );
    assert!(bib.contains(&format!("@article{{{},", whole.key)), "{bib}");
    let csv = s.read("article.analysis.csv");
    assert!(csv.contains(",3; 4,"), "both pages in the table: {csv}");
    let provenance: serde_json::Value =
        serde_json::from_str(&s.read("article.analysis.provenance.json")).unwrap_or_default();
    assert_eq!(
        provenance["references"]["read"][1]["pages"],
        serde_json::json!(["3", "4"]),
        "{provenance:#}"
    );
    assert!(
        provenance["preprocessing"]
            .as_array()
            .is_some_and(|steps| steps.contains(&"chosen_pages:3-4".into())),
        "{provenance:#}"
    );
}

#[tokio::test]
async fn only_the_pages_chosen_in_each_document_are_read() {
    let s = shelf();
    let article = chosen(s.pdf("article.pdf", 6), "3-4");
    let job = s.job(vec![
        article.clone(),
        chosen(s.pdf("thesis.pdf", 9), "2, 8-9"),
    ]);
    let progress = s.run(job.id).await;
    assert_eq!(progress, JobStatus::Completed);
    let of = |stem: &str| -> Vec<u32> {
        let sent = s.sent().into_iter().filter(|(f, ..)| f.starts_with(stem));
        sent.map(|(_, number, _)| number).collect()
    };
    assert_eq!(of("article"), [3, 4]);
    assert_eq!(of("thesis"), [2, 8, 9]);

    // Pages it does not have are refused with the file's name, before anything is made.
    let refused = |source: SourceFile, preset: &str| {
        let jobs = s.store.list_jobs().unwrap_or_default().len();
        let refused = s.engine.create_job(s.asked(vec![source], preset));
        assert_eq!(s.store.list_jobs().unwrap_or_default().len(), jobs);
        refused.err().unwrap_or_else(|| panic!("not refused"))
    };
    let mut beyond = article.clone();
    beyond.chosen_pages = vec![PageRange { first: 5, last: 40 }];
    let error = refused(beyond, "analysis.references");
    assert!(
        matches!(
            &error,
            EngineError::ChosenPages { file, pages: PagesError::NoSuchPage(_) } if file == "article.pdf"
        ),
        "{error}"
    );
    assert_eq!(error.code(), "source.no_such_page");
    // An analysis that reads the document whole would send and bill it whole.
    let error = refused(article, "analysis.summary_research");
    assert_eq!(error.code(), "source.read_whole");
    assert!(error.to_string().contains("article.pdf"), "{error}");
}

/// A text of pages, one of them blank, and a text without pages.
#[tokio::test]
async fn a_text_is_read_in_pages_or_passages_and_its_blank_page_is_not_sent() {
    let s = shelf();
    let text = "--- Page 1 ---\nBibliographie\nTraoré, M. (2004). Le fleuve. Karthala.\n\
        --- Page 2 ---\n\n--- Page 3 ---\nSow, F. (2021). Femmes et savoirs. Karthala.\n";
    let notes = s.file("notes.txt", text.as_bytes());
    let long = format!(
        "{}\n\nBibliographie\nSow, F. (2021). Femmes et savoirs.\n",
        "Le fleuve traverse la ville. ".repeat(450)
    );
    let passages = chosen(s.file("passages.txt", long.as_bytes()), "2");
    let job = s.job(vec![notes, passages]);
    assert_eq!(s.run(job.id).await, JobStatus::Completed);
    let mut sent: Vec<(String, u32)> = s.sent().into_iter().map(|(f, n, _)| (f, n)).collect();
    sent.sort();
    let sent: Vec<(&str, u32)> = sent
        .iter()
        .map(|(f, n)| (f.split(['.', '-']).next().unwrap_or_default(), *n))
        .collect();
    assert_eq!(sent, [("notes", 1), ("notes", 3), ("passages", 2)]);

    let read = s.references(&job, 0);
    assert_eq!(read.references.len(), 3);
    assert_eq!(
        (read.counts.pages_without, read.counts.pages_not_read),
        (1, 0),
        "the blank page cites nothing, and is not a page that failed"
    );
    // The page after a blank one is told that the page before has no entries.
    let third = s
        .sent()
        .into_iter()
        .find(|(f, n, _)| f.starts_with("notes") && *n == 3);
    let third = third.map(|(.., said)| said).unwrap_or_default();
    assert!(!third.contains("<page_before>"), "{third}");
    let kept = s.engine.source_pieces(job.id, job.sources[0].id);
    let blank = kept.unwrap_or_default().into_iter().nth(1);
    assert!(blank.is_some_and(|page| page.status.is_finished() && page.error.is_none()));

    let read = s.references(&job, 1);
    assert_eq!(read.references.len(), 1);
    assert_eq!(
        read.references[0].rows[0].piece,
        PieceRef::Passage { number: 2 }
    );

    // How many passages a text has is known once it is read: one chosen that it lacks is said
    // then, and is not taken for a text that cites nothing.
    let beyond = s.job(vec![chosen(job.sources[1].clone(), "7")]);
    assert_eq!(s.run(beyond.id).await, JobStatus::CompletedWithErrors);
    let read = s.references(&beyond, 0);
    assert_eq!((read.counts.found, read.counts.pages_not_read), (0, 1));
    assert_eq!(s.sent().len(), 3);
}

#[tokio::test]
async fn a_page_that_cites_nothing_is_told_from_one_that_failed_and_a_retry_reads_that_one() {
    let s = shelf();
    locked(&s.publications.failing).push(3);
    let job = s.job(vec![s.pdf("article.pdf", 4)]);
    assert_eq!(s.run(job.id).await, JobStatus::CompletedWithErrors);
    let read = s.references(&job, 0);
    assert_eq!(
        (read.counts.pages_without, read.counts.pages_not_read),
        (2, 1)
    );
    assert_eq!(read.unread.len(), 1);
    assert_eq!(read.unread[0].piece, PieceRef::page(3));
    assert!(
        read.unread[0]
            .reason
            .as_deref()
            .is_some_and(|r| !r.is_empty())
    );
    // The rest of the reference cut stands alone, and says that its start is missing.
    assert_eq!(read.references.len(), 2);
    assert!(read.references[0].to_check);
    let alone = read.references[1].key.clone();

    locked(&s.publications.failing).clear();
    let mut events = s.engine.subscribe();
    s.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(finished(&mut events, job.id).await, JobStatus::Completed);
    assert_eq!(
        s.pages_sent(),
        [1, 2, 3, 4, 3, 4],
        "the page after is read again with it, no other"
    );
    let read = s.references(&job, 0);
    assert_eq!(read.references.len(), 3);
    assert_eq!(read.references[1].pages(), ["3", "4"]);
    assert_eq!(read.references[2].key, alone, "its key did not move");
    assert_eq!(read.counts.pages_not_read, 0);
}

#[tokio::test]
async fn a_bibliography_stopped_goes_on_without_a_reference_twice_nor_one_lost() {
    let s = shelf();
    locked(&s.publications.stop_once).push(4);
    let job = s.job(vec![s.pdf("article.pdf", 5)]);
    assert_eq!(s.run(job.id).await, JobStatus::Paused);
    let read = s.references(&job, 0);
    assert_eq!(read.references.len(), 2, "what is read is there to see");
    assert_eq!(read.counts.pages_not_read, 2);
    assert_eq!(read.unread[0].reason, None, "still to read, not failed");
    // Changed before the job goes on, a reference keeps what was typed.
    s.edit(&job, 2, 0, set("title", "Le fleuve Niger"));

    assert_eq!(s.run(job.id).await, JobStatus::Completed);
    assert_eq!(s.pages_sent(), [1, 2, 3, 4, 4, 5]);
    let read = s.references(&job, 0);
    assert_eq!(read.references.len(), 3);
    assert_eq!(
        read.references[0].text(ReferencePart::Title),
        "Le fleuve Niger"
    );
    assert_eq!(read.references[1].pages(), ["3", "4"]);

    // The same pages asked again cost nothing.
    let again = s.job(job.sources.clone());
    assert_eq!(s.run(again.id).await, JobStatus::Completed);
    assert_eq!(s.pages_sent().len(), 6);
}

fn set(key: &str, value: &str) -> ReferenceEdit {
    ReferenceEdit::Set {
        key: key.into(),
        value: value.into(),
    }
}

#[tokio::test]
async fn what_the_researcher_changes_stays_beside_and_reaches_the_files_without_a_call() {
    let s = shelf();
    let job = s.job(vec![chosen(s.pdf("article.pdf", 4), "3-4")]);
    assert_eq!(s.run(job.id).await, JobStatus::Completed);
    let before = s.references(&job, 0);
    let calls = s.sent().len();
    let bib = "article.analysis.bib";
    let first = s.read(bib);
    assert!(first.contains("Le fleuve"), "{first}");

    // A title corrected and an entry left out: page 3 is the job's first piece, page 4 its next.
    s.edit(&job, 0, 0, set("title", "Le fleuve Sénégal"));
    s.edit(&job, 1, 1, ReferenceEdit::LeaveOut { value: true });
    assert_eq!(s.engine.write_outdated().ok(), Some(0));
    let written = s.read(bib);
    assert!(written.contains("Le fleuve {Sénégal}"), "{written}");
    assert!(!written.contains("Femmes et savoirs"), "{written}");
    let left = s.references(&job, 0);
    assert_eq!(keys(&left), keys(&before), "the keys stay");
    assert_eq!(
        (
            left.counts.found,
            left.counts.included,
            left.counts.left_out
        ),
        (3, 2, 1)
    );
    assert_eq!(left.counts.corrected, 1);

    // What the model read is still there, as it read it.
    let views = s
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_default();
    let schema = job.setups[0].prompt.schema.clone().unwrap_or_default();
    let read = kalamu_core::records::rows(&schema, &views[0].ai_fields);
    assert_eq!(
        kalamu_core::analysis::answer_text(&read[0], "title"),
        "Le fleuve"
    );

    // Opened again, by another run of the app: the same references, and the same file.
    let reopened = test_engine(
        s.store.clone(),
        vec![s.publications.clone()],
        kalamu_catalog::Catalog::bundled(),
        test_config(s.dir.path()),
    );
    let again = reopened.references(job.id, job.setups[0].id, job.sources[0].id);
    assert_eq!(again.ok().as_ref(), Some(&left));
    let copies = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let exported = reopened
        .export_to(job.id, ExportFormat::Bibtex, copies.path(), None, false)
        .unwrap_or_else(|e| panic!("{e}"));
    let copy = std::fs::read_to_string(&exported.files[0]).unwrap_or_default();
    assert_eq!(copy, written);
    assert_eq!(s.sent().len(), calls, "no model was asked");

    // Put back, the page is as the model read it: nothing is kept for it.
    s.edit(
        &job,
        0,
        0,
        ReferenceEdit::PutBack {
            key: "title".into(),
        },
    );
    let source = job.sources[0].id;
    let kept = s
        .store
        .source_corrections(job.id, job.setups[0].id, source)
        .unwrap_or_default();
    let page = kept.iter().find(|c| c.index == 0);
    assert!(page.is_some_and(|c| c.fields.is_none() && !c.changes()));

    // The rows of a bibliography are changed as references alone.
    let row = kalamu_core::RowEdit::Remove { row: 0 };
    let refused = s
        .engine
        .edit_rows(job.id, job.setups[0].id, source, 0, &row);
    assert!(matches!(
        refused,
        Err(EngineError::Rows(kalamu_core::RowError::NotRecords))
    ));
    let refused = s.change(&job, 0, 7, ReferenceEdit::Check { value: true });
    assert!(matches!(
        refused,
        Err(EngineError::Reference(ReferenceEditError::NoReference))
    ));
}

/// A reference read against its page is not a page corrected, and its doubt leaves the review
/// queue with it.
#[tokio::test]
async fn a_reference_checked_leaves_the_queue_and_is_no_correction() {
    let mut s = shelf();
    let mut doubtful = traore();
    doubtful.push(("to_check", "The date is blurred.".into()));
    let page = Page {
        references: vec![doubtful, sow()],
        continues: false,
    };
    let mut pages = cited();
    pages.insert(("article", 1), page);
    s.publications = Arc::new(Publications {
        pages,
        sent: Mutex::default(),
        stop_once: Mutex::default(),
        failing: Mutex::default(),
    });
    s.engine.set_providers(vec![s.publications.clone()]);
    let job = s.job(vec![s.pdf("article.pdf", 1)]);
    assert_eq!(s.run(job.id).await, JobStatus::Completed);
    let scope = ReviewScope {
        documents: 1,
        targets: vec![ReviewTarget {
            document_id: kalamu_core::DocumentId::new(),
            document: "article".into(),
            job_id: job.id,
            source_id: job.sources[0].id,
            setup_id: job.setups[0].id,
            preferred: false,
        }],
        ..ReviewScope::default()
    };
    let listed = || {
        let queue = s.engine.review_queue(&scope).unwrap_or_default();
        assert_eq!(queue.items.len(), 1);
        queue.items[0].clone()
    };
    assert!(
        listed()
            .signals
            .contains(&Signal::References { to_check: 1 })
    );

    s.edit(&job, 0, 0, ReferenceEdit::Check { value: true });
    let page = listed();
    assert_eq!(page.signals, [Signal::NotReviewed]);
    assert!(!page.corrected && page.open);
    let read = s.references(&job, 0);
    assert_eq!((read.counts.to_check, read.counts.corrected), (0, 0));
    assert!(read.references[0].checked);
    assert_eq!(s.engine.write_outdated().ok(), Some(0));
    let provenance: serde_json::Value =
        serde_json::from_str(&s.read("article.analysis.provenance.json")).unwrap_or_default();
    assert_eq!(
        provenance["corrected"],
        serde_json::json!([]),
        "{provenance:#}"
    );
}

/// The pages a bibliography is printed on are looked for in the text a document has: no model is
/// asked, nor the researcher's consent.
#[test]
fn a_bibliography_s_pages_are_looked_for_in_the_text_and_nothing_is_sent() {
    let s = shelf();
    let entry = |n: u32| format!("Auteur {n}, A. ({}). Titre {n}. Karthala.\n", 1990 + n);
    let list: String = (1..20).map(entry).collect();
    let text = format!(
        "--- Page 1 ---\nLe fleuve\nLe fleuve traverse la ville.\n--- Page 2 ---\n\
         Bibliographie\n{list}--- Page 3 ---\n{list}--- Page 4 ---\nIndex\nfleuve, 12\n"
    );
    let found = s
        .engine
        .bibliography_pages(&s.file("notes.txt", text.as_bytes()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(page_ranges::written(&found.pages), "2-3");
    assert!(!found.without_text);

    // A scan has no text to look in: said, not taken for a document without a bibliography.
    let scan = s.engine.bibliography_pages(&s.pdf("article.pdf", 3));
    assert!(scan.is_ok_and(|found| found.without_text && found.pages.is_empty()));
    assert!(s.sent().is_empty());
}

#[test]
fn the_estimate_counts_the_pages_chosen_and_the_references_they_write() {
    let s = shelf();
    let article = s.pdf("article.pdf", 40);
    let estimate = |source: SourceFile, preset: &str| {
        let mut asked = s.asked(vec![source], preset);
        asked.setups[0].provider = ProviderId::new("gemini");
        asked.setups[0].model = "gemini-4-hydrogen".into();
        s.engine.estimate(&EstimateRequest {
            task: Task::Analysis,
            sources: asked.sources,
            setups: asked.setups,
            sample_pages: None,
            sample_spread: false,
        })
    };
    let usd = |e: &crate::Estimate| e.total_usd.unwrap_or_else(|| panic!("a price"));
    let whole = estimate(article.clone(), "analysis.references");
    let pages = estimate(chosen(article.clone(), "37-40"), "analysis.references");
    assert_eq!(pages.rows[0].pages, 4);
    assert_eq!(pages.sample_page_numbers, [37, 38, 39, 40]);
    assert!(whole.sample_page_numbers.is_empty());
    // The four pages of the list write as much either way; the 36 others are what they are.
    assert!(usd(&pages) < usd(&whole));
    assert!(usd(&pages) * 10.0 > usd(&whole), "the list is most of it");
    let register = estimate(chosen(article, "37-40"), "analysis.register");
    assert!(
        usd(&pages) > usd(&register),
        "a denser page than a register's"
    );
}

/// New job asks for pages where they can be chosen, and nowhere else.
#[test]
fn pages_are_chosen_where_a_document_is_read_page_by_page() {
    let s = shelf();
    let sources = vec![
        s.pdf("article.pdf", 6),
        s.file("notes.txt", "Bibliographie\n".as_bytes()),
    ];
    let paged = |preset: &str| {
        let asked = s.asked(sources.clone(), preset);
        s.engine.paged(asked.task, &sources, &asked.setups)
    };
    assert_eq!(paged("analysis.references"), [0, 1]);
    assert_eq!(paged("analysis.register"), [0], "a text is read whole");
    assert!(paged("analysis.summary_research").is_empty());
    let extraction = s.engine.paged(Task::TextExtraction, &sources, &[]);
    assert_eq!(extraction, [0]);
    let correction = s.engine.paged(Task::TextCorrection, &sources, &[]);
    assert_eq!(correction, [0, 1]);
}

/// A bibliography's prompt made into a workflow step writes the file reference managers read and
/// the table of what was read, not the formats the researcher has for texts.
#[test]
fn a_step_that_reads_references_starts_with_their_formats() {
    let s = shelf();
    let usual = crate::starts::Usual {
        text_formats: vec![ExportFormat::Txt, ExportFormat::Docx],
        ..crate::starts::Usual::default()
    };
    let formats = |preset: &str| {
        let ask = crate::starts::PresetPipelineAsk {
            task: Task::Analysis,
            preset_id: preset.into(),
            name: "Step".into(),
            needs: Vec::new(),
        };
        s.engine.preset_pipeline(&ask, &usual).formats
    };
    assert_eq!(
        formats("analysis.references"),
        [ExportFormat::Bibtex, ExportFormat::Xlsx]
    );
    assert_eq!(
        formats("analysis.entities"),
        [ExportFormat::Txt, ExportFormat::Docx]
    );
}
