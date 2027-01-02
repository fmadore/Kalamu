//! The dictionary over a real job database: names gathered from several jobs through the
//! researcher's corrections, merges and their undoing, pairs kept apart, and what survives a
//! restart.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use kalamu_core::{
    AnalysisSchema, Collection, CollectionId, Correction, Document, DocumentId, DocumentLink,
    Field, FieldAnswer, FieldKind, FieldValue, InputKind, Job, JobId, JobSettings, JobStatus,
    JobStore, OutputSettings, PieceRef, PieceState, PieceStatus, ProcessOutput, Project,
    ProjectStore, PromptSnapshot, ProviderId, Setup, SetupId, SetupOptions, SourceFile, SourceId,
    StoredResult, Task, Timestamp,
};
use kalamu_store::SqliteStore;

use super::*;

mod alike;
mod alike_list;
mod export;
mod proposals;
mod pseudonyms;
mod translations;

struct Fixture {
    dictionary: Dictionary,
    store: Arc<SqliteStore>,
    project: ProjectId,
}

fn list(key: &str, label: &str) -> Field {
    Field {
        key: key.into(),
        label: label.into(),
        instructions: String::new(),
        kind: FieldKind::List { max: None },
        reason: false,
        no_dictionary: false,
        part: None,
    }
}

