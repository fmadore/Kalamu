#![allow(clippy::unwrap_used)]

use super::*;
use crate::analysis::PageContext;
use crate::records::context::{Before, Inferred, InferredFrom};
use crate::{Field, FieldKind, FieldValue};

fn register_schema() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![Field {
            key: "entries".into(),
            label: "Entries".into(),
            instructions: String::new(),
            kind: FieldKind::Entries {
                fields: vec![
                    col("parish", "Parish", FieldKind::Text),
                    col("year", "Year", FieldKind::Text),
                    col("entry_no", "Entry number", FieldKind::Text),
                    col("name", "Name", FieldKind::Text),
                    col("kind", "Row kind", FieldKind::Text),
                    col("amount", "Amount", FieldKind::Text),
                    col("subtotal", "Subtotal", FieldKind::Text),
                ],
            },
            reason: false,
            no_dictionary: false,
            part: None,
        }],
    }
}

fn col(key: &str, label: &str, kind: FieldKind) -> Field {
    Field {
        key: key.into(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    }
}

fn cell(key: &str, value: &str) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value: FieldValue::Text(value.into()),
        reason: None,
        inferred: None,
        context: None,
    }
}

fn inferred_cell(key: &str, literal: &str, inferred: &str) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value: FieldValue::Text(literal.into()),
        reason: None,
        inferred: Some(Inferred {
            value: inferred.into(),
            from: InferredFrom::PageBefore,
            words: inferred.into(),
        }),
        context: None,
    }
}

fn row(pairs: &[(&str, &str)]) -> Vec<FieldAnswer> {
    pairs.iter().map(|(k, v)| cell(k, v)).collect()
}

fn page(
    piece_index: u32,
    rows: Vec<Vec<FieldAnswer>>,
    continues: bool,
    reading_version: &str,
) -> CheckPageInput {
    CheckPageInput {
        piece_index,
        piece: PieceRef::page(piece_index + 1),
        page_label: Some(format!("f. {}r", piece_index + 1)),
        failed: None,
        reading_version: reading_version.into(),
        fields: vec![FieldAnswer {
            key: "entries".into(),
            value: FieldValue::Entries(rows),
            reason: None,
            inferred: None,
            context: Some(Box::new(PageContext {
                before: Before::Read,
                continues,
                left_out: 0,
                rows: Vec::new(),
                only_checked: false,
            })),
        }],
    }
}

fn failed_page(piece_index: u32, reason: &str) -> CheckPageInput {
    CheckPageInput {
        piece_index,
        piece: PieceRef::page(piece_index + 1),
        page_label: Some(format!("f. {}r", piece_index + 1)),
        failed: Some(reason.into()),
        reading_version: "failed".into(),
        fields: Vec::new(),
    }
}

fn source(pages: Vec<CheckPageInput>) -> CheckSourceInput {
    CheckSourceInput {
        source_id: SourceId::new(),
        file_name: "register-1920.pdf".into(),
        page_before: true,
        pages,
    }
}

fn parish_check_set(view: CheckView) -> RegisterCheckSet {
    let set = RegisterCheckSet {
        id: "checks-parish".into(),
        name: "Parish register checks".into(),
        description: String::new(),
        version: 1,
        source_view: view,
        rules: vec![
            CheckRule::Required {
                id: "req_name".into(),
                label: "Name required".into(),
                column: "name".into(),
            },
            CheckRule::UniqueKey {
                id: "uniq_entry".into(),
                label: "Unique entry per parish and year".into(),
                key_columns: vec!["entry_no".into()],
                group_by: vec!["parish".into(), "year".into()],
                case_sensitive: true,
            },
            CheckRule::Sequence {
                id: "seq_entry".into(),
                label: "Serial numbering".into(),
                column: "entry_no".into(),
                group_by: vec!["parish".into()],
                reset_on: vec!["year".into()],
                step: 1,
                flag_gaps: true,
                flag_repeats: true,
            },
        ],
    };
    set.validate().unwrap();
    set
}

