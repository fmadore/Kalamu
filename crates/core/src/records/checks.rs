//! Pre-export consistency checks on register rows and extracted tables (#678).
//!
//! Checks are opt-in, run locally on the corrected literal dataset (never calling a model or the
//! network), and never rewrite historical data automatically. They keep literal corrected values
//! apart from inferred values, never coerce string identifiers such as `"001"` to numbers, never
//! treat blank or unparseable cells as zero, and separate incomplete input (unread pages, blank
//! keys, unparseable numbers) from broken rules.
//!
//! Each finding carries a deterministic [`CheckFinding::key`] derived from its rule definition,
//! view (`original_rows` vs `joined_entries`), row identities and relevant literal values.
//! Re-running unchanged checks preserves acknowledgements and deferrals, while any edit to a
//! relevant value, a page-break join or the rule itself yields a new key and reopens the finding.

mod evaluate;
mod export;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::fingerprint::sha256_hex;
use crate::{AnalysisSchema, Field, FieldAnswer, JobId, PieceRef, SetupId, SourceId, Timestamp};

pub use evaluate::{evaluate, preview};
pub use export::{
    EXCEPTIONS_SCHEMA, EXCEPTIONS_SCHEMA_VERSION, exceptions_json, exceptions_json_value,
    exceptions_table,
};

fn default_version() -> u32 {
    1
}

fn default_step() -> u32 {
    1
}

fn default_true() -> bool {
    true
}

/// Which view of a register a check set evaluates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CheckView {
    /// Every row as it stands on its own page.
    #[default]
    OriginalRows,
    /// Rows marked as continuing across a page break joined into one logical entry, while keeping
    /// links to every original fragment's page.
    JoinedEntries,
}

/// Explicit rounding rule required by every [`CheckRule::Subtotal`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum RoundingMode {
    /// Computed sum must equal the stated subtotal at full precision.
    Exact,
    /// Round exact sum to `decimal_places` (half away from zero).
    HalfUp,
    /// Round exact sum to `decimal_places` (banker's rounding: half to even).
    HalfEven,
    /// Truncate exact sum toward zero to `decimal_places`.
    Truncate,
    /// Accept when `|sum - stated| <= max_diff` (fixed-point decimal string, e.g. `"0.01"`).
    Tolerance { max_diff: String },
}

/// One validation rule inside a [`RegisterCheckSet`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CheckRule {
    /// The column's literal corrected value must be non-empty.
    Required {
        #[serde(default)]
        id: String,
        label: String,
        column: String,
    },
    /// Any non-empty literal value (or each item of a list column) must appear in `values`.
    AllowedValues {
        #[serde(default)]
        id: String,
        label: String,
        column: String,
        values: Vec<String>,
        #[serde(default)]
        case_sensitive: bool,
    },
    /// Literal tuple of `key_columns` must be unique within each `group_by` scope. Identifiers
    /// like `"001"` and `"1"` stay distinct strings and are never coerced to numbers.
    UniqueKey {
        #[serde(default)]
        id: String,
        label: String,
        key_columns: Vec<String>,
        #[serde(default)]
        group_by: Vec<String>,
        #[serde(default)]
        case_sensitive: bool,
    },
    /// Integer serial numbers in `column` advance by `step` within each `(group_by, reset_on)`
    /// scope, resetting cleanly whenever any `reset_on` column changes.
    Sequence {
        #[serde(default)]
        id: String,
        label: String,
        column: String,
        #[serde(default)]
        group_by: Vec<String>,
        #[serde(default)]
        reset_on: Vec<String>,
        #[serde(default = "default_step")]
        step: u32,
        #[serde(default = "default_true")]
        flag_gaps: bool,
        #[serde(default = "default_true")]
        flag_repeats: bool,
    },
    /// Opt-in subtotal verification with explicit grouping, unit and rounding rule. Missing or
    /// unparseable amounts are reported as incomplete input and never treated as zero.
    Subtotal {
        #[serde(default)]
        id: String,
        label: String,
        amount_column: String,
        total_column: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        row_kind_column: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        total_marker: Option<String>,
        #[serde(default)]
        group_by: Vec<String>,
        unit: String,
        decimal_places: u8,
        rounding: RoundingMode,
    },
}

