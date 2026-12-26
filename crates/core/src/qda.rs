//! A project for qualitative analysis software (#285), as the REFI-QDA standard exchanges it
//! (`.qdpx`, which NVivo, MAXQDA and ATLAS.ti import): the documents' texts as read and
//! corrected, and the passages a model coded in them, each with the code it was coded with.
//!
//! What is here is the exchange's content, gathered from stored results; the `export` crate
//! writes it. Positions are in Unicode code points from the start of the document's text, the
//! standard's unit (REFI-QDA 1.5, 10.2), the start counted and the end not. A passage is only
//! ever its own words: one whose place holds others is not exchanged ([`QdaPassage::covers`]),
//! and a document that cannot be there is said, with why ([`QdaLeftOut`]).
//!
//! What a model proposed is never passed off as the researcher's coding: the codes Kalamu
//! writes sit under one code named for the analysis, and each passage says who proposed it and
//! whether the researcher checked it.

use std::collections::BTreeMap;

use crate::analysis::cited::CitedEntry;
use crate::fingerprint::sha256_hex;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    DescriptionField, Field, FieldAnswer, FieldKind, FieldValue, JobId, Memo, SetupId, SourceId,
    TextOf, Timestamp,
};

/// One project document handed to the engine's whole-project export, as `projects` reads it
/// (its metadata, collections, tags and chosen analysis result), so neither crate knows the
/// other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectQdaDoc {
    pub title: String,
    pub metadata: BTreeMap<DescriptionField, String>,
    pub collections: Vec<String>,
    pub tags: Vec<String>,
    /// The chosen cited analysis (`themes` / interview analysis) when one exists for this document.
    pub analysis: Option<(JobId, SetupId, SourceId)>,
    /// What it is read in, for a document no such analysis has answered.
    pub text: TextOf,
}

/// Whole-project REFI-QDA input, read by `projects` with the dictionary's labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectQdaInput {
    pub name: String,
    pub documents: Vec<ProjectQdaDoc>,
    pub memos: Vec<Memo>,
    /// Dictionary canonical labels keyed by `(field_key, raw_spelling)` -> canonical label.
    pub labels: BTreeMap<(String, String), String>,
}

/// The exchange: a name, when it was made and by which Kalamu, and its documents, optionally
/// enriched with variables, cases, researcher notes and collection sets for whole-project export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QdaProject {
    pub name: String,
    pub made_at: Timestamp,
    /// What made it, written as the project's `origin`: `Kalamu 1.12.0`.
    pub origin: String,
    pub documents: Vec<QdaDocument>,
    pub variables: Vec<QdaVariable>,
    pub cases: Vec<QdaCase>,
    pub notes: Vec<QdaNote>,
    pub sets: Vec<QdaSet>,
    /// The documents asked for that are not among `documents`, for the shell to say.
    pub left_out: Vec<QdaLeftOut>,
}

/// A document an exchange could not hold, and why: said to the researcher, never left out in
/// silence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QdaLeftOut {
    /// Its title in the project, or its file's name.
    pub name: String,
    pub why: QdaLeftOutWhy,
}

/// Why a document is not in an exchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum QdaLeftOutWhy {
    /// The analysis exported has no answer for it: it failed, or is still to be read.
    NoAnswer,
    /// Nothing has been read into text from it yet.
    NoText,
    /// Read more than once, with no reading preferred.
    Undecided,
    /// Its text is no longer the one that was read: a quotation's place holds other words.
    Changed,
    /// Its file can no longer be read: moved, deleted, or in a folder that cannot be opened.
    Unreadable,
}

/// One metadata variable (from archival or fieldwork description fields).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QdaVariable {
    pub key: String,
    pub name: String,
    pub about: Option<String>,
}

/// One case (typically one interview/document) linking its source and metadata variable values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QdaCase {
    pub name: String,
    pub about: Option<String>,
    pub source_indices: Vec<usize>,
    pub values: Vec<(String, String)>,
}