#[test]
fn handles_jump_yearly_reset_reused_parish_duplicate_missing_page_and_continued_row() {
    let schema = register_schema();
    let job_id = JobId::new();
    let setup_id = SetupId::new();

    // Page 1: Saint-Paul 1920 entries 1, 2, then legitimate jump to 4, then entry 5 starting on p1.
    let p1 = page(
        0,
        vec![
            row(&[
                ("parish", "Saint-Paul"),
                ("year", "1920"),
                ("entry_no", "1"),
                ("name", "Alice"),
            ]),
            row(&[
                ("parish", "Saint-Paul"),
                ("year", "1920"),
                ("entry_no", "2"),
                ("name", "Benoit"),
            ]),
            row(&[
                ("parish", "Saint-Paul"),
                ("year", "1920"),
                ("entry_no", "4"),
                ("name", "Claire"),
            ]),
            row(&[
                ("parish", "Saint-Paul"),
                ("year", "1920"),
                ("entry_no", "5"),
                ("name", "Denis"),
            ]),
        ],
        false,
        "v1-p1",
    );
    // Page 2: row 0 continues entry 5 (blank parish/year/entry_no on continuation fragment),
    // then duplicate entry 5 in Saint-Paul 1920,
    // then yearly reset to 1921 entry 1 (valid!),
    // then reused number 1 in Saint-Jean 1920 (valid!).
    let p2 = page(
        1,
        vec![
            row(&[
                ("parish", ""),
                ("year", ""),
                ("entry_no", ""),
                ("name", "Moreau"),
            ]),
            row(&[
                ("parish", "Saint-Paul"),
                ("year", "1920"),
                ("entry_no", "5"),
                ("name", "Dupont"),
            ]),
            row(&[
                ("parish", "Saint-Paul"),
                ("year", "1921"),
                ("entry_no", "1"),
                ("name", "Elise"),
            ]),
            row(&[
                ("parish", "Saint-Jean"),
                ("year", "1920"),
                ("entry_no", "1"),
                ("name", "Félix"),
            ]),
        ],
        true,
        "v1-p2",
    );
    // Page 3: missing/unread page (failed).
    let p3 = failed_page(2, "Scan blurred");
    // Page 4: Saint-Jean 1920 continues at entry 3 (gap across unread page 3).
    let p4 = page(
        3,
        vec![row(&[
            ("parish", "Saint-Jean"),
            ("year", "1920"),
            ("entry_no", "3"),
            ("name", "Gaston"),
        ])],
        false,
        "v1-p4",
    );

    let src = source(vec![p1, p2, p3, p4]);
    let set = parish_check_set(CheckView::JoinedEntries);
    let report = evaluate(job_id, setup_id, "Test".into(), &set, &schema, &[src], &[]);

    // Preview reports both original row count (9) and joined logical entry count (8) with 1 continued entry.
    assert_eq!(report.preview.original_rows, 9);
    assert_eq!(report.preview.joined_entries, 8);
    assert_eq!(report.preview.continued_entries, 1);
    assert_eq!(report.preview.unread_pages, 1);

    // 1. Missing/unread page appears separately as IncompleteInput.
    let unread: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::UnreadPage)
        .collect();
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].category, FindingCategory::IncompleteInput);
    assert_eq!(unread[0].primary_rows[0].piece_index, 2);

    // 2. No false MissingRequired or MissingKeyCell on page 2's continuation fragment because
    //    JoinedEntries counted entry 5 once!
    assert!(
        report.findings.iter().all(
            |f| f.kind != FindingKind::MissingRequired && f.kind != FindingKind::MissingKeyCell
        ),
        "continuation fragment must be joined, not flagged blank: {:?}",
        report.findings
    );

    // 3. Legitimate jump (2 -> 4 in Saint-Paul 1920) AND gap across unread page (1 -> 3 in Saint-Jean 1920).
    let gaps: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::SequenceGap)
        .collect();
    assert_eq!(gaps.len(), 2);
    assert_eq!(gaps[0].observed, "2 → 4");
    assert_eq!(gaps[0].expected.as_deref(), Some("3"));
    assert_eq!(gaps[1].observed, "1 → 3");
    assert!(
        gaps[1].expected.as_deref().unwrap().contains("unread page"),
        "expected unread-page hint, got {:?}",
        gaps[1].expected
    );

    // 4. Duplicate entry 5 in Saint-Paul 1920 links back to BOTH original fragments of the first entry 5!
    let dups: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::DuplicateKey)
        .collect();
    assert_eq!(dups.len(), 1);
    assert_eq!(dups[0].observed, "5");
    assert_eq!(dups[0].primary_rows.len(), 1);
    assert_eq!(dups[0].primary_rows[0].piece_index, 1);
    // Related entry 5 spans page 1 (piece 0, row 3) AND page 2 (piece 1, row 0).
    assert_eq!(dups[0].related_rows.len(), 2);
    assert_eq!(dups[0].related_rows[0].piece_index, 0);
    assert_eq!(dups[0].related_rows[0].row_index, Some(3));
    assert_eq!(dups[0].related_rows[1].piece_index, 1);
    assert_eq!(dups[0].related_rows[1].row_index, Some(0));

    // 5. Neither yearly reset (Saint-Paul 1921 #1) nor reused number in Saint-Jean 1920 #1 was flagged.
    let repeats: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::SequenceRepeat)
        .collect();
    assert_eq!(repeats.len(), 1);
    assert_eq!(repeats[0].observed, "5");
    assert_eq!(repeats[0].related_rows.len(), 2);

    // 6. Broken rules and incomplete inputs are counted separately.
    assert_eq!(report.counts.open_incomplete, 1);
    assert_eq!(report.counts.open_broken, 4); // 2 gaps + 1 duplicate + 1 sequence repeat
}

