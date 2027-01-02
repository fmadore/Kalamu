//! Project search over a real job database and index: passages across documents and
//! recordings, corrections and names replacing the model's text, preferences, links removed,
//! accents and vowel marks, repeated phrases and several set-ups, and an index made again.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use kalamu_core::{
    AnalysisSchema, Collection, CollectionId, Correction, Document, DocumentId, DocumentLink,
    Field, FieldAnswer, FieldKind, FieldValue, InputKind, Job, JobId, JobSettings, JobStatus,
    JobStore, OutputSettings, Passage, PieceRef, PieceState, PieceStatus, ProcessOutput, Project,
    ProjectStore, PromptSnapshot, ProviderId, SearchIndex, Segment, Setup, SetupId, SetupOptions,
    SourceFile, SourceId, SpeakerNames, StoredResult, Task, Timestamp,
};
use kalamu_store::{SqliteIndex, SqliteStore, SqliteVectors};

use super::*;

mod concordance;
mod failing;
mod index;
mod kinds;
mod meaning;
mod meaning_media;
mod meaning_scale;
mod merged;
mod quotations;
mod reuse;
mod reuse_scale;
mod scale;

struct Fixture {
    search: Search,
    store: Arc<SqliteStore>,
    index: Arc<SqliteIndex>,
    vectors: Arc<SqliteVectors>,
    project: ProjectId,
}

fn never() -> bool {
    false
}

fn quiet(_: u32, _: u32) {}

fn source(name: &str, kind: InputKind) -> SourceFile {
    SourceFile {
        id: SourceId::new(),
        path: format!(r"C:\archive\{name}"),
        file_name: name.into(),
        sha256: name.into(),
        size_bytes: 1,
        modified_ms: None,
        kind,
        page_count: Some(1),
        duration_ms: None,
        split_spreads: false,
        even_out_volume: false,
        dense_pages: None,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: Vec::new(),
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        imported: None,
        imported_ocr: None,
        read_as: None,
    }
}

fn setup(label: &str, schema: Option<AnalysisSchema>) -> Setup {
    Setup {
        id: SetupId::new(),
        label: label.into(),
        provider: ProviderId::new("gemini"),
        model: label.into(),
        prompt: PromptSnapshot {
            preset_id: None,
            preset_name: "Preset".into(),
            template: String::new(),
            text: String::new(),
            user_prompt: String::new(),
            schema,
        },
        options: SetupOptions::default(),
        merge: None,
        pages_cap: None,
        windows: None,
    }
}

/// What one piece holds: the text, or an analysis's answers, and its timed lines.
#[derive(Clone, Default)]
struct Read {
    piece: Option<PieceRef>,
    text: String,
    segments: Vec<Segment>,
    fields: Vec<FieldAnswer>,
    failed: bool,
}

fn page(text: &str) -> Read {
    Read {
        text: text.into(),
        ..Read::default()
    }
}

fn request(query: &str) -> SearchRequest {
    SearchRequest {
        query: query.into(),
        mode: MatchMode::Phrase,
        near: 10,
        collection: None,
        tag: None,
        task: None,
        review: ReviewFilter::Any,
        results: ResultPolicy::Preferred,
        generated: false,
    }
}

impl Fixture {
    fn new() -> Self {
        Self::on(
            Arc::new(SqliteStore::in_memory().unwrap()),
            Arc::new(SqliteIndex::in_memory().unwrap()),
        )
    }

    fn on(store: Arc<SqliteStore>, index: Arc<SqliteIndex>) -> Self {
        let project = Project {
            id: ProjectId::new(),
            name: "Presse islamique".into(),
            description: String::new(),
            archived: false,
            source_defaults: Default::default(),
            kept_here: None,
            created_at: Timestamp(1),
            updated_at: Timestamp(1),
        };
        store.put_project(&project).unwrap();
        let vectors = Arc::new(SqliteVectors::in_memory().unwrap());
        Self {
            search: Search::new(store.clone(), store.clone(), index.clone())
                .with_vectors(vectors.clone()),
            store,
            index,
            vectors,
            project: project.id,
        }
    }

