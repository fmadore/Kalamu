//! Pure local evaluator for [`RegisterCheckSet`].
//!
//! Reads literal corrected values only (`answer.value`, never `answer.inferred`), performs exact
//! fixed-point arithmetic (`i128`) for subtotals, preserves exact string identifiers in unique
//! keys, and computes deterministic finding keys so unchanged reruns preserve acknowledgements.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::fingerprint::sha256_hex;
use crate::records::joined::{PageShape, group_entries, join_column, page_continues};
use crate::{AnalysisSchema, Field, FieldAnswer, FieldValue, JobId, SetupId, SourceId, records};

use super::{
    CheckCounts, CheckFinding, CheckPageInput, CheckPreview, CheckRowRef, CheckRule,
    CheckSourceInput, CheckView, FindingCategory, FindingDecision, FindingDecisionKind,
    FindingKind, FindingStatus, RegisterCheckReport, RegisterCheckSet, RoundingMode,
    column_mappings, resolve_column,
};

/// One row or logical entry ready for rule evaluation, backed by 1+ original page fragments.
struct EvalEntry {
    fragments: Vec<CheckRowRef>,
    /// Literal corrected values keyed by schema column key.
    cells: BTreeMap<String, FieldValue>,
    /// Index of the source in the input slice, and the first/last page index it spans.
    source_idx: usize,
    first_piece: u32,
    last_piece: u32,
}

impl EvalEntry {
    fn literal(&self, col: &Field) -> String {
        self.cells
            .get(&col.key)
            .map(FieldValue::joined)
            .unwrap_or_default()
            .trim()
            .to_string()
    }

    fn list_items(&self, col: &Field) -> Vec<String> {
        match self.cells.get(&col.key) {
            Some(FieldValue::List(items)) => items
                .iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            Some(other) => {
                let text = other.joined();
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    Vec::new()
                } else {
                    vec![trimmed.to_string()]
                }
            }
            None => Vec::new(),
        }
    }

    fn relevant_signature(&self, cols: &[&Field]) -> Vec<(String, String)> {
        cols.iter()
            .map(|c| (c.key.clone(), self.literal(c)))
            .collect()
    }
}

/// Previews how a check set maps onto the schema and how many rows, logical entries, unread pages
/// and inferred cells the selection holds.
pub fn preview(
    check_set: &RegisterCheckSet,
    schema: &AnalysisSchema,
    sources: &[CheckSourceInput],
) -> CheckPreview {
    let (columns, unmatched_columns) = column_mappings(check_set, schema);
    let schema_cols = records::columns(schema);
    let mut original_rows: u32 = 0;
    let mut joined_entries: u32 = 0;
    let mut continued_entries: u32 = 0;
    let mut unread_pages: u32 = 0;
    let mut inferred_cells: u32 = 0;
    let page_before_available = sources.iter().any(|s| s.page_before);

    for source in sources {
        let mut shapes = Vec::with_capacity(source.pages.len());
        for page in &source.pages {
            if page.failed.is_some() {
                unread_pages += 1;
                shapes.push(PageShape {
                    failed: true,
                    rows: 0,
                    continues: false,
                });
                continue;
            }
            let page_rows = records::rows(schema, &page.fields);
            original_rows += page_rows.len() as u32;
            for row in page_rows {
                for answer in row {
                    if answer.inferred.is_some() && schema_cols.iter().any(|c| c.key == answer.key)
                    {
                        inferred_cells += 1;
                    }
                }
            }
            shapes.push(PageShape {
                failed: false,
                rows: page_rows.len(),
                continues: page_continues(schema, &page.fields),
            });
        }
        let grouped = group_entries(&shapes);
        joined_entries += grouped.len() as u32;
        continued_entries += grouped.iter().filter(|g| g.len() > 1).count() as u32;
    }

    CheckPreview {
        check_set_id: check_set.id.clone(),
        check_set_name: check_set.name.clone(),
        check_set_version: check_set.version,
        source_view: check_set.source_view,
        page_before_available,
        columns,
        unmatched_columns,
        original_rows,
        joined_entries,
        continued_entries,
        unread_pages,
        inferred_cells,
    }
}