/// One researcher analytic memo exported as a REFI-QDA `<Note>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QdaNote {
    pub key: String,
    pub name: String,
    pub body: String,
    pub created_at: Timestamp,
}

/// One collection or tag grouping exported as a REFI-QDA `<Set>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QdaSet {
    pub key: String,
    pub name: String,
    pub about: Option<String>,
    pub source_indices: Vec<usize>,
}

/// One document: its text, a note of where the text and its codes came from, and the passages
/// coded in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QdaDocument {
    /// Its name in the program it is imported into: the document's title, or its file's name.
    pub name: String,
    /// The text the passages are counted in, as the analysis read it. The exporter writes its
    /// line breaks in the standard's form, and moves the passages with them.
    pub text: String,
    /// Where it came from: the file read, the model and prompt that read and analysed it, the
    /// date; the document's description in the program.
    pub about: String,
    pub passages: Vec<QdaPassage>,
}

/// A passage coded with one code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QdaPassage {
    /// The code's path under the analysis's own code: the field, then the entry
    /// (`["Themes", "Land and inheritance"]`). Two passages with the same path share the code.
    pub code: Vec<String>,
    /// What the code means, when the analysis says (a theme's description); kept from the first
    /// passage that gives one.
    pub code_about: Option<String>,
    /// Where it is in the document's text, in code points: `start` counted, `end` not.
    pub start: usize,
    pub end: usize,
    /// The words quoted, which the text holds there.
    pub quote: String,
    /// Who proposed it and whether the researcher checked it, as the passage's description.
    pub about: String,
}

impl QdaPassage {
    /// Whether `text`, a document's code points, holds the passage's words at its place. One
    /// that runs past the end, or whose place holds other words, is of another text.
    pub fn covers(&self, text: &[char]) -> bool {
        self.start < self.end
            && text
                .get(self.start..self.end)
                .is_some_and(|words| words.iter().copied().eq(self.quote.chars()))
    }
}

/// Who proposed the passages of one document's analysis, and whether the researcher checked it.
#[derive(Debug, Clone, Copy)]
pub struct Proposed<'a> {
    /// The analysis's code, under which all its codes sit: `Kalamu: Interview analysis`.
    pub analysis: &'a str,
    /// The model that proposed them, by its name.
    pub model: &'a str,
    /// The researcher marked the analysis of this document as checked.
    pub checked: bool,
}

/// The passages one document's corrected answers quote, for each field that cites the text:
/// coded `[analysis, field, entry]`, the entry by its first field (a theme's name), or
/// `[analysis, field]` for an entry that is quotations alone. The code's description is the
/// entry's other fields. A quotation the researcher added says so; any other says the model
/// proposed it, and whether the researcher checked the analysis.
pub fn passages(fields: &[Field], answers: &[FieldAnswer], by: Proposed<'_>) -> Vec<QdaPassage> {
    passages_with_labels(fields, answers, by, &BTreeMap::new())
}

/// Same as [`passages`], replacing raw theme/emic names matching keys in `labels` (mapped by
/// `(field_key, form)` or by reconciled theme name in `"themes"`) with their canonical label.
pub fn passages_with_labels(
    fields: &[Field],
    answers: &[FieldAnswer],
    by: Proposed<'_>,
    labels: &BTreeMap<(String, String), String>,
) -> Vec<QdaPassage> {
    let mut out = Vec::new();
    for answer in answers {
        let FieldValue::Cited(value) = &answer.value else {
            continue;
        };
        let field = fields.iter().find(|f| f.key == answer.key);
        let label = field.map_or_else(|| answer.key.clone(), |f| f.label.trim().to_string());
        let inner: &[Field] = match field.map(|f| &f.kind) {
            Some(FieldKind::Cited { fields, .. }) => fields,
            _ => &[],
        };
        for entry in &value.entries {
            let mut code = vec![by.analysis.to_string(), label.clone()];
            if let Some(name) = entry.answers.first().map(|a| a.value.joined()) {
                let raw = name.split_whitespace().collect::<Vec<_>>().join(" ");
                if !raw.is_empty() {
                    let canonical = labels
                        .get(&(answer.key.clone(), raw.clone()))
                        .cloned()
                        .unwrap_or(raw);
                    code.push(canonical);
                }
            }
            let code_about = described(entry, inner);
            for evidence in &entry.evidence {
                let about = if evidence.added {
                    "Added by the researcher in Kalamu.".to_string()
                } else if by.checked {
                    format!(
                        "Proposed by {} in Kalamu; checked by the researcher.",
                        by.model
                    )
                } else {
                    format!(
                        "Proposed by {} in Kalamu; not checked by the researcher.",
                        by.model
                    )
                };
                out.push(QdaPassage {
                    code: code.clone(),
                    code_about: code_about.clone(),
                    start: evidence.anchor.start as usize,
                    end: evidence.anchor.end as usize,
                    quote: evidence.quote.clone(),
                    about,
                });
            }
        }
    }
    out
}