impl CheckRule {
    pub fn id(&self) -> &str {
        match self {
            Self::Required { id, .. }
            | Self::AllowedValues { id, .. }
            | Self::UniqueKey { id, .. }
            | Self::Sequence { id, .. }
            | Self::Subtotal { id, .. } => id,
        }
    }

    pub fn id_mut(&mut self) -> &mut String {
        match self {
            Self::Required { id, .. }
            | Self::AllowedValues { id, .. }
            | Self::UniqueKey { id, .. }
            | Self::Sequence { id, .. }
            | Self::Subtotal { id, .. } => id,
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Required { label, .. }
            | Self::AllowedValues { label, .. }
            | Self::UniqueKey { label, .. }
            | Self::Sequence { label, .. }
            | Self::Subtotal { label, .. } => label,
        }
    }

    /// Every column name referenced by this rule, in declaration order (deduplicated).
    pub fn referenced_columns(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        fn push<'a>(out: &mut Vec<&'a str>, col: &'a str) {
            let trimmed = col.trim();
            if !trimmed.is_empty() && !out.contains(&trimmed) {
                out.push(trimmed);
            }
        }
        match self {
            Self::Required { column, .. } | Self::AllowedValues { column, .. } => {
                push(&mut out, column)
            }
            Self::UniqueKey {
                key_columns,
                group_by,
                ..
            } => {
                for c in key_columns {
                    push(&mut out, c);
                }
                for c in group_by {
                    push(&mut out, c);
                }
            }
            Self::Sequence {
                column,
                group_by,
                reset_on,
                ..
            } => {
                push(&mut out, column);
                for c in group_by {
                    push(&mut out, c);
                }
                for c in reset_on {
                    push(&mut out, c);
                }
            }
            Self::Subtotal {
                amount_column,
                total_column,
                row_kind_column,
                group_by,
                ..
            } => {
                push(&mut out, amount_column);
                push(&mut out, total_column);
                if let Some(c) = row_kind_column {
                    push(&mut out, c);
                }
                for c in group_by {
                    push(&mut out, c);
                }
            }
        }
        out
    }

    /// Canonical SHA-256 fingerprint of this rule's definition and source view. Changing any
    /// parameter of this rule changes its fingerprint and reopens its findings without affecting
    /// other rules in the same set.
    pub fn fingerprint(&self, source_view: CheckView) -> String {
        let payload = serde_json::json!({
            "source_view": source_view,
            "rule": self,
        });
        sha256_hex(payload.to_string().as_bytes())[..16].to_string()
    }
}

/// An opt-in named set of register checks, versioned whenever its rules or source view change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RegisterCheckSet {
    /// Empty for an unsaved set; `"checks-<uuid>"` once saved in the library.
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Raised by 1 whenever `source_view` or `rules` change on save.
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub source_view: CheckView,
    pub rules: Vec<CheckRule>,
}

impl RegisterCheckSet {
    /// Whether two check sets define the exact same checks (ignoring name, description, id and
    /// version).
    pub fn same_definition(&self, other: &Self) -> bool {
        self.source_view == other.source_view && self.rules == other.rules
    }

    /// Gives every rule with an empty id a stable slug derived from its label, deduplicated.
    pub fn assign_ids(&mut self) {
        let mut used: BTreeSet<String> = self
            .rules
            .iter()
            .map(|r| r.id().trim().to_string())
            .filter(|id| !id.is_empty())
            .collect();
        for (idx, rule) in self.rules.iter_mut().enumerate() {
            if !rule.id().trim().is_empty() {
                let trimmed = rule.id().trim().to_string();
                *rule.id_mut() = trimmed;
                continue;
            }
            let base = slug(rule.label());
            let base = if base.is_empty() {
                format!("rule_{}", idx + 1)
            } else {
                base
            };
            let mut candidate = base.clone();
            let mut n = 2;
            while used.contains(&candidate) {
                candidate = format!("{base}_{n}");
                n += 1;
            }
            used.insert(candidate.clone());
            *rule.id_mut() = candidate;
        }
    }