/// Evaluates `check_set` locally over `sources` using literal corrected values and reconciles
/// every finding against `decisions`. Never makes network or model calls.
pub fn evaluate(
    job_id: JobId,
    setup_id: SetupId,
    setup_label: String,
    check_set: &RegisterCheckSet,
    schema: &AnalysisSchema,
    sources: &[CheckSourceInput],
    decisions: &[FindingDecision],
) -> RegisterCheckReport {
    let preview = preview(check_set, schema, sources);
    let schema_cols = records::columns(schema);
    let (entries, unread_refs) = build_entries(check_set.source_view, schema, schema_cols, sources);
    let unread_between = unread_piece_index_set(sources);
    let decisions_by_key: HashMap<&str, &FindingDecision> = decisions
        .iter()
        .map(|d| (d.finding_key.as_str(), d))
        .collect();

    let mut findings: Vec<CheckFinding> = Vec::new();

    // 1. Unread/failed pages are always surfaced separately as IncompleteInput.
    for (row_ref, reason) in &unread_refs {
        let observed = if reason.trim().is_empty() {
            "Page not read".to_string()
        } else {
            reason.trim().to_string()
        };
        let key = finding_key(
            &check_set.id,
            "unread_page",
            "unread_page",
            check_set.source_view,
            FindingKind::UnreadPage,
            std::slice::from_ref(row_ref),
            &[],
            &observed,
            None,
            &[],
        );
        findings.push(make_finding(
            key,
            "unread_page".to_string(),
            "Unread page".to_string(),
            check_set.version,
            FindingKind::UnreadPage,
            check_set.source_view,
            observed,
            None,
            None,
            vec![row_ref.clone()],
            Vec::new(),
            &decisions_by_key,
        ));
    }

    // 2. Evaluate each rule in order.
    for rule in &check_set.rules {
        let rule_fp = rule.fingerprint(check_set.source_view);
        let ctx = RuleContext {
            check_set,
            schema_cols,
            entries: &entries,
            unread_between: &unread_between,
            decisions: &decisions_by_key,
            rule_fp: &rule_fp,
        };
        match rule {
            CheckRule::Required { column, .. } => eval_required(&ctx, rule, column, &mut findings),
            CheckRule::AllowedValues {
                column,
                values,
                case_sensitive,
                ..
            } => eval_allowed(&ctx, rule, column, values, *case_sensitive, &mut findings),
            CheckRule::UniqueKey {
                key_columns,
                group_by,
                case_sensitive,
                ..
            } => eval_unique(
                &ctx,
                rule,
                key_columns,
                group_by,
                *case_sensitive,
                &mut findings,
            ),
            CheckRule::Sequence {
                column,
                group_by,
                reset_on,
                step,
                flag_gaps,
                flag_repeats,
                ..
            } => eval_sequence(
                &ctx,
                rule,
                column,
                group_by,
                reset_on,
                *step,
                *flag_gaps,
                *flag_repeats,
                &mut findings,
            ),
            CheckRule::Subtotal {
                amount_column,
                total_column,
                row_kind_column,
                total_marker,
                group_by,
                unit,
                decimal_places,
                rounding,
                ..
            } => eval_subtotal(
                &ctx,
                rule,
                SubtotalSpec {
                    amount_column,
                    total_column,
                    row_kind_column: row_kind_column.as_deref(),
                    total_marker: total_marker.as_deref(),
                    group_by,
                    unit,
                    decimal_places: *decimal_places,
                    rounding,
                },
                &mut findings,
            ),
        }
    }

    let counts = count_findings(&findings);
    RegisterCheckReport {
        job_id,
        setup_id,
        setup_label,
        check_set: check_set.clone(),
        preview,
        counts,
        findings,
    }
}

struct RuleContext<'a> {
    check_set: &'a RegisterCheckSet,
    schema_cols: &'a [Field],
    entries: &'a [EvalEntry],
    unread_between: &'a HashMap<usize, BTreeSet<u32>>,
    decisions: &'a HashMap<&'a str, &'a FindingDecision>,
    rule_fp: &'a str,
}

impl<'a> RuleContext<'a> {
    fn emit_missing_column(&self, rule: &CheckRule, missing: &str, out: &mut Vec<CheckFinding>) {
        let observed = format!("Column “{missing}” is not in this schema");
        let key = finding_key(
            &self.check_set.id,
            rule.id(),
            self.rule_fp,
            self.check_set.source_view,
            FindingKind::MissingColumn,
            &[],
            &[],
            &observed,
            None,
            &[(missing.to_string(), String::new())],
        );
        out.push(make_finding(
            key,
            rule.id().to_string(),
            rule.label().to_string(),
            self.check_set.version,
            FindingKind::MissingColumn,
            self.check_set.source_view,
            observed,
            None,
            None,
            Vec::new(),
            Vec::new(),
            self.decisions,
        ));
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &self,
        rule: &CheckRule,
        kind: FindingKind,
        observed: String,
        expected: Option<String>,
        group: Option<String>,
        primary: Vec<CheckRowRef>,
        related: Vec<CheckRowRef>,
        relevant: &[(String, String)],
        out: &mut Vec<CheckFinding>,
    ) {
        let key = finding_key(
            &self.check_set.id,
            rule.id(),
            self.rule_fp,
            self.check_set.source_view,
            kind,
            &primary,
            &related,
            &observed,
            expected.as_deref(),
            relevant,
        );
        out.push(make_finding(
            key,
            rule.id().to_string(),
            rule.label().to_string(),
            self.check_set.version,
            kind,
            self.check_set.source_view,
            observed,
            expected,
            group,
            primary,
            related,
            self.decisions,
        ));
    }
}

fn eval_required(
    ctx: &RuleContext<'_>,
    rule: &CheckRule,
    column: &str,
    out: &mut Vec<CheckFinding>,
) {
    let Some(col) = resolve_column(ctx.schema_cols, column) else {
        ctx.emit_missing_column(rule, column, out);
        return;
    };
    for entry in ctx.entries {
        if entry.literal(col).is_empty() {
            let relevant = entry.relevant_signature(&[col]);
            ctx.push(
                rule,
                FindingKind::MissingRequired,
                String::new(),
                Some(format!("Non-empty {}", col.label)),
                None,
                entry.fragments.clone(),
                Vec::new(),
                &relevant,
                out,
            );
        }
    }
}