    fn document(&self, title: &str, kind: InputKind) -> (DocumentId, SourceFile) {
        let source = source(title, kind);
        let document = Document {
            id: DocumentId::new(),
            project_id: self.project,
            title: title.into(),
            source: source.clone(),
            created_at: Timestamp::now(),
            tags: Vec::new(),
            source_description: Default::default(),
            reference: None,
        };
        self.store.put_document(&document).unwrap();
        (document.id, source)
    }

    /// A job of `task` over one document, one set-up per list of pieces read, tied to it.
    fn job(
        &self,
        task: Task,
        document: &(DocumentId, SourceFile),
        setups: &[(&str, Vec<Read>)],
        schema: Option<AnalysisSchema>,
    ) -> Job {
        let labels: Vec<&str> = setups.iter().map(|(label, _)| *label).collect();
        let job = self.job_over(task, vec![document.1.clone()], &labels, schema);
        let reads: Vec<&[Read]> = setups.iter().map(|(_, reads)| reads.as_slice()).collect();
        self.read(&job, document, &reads);
        job
    }

    /// A job of `task` over `sources`, with nothing read yet.
    fn job_over(
        &self,
        task: Task,
        sources: Vec<SourceFile>,
        labels: &[&str],
        schema: Option<AnalysisSchema>,
    ) -> Job {
        let job = Job {
            id: JobId::new(),
            name: format!("{task:?}"),
            task,
            created_at: Timestamp::now(),
            sources,
            setups: labels
                .iter()
                .map(|label| setup(label, schema.clone()))
                .collect(),
            settings: JobSettings::default(),
            output: OutputSettings::default(),
            status: JobStatus::Completed,
        };
        self.store.create_job(&job).unwrap();
        job
    }

    /// What each set-up read of one of the job's files, tied to its document.
    fn read(&self, job: &Job, document: &(DocumentId, SourceFile), setups: &[&[Read]]) {
        for (setup, reads) in job.setups.iter().zip(setups) {
            for (index, read) in reads.iter().enumerate() {
                let key = format!("{}-{}-{}-{index}", job.id, setup.id, document.1.id);
                if !read.failed {
                    self.store
                        .put_result(&StoredResult {
                            cache_key: key.clone(),
                            provider: ProviderId::new("gemini"),
                            model: setup.model.clone(),
                            output: ProcessOutput {
                                text: read.text.clone(),
                                segments: read.segments.clone(),
                                fields: read.fields.clone(),
                                ..ProcessOutput::default()
                            },
                            request: Vec::new(),
                            cost_usd: None,
                            duration_ms: 1,
                            created_at: Timestamp::now(),
                            read_on: None,
                        })
                        .unwrap();
                }
                self.store
                    .upsert_piece(&PieceState {
                        job_id: job.id,
                        setup_id: setup.id,
                        source_id: document.1.id,
                        index: index as u32,
                        piece: read
                            .piece
                            .clone()
                            .unwrap_or_else(|| PieceRef::page(index as u32 + 1)),
                        status: if read.failed {
                            PieceStatus::Failed
                        } else {
                            PieceStatus::Done
                        },
                        cache_key: (!read.failed).then_some(key),
                        error: None,
                        reason: None,
                        attempts: 1,
                        updated_at: Timestamp::now(),
                        alone: false,
                    })
                    .unwrap();
            }
        }
        self.store
            .put_link(&DocumentLink {
                document_id: document.0,
                job_id: job.id,
                source_id: document.1.id,
                linked_at: Timestamp::now(),
            })
            .unwrap();
    }

    fn extraction(&self, document: &(DocumentId, SourceFile), pages: &[&str]) -> Job {
        self.job(
            Task::TextExtraction,
            document,
            &[("Gemini", pages.iter().map(|p| page(p)).collect())],
            None,
        )
    }