    /// Trims whitespace across names and columns, then validates every rule.
    pub fn tidy(&mut self) {
        self.name = self.name.trim().to_string();
        self.description = self.description.trim().to_string();
        if self.version == 0 {
            self.version = 1;
        }
        for rule in &mut self.rules {
            match rule {
                CheckRule::Required { id, label, column } => {
                    *id = id.trim().to_string();
                    *label = label.trim().to_string();
                    *column = column.trim().to_string();
                }
                CheckRule::AllowedValues {
                    id,
                    label,
                    column,
                    values,
                    ..
                } => {
                    *id = id.trim().to_string();
                    *label = label.trim().to_string();
                    *column = column.trim().to_string();
                    *values = values
                        .iter()
                        .map(|v| v.trim().to_string())
                        .filter(|v| !v.is_empty())
                        .collect();
                }
                CheckRule::UniqueKey {
                    id,
                    label,
                    key_columns,
                    group_by,
                    ..
                } => {
                    *id = id.trim().to_string();
                    *label = label.trim().to_string();
                    *key_columns = clean_cols(key_columns);
                    *group_by = clean_cols(group_by);
                }
                CheckRule::Sequence {
                    id,
                    label,
                    column,
                    group_by,
                    reset_on,
                    ..
                } => {
                    *id = id.trim().to_string();
                    *label = label.trim().to_string();
                    *column = column.trim().to_string();
                    *group_by = clean_cols(group_by);
                    *reset_on = clean_cols(reset_on);
                }
                CheckRule::Subtotal {
                    id,
                    label,
                    amount_column,
                    total_column,
                    row_kind_column,
                    total_marker,
                    group_by,
                    unit,
                    rounding,
                    ..
                } => {
                    *id = id.trim().to_string();
                    *label = label.trim().to_string();
                    *amount_column = amount_column.trim().to_string();
                    *total_column = total_column.trim().to_string();
                    *row_kind_column = row_kind_column
                        .take()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                    *total_marker = total_marker
                        .take()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                    *group_by = clean_cols(group_by);
                    *unit = unit.trim().to_string();
                    if let RoundingMode::Tolerance { max_diff } = rounding {
                        *max_diff = max_diff.trim().to_string();
                    }
                }
            }
        }
    }