fn eval_allowed(
    ctx: &RuleContext<'_>,
    rule: &CheckRule,
    column: &str,
    values: &[String],
    case_sensitive: bool,
    out: &mut Vec<CheckFinding>,
) {
    let Some(col) = resolve_column(ctx.schema_cols, column) else {
        ctx.emit_missing_column(rule, column, out);
        return;
    };
    let expected = values.join(", ");
    let allowed = |candidate: &str| {
        if case_sensitive {
            values.iter().any(|v| v == candidate)
        } else {
            let low = candidate.to_lowercase();
            values.iter().any(|v| v.to_lowercase() == low)
        }
    };
    for entry in ctx.entries {
        let items = entry.list_items(col);
        if items.is_empty() {
            continue;
        }
        let invalid: Vec<String> = items.into_iter().filter(|item| !allowed(item)).collect();
        if !invalid.is_empty() {
            let relevant = entry.relevant_signature(&[col]);
            ctx.push(
                rule,
                FindingKind::DisallowedValue,
                invalid.join("; "),
                Some(expected.clone()),
                None,
                entry.fragments.clone(),
                Vec::new(),
                &relevant,
                out,
            );
        }
    }
}

fn eval_unique(
    ctx: &RuleContext<'_>,
    rule: &CheckRule,
    key_columns: &[String],
    group_by: &[String],
    case_sensitive: bool,
    out: &mut Vec<CheckFinding>,
) {
    let Some(key_cols) = resolve_all(ctx, rule, key_columns, out) else {
        return;
    };
    let Some(group_cols) = resolve_all(ctx, rule, group_by, out) else {
        return;
    };
    let all_cols: Vec<&Field> = key_cols.iter().chain(group_cols.iter()).copied().collect();

    // Exact literal tuple comparison: `"001"` and `"1"` stay distinct strings.
    let mut seen: HashMap<(Vec<String>, Vec<String>), Vec<usize>> = HashMap::new();
    for (idx, entry) in ctx.entries.iter().enumerate() {
        let raw_keys: Vec<String> = key_cols.iter().map(|c| entry.literal(c)).collect();
        let raw_groups: Vec<String> = group_cols.iter().map(|c| entry.literal(c)).collect();
        let group_label = format_group(&group_cols, &raw_groups);

        if raw_keys.iter().any(|v| v.is_empty()) {
            let missing_names: Vec<&str> = key_cols
                .iter()
                .zip(&raw_keys)
                .filter(|(_, v)| v.is_empty())
                .map(|(c, _)| c.label.as_str())
                .collect();
            let relevant = entry.relevant_signature(&all_cols);
            ctx.push(
                rule,
                FindingKind::MissingKeyCell,
                format!("Blank key cell: {}", missing_names.join(", ")),
                None,
                group_label,
                entry.fragments.clone(),
                Vec::new(),
                &relevant,
                out,
            );
            continue;
        }
        let norm = |vals: &[String]| -> Vec<String> {
            if case_sensitive {
                vals.to_vec()
            } else {
                vals.iter().map(|v| v.to_lowercase()).collect()
            }
        };
        let map_key = (norm(&raw_groups), norm(&raw_keys));
        if let Some(earlier) = seen.get(&map_key) {
            let related: Vec<CheckRowRef> = earlier
                .iter()
                .flat_map(|&i| ctx.entries[i].fragments.clone())
                .collect();
            let mut relevant = entry.relevant_signature(&all_cols);
            for &i in earlier {
                relevant.extend(ctx.entries[i].relevant_signature(&all_cols));
            }
            ctx.push(
                rule,
                FindingKind::DuplicateKey,
                raw_keys.join(" · "),
                Some("Unique value".to_string()),
                group_label,
                entry.fragments.clone(),
                related,
                &relevant,
                out,
            );
        }
        seen.entry(map_key).or_default().push(idx);
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_sequence(
    ctx: &RuleContext<'_>,
    rule: &CheckRule,
    column: &str,
    group_by: &[String],
    reset_on: &[String],
    step: u32,
    flag_gaps: bool,
    flag_repeats: bool,
    out: &mut Vec<CheckFinding>,
) {
    let Some(col) = resolve_column(ctx.schema_cols, column) else {
        ctx.emit_missing_column(rule, column, out);
        return;
    };
    let Some(group_cols) = resolve_all(ctx, rule, group_by, out) else {
        return;
    };
    let Some(reset_cols) = resolve_all(ctx, rule, reset_on, out) else {
        return;
    };
    let scope_cols: Vec<&Field> = group_cols
        .iter()
        .chain(reset_cols.iter())
        .copied()
        .collect();
    let all_cols: Vec<&Field> = std::iter::once(col)
        .chain(scope_cols.iter().copied())
        .collect();
    let step_i = i128::from(step);

    // Track per (group, reset) scope: last valid (entry_index, literal_value, integer_value) and
    // every integer value already seen in this scope (so out-of-order repeats are caught too).
    struct ScopeState {
        last: Option<(usize, String, i128)>,
        seen: HashMap<i128, Vec<usize>>,
    }
    let mut scopes: HashMap<Vec<String>, ScopeState> = HashMap::new();

    for (idx, entry) in ctx.entries.iter().enumerate() {
        let raw_val = entry.literal(col);
        let scope_raw: Vec<String> = scope_cols.iter().map(|c| entry.literal(c)).collect();
        let group_label = format_group(&scope_cols, &scope_raw);

        if raw_val.is_empty() {
            let relevant = entry.relevant_signature(&all_cols);
            ctx.push(
                rule,
                FindingKind::UnparseableNumber,
                format!("Blank {}", col.label),
                Some("Integer sequence number".to_string()),
                group_label,
                entry.fragments.clone(),
                Vec::new(),
                &relevant,
                out,
            );
            continue;
        }
        let Some(num) = parse_strict_integer(&raw_val) else {
            let relevant = entry.relevant_signature(&all_cols);
            ctx.push(
                rule,
                FindingKind::UnparseableNumber,
                raw_val,
                Some("Integer sequence number".to_string()),
                group_label,
                entry.fragments.clone(),
                Vec::new(),
                &relevant,
                out,
            );
            continue;
        };

        let scope_key: Vec<String> = scope_raw.iter().map(|s| s.to_lowercase()).collect();
        let state = scopes.entry(scope_key).or_insert_with(|| ScopeState {
            last: None,
            seen: HashMap::new(),
        });

        if flag_repeats && let Some(prev_indices) = state.seen.get(&num) {
            let related: Vec<CheckRowRef> = prev_indices
                .iter()
                .flat_map(|&i| ctx.entries[i].fragments.clone())
                .collect();
            let mut relevant = entry.relevant_signature(&all_cols);
            for &i in prev_indices {
                relevant.extend(ctx.entries[i].relevant_signature(&all_cols));
            }
            ctx.push(
                rule,
                FindingKind::SequenceRepeat,
                raw_val.clone(),
                state
                    .last
                    .as_ref()
                    .map(|(_, _, last_num)| (last_num + step_i).to_string()),
                group_label.clone(),
                entry.fragments.clone(),
                related,
                &relevant,
                out,
            );
        } else if flag_gaps
            && let Some((prev_idx, ref prev_raw, prev_num)) = state.last
            && num != prev_num + step_i
        {
            let expected_num = prev_num + step_i;
            let unread_gap = has_unread_between(ctx.unread_between, &ctx.entries[prev_idx], entry);
            let expected = if unread_gap {
                format!("{expected_num} (unread page between rows)")
            } else {
                expected_num.to_string()
            };
            let mut relevant = entry.relevant_signature(&all_cols);
            relevant.extend(ctx.entries[prev_idx].relevant_signature(&all_cols));
            ctx.push(
                rule,
                FindingKind::SequenceGap,
                format!("{prev_raw} → {raw_val}"),
                Some(expected),
                group_label,
                entry.fragments.clone(),
                ctx.entries[prev_idx].fragments.clone(),
                &relevant,
                out,
            );
        }

        state.seen.entry(num).or_default().push(idx);
        state.last = Some((idx, raw_val, num));
    }
}

struct SubtotalSpec<'a> {
    amount_column: &'a str,
    total_column: &'a str,
    row_kind_column: Option<&'a str>,
    total_marker: Option<&'a str>,
    group_by: &'a [String],
    unit: &'a str,
    decimal_places: u8,
    rounding: &'a RoundingMode,
}

fn eval_subtotal(
    ctx: &RuleContext<'_>,
    rule: &CheckRule,
    spec: SubtotalSpec<'_>,
    out: &mut Vec<CheckFinding>,
) {
    let Some(amount_col) = resolve_column(ctx.schema_cols, spec.amount_column) else {
        ctx.emit_missing_column(rule, spec.amount_column, out);
        return;
    };
    let Some(total_col) = resolve_column(ctx.schema_cols, spec.total_column) else {
        ctx.emit_missing_column(rule, spec.total_column, out);
        return;
    };
    let kind_col = match spec.row_kind_column {
        Some(name) => match resolve_column(ctx.schema_cols, name) {
            Some(col) => Some(col),
            None => {
                ctx.emit_missing_column(rule, name, out);
                return;
            }
        },
        None => None,
    };
    let Some(group_cols) = resolve_all(ctx, rule, spec.group_by, out) else {
        return;
    };
    let mut all_cols: Vec<&Field> = vec![amount_col, total_col];
    if let Some(c) = kind_col {
        all_cols.push(c);
    }
    all_cols.extend(group_cols.iter().copied());

    // Group entries preserving order of first appearance.
    let mut group_order: Vec<Vec<String>> = Vec::new();
    let mut grouped: HashMap<Vec<String>, (Vec<String>, Vec<usize>)> = HashMap::new();
    for (idx, entry) in ctx.entries.iter().enumerate() {
        let raw_groups: Vec<String> = group_cols.iter().map(|c| entry.literal(c)).collect();
        let key: Vec<String> = raw_groups.iter().map(|s| s.to_lowercase()).collect();
        if !grouped.contains_key(&key) {
            group_order.push(key.clone());
        }
        grouped
            .entry(key)
            .or_insert_with(|| (raw_groups, Vec::new()))
            .1
            .push(idx);
    }

    for key in group_order {
        let (raw_groups, indices) = &grouped[&key];
        let group_label = format_group(&group_cols, raw_groups);
        let mut detail_indices = Vec::new();
        let mut total_indices = Vec::new();
        for &idx in indices {
            let entry = &ctx.entries[idx];
            let is_total = match (kind_col, spec.total_marker) {
                (Some(kc), Some(marker)) => entry.literal(kc).eq_ignore_ascii_case(marker),
                _ => !entry.literal(total_col).is_empty(),
            };
            if is_total {
                total_indices.push(idx);
            } else {
                detail_indices.push(idx);
            }
        }
        if total_indices.is_empty() {
            continue;
        }

        // Parse every detail row's amount strictly (missing/unparseable => IncompleteInput, NEVER 0).
        let mut parsed_details: Vec<(usize, Decimal)> = Vec::new();
        let mut incomplete = false;
        for &idx in &detail_indices {
            let entry = &ctx.entries[idx];
            let raw = entry.literal(amount_col);
            if raw.is_empty() {
                incomplete = true;
                let relevant = entry.relevant_signature(&all_cols);
                ctx.push(
                    rule,
                    FindingKind::MissingSubtotalInput,
                    format!("Blank {}", amount_col.label),
                    Some(format!("Numeric amount ({})", spec.unit)),
                    group_label.clone(),
                    entry.fragments.clone(),
                    Vec::new(),
                    &relevant,
                    out,
                );
                continue;
            }
            match Decimal::parse(&raw) {
                Some(dec) => parsed_details.push((idx, dec)),
                None => {
                    incomplete = true;
                    let relevant = entry.relevant_signature(&all_cols);
                    ctx.push(
                        rule,
                        FindingKind::UnparseableNumber,
                        raw,
                        Some(format!("Numeric amount ({})", spec.unit)),
                        group_label.clone(),
                        entry.fragments.clone(),
                        Vec::new(),
                        &relevant,
                        out,
                    );
                }
            }
        }

        let max_scale = parsed_details
            .iter()
            .map(|(_, d)| d.scale)
            .max()
            .unwrap_or(0)
            .max(spec.decimal_places);

        for &t_idx in &total_indices {
            let t_entry = &ctx.entries[t_idx];
            let raw_total = t_entry.literal(total_col);
            if raw_total.is_empty() {
                let relevant = t_entry.relevant_signature(&all_cols);
                ctx.push(
                    rule,
                    FindingKind::MissingSubtotalInput,
                    format!("Blank {}", total_col.label),
                    Some(format!("Subtotal ({})", spec.unit)),
                    group_label.clone(),
                    t_entry.fragments.clone(),
                    Vec::new(),
                    &relevant,
                    out,
                );
                continue;
            }
            let Some(stated) = Decimal::parse(&raw_total) else {
                let relevant = t_entry.relevant_signature(&all_cols);
                ctx.push(
                    rule,
                    FindingKind::UnparseableNumber,
                    raw_total,
                    Some(format!("Subtotal ({})", spec.unit)),
                    group_label.clone(),
                    t_entry.fragments.clone(),
                    Vec::new(),
                    &relevant,
                    out,
                );
                continue;
            };
            // Do not fire a misleading arithmetic mismatch if detail amounts were blank or
            // unparseable: IncompleteInput already explains why the subtotal could not be verified.
            if incomplete {
                continue;
            }

            let sum_scale = max_scale.max(stated.scale);
            let mut sum_units: i128 = 0;
            for (_, d) in &parsed_details {
                sum_units += d.rescale(sum_scale);
            }
            let exact_sum = Decimal {
                units: sum_units,
                scale: sum_scale,
            };
            let matches = match spec.rounding {
                RoundingMode::Exact => exact_sum.equals(&stated),
                RoundingMode::HalfUp => {
                    exact_sum.round_half_up(spec.decimal_places).equals(&stated)
                }
                RoundingMode::HalfEven => exact_sum
                    .round_half_even(spec.decimal_places)
                    .equals(&stated),
                RoundingMode::Truncate => exact_sum.truncate(spec.decimal_places).equals(&stated),
                RoundingMode::Tolerance { max_diff } => {
                    let tol = Decimal::parse(max_diff).unwrap_or(Decimal { units: 0, scale: 0 });
                    let cmp_scale = sum_scale.max(stated.scale).max(tol.scale);
                    let diff = (exact_sum.rescale(cmp_scale) - stated.rescale(cmp_scale)).abs();
                    diff <= tol.rescale(cmp_scale)
                }
            };
            if !matches {
                let expected_dec = match spec.rounding {
                    RoundingMode::Exact | RoundingMode::Tolerance { .. } => {
                        exact_sum.format(spec.decimal_places.max(exact_sum.min_scale()))
                    }
                    RoundingMode::HalfUp => exact_sum
                        .round_half_up(spec.decimal_places)
                        .format(spec.decimal_places),
                    RoundingMode::HalfEven => exact_sum
                        .round_half_even(spec.decimal_places)
                        .format(spec.decimal_places),
                    RoundingMode::Truncate => exact_sum
                        .truncate(spec.decimal_places)
                        .format(spec.decimal_places),
                };
                let related: Vec<CheckRowRef> = detail_indices
                    .iter()
                    .flat_map(|&i| ctx.entries[i].fragments.clone())
                    .collect();
                let mut relevant = t_entry.relevant_signature(&all_cols);
                for &i in &detail_indices {
                    relevant.extend(ctx.entries[i].relevant_signature(&all_cols));
                }
                ctx.push(
                    rule,
                    FindingKind::SubtotalMismatch,
                    format!("{raw_total} {}", spec.unit),
                    Some(format!("{expected_dec} {}", spec.unit)),
                    group_label.clone(),
                    t_entry.fragments.clone(),
                    related,
                    &relevant,
                    out,
                );
            }
        }
    }
}

fn resolve_all<'a>(
    ctx: &RuleContext<'a>,
    rule: &CheckRule,
    names: &[String],
    out: &mut Vec<CheckFinding>,
) -> Option<Vec<&'a Field>> {
    let mut resolved = Vec::with_capacity(names.len());
    let mut missing = false;
    for name in names {
        match resolve_column(ctx.schema_cols, name) {
            Some(col) => resolved.push(col),
            None => {
                ctx.emit_missing_column(rule, name, out);
                missing = true;
            }
        }
    }
    (!missing).then_some(resolved)
}