    fn correct(&self, job: &Job, setup: usize, index: u32, text: Option<&str>, reviewed: bool) {
        self.store
            .put_correction(&Correction {
                job_id: job.id,
                setup_id: job.setups[setup].id,
                source_id: job.sources[0].id,
                index,
                text: text.map(str::to_string),
                fields: None,
                reviewed,
                // Each save is later than the one before, as the engine stamps it.
                updated_at: Timestamp(Timestamp::now().0 + i64::from(index) + 1),
            })
            .unwrap();
    }

    fn find(&self, request: &SearchRequest) -> SearchView {
        self.search
            .search(self.project, request, &never, &quiet)
            .unwrap()
    }

    /// The passages whose indexed text holds `term`, as the index holds it.
    fn indexed(&self, term: &str) -> Vec<Passage> {
        let jobs = self.index.indexed_jobs().unwrap();
        let mut found = Vec::new();
        self.index
            .visit(&[vec![term.to_string()]], &jobs, &mut |passage| {
                found.push(passage);
                true
            })
            .unwrap();
        found
    }
}

/// Every match listed, as `title | piece | nth | words`.
fn listed(view: &SearchView) -> Vec<String> {
    view.documents
        .iter()
        .flat_map(|d| {
            d.results.iter().flat_map(move |r| {
                r.hits.iter().map(move |h| {
                    format!(
                        "{} | {} | {} | {}",
                        d.title,
                        h.piece.label(),
                        h.nth,
                        h.words
                    )
                })
            })
        })
        .collect()
}

#[test]
fn one_query_finds_passages_across_documents_and_recordings() {
    let f = Fixture::new();
    let issue = f.document("Le Musulman 12", InputKind::Pdf);
    let other = f.document("Le Musulman 13", InputKind::Pdf);
    let interview = f.document("Entretien Bobo", InputKind::Audio);
    f.extraction(
        &issue,
        &[
            "Éditorial",
            "L'Union culturelle musulmane tient son congrès.",
        ],
    );
    f.extraction(&other, &["Rien sur ce sujet."]);
    let start_ms = 20 * 60 * 1000;
    f.job(
        Task::AudioTranscription,
        &interview,
        &[(
            "Whisper",
            vec![
                page("Avant tout."),
                Read {
                    piece: Some(PieceRef::Segment {
                        index: 1,
                        start_ms,
                        end_ms: start_ms + 60_000,
                    }),
                    text: "Speaker 1: Bonjour.\nSpeaker 2: J'étais à l'Union Culturelle \
                       Musulmane en 1975."
                        .into(),
                    segments: vec![
                        Segment {
                            start_ms: 0,
                            end_ms: 2_000,
                            speaker: Some("Speaker 1".into()),
                            text: "Bonjour.".into(),
                            cue: None,
                        },
                        Segment {
                            start_ms: 2_000,
                            end_ms: 9_000,
                            speaker: Some("Speaker 2".into()),
                            text: "J'étais à l'Union Culturelle Musulmane en 1975.".into(),
                            cue: None,
                        },
                    ],
                    ..Read::default()
                },
            ],
        )],
        None,
    );

    let view = f.find(&request("union culturelle"));
    assert_eq!(
        listed(&view),
        vec![
            "Entretien Bobo | 00:20:00 | 0 | Union Culturelle",
            "Le Musulman 12 | 2 | 0 | Union culturelle",
        ]
    );
    let recording = &view.documents[0].results[0];
    assert_eq!(recording.source_id, interview.1.id);
    assert_eq!(recording.hits[0].index, 1);
    assert_eq!(recording.hits[0].at_ms, Some(start_ms + 2_000));
    assert_eq!(view.documents[1].results[0].hits[0].before, "L'");
    assert_eq!(view.matches, 2);
    assert_eq!(view.coverage.documents, 3);
    assert_eq!(view.coverage.searched, 3);
    assert_eq!(view.coverage.pieces, 5);
}

