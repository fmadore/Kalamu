//! A literature review of fourteen publications, twelve of them kept: read under two versions of
//! one prompt by two models, one article read under both, another twice alike, a scan whose text
//! lacks a page, one waiting, one that failed and one never read.

use std::collections::BTreeMap;

use kalamu_core::analysis::cited::{CitedEntry, CitedValue, Evidence, Unsupported};
use kalamu_core::{
    AnalysisSchema, Anchor, DerivedFrom, DocumentId, DocumentReference, Field, FieldAnswer,
    FieldKind, FieldValue, Snapshot,
};
use serde_json::json;

use super::*;
use crate::{AnswerMatrix, MatrixAsk};

pub(super) const FLASH: &str = "gemini-3.8-flash";
pub(super) const PRO: &str = "gemini-3.8-pro";

pub(super) fn words() -> DecisionWords {
    let every = [("Kept", "Set aside"), ("Gardé", "Écarté")];
    DecisionWords::new(every[0], &every)
}

fn field(label: &str, kind: FieldKind) -> Field {
    Field {
        key: String::new(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    }
}

fn choice(values: &[&str]) -> FieldKind {
    FieldKind::Choice {
        values: values.iter().map(|v| v.to_string()).collect(),
    }
}

/// The first version of the prompt asks an argument and the sources; the second words the
/// argument otherwise and asks for the limits the authors state.
fn schema(version: u32) -> AnalysisSchema {
    let mut argument = field("Argument", FieldKind::Text);
    let sources = FieldKind::Cited {
        fields: vec![
            field("Kind", choice(&["Archives", "Interviews", "Press"])),
            field("Use", choice(&["Used by the authors", "Only discussed"])),
        ],
        max: None,
        answer: false,
    };
    let mut fields = vec![field("Sources", sources)];
    if version == 1 {
        fields.insert(0, argument);
    } else {
        argument.instructions = "In one sentence, as the authors put it.".into();
        fields.insert(0, argument);
        fields.push(field("Limits stated by the authors", FieldKind::Text));
    }
    let mut schema = AnalysisSchema { fields };
    schema.assign_keys();
    schema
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

pub(super) fn says(key: &str, value: &str) -> FieldAnswer {
    answer(key, FieldValue::Text(value.into()))
}

/// A source the document names, with a passage of it on `page`; without one, an entry no
/// passage shows.
pub(super) fn source_named(
    kind: &str,
    how: &str,
    page: Option<u32>,
) -> (Vec<FieldAnswer>, Option<Evidence>) {
    let evidence = page.map(|page| Evidence {
        anchor: Anchor {
            part: page - 1,
            start: 10 * page,
            end: 10 * page + 5,
        },
        quote: format!("{kind} on page {page}"),
        turn: page,
        end_turn: None,
        speaker: None,
        speakers: Vec::new(),
        start_ms: None,
        end_ms: None,
        page: Some(PieceRef::page(page)),
        unsure: false,
        added: false,
    });
    (vec![says("kind", kind), says("use", how)], evidence)
}

pub(super) fn cited(named: Vec<(Vec<FieldAnswer>, Option<Evidence>)>) -> FieldAnswer {
    let mut value = CitedValue::default();
    for (at, (answers, evidence)) in named.into_iter().enumerate() {
        let id = at as u32 + 1;
        match evidence {
            Some(evidence) => value.entries.push(CitedEntry {
                id,
                answers,
                evidence: vec![evidence],
                ..CitedEntry::default()
            }),
            None => {
                value.dropped += 1;
                value.unsupported.push(Unsupported {
                    id,
                    answers,
                    rejected: Vec::new(),
                });
            }
        }
        value.numbered = id;
    }
    answer("sources", FieldValue::Cited(value))
}

/// What became of a document given to a job.
enum Given {
    Says(Vec<FieldAnswer>),
    Waits,
    Fails,
}

impl Fixture {
    /// An analysis under a version of the prompt, asked and answered at `at`.
    fn asked(&self, at: i64, version: u32, model: &str, given: Vec<(&SourceFile, Given)>) -> Job {
        let waits = given.iter().any(|(_, g)| matches!(g, Given::Waits));
        let setup = Setup {
            id: SetupId::new(),
            label: model.into(),
            provider: ProviderId::new("gemini"),
            model: model.into(),
            prompt: PromptSnapshot {
                preset_id: Some("mine.evidence".into()),
                preset_name: "Evidence for the review".into(),
                template: String::new(),
                text: format!("Version {version}"),
                user_prompt: String::new(),
                schema: Some(schema(version)),
            },
            options: SetupOptions::default(),
            merge: None,
            pages_cap: None,
            windows: None,
        };
        let job = Job {
            id: JobId::new(),
            name: format!("Evidence, {at}"),
            task: Task::Analysis,
            created_at: Timestamp(at),
            sources: given.iter().map(|(s, _)| (*s).clone()).collect(),
            setups: vec![setup],
            settings: JobSettings::default(),
            output: OutputSettings::default(),
            status: match waits {
                true => JobStatus::Paused,
                false => JobStatus::Completed,
            },
        };
        self.store.create_job(&job).unwrap();
        for (source, given) in given {
            let key = format!("{}-{}", job.id, source.id);
            let status = match &given {
                Given::Says(_) => PieceStatus::Done,
                Given::Waits => PieceStatus::Pending,
                Given::Fails => PieceStatus::Failed,
            };
            let read = matches!(given, Given::Says(_));
            if let Given::Says(fields) = given {
                self.store
                    .put_result(&StoredResult {
                        cache_key: key.clone(),
                        provider: ProviderId::new("gemini"),
                        model: model.into(),
                        output: ProcessOutput {
                            fields,
                            ..ProcessOutput::default()
                        },
                        request: Vec::new(),
                        cost_usd: Some(0.01),
                        duration_ms: 1,
                        created_at: Timestamp(at + 500),
                        read_on: None,
                    })
                    .unwrap();
            }
            self.store
                .upsert_piece(&PieceState {
                    job_id: job.id,
                    setup_id: job.setups[0].id,
                    source_id: source.id,
                    index: 0,
                    piece: PieceRef::Whole,
                    status,
                    cache_key: read.then_some(key),
                    error: None,
                    reason: None,
                    attempts: 1,
                    updated_at: Timestamp(at + 500),
                    alone: false,
                })
                .unwrap();
        }
        job
    }

    pub(super) fn correct(&self, job: &Job, source: SourceId, fields: Option<Vec<FieldAnswer>>) {
        self.store
            .put_correction(&Correction {
                job_id: job.id,
                setup_id: job.setups[0].id,
                source_id: source,
                index: 0,
                text: None,
                fields,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap();
    }
}

/// The review: its files' names, in the order they were added.
pub(super) const FILES: [&str; 14] = [
    "diallo", "ba", "kane", "haan-a", "haan-b", "traore", "sow", "scan", "ndiaye", "ly", "cisse",
    "barry", "sarr", "fall",
];

pub(in crate::tests) struct Review {
    pub(super) f: Fixture,
    pub(in crate::tests) project: ProjectId,
    pub(super) sources: Vec<SourceFile>,
    docs: Vec<DocumentId>,
    /// The job that read most of them, under the second version.
    pub(super) second: Job,
    /// Every job of the review, the oldest first.
    pub(super) jobs: Vec<JobId>,
}

impl Review {
    pub(super) fn at(name: &str) -> usize {
        FILES.iter().position(|n| *n == name).unwrap()
    }

    pub(super) fn doc(&self, name: &str) -> DocumentId {
        self.docs[Self::at(name)]
    }

    pub(in crate::tests) fn matrix(&self, ask: &MatrixAsk) -> AnswerMatrix {
        self.f.projects.answer_matrix(ask, &words()).unwrap()
    }

    pub(super) fn shown(&self, ask: &MatrixAsk) -> AnswerMatrix {
        self.matrix(ask).shown(&ask.filter, ask.order)
    }

    pub(super) fn ask(&self) -> MatrixAsk {
        MatrixAsk::of(self.project)
    }
}

fn used(argument: &str) -> Vec<FieldAnswer> {
    vec![
        says("argument", argument),
        cited(vec![
            source_named("Archives", "Used by the authors", Some(4)),
            source_named("Interviews", "Only discussed", Some(9)),
        ]),
    ]
}

/// Twelve publications kept, one set aside and one not decided on.
pub(super) fn review() -> Review {
    let f = fixture();
    let project = f.projects.create("Literature review", "").unwrap().id;
    let mut sources: Vec<SourceFile> = FILES
        .iter()
        .map(|name| f.file(&format!("{name}.pdf"), name))
        .collect();
    let docs = f
        .projects
        .add_documents(project, sources.clone(), None)
        .unwrap();
    let reference = |name: &str, key: Option<&str>, authors: &[(&str, &str)], year: u32| {
        let at = Review::at(name);
        let mut document = ProjectStore::document(f.store.as_ref(), docs[at]).unwrap();
        let authors: Vec<_> = authors
            .iter()
            .map(|(family, given)| json!({ "family": family, "given": given }))
            .collect();
        document.reference = Some(DocumentReference {
            key: key.map(String::from),
            csl: json!({ "author": authors, "issued": { "date-parts": [[year]] } }),
        });
        f.store.put_document(&document).unwrap();
    };
    let two = [("Diallo", "Aminata"), ("Koné", "Salif")];
    reference("diallo", Some("diallo2019"), &two, 2019);
    reference("ba", Some("ba2015"), &[("Ba", "Omar")], 2015);
    // Two works under one key, and one with none.
    reference("haan-a", Some("haan1998"), &[("de Haan", "Leo")], 1998);
    reference("haan-b", Some("haan1998"), &[("de Haan", "Leo")], 1998);
    reference("traore", None, &[("Traoré", "Mariam")], 2011);
    f.projects
        .decide(project, &docs[..12], Decide::Keep, &words())
        .unwrap();
    f.projects
        .decide(project, &docs[12..13], Decide::SetAside, &words())
        .unwrap();

    // The scan's text was frozen while its third page could not be read.
    let snapshot = Snapshot {
        id: "scan-text".into(),
        job_id: JobId::new(),
        setup_id: SetupId::new(),
        source_id: SourceId::new(),
        task: Task::TextExtraction,
        original_path: sources[Review::at("scan")].path.clone(),
        sha256: "a".repeat(64),
        parts: Vec::new(),
        missing: vec![3],
        created_at: Timestamp(1),
        lines: Vec::new(),
        turns: Vec::new(),
        speaker_roles: BTreeMap::new(),
        page_regions: Vec::new(),
        original_source: None,
    };
    f.store.put_snapshot(&snapshot).unwrap();
    sources[Review::at("scan")].derived_from = Some(DerivedFrom {
        snapshot_id: snapshot.id,
        job_id: snapshot.job_id,
        setup_id: snapshot.setup_id,
        source_id: snapshot.source_id,
        original_path: snapshot.original_path,
        unit: None,
        timed: false,
        pseudonymised: false,
        made_with: None,
        upstream_sha256: None,
        made_from: None,
        placed: false,
        has_pages: false,
    });

    let of = |name: &str| &sources[Review::at(name)];
    let with_limits = |mut answers: Vec<FieldAnswer>, limits: &str| {
        answers.push(says("limits_stated_by_the_authors", limits));
        Given::Says(answers)
    };
    let first = f.asked(
        1_000,
        1,
        FLASH,
        vec![
            (of("kane"), Given::Says(used("Trade made the town."))),
            (of("traore"), Given::Says(used("Women held the market."))),
        ],
    );
    let second = f.asked(
        2_000,
        2,
        FLASH,
        vec![
            (
                of("diallo"),
                with_limits(used("Imams shaped it."), "One city."),
            ),
            (
                of("ba"),
                with_limits(
                    vec![
                        says("argument", "The archive is silent."),
                        cited(vec![source_named("Archives", "Only discussed", Some(2))]),
                    ],
                    "",
                ),
            ),
            (of("haan-a"), with_limits(used("Islands traded."), "")),
            (
                of("haan-b"),
                with_limits(used("Islands fished."), "Few boats."),
            ),
            (of("traore"), with_limits(used("Women ran the market."), "")),
            (of("sow"), with_limits(used("The school came late."), "")),
            (
                of("scan"),
                with_limits(
                    vec![
                        says("argument", "The strike began in the port."),
                        cited(vec![source_named("Press", "Used by the authors", None)]),
                    ],
                    "",
                ),
            ),
            (of("ly"), Given::Fails),
            (of("barry"), with_limits(used("Rain decided."), "")),
            (of("sarr"), with_limits(used("Not of the subject."), "")),
        ],
    );
    let other = f.asked(
        3_000,
        2,
        PRO,
        vec![(of("sow"), with_limits(used("The school came first."), ""))],
    );
    let again = f.asked(
        4_000,
        2,
        FLASH,
        vec![
            (
                of("barry"),
                with_limits(used("Rain and locusts decided."), ""),
            ),
            (of("ndiaye"), Given::Waits),
        ],
    );
    let jobs: Vec<JobId> = [&first, &second, &other, &again].map(|j| j.id).into();
    for job in &jobs {
        f.projects.link_job(project, *job, None).unwrap();
    }
    f.projects
        .set_preferred(
            project,
            docs[Review::at("sow")],
            Task::Analysis,
            Some((other.id, other.setups[0].id)),
        )
        .unwrap();
    Review {
        f,
        project,
        docs,
        sources,
        second,
        jobs,
    }
}

/// A project of `size` publications, all kept and read by one analysis, for a timing.
pub(in crate::tests) fn many(size: usize) -> Review {
    let f = fixture();
    let project = f.projects.create("Literature review", "").unwrap().id;
    let one = f.file("one.pdf", "one");
    let sources: Vec<SourceFile> = (0..size)
        .map(|n| SourceFile {
            id: SourceId::new(),
            sha256: kalamu_core::fingerprint::sha256_hex(n.to_string().as_bytes()),
            path: format!("/library/article-{n:05}.pdf"),
            file_name: format!("article-{n:05}.pdf"),
            ..one.clone()
        })
        .collect();
    let docs = f
        .projects
        .add_documents(project, sources.clone(), None)
        .unwrap();
    f.projects
        .decide(project, &docs, Decide::Keep, &words())
        .unwrap();
    let says = |n: usize| Given::Says(used(&format!("The argument of article {n}.")));
    let given = sources.iter().enumerate().map(|(n, s)| (s, says(n)));
    let second = f.asked(1_000, 1, FLASH, given.collect());
    f.projects.link_job(project, second.id, None).unwrap();
    let jobs = vec![second.id];
    Review {
        f,
        project,
        docs,
        sources,
        second,
        jobs,
    }
}