fn build_entries(
    view: CheckView,
    schema: &AnalysisSchema,
    columns: &[Field],
    sources: &[CheckSourceInput],
) -> (Vec<EvalEntry>, Vec<(CheckRowRef, String)>) {
    let mut entries = Vec::new();
    let mut unread = Vec::new();

    for (source_idx, source) in sources.iter().enumerate() {
        let mut shapes = Vec::with_capacity(source.pages.len());
        let mut page_rows_list: Vec<&[Vec<FieldAnswer>]> = Vec::with_capacity(source.pages.len());
        for page in &source.pages {
            if let Some(reason) = &page.failed {
                unread.push((
                    CheckRowRef {
                        row_id: format!("{}:{}:page", source.source_id, page.piece_index),
                        source_id: source.source_id,
                        file_name: source.file_name.clone(),
                        piece_index: page.piece_index,
                        piece: page.piece.clone(),
                        page_label: page.page_label.clone(),
                        row_index: None,
                        reading_version: page.reading_version.clone(),
                    },
                    reason.clone(),
                ));
                shapes.push(PageShape {
                    failed: true,
                    rows: 0,
                    continues: false,
                });
                page_rows_list.push(&[]);
            } else {
                let rows = records::rows(schema, &page.fields);
                shapes.push(PageShape {
                    failed: false,
                    rows: rows.len(),
                    continues: page_continues(schema, &page.fields),
                });
                page_rows_list.push(rows);
            }
        }

        match view {
            CheckView::OriginalRows => {
                for (at, page) in source.pages.iter().enumerate() {
                    if page.failed.is_some() {
                        continue;
                    }
                    for (row_idx, row) in page_rows_list[at].iter().enumerate() {
                        let frag = row_ref(source, page, row_idx);
                        let cells = row_cells(columns, row);
                        entries.push(EvalEntry {
                            fragments: vec![frag],
                            cells,
                            source_idx,
                            first_piece: page.piece_index,
                            last_piece: page.piece_index,
                        });
                    }
                }
            }
            CheckView::JoinedEntries => {
                for places in group_entries(&shapes) {
                    let mut fragments = Vec::with_capacity(places.len());
                    for &(at, row_idx) in &places {
                        fragments.push(row_ref(source, &source.pages[at], row_idx));
                    }
                    let mut cells = BTreeMap::new();
                    for col in columns {
                        let vals = places.iter().filter_map(|&(at, row_idx)| {
                            page_rows_list[at][row_idx]
                                .iter()
                                .find(|a| a.key == col.key)
                                .map(|a| &a.value)
                        });
                        cells.insert(col.key.clone(), join_column(vals, col));
                    }
                    let first_piece = fragments.first().map_or(0, |f| f.piece_index);
                    let last_piece = fragments.last().map_or(first_piece, |f| f.piece_index);
                    entries.push(EvalEntry {
                        fragments,
                        cells,
                        source_idx,
                        first_piece,
                        last_piece,
                    });
                }
            }
        }
    }

    (entries, unread)
}