/// A word is heard at its line's time whether the model gave its lines apart or wrote the time
/// into its text, and after the researcher corrected the part.
#[test]
fn a_word_of_a_corrected_recording_opens_where_it_is_said() {
    let f = Fixture::new();
    let part = PieceRef::Segment {
        index: 0,
        start_ms: 60_000,
        end_ms: 120_000,
    };
    let line = |start_ms: u64, text: &str| Segment {
        start_ms,
        end_ms: start_ms + 2_000,
        speaker: None,
        text: text.into(),
        cue: None,
    };
    let apart = Read {
        piece: Some(part.clone()),
        text: "Bonjour.\nIl a fait la harge en 1975.".into(),
        segments: vec![
            line(0, "Bonjour."),
            line(2_000, "Il a fait la harge en 1975."),
        ],
        ..Read::default()
    };
    let written = Read {
        piece: Some(part.clone()),
        text: "[00:00:00] Bonjour.\n[00:00:02] Il a fait la harge en 1975.".into(),
        ..Read::default()
    };
    for (name, read) in [("Entretien 1", apart), ("Entretien 2", written)] {
        let interview = f.document(name, InputKind::Audio);
        let text = read.text.replace("la harge", "le hajj");
        let job = f.job(
            Task::AudioTranscription,
            &interview,
            &[("Whisper", vec![read])],
            None,
        );
        f.correct(&job, 0, 0, Some(&text), false);
    }
    let view = f.find(&request("hajj"));
    let at: Vec<Option<u64>> = view
        .documents
        .iter()
        .map(|d| d.results[0].hits[0].at_ms)
        .collect();
    assert_eq!(at, [Some(62_000), Some(62_000)]);
}

#[test]
fn corrections_and_speaker_names_replace_the_models_text() {
    let f = Fixture::new();
    let letter = f.document("Lettre", InputKind::Pdf);
    let job = f.extraction(&letter, &["Le Cheikh Tidjane Sy est venu."]);
    assert_eq!(f.find(&request("tidjane")).matches, 1);

    // The researcher corrects the reading: the model's spelling is no longer found.
    f.correct(&job, 0, 0, Some("Le Cheikh Tidiane Sy est venu."), false);
    assert_eq!(f.find(&request("tidjane")).matches, 0);
    let view = f.find(&request("tidiane"));
    let hit = &view.documents[0].results[0].hits[0];
    assert!(hit.corrected && !hit.reviewed);

    // Marked reviewed: the review filter sees it.
    f.correct(&job, 0, 0, Some("Le Cheikh Tidiane Sy est venu."), true);
    let mut reviewed = request("tidiane");
    reviewed.review = ReviewFilter::NotReviewed;
    assert_eq!(f.find(&reviewed).matches, 0);
    reviewed.review = ReviewFilter::Reviewed;
    assert_eq!(f.find(&reviewed).matches, 1);

    // Speakers named in a recording are found by their names.
    let interview = f.document("Entretien", InputKind::Audio);
    let recording = f.job(
        Task::AudioTranscription,
        &interview,
        &[("Whisper", vec![page("Speaker 2: Je suis né à Kankan.")])],
        None,
    );
    assert_eq!(f.find(&request("Imam Ouédraogo")).matches, 0);
    f.store
        .put_speaker_names(
            recording.id,
            &SpeakerNames {
                setup_id: recording.setups[0].id,
                source_id: interview.1.id,
                names: [("Speaker 2".to_string(), "Imam Ouédraogo".to_string())].into(),
                roles: Default::default(),
            },
        )
        .unwrap();
    assert_eq!(f.find(&request("imam ouedraogo")).matches, 1);
}

#[test]
fn accents_vowel_marks_and_repeated_phrases_are_each_found() {
    let f = Fixture::new();
    let doc = f.document("Al-Nour", InputKind::Pdf);
    f.extraction(
        &doc,
        &[
            "قَالَ الشَّيْخُ: الشيخ في المسجد، والشيخ يتكلم.",
            "Père Éric, puis le PERE ERIC, puis père éric.",
        ],
    );
    let view = f.find(&request("الشيخ"));
    assert_eq!(
        listed(&view),
        vec![
            "Al-Nour | 1 | 0 | الشَّيْخُ",
            "Al-Nour | 1 | 1 | الشيخ",
            "Al-Nour | 1 | 2 | الشيخ",
        ]
    );
    let view = f.find(&request("pere eric"));
    assert_eq!(view.matches, 3);
    let words: Vec<_> = view.documents[0].results[0]
        .hits
        .iter()
        .map(|h| h.words.as_str())
        .collect();
    assert_eq!(words, vec!["Père Éric", "PERE ERIC", "père éric"]);
    // Too short a query is refused rather than finding everything.
    assert!(matches!(
        f.search.search(f.project, &request("é "), &never, &quiet),
        Err(SearchError::TooShort)
    ));
}