#[test]
fn never_substitutes_inferred_coerces_zero_padded_ids_or_treats_blank_as_zero() {
    let schema = register_schema();
    let job_id = JobId::new();
    let setup_id = SetupId::new();

    // Row 0 has literal blank `name` with inferred "Marie" — must STILL fail Required!
    // Row 0 has entry_no "001" and Row 1 has entry_no "1" — UniqueKey must treat them as DISTINCT!
    // Row 1 has blank `amount` while Row 2 has subtotal "10.00" — must emit IncompleteInput, NOT treat blank as 0!
    let p1 = page(
        0,
        vec![
            vec![
                cell("parish", "Nord"),
                cell("entry_no", "001"),
                inferred_cell("name", "", "Marie"),
                cell("kind", "item"),
                cell("amount", "10.00"),
                cell("subtotal", ""),
            ],
            vec![
                cell("parish", "Nord"),
                cell("entry_no", "1"),
                cell("name", "Paul"),
                cell("kind", "item"),
                cell("amount", ""),
                cell("subtotal", ""),
            ],
            vec![
                cell("parish", "Nord"),
                cell("entry_no", "2"),
                cell("name", "Total"),
                cell("kind", "subtotal"),
                cell("amount", ""),
                cell("subtotal", "10.00"),
            ],
        ],
        false,
        "v1",
    );

    let set = RegisterCheckSet {
        id: "checks-strict".into(),
        name: "Strict literal checks".into(),
        description: String::new(),
        version: 1,
        source_view: CheckView::OriginalRows,
        rules: vec![
            CheckRule::Required {
                id: "req_name".into(),
                label: "Name required".into(),
                column: "name".into(),
            },
            CheckRule::UniqueKey {
                id: "uniq_id".into(),
                label: "Unique literal id".into(),
                key_columns: vec!["entry_no".into()],
                group_by: vec!["parish".into()],
                case_sensitive: true,
            },
            CheckRule::Subtotal {
                id: "sub_parish".into(),
                label: "Parish subtotal".into(),
                amount_column: "amount".into(),
                total_column: "subtotal".into(),
                row_kind_column: Some("kind".into()),
                total_marker: Some("subtotal".into()),
                group_by: vec!["parish".into()],
                unit: "francs".into(),
                decimal_places: 2,
                rounding: RoundingMode::Exact,
            },
        ],
    };

    let report = evaluate(
        job_id,
        setup_id,
        "Test".into(),
        &set,
        &schema,
        &[source(vec![p1])],
        &[],
    );

    assert_eq!(report.preview.inferred_cells, 1);

    // Required flagged row 0 despite inferred value.
    assert!(report.findings.iter().any(|f| {
        f.kind == FindingKind::MissingRequired && f.primary_rows[0].row_index == Some(0)
    }));
    // "001" vs "1" did NOT trigger DuplicateKey.
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.kind != FindingKind::DuplicateKey)
    );
    // Blank amount triggered IncompleteInput (MissingSubtotalInput), NOT SubtotalMismatch.
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::MissingSubtotalInput
                && f.category == FindingCategory::IncompleteInput)
    );
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.kind != FindingKind::SubtotalMismatch)
    );
}