    /// Validates that the check set is well-formed and every rule specifies its required fields.
    pub fn validate(&self) -> Result<(), CheckSetError> {
        if self.name.trim().is_empty() {
            return Err(CheckSetError::Unnamed);
        }
        if self.rules.is_empty() {
            return Err(CheckSetError::Empty);
        }
        let mut seen_ids = BTreeSet::new();
        for rule in &self.rules {
            let id = rule.id().trim();
            if id.is_empty() {
                return Err(CheckSetError::UnnamedRule);
            }
            if !seen_ids.insert(id.to_string()) {
                return Err(CheckSetError::DuplicateRuleId(id.to_string()));
            }
            if rule.label().trim().is_empty() {
                return Err(CheckSetError::UnnamedRule);
            }
            match rule {
                CheckRule::Required { column, .. } => {
                    if column.trim().is_empty() {
                        return Err(CheckSetError::MissingColumn(rule.label().to_string()));
                    }
                }
                CheckRule::AllowedValues { column, values, .. } => {
                    if column.trim().is_empty() {
                        return Err(CheckSetError::MissingColumn(rule.label().to_string()));
                    }
                    if values.is_empty() {
                        return Err(CheckSetError::EmptyAllowedValues(rule.label().to_string()));
                    }
                }
                CheckRule::UniqueKey { key_columns, .. } => {
                    if key_columns.is_empty() {
                        return Err(CheckSetError::MissingColumn(rule.label().to_string()));
                    }
                }
                CheckRule::Sequence {
                    column,
                    step,
                    flag_gaps,
                    flag_repeats,
                    ..
                } => {
                    if column.trim().is_empty() {
                        return Err(CheckSetError::MissingColumn(rule.label().to_string()));
                    }
                    if *step == 0 {
                        return Err(CheckSetError::InvalidStep(rule.label().to_string()));
                    }
                    if !*flag_gaps && !*flag_repeats {
                        return Err(CheckSetError::SequenceChecksNothing(
                            rule.label().to_string(),
                        ));
                    }
                }
                CheckRule::Subtotal {
                    amount_column,
                    total_column,
                    row_kind_column,
                    total_marker,
                    unit,
                    decimal_places,
                    rounding,
                    ..
                } => {
                    if amount_column.trim().is_empty() || total_column.trim().is_empty() {
                        return Err(CheckSetError::MissingColumn(rule.label().to_string()));
                    }
                    if row_kind_column.is_some() != total_marker.is_some() {
                        return Err(CheckSetError::IncompleteSubtotalMarker(
                            rule.label().to_string(),
                        ));
                    }
                    if unit.trim().is_empty() {
                        return Err(CheckSetError::MissingUnit(rule.label().to_string()));
                    }
                    if *decimal_places > 9 {
                        return Err(CheckSetError::TooManyDecimals(rule.label().to_string()));
                    }
                    if let RoundingMode::Tolerance { max_diff } = rounding
                        && evaluate::parse_non_negative_decimal(max_diff).is_none()
                    {
                        return Err(CheckSetError::InvalidTolerance(rule.label().to_string()));
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CheckSetError {
    #[error("A check set needs a name")]
    Unnamed,
    #[error("A check set needs at least one rule")]
    Empty,
    #[error("Every rule needs a label")]
    UnnamedRule,
    #[error("Two rules share the id “{0}”")]
    DuplicateRuleId(String),
    #[error("Rule “{0}” needs a column")]
    MissingColumn(String),
    #[error("Rule “{0}” needs at least one allowed value")]
    EmptyAllowedValues(String),
    #[error("Sequence rule “{0}” needs a step of 1 or more")]
    InvalidStep(String),
    #[error("Sequence rule “{0}” must check gaps, repeats, or both")]
    SequenceChecksNothing(String),
    #[error("Subtotal rule “{0}” needs both a row-kind column and a total marker, or neither")]
    IncompleteSubtotalMarker(String),
    #[error("Subtotal rule “{0}” needs an explicit unit")]
    MissingUnit(String),
    #[error("Subtotal rule “{0}” supports at most 9 decimal places")]
    TooManyDecimals(String),
    #[error("Subtotal rule “{0}” needs a non-negative tolerance number")]
    InvalidTolerance(String),
    #[error("Acknowledging a finding requires a short note explaining why")]
    NoteRequired,
}

impl CheckSetError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unnamed => "register_checks.unnamed",
            Self::Empty => "register_checks.empty",
            Self::UnnamedRule => "register_checks.unnamed_rule",
            Self::DuplicateRuleId(_) => "register_checks.duplicate_rule",
            Self::MissingColumn(_) => "register_checks.missing_column",
            Self::EmptyAllowedValues(_) => "register_checks.empty_allowed",
            Self::InvalidStep(_) => "register_checks.invalid_step",
            Self::SequenceChecksNothing(_) => "register_checks.sequence_empty",
            Self::IncompleteSubtotalMarker(_) => "register_checks.subtotal_marker",
            Self::MissingUnit(_) => "register_checks.missing_unit",
            Self::TooManyDecimals(_) => "register_checks.too_many_decimals",
            Self::InvalidTolerance(_) => "register_checks.invalid_tolerance",
            Self::NoteRequired => "register_checks.note_required",
        }
    }
}

/// One fragment of a row (or an unread page when `row_index` is `None`), pointing back to its
/// original file and page so every finding navigates directly to the source page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckRowRef {
    /// Stable identity of this row fragment (`"{source_id}:{piece_index}:{row_index}"` or
    /// `"{source_id}:{piece_index}:page"` for an unread page).
    pub row_id: String,
    pub source_id: SourceId,
    pub file_name: String,
    pub piece_index: u32,
    pub piece: PieceRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page_label: Option<String>,
    /// 0-based row position on the page; `None` for a whole unread page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub row_index: Option<u32>,
    /// Reading version of this page (`cache_key` prefix + correction timestamp).
    pub reading_version: String,
}

/// Separates findings where a rule was checked and violated from findings caused by missing or
/// unreadable input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FindingCategory {
    RuleBroken,
    IncompleteInput,
}

/// Specific kind of register check finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FindingKind {
    MissingRequired,
    DisallowedValue,
    DuplicateKey,
    SequenceGap,
    SequenceRepeat,
    SubtotalMismatch,
    UnreadPage,
    MissingKeyCell,
    UnparseableNumber,
    MissingSubtotalInput,
    MissingColumn,
}