fn row_ref(source: &CheckSourceInput, page: &CheckPageInput, row_idx: usize) -> CheckRowRef {
    CheckRowRef {
        row_id: format!("{}:{}:{row_idx}", source.source_id, page.piece_index),
        source_id: source.source_id,
        file_name: source.file_name.clone(),
        piece_index: page.piece_index,
        piece: page.piece.clone(),
        page_label: page.page_label.clone(),
        row_index: Some(row_idx as u32),
        reading_version: page.reading_version.clone(),
    }
}

fn row_cells(columns: &[Field], row: &[FieldAnswer]) -> BTreeMap<String, FieldValue> {
    columns
        .iter()
        .map(|col| {
            let value = row
                .iter()
                .find(|a| a.key == col.key)
                .map(|a| a.value.clone())
                .unwrap_or_else(|| records::empty(col));
            (col.key.clone(), value)
        })
        .collect()
}

fn unread_piece_index_set(sources: &[CheckSourceInput]) -> HashMap<usize, BTreeSet<u32>> {
    sources
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let failed: BTreeSet<u32> = s
                .pages
                .iter()
                .filter(|p| p.failed.is_some())
                .map(|p| p.piece_index)
                .collect();
            (i, failed)
        })
        .collect()
}

fn has_unread_between(
    unread: &HashMap<usize, BTreeSet<u32>>,
    prev: &EvalEntry,
    curr: &EvalEntry,
) -> bool {
    if prev.source_idx != curr.source_idx || prev.last_piece + 1 >= curr.first_piece {
        return false;
    }
    unread.get(&prev.source_idx).is_some_and(|set| {
        set.range((prev.last_piece + 1)..curr.first_piece)
            .next()
            .is_some()
    })
}