fn source(name: &str) -> SourceFile {
    SourceFile {
        id: SourceId::new(),
        path: format!(r"C:\archive\{name}.pdf"),
        file_name: format!("{name}.pdf"),
        sha256: name.into(),
        size_bytes: 1,
        modified_ms: None,
        kind: InputKind::Pdf,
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

fn fixture_on(store: Arc<SqliteStore>) -> Fixture {
    let project = Project {
        id: ProjectId::new(),
        name: "Missions".into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project).unwrap();
    Fixture {
        dictionary: Dictionary::new(store.clone(), store.clone(), store.clone()),
        project: project.id,
        store,
    }
}

fn fixture() -> Fixture {
    fixture_on(Arc::new(SqliteStore::in_memory().unwrap()))
}

/// What one set-up answered for one document: people, then places.
type Answer<'a> = (&'a [&'a str], &'a [&'a str]);

impl Fixture {
    fn document(&self, name: &str) -> (DocumentId, SourceFile) {
        let source = source(name);
        let document = Document {
            id: DocumentId::new(),
            project_id: self.project,
            title: name.into(),
            source: source.clone(),
            created_at: Timestamp::now(),
            tags: Vec::new(),
            source_description: Default::default(),
            reference: None,
        };
        self.store.put_document(&document).unwrap();
        (document.id, source)
    }

    /// An analysis of `task` over the documents, one set-up per answer list, each document's
    /// one piece answered as given, and tied to the documents.
    fn analysis(&self, documents: &[(DocumentId, SourceFile)], answers: &[&[Answer<'_>]]) -> Job {
        let schema = AnalysisSchema {
            fields: vec![
                list("people", "People"),
                list("places", "Places"),
                Field {
                    key: "summary".into(),
                    label: "Summary".into(),
                    instructions: String::new(),
                    kind: FieldKind::Text,
                    reason: false,
                    no_dictionary: false,
                    part: None,
                },
            ],
        };
        let setups: Vec<Setup> = answers
            .iter()
            .enumerate()
            .map(|(i, _)| Setup {
                id: SetupId::new(),
                label: format!("model-{i}"),
                provider: ProviderId::new("gemini"),
                model: format!("model-{i}"),
                prompt: PromptSnapshot {
                    preset_id: None,
                    preset_name: "People and places".into(),
                    template: String::new(),
                    text: String::new(),
                    user_prompt: String::new(),
                    schema: Some(schema.clone()),
                },
                options: SetupOptions::default(),
                merge: None,
                pages_cap: None,
                windows: None,
            })
            .collect();
        let job = Job {
            id: JobId::new(),
            name: "People and places".into(),
            task: Task::Analysis,
            created_at: Timestamp::now(),
            sources: documents.iter().map(|(_, s)| s.clone()).collect(),
            setups,
            settings: JobSettings::default(),
            output: OutputSettings::default(),
            status: JobStatus::Completed,
        };
        self.store.create_job(&job).unwrap();
        for (setup, per_document) in job.setups.iter().zip(answers) {
            for ((document, source), (people, places)) in documents.iter().zip(*per_document) {
                let key = format!("{}-{}-{}", job.id, setup.id, source.id);
                let strings = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
                self.store
                    .put_result(&StoredResult {
                        cache_key: key.clone(),
                        provider: ProviderId::new("gemini"),
                        model: setup.model.clone(),
                        output: ProcessOutput {
                            fields: vec![
                                answer("people", FieldValue::List(strings(people))),
                                answer("places", FieldValue::List(strings(places))),
                                answer("summary", FieldValue::Text("A letter.".into())),
                            ],
                            ..ProcessOutput::default()
                        },
                        request: Vec::new(),
                        cost_usd: Some(0.01),
                        duration_ms: 1,
                        created_at: Timestamp::now(),
                        read_on: None,
                    })
                    .unwrap();
                self.store
                    .upsert_piece(&PieceState {
                        job_id: job.id,
                        setup_id: setup.id,
                        source_id: source.id,
                        index: 0,
                        piece: PieceRef::page(1),
                        status: PieceStatus::Done,
                        cache_key: Some(key),
                        error: None,
                        reason: None,
                        attempts: 1,
                        updated_at: Timestamp::now(),
                        alone: false,
                    })
                    .unwrap();
                self.store
                    .put_link(&DocumentLink {
                        document_id: *document,
                        job_id: job.id,
                        source_id: source.id,
                        linked_at: Timestamp::now(),
                    })
                    .unwrap();
            }
        }
        job
    }

    fn view(&self) -> DictionaryView {
        self.dictionary.view(self.project, None).unwrap()
    }
}

fn answer(key: &str, value: FieldValue) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value,
        reason: None,
        inferred: None,
        context: None,
    }
}

fn row<'a>(view: &'a DictionaryView, namespace: &str, label: &str) -> &'a DictionaryRow {
    view.rows
        .iter()
        .find(|r| r.namespace == namespace && r.label == label)
        .unwrap_or_else(|| panic!("no row {namespace}/{label}"))
}

fn form(form: &str) -> Item {
    Item::Form { form: form.into() }
}

#[test]
fn names_are_gathered_across_jobs_counting_documents_and_agreement() {
    let f = fixture();
    let letter = f.document("letter");
    let report = f.document("report");
    // Two models read the letter; only one lists the imam.
    f.analysis(
        std::slice::from_ref(&letter),
        &[
            &[(&["Moussa Traoré", "  El Hadj   Oumar "], &["Kankan"])],
            &[(&["El Hadj Oumar"], &["Kankan"])],
        ],
    );
    f.analysis(
        std::slice::from_ref(&report),
        &[&[(&["El Hadj Oumar", "Kankan"], &["Bamako"])]],
    );

    let view = f.view();
    assert_eq!((view.documents, view.documents_read), (2, 2));
    let keys: Vec<(&str, &str)> = view
        .namespaces
        .iter()
        .map(|n| (n.key.as_str(), n.label.as_str()))
        .collect();
    assert_eq!(keys, vec![("people", "People"), ("places", "Places")]);

    let oumar = row(&view, "people", "El Hadj Oumar");
    assert_eq!((oumar.documents, oumar.listed, oumar.read), (2, 3, 3));
    let moussa = row(&view, "people", "Moussa Traoré");
    assert_eq!((moussa.documents, moussa.listed, moussa.read), (1, 1, 2));
    // The same spelling in two fields is two rows: a person is not a town.
    assert_eq!(row(&view, "people", "Kankan").documents, 1);
    assert_eq!(row(&view, "places", "Kankan").documents, 1);
    assert!(view.rows.iter().all(|r| r.namespace != "summary"));

    let evidence = f
        .dictionary
        .evidence(f.project, "people", &["Moussa Traoré".into()])
        .unwrap();
    assert_eq!(evidence.len(), 1);
    assert_eq!(evidence[0].document, "letter");
    assert_eq!(evidence[0].setup_label, "model-0");
}

#[test]
fn the_researchers_corrected_answers_replace_the_models() {
    let f = fixture();
    let letter = f.document("letter");
    let job = f.analysis(
        std::slice::from_ref(&letter),
        &[&[(&["Moussa Traore"], &[])]],
    );
    f.store
        .put_correction(&Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: letter.1.id,
            index: 0,
            text: None,
            fields: Some(vec![answer(
                "people",
                FieldValue::List(vec!["Moussa Traoré".into()]),
            )]),
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    let view = f.view();
    assert_eq!(row(&view, "people", "Moussa Traoré").documents, 1);
    assert!(view.rows.iter().all(|r| r.label != "Moussa Traore"));
}

#[test]
fn a_name_the_researcher_added_is_a_spelling_like_any_other_said_to_be_theirs() {
    let f = fixture();
    let letter = f.document("letter");
    let job = f.analysis(
        std::slice::from_ref(&letter),
        &[&[(&["Moussa Traoré"], &[])]],
    );
    let model = kalamu_core::list_items::add_items(
        &[
            answer("people", FieldValue::List(vec!["Moussa Traoré".into()])),
            answer("places", FieldValue::List(Vec::new())),
            answer("summary", FieldValue::Text("A letter.".into())),
        ],
        "people",
        &["Almamy  Samory".into()],
    )
    .0;
    f.store
        .put_correction(&Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: letter.1.id,
            index: 0,
            text: None,
            fields: Some(model),
            reviewed: false,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    let view = f.view();
    assert_eq!(row(&view, "people", "Almamy Samory").documents, 1);
    assert_eq!(row(&view, "people", "Moussa Traoré").documents, 1);
    let evidence = f
        .dictionary
        .evidence(
            f.project,
            "people",
            &["Almamy Samory".into(), "Moussa Traoré".into()],
        )
        .unwrap();
    assert_eq!(evidence.len(), 1);
    assert_eq!(
        evidence[0].forms,
        vec!["Almamy Samory".to_string(), "Moussa Traoré".to_string()]
    );
    assert_eq!(evidence[0].by_hand, vec!["Almamy Samory".to_string()]);
}

#[test]
fn variants_are_merged_relabelled_split_and_kept_apart() {
    let f = fixture();
    let docs = [f.document("a"), f.document("b"), f.document("c")];
    f.analysis(
        &docs,
        &[&[
            (&["Moussa Traoré"], &["Côte d'Ivoire"]),
            (&["Traore Moussa"], &["Ivory Coast"]),
            (&["Moussa Traoré"], &["Côte d’Ivoire"]),
        ]],
    );
    let view = f.view();
    // Accents and word order set aside, the two spellings are offered as possibly one; the
    // translated name is not, and the curly apostrophe is.
    let moussa = row(&view, "people", "Moussa Traoré");
    assert_eq!(moussa.similar, vec!["form:Traore Moussa".to_string()]);
    assert!(row(&view, "places", "Ivory Coast").similar.is_empty());
    assert_eq!(row(&view, "places", "Côte d'Ivoire").similar.len(), 1);

    // Multilingual variants are merged by the researcher, under a label of their own.
    let country = f
        .dictionary
        .merge(
            f.project,
            "places",
            &[
                form("Côte d'Ivoire"),
                form("Ivory Coast"),
                form("Côte d’Ivoire"),
            ],
            " Côte d'Ivoire  (colony) ",
        )
        .unwrap();
    let view = f.view();
    let merged = row(&view, "places", "Côte d'Ivoire (colony)");
    assert_eq!(merged.entry, Some(country.id));
    assert_eq!((merged.documents, merged.forms.len()), (3, 3));
    assert!(merged.reviewed);
    // An export writes the answers under that label, in its field only.
    let labels = f.dictionary.labels(f.project).unwrap();
    let written = ["Ivory Coast".to_string(), "Côte d’Ivoire".to_string()];
    assert_eq!(
        labels.applied("places", &written),
        ["Côte d'Ivoire (colony)"]
    );
    assert_eq!(labels.applied("people", &written), written);

    // Two people who share a look are kept apart, then cannot be merged.
    f.dictionary
        .keep_apart(
            f.project,
            "people",
            &form("Moussa Traoré"),
            &form("Traore Moussa"),
        )
        .unwrap();
    let view = f.view();
    let moussa = row(&view, "people", "Moussa Traoré");
    assert!(moussa.similar.is_empty());
    assert_eq!(moussa.apart.len(), 1);
    let (a, b) = (
        moussa.entry.unwrap(),
        row(&view, "people", "Traore Moussa").entry.unwrap(),
    );
    assert!(matches!(
        f.dictionary.merge(
            f.project,
            "people",
            &[Item::Entry { id: a }, Item::Entry { id: b }],
            "Moussa Traoré"
        ),
        Err(DictionaryError::KeptApart)
    ));
    assert!(matches!(
        f.dictionary.merge(
            f.project,
            "people",
            &[Item::Entry { id: country.id }, form("x")],
            "x"
        ),
        Err(DictionaryError::Namespaces)
    ));
    f.dictionary.undo_apart(f.project, a, b).unwrap();
    f.dictionary
        .merge(
            f.project,
            "people",
            &[Item::Entry { id: b }, Item::Entry { id: a }],
            "Moussa Traoré",
        )
        .unwrap();
    let view = f.view();
    let moussa = row(&view, "people", "Moussa Traoré");
    assert_eq!(moussa.entry, Some(a), "the older entry keeps its id");
    assert_eq!(moussa.documents, 3);

    // Splitting a form out undoes part of a merge; the rest stays reviewed.
    f.dictionary
        .split(f.project, country.id, &["Ivory Coast".into()])
        .unwrap();
    f.dictionary
        .relabel(f.project, country.id, "Côte d'Ivoire")
        .unwrap();
    let view = f.view();
    assert_eq!(row(&view, "places", "Côte d'Ivoire").forms.len(), 2);
    let loose = row(&view, "places", "Ivory Coast");
    assert_eq!((loose.entry, loose.reviewed), (None, false));
    // Splitting every form out removes the entry.
    f.dictionary
        .split(
            f.project,
            country.id,
            &["Côte d'Ivoire".into(), "Côte d’Ivoire".into()],
        )
        .unwrap();
    assert!(f.view().rows.iter().all(|r| r.entry != Some(country.id)));
}

/// Names of several words that sound alike are possibly the same, whatever the transliteration;
/// what often sounds alike and is not is left alone.
#[test]
fn names_that_sound_alike_are_possibly_the_same() {
    let f = fixture();
    let docs = [f.document("a")];
    let people = [
        "Aboubacar Cissé",
        "Cissé, Aboubakar",
        "Ahmadou Bamba (1853-1927)",
        "Cheikh Amadou Bamba",
        "Amadou Bamba (1990)",
        "Bamba, Amadou, 1990-",
        "Amadou Bamba, 1990-2020",
        // A silent letter, and one that is heard; one surname under two titles, one initial for
        // two forenames, two sisters.
        "Alpha Condé",
        "Alpha Conté",
        "Imam Traoré",
        "El Hadj Traoré",
        "Traoré",
        "I. Sanou",
        "E. Sanou",
        "Aminata Sow",
        "Aminata Sy",
    ];
    // Towns of one word: Kouba is in Algiers. Numbers, Roman and of other scripts.
    let places = [
        "Cuba",
        "Kouba",
        "XVIIe siècle",
        "XVIIIe siècle",
        "Mosquée Hassan II",
        "Mosquée Hassan III",
        "مؤتمر باماكو ٢٠٠١",
        "مؤتمر باماكو ٢٠١١",
        "Bobo-Dioulasso",
        "Bobo Diulasso",
        "Fin du XIXe siècle",
        "Fin du XIXème siècle",
    ];
    f.analysis(&docs, &[&[(&people, &places)]]);
    let view = f.view();
    let alike = |namespace: &str, label: &str| -> Vec<String> {
        let keys = &row(&view, namespace, label).similar;
        keys.iter()
            .map(|k| k.trim_start_matches("form:").to_string())
            .collect()
    };
    assert_eq!(alike("people", "Aboubacar Cissé"), ["Cissé, Aboubakar"]);
    // A date goes with the name written without one, and not with another date; a life not over
    // when it was written, with its end.
    let [undated, born, living, over] = [people[3], people[4], people[5], people[6]];
    for (dated, mut others) in [
        (people[2], vec![undated]),
        (undated, vec![people[2], born, over, living]),
        (born, vec![undated, living]),
        (living, vec![born, over, undated]),
        (over, vec![living, undated]),
    ] {
        let mut found = alike("people", dated);
        found.sort_unstable();
        others.sort_unstable();
        assert_eq!(found, others, "{dated}");
    }
    for alone in &people[7..] {
        assert!(alike("people", alone).is_empty(), "{alone}");
    }
    for alone in &places[..8] {
        assert!(alike("places", alone).is_empty(), "{alone}");
    }
    assert_eq!(alike("places", places[8]), [places[9]]);
    assert_eq!(alike("places", places[10]), [places[11]]);

    // Two people for the researcher are no longer offered as one.
    let kept = [form("Aboubacar Cissé"), form("Cissé, Aboubakar")];
    f.dictionary
        .keep_apart(f.project, "people", &kept[0], &kept[1])
        .unwrap();
    assert!(
        row(&f.view(), "people", "Aboubacar Cissé")
            .similar
            .is_empty()
    );
}

#[test]
fn decisions_survive_a_restart_and_entries_without_evidence_are_marked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jobs.sqlite");
    let (project, job, entry) = {
        let f = fixture_on(Arc::new(SqliteStore::open(&path).unwrap()));
        let letter = f.document("letter");
        let job = f.analysis(
            std::slice::from_ref(&letter),
            &[&[(&["Père Éric", "Pere Eric"], &[])]],
        );
        let entry = f
            .dictionary
            .merge(
                f.project,
                "people",
                &[form("Père Éric"), form("Pere Eric")],
                "Père Éric",
            )
            .unwrap();
        f.dictionary
            .set_reviewed(f.project, "people", &[Item::Entry { id: entry.id }], false)
            .unwrap();
        (f.project, job, entry.id)
    };
    let store = Arc::new(SqliteStore::open(&path).unwrap());
    let dictionary = Dictionary::new(store.clone(), store.clone(), store.clone());
    let view = dictionary.view(project, None).unwrap();
    assert_eq!(view.rows.len(), 1);
    assert_eq!(view.rows[0].entry, Some(entry));
    assert!(!view.rows[0].reviewed);
    assert_eq!(view.namespaces[0].to_review, 1);

    // The job deleted, the entry stays, its evidence gone.
    store.delete_job(job.id).unwrap();
    let view = dictionary.view(project, None).unwrap();
    assert!(view.rows[0].unseen);
    assert_eq!(view.rows[0].documents, 0);
}

#[test]
fn many_rows_are_marked_reviewed_together_or_none_is() {
    let f = fixture();
    let letter = f.document("letter");
    f.analysis(
        std::slice::from_ref(&letter),
        &[&[(
            &["Père Éric", "Pere Eric", "Imam Diallo", "Governor Clozel"],
            &[],
        )]],
    );
    let entry = f
        .dictionary
        .merge(
            f.project,
            "people",
            &[form("Père Éric"), form("Pere Eric")],
            "Père Éric",
        )
        .unwrap();
    let mark = |items: &[Item], reviewed| {
        f.dictionary
            .set_reviewed(f.project, "people", items, reviewed)
    };
    let reviewed = || -> Vec<(String, bool)> {
        let mut rows: Vec<(String, bool)> = f
            .view()
            .rows
            .into_iter()
            .map(|r| (r.label, r.reviewed))
            .collect();
        rows.sort();
        rows
    };
    let all = |a: bool, b: bool, c: bool| {
        [("Governor Clozel", a), ("Imam Diallo", b), ("Père Éric", c)]
            .map(|(label, done)| (label.to_string(), done))
    };
    let eric = Item::Entry { id: entry.id };
    mark(std::slice::from_ref(&eric), false).unwrap();
    assert_eq!(reviewed(), all(false, false, false));

    // One of them is no longer there: the others are left as they were.
    let gone = Item::Entry { id: EntryId::new() };
    assert!(matches!(
        mark(&[form("Imam Diallo"), eric.clone(), gone], true),
        Err(DictionaryError::NoEntry)
    ));
    assert_eq!(reviewed(), all(false, false, false));

    // A form twice makes one entry, and one an entry holds marks that entry.
    mark(
        &[
            form("Imam Diallo"),
            form("Imam Diallo"),
            form("Pere Eric"),
            form("Governor Clozel"),
        ],
        true,
    )
    .unwrap();
    assert_eq!(reviewed(), all(true, true, true));
    assert_eq!(f.store.entries(f.project).unwrap().len(), 3);

    // Not reviewed again: an entry is, a form alone was never.
    let diallo = f.view().rows.into_iter().find(|r| r.label == "Imam Diallo");
    let diallo = Item::Entry {
        id: diallo.unwrap().entry.unwrap(),
    };
    mark(&[diallo, form("Moussa Keita")], false).unwrap();
    assert_eq!(reviewed(), all(true, false, true));
    assert_eq!(f.store.entries(f.project).unwrap().len(), 3);
}

#[test]
fn a_collection_shows_what_its_documents_name() {
    let f = fixture();
    let letter = f.document("letter");
    let report = f.document("report");
    f.analysis(
        &[letter.clone(), report.clone()],
        &[&[(&["Imam Diallo"], &[]), (&["Governor Clozel"], &[])]],
    );
    let letters = Collection {
        id: CollectionId::new(),
        project_id: f.project,
        name: "Letters".into(),
        created_at: Timestamp::now(),
    };
    f.store.put_collection(&letters).unwrap();
    f.store.add_member(letters.id, letter.0).unwrap();
    let view = f.dictionary.view(f.project, Some(letters.id)).unwrap();
    let labels: Vec<&str> = view.rows.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels, vec!["Imam Diallo"]);
    assert_eq!(view.documents, 1);
}

#[test]
fn cited_themes_and_emic_terms_are_ingested_while_no_dictionary_lists_are_excluded() {
    use kalamu_core::analysis::cited::{CitedEntry, CitedValue, Evidence};
    use kalamu_core::{Anchor, PieceRef, PieceState, PieceStatus, ProcessOutput, StoredResult};
    let f = fixture();
    let doc = f.document("interview");
    let mut absent_field = list("guide_themes_not_found", "Guide themes not found");
    absent_field.no_dictionary = true;
    let schema = AnalysisSchema {
        fields: vec![
            absent_field,
            Field {
                key: "themes".into(),
                label: "Themes".into(),
                instructions: String::new(),
                kind: FieldKind::Cited {
                    fields: vec![Field {
                        key: "name".into(),
                        label: "Name".into(),
                        instructions: String::new(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                        part: None,
                    }],
                    max: None,
                    answer: false,
                },
                reason: false,
                no_dictionary: false,
                part: None,
            },
            Field {
                key: "local_terms_and_idioms".into(),
                label: "Local terms and idioms".into(),
                instructions: String::new(),
                kind: FieldKind::Cited {
                    fields: vec![Field {
                        key: "term".into(),
                        label: "Term".into(),
                        instructions: String::new(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                        part: None,
                    }],
                    max: None,
                    answer: false,
                },
                reason: false,
                no_dictionary: false,
                part: None,
            },
        ],
    };
    let setup_id = SetupId::new();
    let job = Job {
        id: JobId::new(),
        name: "Interview".into(),
        task: Task::Analysis,
        sources: vec![doc.1.clone()],
        setups: vec![Setup {
            id: setup_id,
            label: "Claude".into(),
            provider: ProviderId::new("anthropic"),
            model: "claude".into(),
            prompt: PromptSnapshot {
                preset_id: Some("analysis.interview".into()),
                preset_name: "Interview".into(),
                template: String::new(),
                text: String::new(),
                user_prompt: String::new(),
                schema: Some(schema),
            },
            options: SetupOptions::default(),
            merge: None,
            pages_cap: None,
            windows: None,
        }],
        settings: JobSettings::default(),
        output: OutputSettings::default(),
        status: JobStatus::Completed,
        created_at: Timestamp::now(),
    };
    f.store.create_job(&job).unwrap();
    let ev = Evidence {
        anchor: Anchor {
            part: 0,
            start: 0,
            end: 5,
        },
        quote: "quote".into(),
        turn: 1,
        ..Evidence::default()
    };
    let cited_field = |key: &str, head_key: &str, vals: &[&str]| FieldAnswer {
        key: key.into(),
        value: FieldValue::Cited(CitedValue {
            entries: vals
                .iter()
                .map(|val| CitedEntry {
                    answers: vec![FieldAnswer {
                        key: head_key.into(),
                        value: FieldValue::Text((*val).into()),
                        reason: None,
                        inferred: None,
                        context: None,
                    }],
                    evidence: vec![ev.clone()],
                    ..CitedEntry::default()
                })
                .collect(),
            ..CitedValue::default()
        }),
        reason: None,
        inferred: None,
        context: None,
    };
    let cache_key = format!("{}-cited", job.id);
    f.store
        .put_result(&StoredResult {
            cache_key: cache_key.clone(),
            provider: ProviderId::new("anthropic"),
            model: "claude".into(),
            output: ProcessOutput {
                fields: vec![
                    FieldAnswer {
                        key: "guide_themes_not_found".into(),
                        value: FieldValue::List(vec!["Unmentioned guide topic".into()]),
                        reason: None,
                        inferred: None,
                        context: None,
                    },
                    cited_field("themes", "name", &["Land disputes", "Land conflict"]),
                    cited_field("local_terms_and_idioms", "term", &["Baraka"]),
                ],
                ..ProcessOutput::default()
            },
            request: Vec::new(),
            cost_usd: Some(0.01),
            duration_ms: 1,
            created_at: Timestamp::now(),
            read_on: None,
        })
        .unwrap();
    f.store
        .upsert_piece(&PieceState {
            job_id: job.id,
            setup_id,
            source_id: doc.1.id,
            piece: PieceRef::Whole,
            index: 0,
            status: PieceStatus::Done,
            cache_key: Some(cache_key),
            error: None,
            reason: None,
            attempts: 1,
            updated_at: Timestamp::now(),
            alone: false,
        })
        .unwrap();
    f.store
        .put_link(&DocumentLink {
            document_id: doc.0,
            job_id: job.id,
            source_id: doc.1.id,
            linked_at: Timestamp::now(),
        })
        .unwrap();

    let view = f.dictionary.view(f.project, None).unwrap();
    let ns_keys: Vec<&str> = view.namespaces.iter().map(|n| n.key.as_str()).collect();
    assert!(!ns_keys.contains(&"guide_themes_not_found"));
    assert!(ns_keys.contains(&"themes"));
    assert!(ns_keys.contains(&"local_terms_and_idioms"));

    let entry = f
        .dictionary
        .merge(
            f.project,
            "themes",
            &[form("Land disputes"), form("Land conflict")],
            "Land tenure",
        )
        .unwrap();
    let map = f.dictionary.label_map(f.project, "themes").unwrap();
    assert_eq!(
        map.get("Land disputes").map(String::as_str),
        Some("Land tenure")
    );
    assert_eq!(
        map.get("Land conflict").map(String::as_str),
        Some("Land tenure")
    );
    assert_eq!(entry.label, "Land tenure");

    // Several namespaces at once, each keyed by its own: the same labels.
    let keyed = f
        .dictionary
        .labels_by_namespace(f.project, &["themes", "local_terms_and_idioms"])
        .unwrap();
    let themes: std::collections::BTreeMap<String, String> = keyed
        .iter()
        .filter(|((namespace, _), _)| namespace == "themes")
        .map(|((_, form), label)| (form.clone(), label.clone()))
        .collect();
    assert_eq!(themes, map);
    assert!(
        keyed
            .keys()
            .all(|(namespace, _)| namespace == "themes" || namespace == "local_terms_and_idioms")
    );
    assert!(
        f.dictionary
            .labels_by_namespace(f.project, &[])
            .unwrap()
            .is_empty()
    );
}