impl FindingKind {
    pub fn category(self) -> FindingCategory {
        match self {
            Self::MissingRequired
            | Self::DisallowedValue
            | Self::DuplicateKey
            | Self::SequenceGap
            | Self::SequenceRepeat
            | Self::SubtotalMismatch => FindingCategory::RuleBroken,
            Self::UnreadPage
            | Self::MissingKeyCell
            | Self::UnparseableNumber
            | Self::MissingSubtotalInput
            | Self::MissingColumn => FindingCategory::IncompleteInput,
        }
    }
}

/// Researcher disposition on a finding; never modifies the extracted register value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FindingDecisionKind {
    /// Accepted as written in the historical source, with a required explanatory note.
    Acknowledged,
    /// Set aside for later follow-up.
    Deferred,
}

/// Current status of a finding after applying recorded decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FindingStatus {
    Open,
    Acknowledged,
    Deferred,
}

/// A recorded researcher decision on one finding, stored beside the job (never inside answers).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FindingDecision {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub finding_key: String,
    pub check_set_id: String,
    pub rule_id: String,
    pub rule_version: u32,
    pub row_ids: Vec<String>,
    pub reading_version: String,
    pub decision: FindingDecisionKind,
    pub note: String,
    pub decided_at: Timestamp,
}

/// One reviewable finding produced by evaluating a [`RegisterCheckSet`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckFinding {
    /// Deterministic key across rule definition, view, row identities and relevant literal values.
    pub key: String,
    pub rule_id: String,
    pub rule_label: String,
    pub rule_version: u32,
    pub category: FindingCategory,
    pub kind: FindingKind,
    pub source_view: CheckView,
    /// Literal observed text (never coerced to a number or replaced by an inferred value).
    pub observed: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub expected: Option<String>,
    /// Group and reset boundary values when the rule is scoped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub group: Option<String>,
    /// Primary row fragment(s): 2+ entries when a logical entry spans a page break, so every
    /// fragment leads back to its original page.
    pub primary_rows: Vec<CheckRowRef>,
    /// Related row fragment(s) (earlier duplicate, previous sequence entry, subtotal detail rows).
    #[serde(default)]
    pub related_rows: Vec<CheckRowRef>,
    /// Combined reading version of all rows contributing to this finding.
    pub reading_version: String,
    pub status: FindingStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decision: Option<FindingDecision>,
}

/// How one column name in a check set maps onto the schema's columns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ColumnMapping {
    pub column: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub matched_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub matched_label: Option<String>,
    pub rule_ids: Vec<String>,
}