fn format_group(cols: &[&Field], raw: &[String]) -> Option<String> {
    if cols.is_empty() {
        return None;
    }
    let parts: Vec<String> = cols
        .iter()
        .zip(raw)
        .map(|(c, v)| {
            let shown = if v.is_empty() { "—" } else { v.as_str() };
            format!("{}: {shown}", c.label)
        })
        .collect();
    Some(parts.join(" · "))
}

#[allow(clippy::too_many_arguments)]
fn finding_key(
    check_set_id: &str,
    rule_id: &str,
    rule_fp: &str,
    source_view: CheckView,
    kind: FindingKind,
    primary: &[CheckRowRef],
    related: &[CheckRowRef],
    observed: &str,
    expected: Option<&str>,
    relevant: &[(String, String)],
) -> String {
    let primary_ids: Vec<&str> = primary.iter().map(|r| r.row_id.as_str()).collect();
    let related_ids: Vec<&str> = related.iter().map(|r| r.row_id.as_str()).collect();
    let payload = serde_json::json!({
        "set": check_set_id,
        "rule": rule_id,
        "fp": rule_fp,
        "view": source_view,
        "kind": kind,
        "primary": primary_ids,
        "related": related_ids,
        "observed": observed,
        "expected": expected,
        "relevant": relevant,
    });
    sha256_hex(payload.to_string().as_bytes())[..24].to_string()
}