#[test]
fn subtotal_rounding_modes_and_exact_fixed_point_arithmetic() {
    let schema = register_schema();
    let job_id = JobId::new();
    let setup_id = SetupId::new();

    // 0.1 + 0.2 = 0.30 (classic float trap), plus 0.005 to exercise HalfUp vs HalfEven vs Truncate.
    let p1 = page(
        0,
        vec![
            row(&[
                ("parish", "A"),
                ("kind", "item"),
                ("amount", "0.10"),
                ("subtotal", ""),
            ]),
            row(&[
                ("parish", "A"),
                ("kind", "item"),
                ("amount", "0.205"),
                ("subtotal", ""),
            ]),
            row(&[
                ("parish", "A"),
                ("kind", "total"),
                ("amount", ""),
                ("subtotal", "0.31"),
            ]),
        ],
        false,
        "v1",
    );
    let src = source(vec![p1]);

    let run = |rounding: RoundingMode| {
        let set = RegisterCheckSet {
            id: "checks-sub".into(),
            name: "Subtotals".into(),
            description: String::new(),
            version: 1,
            source_view: CheckView::OriginalRows,
            rules: vec![CheckRule::Subtotal {
                id: "sub".into(),
                label: "Subtotal".into(),
                amount_column: "amount".into(),
                total_column: "subtotal".into(),
                row_kind_column: Some("kind".into()),
                total_marker: Some("total".into()),
                group_by: vec!["parish".into()],
                unit: "EUR".into(),
                decimal_places: 2,
                rounding,
            }],
        };
        evaluate(
            job_id,
            setup_id,
            "Test".into(),
            &set,
            &schema,
            std::slice::from_ref(&src),
            &[],
        )
    };

    // 0.305 rounded HalfUp to 2 decimals => 0.31 (matches!)
    assert!(run(RoundingMode::HalfUp).findings.is_empty());
    // 0.305 rounded HalfEven to 2 decimals => 0.30 (mismatch: 0.31 vs 0.30)
    let even = run(RoundingMode::HalfEven);
    assert_eq!(even.findings.len(), 1);
    assert_eq!(even.findings[0].kind, FindingKind::SubtotalMismatch);
    assert_eq!(even.findings[0].expected.as_deref(), Some("0.30 EUR"));
    // Truncate => 0.30 (mismatch)
    assert_eq!(run(RoundingMode::Truncate).findings.len(), 1);
    // Tolerance 0.01 => |0.305 - 0.31| = 0.005 <= 0.01 (matches!)
    assert!(
        run(RoundingMode::Tolerance {
            max_diff: "0.01".into()
        })
        .findings
        .is_empty()
    );
}