/// Pre-run preview showing how columns map, whether checks read original rows or joined logical
/// entries, and how many unread pages and inferred cells exist (reaffirming literal-only input).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckPreview {
    pub check_set_id: String,
    pub check_set_name: String,
    pub check_set_version: u32,
    pub source_view: CheckView,
    pub page_before_available: bool,
    pub columns: Vec<ColumnMapping>,
    pub unmatched_columns: Vec<String>,
    pub original_rows: u32,
    pub joined_entries: u32,
    pub continued_entries: u32,
    pub unread_pages: u32,
    pub inferred_cells: u32,
}

/// Summary counts over a [`RegisterCheckReport`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckCounts {
    pub total: u32,
    pub open: u32,
    pub open_broken: u32,
    pub open_incomplete: u32,
    pub acknowledged: u32,
    pub deferred: u32,
    pub pages_flagged: u32,
}

/// A check set attached (opt-in) to one job set-up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AttachedCheckSet {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub check_set: RegisterCheckSet,
    pub attached_at: Timestamp,
}

/// Full local evaluation report for one job set-up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RegisterCheckReport {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub setup_label: String,
    pub check_set: RegisterCheckSet,
    pub preview: CheckPreview,
    pub counts: CheckCounts,
    pub findings: Vec<CheckFinding>,
}

/// One source file's pages handed to [`evaluate`] or [`preview`].
#[derive(Debug, Clone)]
pub struct CheckSourceInput {
    pub source_id: SourceId,
    pub file_name: String,
    pub page_before: bool,
    pub pages: Vec<CheckPageInput>,
}

/// One page's corrected (or model) answers handed to [`evaluate`] or [`preview`].
#[derive(Debug, Clone)]
pub struct CheckPageInput {
    pub piece_index: u32,
    pub piece: PieceRef,
    pub page_label: Option<String>,
    pub failed: Option<String>,
    pub reading_version: String,
    pub fields: Vec<FieldAnswer>,
}

/// Maps a column reference (matching either a schema column's `key` or its `label`, case
/// insensitively) to the schema's [`Field`].
pub(crate) fn resolve_column<'a>(columns: &'a [Field], asked: &str) -> Option<&'a Field> {
    let needle = asked.trim();
    if needle.is_empty() {
        return None;
    }
    columns
        .iter()
        .find(|c| c.key == needle)
        .or_else(|| columns.iter().find(|c| c.key.eq_ignore_ascii_case(needle)))
        .or_else(|| {
            columns
                .iter()
                .find(|c| c.label.trim().eq_ignore_ascii_case(needle))
        })
}

/// Builds a map from every column name referenced in `check_set` to its schema [`Field`].
pub(crate) fn column_mappings(
    check_set: &RegisterCheckSet,
    schema: &AnalysisSchema,
) -> (Vec<ColumnMapping>, Vec<String>) {
    let columns = crate::records::columns(schema);
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for rule in &check_set.rules {
        for col in rule.referenced_columns() {
            by_name
                .entry(col.to_string())
                .or_default()
                .push(rule.id().to_string());
        }
    }
    let mut mappings = Vec::with_capacity(by_name.len());
    let mut unmatched = Vec::new();
    for (column, rule_ids) in by_name {
        let found = resolve_column(columns, &column);
        if found.is_none() {
            unmatched.push(column.clone());
        }
        mappings.push(ColumnMapping {
            column,
            matched_key: found.map(|f| f.key.clone()),
            matched_label: found.map(|f| f.label.clone()),
            rule_ids,
        });
    }
    (mappings, unmatched)
}

fn clean_cols(cols: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for col in cols.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if !out.iter().any(|existing| existing == col) {
            out.push(col.to_string());
        }
    }
    out
}

fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut sep = false;
    for ch in text.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            sep = false;
        } else if !out.is_empty() && !sep {
            out.push('_');
            sep = true;
        }
    }
    out.trim_end_matches('_').to_string()
}