#[test]
fn several_set_ups_stay_results_of_one_document_and_preferences_choose() {
    let f = Fixture::new();
    let doc = f.document("Le Musulman 12", InputKind::Pdf);
    let job = f.job(
        Task::TextExtraction,
        &doc,
        &[
            ("Gemini", vec![page("Mosquée de Bobo-Dioulasso")]),
            ("Mistral", vec![page("Mosquee de Bobo Dioulasso")]),
        ],
        None,
    );
    // No preference: both readings are searched, one document counted.
    let view = f.find(&request("mosquee de bobo"));
    assert_eq!(view.documents.len(), 1);
    assert_eq!(view.documents[0].results.len(), 2);
    assert_eq!(view.coverage.without_preference, 1);
    assert_eq!(view.coverage.searched, 1);

    // Preferred: only that reading, unless every result is asked for.
    f.store
        .set_preferred(
            doc.0,
            Task::TextExtraction,
            Some((job.id, job.setups[1].id)),
        )
        .unwrap();
    let view = f.find(&request("mosquee de bobo"));
    assert_eq!(view.documents[0].results.len(), 1);
    let result = &view.documents[0].results[0];
    assert!(result.preferred);
    assert_eq!(result.setup_label, "Mistral");
    assert_eq!(view.coverage.without_preference, 0);
    let mut all = request("mosquee de bobo");
    all.results = ResultPolicy::All;
    assert_eq!(f.find(&all).documents[0].results.len(), 2);
}

#[test]
fn every_word_and_words_near_each_other_across_documents() {
    let f = Fixture::new();
    let near = f.document("Le Musulman 12", InputKind::Pdf);
    let apart = f.document("Le Musulman 13", InputKind::Pdf);
    let one = f.document("Le Musulman 14", InputKind::Pdf);
    f.extraction(&near, &["L'imam Ouédraogo a prêché à Koupéla."]);
    f.extraction(
        &apart,
        &["L'imam a prêché. Bien plus tard, au marché de la ville, Ouédraogo est venu."],
    );
    f.extraction(&one, &["Ouédraogo seul"]);

    let mut every = request("imam à Ouedraogo");
    every.mode = MatchMode::AllWords;
    let view = f.find(&every);
    assert_eq!(view.terms, ["imam", "Ouedraogo"]);
    assert_eq!(view.ignored, ["à"]);
    // Both words in the same page: the third document holds one only.
    let titles: Vec<&str> = view.documents.iter().map(|d| d.title.as_str()).collect();
    assert_eq!(titles, ["Le Musulman 12", "Le Musulman 13"]);
    assert_eq!(view.matches, 4);
    let hit = &view.documents[1].results[0].hits[1];
    assert_eq!((hit.term.as_str(), hit.nth), ("Ouedraogo", 0));

    let mut close = every.clone();
    close.mode = MatchMode::Near;
    close.near = 3;
    let view = f.find(&close);
    assert_eq!(listed(&view), ["Le Musulman 12 | 1 | 0 | imam Ouédraogo"]);
    let hit = &view.documents[0].results[0].hits[0];
    assert_eq!(hit.term, "imam");
    assert_eq!(
        hit.marks,
        [Mark { start: 0, end: 4 }, Mark { start: 5, end: 14 }]
    );

    // Only words too short: nothing to look for.
    let mut short = request("à l' y");
    short.mode = MatchMode::AllWords;
    assert!(matches!(
        f.search.search(f.project, &short, &never, &quiet),
        Err(SearchError::TooShort)
    ));
}