#[test]
fn rerun_preserves_acknowledgements_and_reopens_on_value_or_rule_change() {
    let schema = register_schema();
    let job_id = JobId::new();
    let setup_id = SetupId::new();
    let src_id = SourceId::new();

    let make_src = |third_no: &str, name_col: &str| CheckSourceInput {
        source_id: src_id,
        file_name: "reg.pdf".into(),
        page_before: false,
        pages: vec![page(
            0,
            vec![
                row(&[
                    ("parish", "P"),
                    ("year", "1920"),
                    ("entry_no", "1"),
                    ("name", "Ann"),
                ]),
                row(&[
                    ("parish", "P"),
                    ("year", "1920"),
                    ("entry_no", third_no),
                    ("name", name_col),
                ]),
            ],
            false,
            "v1",
        )],
    };

    let mut set = parish_check_set(CheckView::OriginalRows);
    let src = make_src("3", "");
    let first = evaluate(
        job_id,
        setup_id,
        "S".into(),
        &set,
        &schema,
        std::slice::from_ref(&src),
        &[],
    );
    assert_eq!(first.findings.len(), 2); // MissingRequired on name + SequenceGap 1 -> 3

    let gap = first
        .findings
        .iter()
        .find(|f| f.kind == FindingKind::SequenceGap)
        .unwrap();
    let req = first
        .findings
        .iter()
        .find(|f| f.kind == FindingKind::MissingRequired)
        .unwrap();

    let decisions = vec![
        FindingDecision {
            job_id,
            setup_id,
            finding_key: gap.key.clone(),
            check_set_id: set.id.clone(),
            rule_id: gap.rule_id.clone(),
            rule_version: gap.rule_version,
            row_ids: gap.primary_rows.iter().map(|r| r.row_id.clone()).collect(),
            reading_version: gap.reading_version.clone(),
            decision: FindingDecisionKind::Acknowledged,
            note: "Number 2 left blank in the original ledger".into(),
            decided_at: Timestamp(100),
        },
        FindingDecision {
            job_id,
            setup_id,
            finding_key: req.key.clone(),
            check_set_id: set.id.clone(),
            rule_id: req.rule_id.clone(),
            rule_version: req.rule_version,
            row_ids: req.primary_rows.iter().map(|r| r.row_id.clone()).collect(),
            reading_version: req.reading_version.clone(),
            decision: FindingDecisionKind::Acknowledged,
            note: "Entry illegible in ledger".into(),
            decided_at: Timestamp(100),
        },
    ];

    // 1. Unchanged rerun preserves both acknowledgements.
    let rerun = evaluate(
        job_id,
        setup_id,
        "S".into(),
        &set,
        &schema,
        &[src],
        &decisions,
    );
    assert_eq!(rerun.counts.open, 0);
    assert_eq!(rerun.counts.acknowledged, 2);

    // 2. Changing the entry number from "3" to "4" reopens SequenceGap, while preserving the
    //    unaffected MissingRequired acknowledgement on the blank name!
    let edited_val = evaluate(
        job_id,
        setup_id,
        "S".into(),
        &set,
        &schema,
        &[make_src("4", "")],
        &decisions,
    );
    let gap_after = edited_val
        .findings
        .iter()
        .find(|f| f.kind == FindingKind::SequenceGap)
        .unwrap();
    let req_after = edited_val
        .findings
        .iter()
        .find(|f| f.kind == FindingKind::MissingRequired)
        .unwrap();
    assert_eq!(gap_after.status, FindingStatus::Open);
    assert_eq!(req_after.status, FindingStatus::Acknowledged);

    // 3. Changing the Sequence rule (e.g. step 1 -> 2, bump version) reopens SequenceGap if still
    //    flagged (e.g. on "4" -> 1 -> 4 != +2) while preserving MissingRequired acknowledgement.
    set.version = 2;
    if let CheckRule::Sequence { step, .. } = &mut set.rules[2] {
        *step = 2;
    }
    let edited_rule = evaluate(
        job_id,
        setup_id,
        "S".into(),
        &set,
        &schema,
        &[make_src("4", "")],
        &decisions,
    );
    assert_eq!(
        edited_rule
            .findings
            .iter()
            .find(|f| f.kind == FindingKind::SequenceGap)
            .unwrap()
            .status,
        FindingStatus::Open
    );
    assert_eq!(
        edited_rule
            .findings
            .iter()
            .find(|f| f.kind == FindingKind::MissingRequired)
            .unwrap()
            .status,
        FindingStatus::Acknowledged
    );
}

#[test]
fn allowed_values_checks_list_and_case_sensitivity() {
    let schema = register_schema();
    let job_id = JobId::new();
    let setup_id = SetupId::new();
    let src = source(vec![page(
        0,
        vec![
            row(&[("kind", "Baptism")]),
            row(&[("kind", "baptism")]),
            row(&[("kind", "Marriage")]),
        ],
        false,
        "v1",
    )]);
    let set = RegisterCheckSet {
        id: "checks-av".into(),
        name: "Allowed".into(),
        description: String::new(),
        version: 1,
        source_view: CheckView::OriginalRows,
        rules: vec![CheckRule::AllowedValues {
            id: "allowed_kind".into(),
            label: "Act type".into(),
            column: "kind".into(),
            values: vec!["Baptism".into(), "Burial".into()],
            case_sensitive: true,
        }],
    };
    let report = evaluate(job_id, setup_id, "S".into(), &set, &schema, &[src], &[]);
    assert_eq!(report.findings.len(), 2);
    assert_eq!(report.findings[0].observed, "baptism");
    assert_eq!(report.findings[1].observed, "Marriage");
}