#[allow(clippy::too_many_arguments)]
fn make_finding(
    key: String,
    rule_id: String,
    rule_label: String,
    rule_version: u32,
    kind: FindingKind,
    source_view: CheckView,
    observed: String,
    expected: Option<String>,
    group: Option<String>,
    primary_rows: Vec<CheckRowRef>,
    related_rows: Vec<CheckRowRef>,
    decisions: &HashMap<&str, &FindingDecision>,
) -> CheckFinding {
    let reading_version = combined_reading_version(&primary_rows, &related_rows);
    let decision = decisions.get(key.as_str()).copied().cloned();
    let status = match decision.as_ref().map(|d| d.decision) {
        Some(FindingDecisionKind::Acknowledged) => FindingStatus::Acknowledged,
        Some(FindingDecisionKind::Deferred) => FindingStatus::Deferred,
        None => FindingStatus::Open,
    };
    CheckFinding {
        key,
        rule_id,
        rule_label,
        rule_version,
        category: kind.category(),
        kind,
        source_view,
        observed,
        expected,
        group,
        primary_rows,
        related_rows,
        reading_version,
        status,
        decision,
    }
}

fn combined_reading_version(primary: &[CheckRowRef], related: &[CheckRowRef]) -> String {
    let parts: BTreeSet<(&str, &str)> = primary
        .iter()
        .chain(related.iter())
        .map(|r| (r.row_id.as_str(), r.reading_version.as_str()))
        .collect();
    if parts.is_empty() {
        return String::new();
    }
    let joined: String = parts
        .into_iter()
        .map(|(id, ver)| format!("{id}={ver}"))
        .collect::<Vec<_>>()
        .join("|");
    sha256_hex(joined.as_bytes())[..16].to_string()
}

fn count_findings(findings: &[CheckFinding]) -> CheckCounts {
    let mut counts = CheckCounts {
        total: findings.len() as u32,
        ..CheckCounts::default()
    };
    let mut flagged_pages: BTreeSet<(SourceId, u32)> = BTreeSet::new();
    for f in findings {
        match f.status {
            FindingStatus::Open => {
                counts.open += 1;
                match f.category {
                    FindingCategory::RuleBroken => counts.open_broken += 1,
                    FindingCategory::IncompleteInput => counts.open_incomplete += 1,
                }
                for r in f.primary_rows.iter().chain(f.related_rows.iter()) {
                    flagged_pages.insert((r.source_id, r.piece_index));
                }
            }
            FindingStatus::Acknowledged => counts.acknowledged += 1,
            FindingStatus::Deferred => counts.deferred += 1,
        }
    }
    counts.pages_flagged = flagged_pages.len() as u32;
    counts
}