#[test]
fn words_of_two_letters_and_alternatives_across_documents() {
    let f = Fixture::new();
    let a = f.document("Le Musulman 12", InputKind::Pdf);
    let b = f.document("Le Musulman 13", InputKind::Pdf);
    let c = f.document("Le Musulman 14", InputKind::Pdf);
    f.extraction(&a, &["Amadou Bâ, imam de Bamako."]);
    f.extraction(&b, &["Le marabout Sy à Kaolack."]);
    f.extraction(&c, &["Kaba et Bassy, à Bamako."]);

    // A word of two letters, found on its own; inside Bamako, Kaba and Bassy it is not.
    let view = f.find(&request("ba"));
    assert_eq!(listed(&view), ["Le Musulman 12 | 1 | 0 | Bâ"]);
    let view = f.find(&request("Bâ OR Sy"));
    assert_eq!(
        listed(&view),
        ["Le Musulman 12 | 1 | 0 | Bâ", "Le Musulman 13 | 1 | 0 | Sy"]
    );
    assert_eq!(view.terms, ["Bâ", "Sy"]);
    let hit = &view.documents[1].results[0].hits[0];
    assert_eq!((hit.term.as_str(), hit.nth), ("Sy", 0));

    // A group of alternatives beside a word every match must hold.
    let mut every = request("imam OR marabout Bamako OU Kaolack");
    every.mode = MatchMode::AllWords;
    let view = f.find(&every);
    let titles: Vec<&str> = view.documents.iter().map(|d| d.title.as_str()).collect();
    assert_eq!(titles, ["Le Musulman 12", "Le Musulman 13"]);
    assert_eq!(view.matches, 4);
}

#[test]
fn an_index_prepared_before_words_of_two_letters_is_made_again() {
    let f = Fixture::new();
    let doc = f.document("Le Musulman 12", InputKind::Pdf);
    f.extraction(&doc, &["Amadou Bâ, imam de Bamako."]);
    assert_eq!(f.find(&request("bamako")).matches, 1);
    // The passage as the previous version indexed it: folded but not spaced, so ` ba ` is not
    // in it.
    let mut old = f.indexed("bamako").remove(0);
    old.stamp = format!("2:{}", old.stamp.split_once(':').unwrap().1);
    let text = folded(&old.parts[0].text);
    f.index.put_passages(&[(old, text)]).unwrap();
    assert!(f.indexed(" ba ").is_empty());
    // The next search makes it again from the store, with nothing asked of the researcher.
    assert_eq!(
        listed(&f.find(&request("Bâ"))),
        ["Le Musulman 12 | 1 | 0 | Bâ"]
    );
}

#[test]
fn a_word_is_found_however_its_letters_are_drawn() {
    let f = Fixture::new();
    let doc = f.document("Al-Nour", InputKind::Pdf);
    f.extraction(
        &doc,
        &[
            "قال الشيخ ﻣﹸﺤﹶﻤﱠﺪ إن الإســلام قديم",
            "Un oﬃcier du XIXᵉ siècle, محمد.",
        ],
    );
    // As typed, and as pasted from a PDF.
    for query in ["محمد", "ﻣﺤﻤﺪ"] {
        assert_eq!(
            listed(&f.find(&request(query))),
            ["Al-Nour | 1 | 0 | ﻣﹸﺤﹶﻤﱠﺪ", "Al-Nour | 2 | 0 | محمد"],
            "{query}"
        );
    }
    for (query, found) in [
        ("الإسلام", "Al-Nour | 1 | 0 | الإســلام"),
        ("officier", "Al-Nour | 2 | 0 | oﬃcier"),
        ("XIXe siècle", "Al-Nour | 2 | 0 | XIXᵉ siècle"),
    ] {
        assert_eq!(listed(&f.find(&request(query))), [found]);
    }
}