/// An entry's fields after its first, each `label: value` on a line of its own; `None` when it
/// has none with a value.
fn described(entry: &CitedEntry, fields: &[Field]) -> Option<String> {
    let lines: Vec<String> = entry
        .answers
        .iter()
        .skip(1)
        .filter_map(|a| {
            let value = a.value.joined();
            if value.trim().is_empty() {
                return None;
            }
            let label = fields
                .iter()
                .find(|f| f.key == a.key)
                .map_or(a.key.as_str(), |f| f.label.trim());
            Some(format!("{label}: {}", value.trim()))
        })
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// A GUID made from `key`, the same each time: the same document, code or passage exported
/// again keeps its identifier, and a test can compare files. Shaped as the standard's GUIDs
/// (`8-4-4-4-12` hexadecimal), with the version and variant of a name-based UUID.
pub fn guid(key: &str) -> String {
    let hex = sha256_hex(format!("kalamu-qdpx/{key}").as_bytes());
    let b = hex.as_bytes();
    let s = |from: usize, to: usize| String::from_utf8_lossy(&b[from..to]).into_owned();
    // Version 5 in the third group's first digit; the variant's two bits in the fourth's.
    let variant = match b[16] {
        b'0'..=b'3' => '8',
        b'4'..=b'7' => '9',
        b'8' | b'9' | b'a' | b'b' => 'a',
        _ => 'b',
    };
    format!(
        "{}-{}-5{}-{}{}-{}",
        s(0, 8),
        s(8, 12),
        s(13, 16),
        variant,
        s(17, 20),
        s(20, 32)
    )
    .to_uppercase()
}

/// The position in code points of byte `byte` of `text`: a position in bytes in the standard's
/// unit. `None` when `byte` is inside a character or past the end.
pub fn code_points_at(text: &str, byte: usize) -> Option<usize> {
    if byte > text.len() || !text.is_char_boundary(byte) {
        return None;
    }
    Some(text[..byte].chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guid_is_the_same_for_the_same_key_and_shaped_as_the_standard_asks() {
        let a = guid("document/1");
        assert_eq!(a, guid("document/1"));
        assert_ne!(a, guid("document/2"));
        let groups: Vec<_> = a.split('-').map(str::len).collect();
        assert_eq!(groups, vec![8, 4, 4, 4, 12]);
        assert!(a.chars().all(|c| c == '-' || c.is_ascii_hexdigit()));
        assert_eq!(&a[14..15], "5");
        assert!(matches!(&a[19..20], "8" | "9" | "A" | "B"));
    }

    #[test]
    fn positions_are_counted_in_code_points() {
        let text = "Ọ̀rọ̀ àgbà: «la terre»";
        let byte = text.find('«').unwrap_or_default();
        assert_eq!(
            code_points_at(text, byte),
            Some(text[..byte].chars().count())
        );
        assert!(
            code_points_at(text, byte) < Some(byte),
            "fewer code points than bytes"
        );
        assert_eq!(code_points_at(text, 1), None, "inside a character");
        assert_eq!(code_points_at(text, text.len() + 1), None);
    }

    #[test]
    fn a_passage_is_only_where_the_text_holds_its_words() {
        let text: Vec<char> = "Le prix du sel, le prix du mil".chars().collect();
        let passage = QdaPassage {
            code: vec!["Themes".into()],
            code_about: None,
            start: 11,
            end: 14,
            quote: "sel".into(),
            about: String::new(),
        };
        assert!(passage.covers(&text));
        assert!(!passage.covers(&text[..13]), "past the end");
        assert!(!passage.covers(&text[1..]), "other words are there");
        let empty = QdaPassage {
            end: 11,
            quote: String::new(),
            ..passage
        };
        assert!(!empty.covers(&text), "empty");
    }

    fn evidence(start: u32, end: u32, added: bool) -> crate::analysis::cited::Evidence {
        crate::analysis::cited::Evidence {
            anchor: crate::snapshot::Anchor {
                part: 0,
                start,
                end,
            },
            quote: String::new(),
            turn: 1,
            end_turn: None,
            speaker: Some("Awa".into()),
            speakers: Vec::new(),
            start_ms: None,
            end_ms: None,
            page: None,
            added,
        }
    }

    fn text(key: &str, value: &str) -> FieldAnswer {
        FieldAnswer {
            key: key.into(),
            value: FieldValue::Text(value.into()),
            reason: None,
            inferred: None,
            context: None,
        }
    }

    #[test]
    fn a_documents_quotations_are_coded_under_the_analysis_field_and_entry() {
        use crate::analysis::cited::CitedValue;
        let inner = vec![
            Field {
                key: "name".into(),
                label: "Name".into(),
                instructions: String::new(),
                kind: FieldKind::Text,
                reason: false,
                no_dictionary: false,
            },
            Field {
                key: "description".into(),
                label: "Description".into(),
                instructions: String::new(),
                kind: FieldKind::Text,
                reason: false,
                no_dictionary: false,
            },
        ];
        let fields = vec![
            Field {
                key: "themes".into(),
                label: " Themes ".into(),
                instructions: String::new(),
                kind: FieldKind::Cited {
                    fields: inner,
                    max: None,
                },
                reason: false,
                no_dictionary: false,
            },
            Field {
                key: "summary".into(),
                label: "Summary".into(),
                instructions: String::new(),
                kind: FieldKind::Text,
                reason: false,
                no_dictionary: false,
            },
        ];
        let answers = vec![
            text("summary", "Not a quotation."),
            FieldAnswer {
                key: "themes".into(),
                value: FieldValue::Cited(CitedValue {
                    entries: vec![
                        CitedEntry {
                            answers: vec![
                                text("name", "Land"),
                                text("description", "Who inherits."),
                            ],
                            evidence: vec![evidence(3, 9, false), evidence(20, 31, true)],
                            added: false,
                            claims: Vec::new(),
                        },
                        CitedEntry {
                            answers: Vec::new(),
                            evidence: vec![evidence(40, 44, false)],
                            added: false,
                            claims: Vec::new(),
                        },
                    ],
                    left_out: 0,
                    dropped: 0,
                }),
                reason: None,
                inferred: None,
                context: None,
            },
        ];
        let by = Proposed {
            analysis: "Kalamu: Interview analysis",
            model: "Gemini 3.8 Flash",
            checked: false,
        };
        let found = passages(&fields, &answers, by);
        assert_eq!(found.len(), 3, "the summary codes nothing");
        assert_eq!(
            found[0].code,
            ["Kalamu: Interview analysis", "Themes", "Land"]
        );
        assert_eq!(
            found[0].code_about.as_deref(),
            Some("Description: Who inherits.")
        );
        assert_eq!((found[0].start, found[0].end), (3, 9));
        assert!(found[0].about.contains("not checked"));
        assert_eq!(found[1].about, "Added by the researcher in Kalamu.");
        assert_eq!(found[2].code, ["Kalamu: Interview analysis", "Themes"]);
        let checked = passages(
            &fields,
            &answers,
            Proposed {
                checked: true,
                ..by
            },
        );
        assert!(checked[0].about.contains("; checked by the researcher"));
    }
}
