//! The analyses of a project's documents, as groups of columns: what each prompt asked, in every
//! version of it, the ways it read them, and its fields.
//!
//! What makes two set-ups one analysis is the prompt they were given (its preset, whatever it
//! was edited to between the two) and the question the researcher asked with it. What makes two
//! versions of it is the prompt as each froze it ([`kalamu_core::PromptSnapshot::fingerprint`]):
//! its instructions, its request, its fields, its languages of answer. A prompt that comes from
//! no preset is an analysis of its own.

use std::collections::HashMap;

use kalamu_core::fingerprint::{sha256_hex, short_fingerprint};
use kalamu_core::records::is_records;
use kalamu_core::{Field, FieldKind, JobId, ProviderId, Setup, SetupId, Task, Timestamp};

use super::{MatrixAnswer, MatrixColumn, MatrixColumns};
use crate::answered::{LoadedJob, question_of};

/// Between a column's id and a field of its entries, and between an analysis's and a column's
/// key: neither holds one.
const OF: char = '.';

pub(super) struct Analysis<'a> {
    pub(super) id: String,
    pub(super) preset_id: Option<&'a str>,
    pub(super) question: Option<String>,
    pub(super) name: &'a str,
    /// The newest job that asked it.
    pub(super) job: JobId,
    /// The newest first.
    pub(super) versions: Vec<Version<'a>>,
    /// The newest first.
    pub(super) kinds: Vec<Kind<'a>>,
    /// The kind of each set-up that asked it, by its place among `kinds`.
    pub(super) setups: HashMap<(JobId, SetupId), usize>,
}

pub(super) struct Version<'a> {
    /// The whole fingerprint.
    pub(super) prompt: String,
    pub(super) first_asked: Timestamp,
    pub(super) fields: &'a [Field],
}

impl Version<'_> {
    pub(super) fn fingerprint(&self) -> String {
        short_fingerprint(&self.prompt)
    }

    pub(super) fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.key == key)
    }
}

pub(super) struct Kind<'a> {
    pub(super) id: String,
    /// The version, by its place.
    pub(super) version: usize,
    pub(super) provider: &'a ProviderId,
    pub(super) model: &'a str,
}

/// A field asked in some version, as the newest that asks it words it.
#[derive(Clone)]
pub(super) struct Column<'a> {
    pub(super) id: String,
    pub(super) field: &'a Field,
    pub(super) differs: bool,
    /// The choices any version offers in it or in its entries' fields, each with what it is a
    /// value of.
    pub(super) values: Vec<(String, &'a str)>,
}

fn id(parts: &[&str]) -> String {
    short_fingerprint(&sha256_hex(parts.join("\n").as_bytes()))
}

/// The analyses that `jobs`, the newest first, gave their documents. A table of records, whose
/// rows are entries and not documents, is not one.
pub(super) fn analyses_of<'a>(jobs: &[&'a LoadedJob]) -> Vec<Analysis<'a>> {
    let mut out: Vec<Analysis<'a>> = Vec::new();
    for LoadedJob { job, .. } in jobs {
        if job.task != Task::Analysis {
            continue;
        }
        for setup in &job.setups {
            let Some(schema) = setup.prompt.schema.as_ref().filter(|s| !is_records(s)) else {
                continue;
            };
            let prompt = setup.prompt.fingerprint();
            let question = question_of(setup);
            let preset_id = setup.prompt.preset_id.as_deref();
            let asked = question.as_deref().unwrap_or_default();
            let id = id(&["analysis", preset_id.unwrap_or(&prompt), asked]);
            let at = out.iter().position(|a| a.id == id).unwrap_or_else(|| {
                out.push(Analysis {
                    id,
                    preset_id,
                    question,
                    name: setup.prompt.preset_name.trim(),
                    job: job.id,
                    versions: Vec::new(),
                    kinds: Vec::new(),
                    setups: HashMap::new(),
                });
                out.len() - 1
            });
            out[at].add(job.id, job.created_at, setup, prompt, &schema.fields);
        }
    }
    out
}