#[test]
fn an_index_prepared_before_drawn_letters_were_found_is_made_again() {
    let f = Fixture::new();
    let doc = f.document("Al-Nour", InputKind::Pdf);
    f.extraction(&doc, &["الشيخ ﻣﺤﻤﺪ"]);
    assert_eq!(f.find(&request("محمد")).matches, 1);
    // The passage as the previous version indexed it: its letters as the text stores them.
    let mut old = f.indexed("محمد").remove(0);
    old.stamp = format!("6:{}", old.stamp.split_once(':').unwrap().1);
    let text = format!(" {} ", old.parts[0].text);
    f.index.put_passages(&[(old, text)]).unwrap();
    assert!(f.indexed("محمد").is_empty() && f.indexed("ﻣﺤﻤﺪ").len() == 1);
    assert_eq!(f.find(&request("محمد")).matches, 1);
}

/// Past the matches listed, every document with a match is still counted (1.13.0-rc2, B3).
#[test]
fn documents_are_counted_past_the_matches_listed() {
    let f = Fixture::new();
    let many = "de ".repeat(crate::MAX_LISTED + 10);
    let a = f.document("A", InputKind::Pdf);
    let b = f.document("B", InputKind::Pdf);
    let c = f.document("C", InputKind::Pdf);
    f.extraction(&a, &[many.as_str()]);
    f.extraction(&b, &["de Bamako"]);
    f.extraction(&c, &["à Kaolack"]);
    let view = f.find(&request("de"));
    assert_eq!(view.listed as usize, crate::MAX_LISTED);
    assert_eq!(view.documents.len(), 1, "only A's matches are listed");
    assert_eq!(view.documents_matched, 2);
}

/// The matches listed are the first by title and in reading order, whatever the order in which
/// the index gives the passages, and every other is counted.
#[test]
fn the_first_matches_by_title_are_listed_in_whatever_order_documents_are_read() {
    let f = Fixture::new();
    let mut expected = Vec::new();
    let mut titles: Vec<String> = (0..40).map(|d| format!("Lettre {d:02}")).collect();
    // Made in another order than their titles', so that each may be read before or after.
    titles.sort_by_key(|t| fold::folded(t).chars().rev().collect::<String>());
    for (d, title) in titles.iter().enumerate() {
        let doc = f.document(title, InputKind::Pdf);
        let counts: Vec<usize> = (0..3).map(|p| (d * 7 + p * 13) % 40).collect();
        let pages: Vec<String> = counts
            .iter()
            .map(|n| format!("Rapport. {}", "La Mission, la mission. ".repeat(*n)))
            .collect();
        f.extraction(&doc, &pages.iter().map(String::as_str).collect::<Vec<_>>());
        for (p, n) in counts.into_iter().enumerate() {
            for nth in 0..n * 2 {
                let words = ["Mission", "mission"][nth % 2];
                expected.push(format!("{title} | {} | {nth} | {words}", p + 1));
            }
        }
    }
    // By title, a page's matches staying as they are read.
    expected.sort_by_key(|line| {
        let mut parts = line.split(" | ").map(str::to_string);
        (
            parts.next(),
            parts.next(),
            parts.next().and_then(|n| n.parse::<u32>().ok()),
        )
    });
    assert!(expected.len() > crate::MAX_LISTED * 2);
    let view = f.find(&request("mission"));
    assert_eq!(view.matches as usize, expected.len());
    assert_eq!(view.listed as usize, crate::MAX_LISTED);
    assert_eq!(view.documents_matched, 40);
    assert_eq!(listed(&view), expected[..crate::MAX_LISTED]);
}

/// A newer search stops one that is still reading its passages.
#[test]
fn a_search_stops_while_it_reads_when_a_newer_one_has_begun() {
    let f = Fixture::new();
    let doc = f.document("Le Musulman 12", InputKind::Pdf);
    f.extraction(&doc, &["La mission.", "La mission.", "La mission."]);
    f.search.prepare(f.project, &never, &quiet).unwrap();
    // Asked once for the job, then as each passage comes: true from the second passage on.
    let asked = std::cell::Cell::new(0);
    let newer = || {
        asked.set(asked.get() + 1);
        asked.get() > 2
    };
    let ended = f
        .search
        .search(f.project, &request("mission"), &newer, &quiet);
    assert!(matches!(ended, Err(SearchError::Stopped)));
    assert_eq!(asked.get(), 3, "the third passage is not read");
}