/// Strict base-10 integer parser for serial numbers: rejects whitespace inside, decimal points,
/// words or suffixes like `"12 bis"`. Preserves zero-padded integers (`"001"` -> `1`) for
/// numeric sequence order while `observed` keeps the exact literal text.
fn parse_strict_integer(text: &str) -> Option<i128> {
    let s = text.trim();
    if s.is_empty() {
        return None;
    }
    let digits = s
        .strip_prefix('-')
        .or_else(|| s.strip_prefix('+'))
        .unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<i128>().ok()
}

/// Exact fixed-point decimal (`units * 10^(-scale)`), avoiding floating-point rounding drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Decimal {
    units: i128,
    scale: u8,
}

impl Decimal {
    fn parse(text: &str) -> Option<Self> {
        let s = text.trim();
        if s.is_empty() {
            return None;
        }
        let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
            (true, r.trim())
        } else if let Some(r) = s.strip_prefix('+') {
            (false, r.trim())
        } else {
            (false, s)
        };
        if rest.is_empty() {
            return None;
        }
        // Accept plain decimal with '.' or a single ',' as decimal separator; reject ambiguous
        // mixed punctuation or non-digit text so we never misread historical notation.
        let dot_count = rest.bytes().filter(|&b| b == b'.').count();
        let comma_count = rest.bytes().filter(|&b| b == b',').count();
        if dot_count + comma_count > 1 {
            return None;
        }
        let sep = if dot_count == 1 {
            Some('.')
        } else if comma_count == 1 {
            Some(',')
        } else {
            None
        };
        let (int_part, frac_part) = match sep {
            Some(ch) => rest.split_once(ch)?,
            None => (rest, ""),
        };
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        if !int_part.bytes().all(|b| b.is_ascii_digit())
            || !frac_part.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        if frac_part.len() > 12 {
            return None;
        }
        let scale = frac_part.len() as u8;
        let combined = format!("{int_part}{frac_part}");
        let mag = combined.parse::<i128>().ok()?;
        let units = if neg { mag.checked_neg()? } else { mag };
        Some(Self { units, scale })
    }

    fn rescale(self, target_scale: u8) -> i128 {
        if target_scale >= self.scale {
            let factor = pow10(target_scale - self.scale);
            self.units.saturating_mul(factor)
        } else {
            let factor = pow10(self.scale - target_scale);
            self.units / factor
        }
    }

    fn equals(self, other: &Self) -> bool {
        let scale = self.scale.max(other.scale);
        self.rescale(scale) == other.rescale(scale)
    }

    fn round_half_up(self, target_scale: u8) -> Self {
        if target_scale >= self.scale {
            return Self {
                units: self.rescale(target_scale),
                scale: target_scale,
            };
        }
        let factor = pow10(self.scale - target_scale);
        let q = self.units / factor;
        let r = (self.units % factor).abs();
        let half = factor / 2;
        let rounded = if r >= half {
            if self.units >= 0 { q + 1 } else { q - 1 }
        } else {
            q
        };
        Self {
            units: rounded,
            scale: target_scale,
        }
    }

    fn round_half_even(self, target_scale: u8) -> Self {
        if target_scale >= self.scale {
            return Self {
                units: self.rescale(target_scale),
                scale: target_scale,
            };
        }
        let factor = pow10(self.scale - target_scale);
        let q = self.units / factor;
        let r = (self.units % factor).abs();
        let half = factor / 2;
        let bump = r > half || (r == half && q % 2 != 0);
        let rounded = if bump {
            if self.units >= 0 { q + 1 } else { q - 1 }
        } else {
            q
        };
        Self {
            units: rounded,
            scale: target_scale,
        }
    }

    fn truncate(self, target_scale: u8) -> Self {
        if target_scale >= self.scale {
            return Self {
                units: self.rescale(target_scale),
                scale: target_scale,
            };
        }
        let factor = pow10(self.scale - target_scale);
        Self {
            units: self.units / factor,
            scale: target_scale,
        }
    }

    fn min_scale(self) -> u8 {
        let mut s = self.scale;
        let mut u = self.units;
        while s > 0 && u % 10 == 0 {
            u /= 10;
            s -= 1;
        }
        s
    }

    fn format(self, display_scale: u8) -> String {
        let scaled = self.rescale(display_scale);
        let neg = scaled < 0;
        let abs = scaled.unsigned_abs();
        if display_scale == 0 {
            return if neg {
                format!("-{abs}")
            } else {
                abs.to_string()
            };
        }
        let factor = pow10(display_scale) as u128;
        let whole = abs / factor;
        let frac = abs % factor;
        let sign = if neg { "-" } else { "" };
        let width = display_scale as usize;
        format!("{sign}{whole}.{frac:0width$}")
    }
}

pub(crate) fn parse_non_negative_decimal(text: &str) -> Option<()> {
    let dec = Decimal::parse(text)?;
    (dec.units >= 0).then_some(())
}

fn pow10(n: u8) -> i128 {
    10_i128.saturating_pow(u32::from(n))
}