impl<'a> Analysis<'a> {
    /// One more set-up that asked it, of a job no newer than those before.
    fn add(
        &mut self,
        job: JobId,
        asked: Timestamp,
        setup: &'a Setup,
        prompt: String,
        fields: &'a [Field],
    ) {
        let version = match self.versions.iter().position(|v| v.prompt == prompt) {
            Some(at) => {
                self.versions[at].first_asked = asked;
                at
            }
            None => {
                self.versions.push(Version {
                    prompt,
                    first_asked: asked,
                    fields,
                });
                self.versions.len() - 1
            }
        };
        let (provider, model) = (&setup.provider, setup.model.as_str());
        let kind = self
            .kinds
            .iter()
            .position(|k| k.version == version && k.provider == provider && k.model == model)
            .unwrap_or_else(|| {
                let prompt = &self.versions[version].prompt;
                self.kinds.push(Kind {
                    id: id(&["kind", &self.id, prompt, provider.as_str(), model]),
                    version,
                    provider,
                    model,
                });
                self.kinds.len() - 1
            });
        self.setups.insert((job, setup.id), kind);
    }

    /// Its columns: the newest version's fields in their order, then those only an older one
    /// asks.
    pub(super) fn columns(&self) -> Vec<Column<'a>> {
        let mut out: Vec<Column<'a>> = Vec::new();
        for field in self.versions.iter().flat_map(|v| v.fields) {
            let id = format!("{}{OF}{}", self.id, field.key);
            match out.iter_mut().find(|c| c.id == id) {
                Some(known) => {
                    known.differs |= !same_words(known.field, field);
                    for value in values_of(&id, field) {
                        if !known.values.contains(&value) {
                            known.values.push(value);
                        }
                    }
                }
                None => out.push(Column {
                    values: values_of(&id, field),
                    id,
                    field,
                    differs: false,
                }),
            }
        }
        out
    }
}

/// Whether two versions ask a field in the same words, for the same kind of answer.
fn same_words(a: &Field, b: &Field) -> bool {
    a.label.trim() == b.label.trim()
        && a.instructions.trim() == b.instructions.trim()
        && a.kind == b.kind
}

/// The choices a field offers, or its entries' own fields do.
fn values_of<'a>(id: &str, field: &'a Field) -> Vec<(String, &'a str)> {
    let offered = |of: String, field: &'a Field| -> Vec<(String, &'a str)> {
        match &field.kind {
            FieldKind::Choice { values } | FieldKind::Choices { values } => {
                values.iter().map(|v| (of.clone(), v.as_str())).collect()
            }
            _ => Vec::new(),
        }
    };
    match &field.kind {
        FieldKind::Cited { fields, .. } => fields
            .iter()
            .flat_map(|own| offered(format!("{id}{OF}{}", own.key), own))
            .collect(),
        _ => offered(id.to_string(), field),
    }
}

impl MatrixColumns {
    pub(super) fn shows(&self, column: &str) -> bool {
        match self {
            Self::All => true,
            Self::But { columns } => !columns.iter().any(|c| c == column),
            Self::Only { columns } => columns.iter().any(|c| c == column),
        }
    }
}

impl MatrixAnswer {
    /// `value` looked for in a column, or in a field of its entries; none for the documents it
    /// was asked of that have no answer there.
    pub fn new(column: &MatrixColumn, own: Option<&Field>, value: Option<String>) -> Self {
        Self {
            of: match own {
                Some(own) => format!("{}{OF}{}", column.id, own.key),
                None => column.id.clone(),
            },
            value,
        }
    }

    /// The column it is looked for in, and the entries' field when it is one of theirs.
    pub(super) fn place(&self) -> (&str, Option<&str>) {
        let mut parts = self.of.match_indices(OF).map(|(at, _)| at).skip(1);
        match parts.next() {
            Some(at) => (&self.of[..at], Some(&self.of[at + OF.len_utf8()..])),
            None => (&self.of, None),
        }
    }
}
