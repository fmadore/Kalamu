//! Two people deciding the same calibration sample blindly (#494): exporting the sample's
//! files as a plain CSV (never carrying the model's answers or probabilities, either blank for
//! a colleague or with your own hand decisions) and comparing your hand decisions against a
//! colleague's CSV or TSV file to compute exact agreement, Cohen's kappa (through
//! [`crate::agreement::binary_agreement`]), the 2×2 breakdown and every disagreement.
//!
//! Pure rules with no I/O: the shells read and write the file bytes.

use std::collections::HashMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::SourceId;
use crate::agreement::binary_agreement;

/// One file of a calibration sample, as exported or compared against a colleague's sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SampleEntry {
    pub source_id: SourceId,
    pub file_name: String,
    pub path: String,
    /// Your hand decision in this project: `Some(true)` for Keep, `Some(false)` for Set aside,
    /// `None` if not yet decided by hand.
    pub by_hand: Option<bool>,
}

/// A file in the calibration sample where two people disagreed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SampleDisagreement {
    pub source_id: SourceId,
    pub file_name: String,
    /// Your decision (`true` = Keep, `false` = Set aside).
    pub first_keep: bool,
    /// The colleague's decision (`true` = Keep, `false` = Set aside).
    pub second_keep: bool,
}

/// How far two people agreed when deciding the same calibration sample blindly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SampleAgreement {
    /// Files in the calibration sample.
    pub sampled: u32,
    /// Sample files decided by both people.
    pub both: u32,
    /// Sample files decided only by you.
    pub only_first: u32,
    /// Sample files decided only by the colleague.
    pub only_second: u32,
    /// Rows in the colleague's file that matched no file in this sample.
    pub unmatched: u32,
    /// Both kept.
    pub both_kept: u32,
    /// Both set aside.
    pub both_set_aside: u32,
    /// You kept, colleague set aside.
    pub first_kept_only: u32,
    /// You set aside, colleague kept.
    pub second_kept_only: u32,
    /// Share of `both` files given the same decision; `None` when `both == 0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub agreement: Option<f64>,
    /// Cohen's kappa over `both` files; `None` when `both == 0` or chance agreement is 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kappa: Option<f64>,
    /// Sample files where the two people disagreed, in the sample's order.
    pub disagreements: Vec<SampleDisagreement>,
}

/// Why a colleague's sample decisions sheet could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SampleSheetError {
    #[error("The file is empty: expected a header row with file and decision columns")]
    Empty,
    #[error(
        "The file needs a file column (file, path or source_id) and a decision column \
         (decision)"
    )]
    MissingColumns,
    #[error(
        "Row {row} has an unrecognised decision {value:?}: use keep/set_aside (or yes/no, \
         Gardé/Écarté, Behalten/Zurückgestellt) or leave it blank"
    )]
    UnknownDecision { row: usize, value: String },
    #[error(
        "Row {row} names {file:?}, which matches more than one file in the sample: include \
         source_id or path to tell them apart"
    )]
    AmbiguousFile { row: usize, file: String },
    #[error("Row {row} gives a conflicting second decision for {file:?}")]
    DuplicateFile { row: usize, file: String },
}

/// Formats `entries` as a UTF-8 CSV (with BOM so Excel opens accented names cleanly) with
/// columns `file,decision,source_id`. Never includes model probabilities. When
/// `include_decisions` is false, every `decision` cell is left blank so a colleague decides
/// blindly; when true, hand decisions are written as `keep` or `set_aside`.
pub fn format_sample_sheet(entries: &[SampleEntry], include_decisions: bool) -> String {
    let mut out = String::from("\u{feff}file,decision,source_id\r\n");
    for entry in entries {
        let decision = if include_decisions {
            match entry.by_hand {
                Some(true) => "keep",
                Some(false) => "set_aside",
                None => "",
            }
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "{},{decision},{}\r",
            csv_cell(&entry.file_name),
            entry.source_id
        );
    }
    out
}

/// Escapes a CSV cell per RFC 4180, keeping file names exact for round-trip matching and quoting
/// whenever a value contains a comma, quote or line break.
fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// Compares your hand decisions in `sample` against a colleague's CSV or TSV `text`.
pub fn compare_sample_sheet(
    sample: &[SampleEntry],
    text: &str,
) -> Result<SampleAgreement, SampleSheetError> {
    let rows = parse_delimited(text);
    let Some(header) = rows.first() else {
        return Err(SampleSheetError::Empty);
    };
    let cols = locate_columns(header)?;

    let by_source: HashMap<SourceId, usize> = sample
        .iter()
        .enumerate()
        .map(|(i, e)| (e.source_id, i))
        .collect();
    let by_path: HashMap<&str, usize> = sample
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.path.is_empty())
        .map(|(i, e)| (e.path.as_str(), i))
        .collect();
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut by_name_lower: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, e) in sample.iter().enumerate() {
        by_name.entry(e.file_name.as_str()).or_default().push(i);
        by_name_lower
            .entry(e.file_name.to_lowercase())
            .or_default()
            .push(i);
    }

    let mut second: Vec<Option<bool>> = vec![None; sample.len()];
    let mut seen: Vec<bool> = vec![false; sample.len()];
    let mut unmatched: u32 = 0;

    for (offset, row) in rows.iter().enumerate().skip(1) {
        let row_num = offset + 1;
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let cell =
            |idx: Option<usize>| idx.and_then(|i| row.get(i)).map(|s| s.trim()).unwrap_or("");
        let raw_decision = cell(Some(cols.decision));
        let parsed =
            parse_decision(raw_decision).map_err(|()| SampleSheetError::UnknownDecision {
                row: row_num,
                value: raw_decision.to_string(),
            })?;
        let raw_id = cell(cols.source_id);
        let raw_path = cell(cols.path);
        let raw_file = cell(cols.file);

        let matched = if !raw_id.is_empty() {
            raw_id
                .parse::<SourceId>()
                .ok()
                .and_then(|id| by_source.get(&id).copied())
        } else {
            None
        }
        .or_else(|| {
            (!raw_path.is_empty())
                .then(|| by_path.get(raw_path).copied())
                .flatten()
        });

        let index = match matched {
            Some(idx) => Some(idx),
            None if !raw_file.is_empty() => match by_name.get(raw_file).map(Vec::as_slice) {
                Some([one]) => Some(*one),
                Some(many) if many.len() > 1 => {
                    return Err(SampleSheetError::AmbiguousFile {
                        row: row_num,
                        file: raw_file.to_string(),
                    });
                }
                _ => match by_name_lower
                    .get(&raw_file.to_lowercase())
                    .map(Vec::as_slice)
                {
                    Some([one]) => Some(*one),
                    Some(many) if many.len() > 1 => {
                        return Err(SampleSheetError::AmbiguousFile {
                            row: row_num,
                            file: raw_file.to_string(),
                        });
                    }
                    _ => None,
                },
            },
            None => None,
        };

        let Some(idx) = index else {
            unmatched += 1;
            continue;
        };
        if seen[idx] && second[idx] != parsed {
            return Err(SampleSheetError::DuplicateFile {
                row: row_num,
                file: sample[idx].file_name.clone(),
            });
        }
        seen[idx] = true;
        second[idx] = parsed;
    }

    let mut both = 0u32;
    let mut only_first = 0u32;
    let mut only_second = 0u32;
    let mut both_kept = 0u32;
    let mut both_set_aside = 0u32;
    let mut first_kept_only = 0u32;
    let mut second_kept_only = 0u32;
    let mut disagreements = Vec::new();

    for (entry, other) in sample.iter().zip(second) {
        match (entry.by_hand, other) {
            (Some(true), Some(true)) => {
                both += 1;
                both_kept += 1;
            }
            (Some(false), Some(false)) => {
                both += 1;
                both_set_aside += 1;
            }
            (Some(true), Some(false)) => {
                both += 1;
                first_kept_only += 1;
                disagreements.push(SampleDisagreement {
                    source_id: entry.source_id,
                    file_name: entry.file_name.clone(),
                    first_keep: true,
                    second_keep: false,
                });
            }
            (Some(false), Some(true)) => {
                both += 1;
                second_kept_only += 1;
                disagreements.push(SampleDisagreement {
                    source_id: entry.source_id,
                    file_name: entry.file_name.clone(),
                    first_keep: false,
                    second_keep: true,
                });
            }
            (Some(_), None) => only_first += 1,
            (None, Some(_)) => only_second += 1,
            (None, None) => {}
        }
    }

    let (agreement, kappa) =
        binary_agreement(both_kept, both_set_aside, first_kept_only, second_kept_only);

    Ok(SampleAgreement {
        sampled: sample.len() as u32,
        both,
        only_first,
        only_second,
        unmatched,
        both_kept,
        both_set_aside,
        first_kept_only,
        second_kept_only,
        agreement,
        kappa,
        disagreements,
    })
}

struct Columns {
    file: Option<usize>,
    path: Option<usize>,
    source_id: Option<usize>,
    decision: usize,
}

fn locate_columns(header: &[String]) -> Result<Columns, SampleSheetError> {
    let mut file = None;
    let mut path = None;
    let mut source_id = None;
    let mut decision = None;
    for (i, raw) in header.iter().enumerate() {
        let name = normalise_token(raw);
        match name.as_str() {
            "file" | "file_name" | "filename" | "fichier" | "datei" | "document" | "name"
            | "nom" => {
                file.get_or_insert(i);
            }
            "path" | "chemin" | "pfad" => {
                path.get_or_insert(i);
            }
            "source_id" | "sourceid" | "source" | "id" => {
                source_id.get_or_insert(i);
            }
            "decision" | "entscheidung" | "label" | "verdict" | "keep" => {
                decision.get_or_insert(i);
            }
            _ => {}
        }
    }
    let Some(decision) = decision else {
        return Err(SampleSheetError::MissingColumns);
    };
    if file.is_none() && path.is_none() && source_id.is_none() {
        return Err(SampleSheetError::MissingColumns);
    }
    Ok(Columns {
        file,
        path,
        source_id,
        decision,
    })
}

/// Parses a single decision cell in English, French, German or boolean/numeric form.
fn parse_decision(raw: &str) -> Result<Option<bool>, ()> {
    let token = normalise_token(raw);
    match token.as_str() {
        "" | "check" | "to_check" | "a_verifier" | "zu_prufen" | "uncertain" | "?" => Ok(None),
        "keep" | "kept" | "yes" | "y" | "1" | "true" | "garde" | "garder" | "oui" | "o"
        | "behalten" | "ja" | "j" => Ok(Some(true)),
        "set_aside" | "aside" | "no" | "n" | "0" | "false" | "ecarte" | "ecarter" | "non"
        | "zuruckgestellt" | "zuruckstellen" | "nein" => Ok(Some(false)),
        _ => Err(()),
    }
}

/// Lowercases, strips common accents (French/German), and folds whitespace/hyphens into `_`.
fn normalise_token(raw: &str) -> String {
    let mut out = String::new();
    let mut sep = false;
    for ch in raw.trim().chars() {
        if ch.is_whitespace() || ch == '-' || ch == '_' {
            if !out.is_empty() {
                sep = true;
            }
            continue;
        }
        if sep {
            out.push('_');
            sep = false;
        }
        for lower in ch.to_lowercase() {
            match lower {
                'é' | 'è' | 'ê' | 'ë' => out.push('e'),
                'à' | 'â' | 'ä' => out.push('a'),
                'î' | 'ï' => out.push('i'),
                'ô' | 'ö' => out.push('o'),
                'ù' | 'û' | 'ü' => out.push('u'),
                'ç' => out.push('c'),
                'ß' => out.push_str("ss"),
                other => out.push(other),
            }
        }
    }
    out
}

/// Parses RFC-4180 CSV / semicolon-CSV / TSV, auto-detecting delimiter from the first non-empty
/// line and stripping a leading UTF-8 BOM.
fn parse_delimited(text: &str) -> Vec<Vec<String>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let first_line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    let delimiter = if first_line.contains('\t') {
        '\t'
    } else if first_line.contains(';') && !first_line.contains(',') {
        ';'
    } else {
        ','
    };

    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cell.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cell.push(ch);
            }
        } else if ch == '"' && cell.trim().is_empty() {
            cell.clear();
            in_quotes = true;
        } else if ch == delimiter {
            row.push(std::mem::take(&mut cell));
        } else if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut cell));
            if !row.iter().all(|c| c.trim().is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else if ch == '\n' {
            row.push(std::mem::take(&mut cell));
            if !row.iter().all(|c| c.trim().is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            cell.push(ch);
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        if !row.iter().all(|c| c.trim().is_empty()) {
            rows.push(row);
        }
    }
    rows
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn sample_entries(given: &[(&str, Option<bool>)]) -> Vec<SampleEntry> {
        given
            .iter()
            .map(|(name, by_hand)| SampleEntry {
                source_id: SourceId::new(),
                file_name: (*name).to_string(),
                path: format!("/archive/{name}"),
                by_hand: *by_hand,
            })
            .collect()
    }

    #[test]
    fn blank_and_decided_sheets_round_trip_without_probabilities() {
        let entries = sample_entries(&[
            ("a, comma.jpg", Some(true)),
            ("b.jpg", Some(false)),
            ("c.jpg", None),
        ]);
        let blank = format_sample_sheet(&entries, false);
        assert!(blank.starts_with("\u{feff}file,decision,source_id\r\n"));
        assert!(!blank.contains("keep"));
        assert!(!blank.contains("set_aside"));
        assert!(blank.contains("\"a, comma.jpg\",,"));

        let decided = format_sample_sheet(&entries, true);
        assert!(decided.contains("\"a, comma.jpg\",keep,"));
        assert!(decided.contains("b.jpg,set_aside,"));

        // Comparing your own exported decisions against yourself gives 100% agreement, kappa = 1.
        let same = compare_sample_sheet(&entries, &decided).unwrap();
        assert_eq!(same.sampled, 3);
        assert_eq!(same.both, 2);
        assert_eq!(same.both_kept, 1);
        assert_eq!(same.both_set_aside, 1);
        assert_eq!(same.agreement, Some(1.0));
        assert_eq!(same.kappa, Some(1.0));
        assert!(same.disagreements.is_empty());
    }

    #[test]
    fn french_semicolon_excel_sheet_computes_exact_agreement_and_kappa() {
        let entries = sample_entries(&[
            ("doc-1.jpg", Some(true)),
            ("doc-2.jpg", Some(true)),
            ("doc-3.jpg", Some(true)),
            ("doc-4.jpg", Some(false)),
            ("doc-5.jpg", Some(false)),
            ("doc-6.jpg", None),
        ]);
        // French Excel: `;` separator, accented headers and labels, 1 disagreement + 1 unmatched.
        let csv = "\u{feff}Fichier;Décision\r\n\
                   doc-1.jpg;Gardé\r\n\
                   doc-2.jpg;Gardé\r\n\
                   doc-3.jpg;Écarté\r\n\
                   doc-4.jpg;Écarté\r\n\
                   doc-5.jpg;\r\n\
                   doc-6.jpg;Oui\r\n\
                   extra.jpg;Gardé\r\n";
        let res = compare_sample_sheet(&entries, csv).unwrap();
        assert_eq!(res.sampled, 6);
        assert_eq!(res.both, 4);
        assert_eq!(res.only_first, 1);
        assert_eq!(res.only_second, 1);
        assert_eq!(res.unmatched, 1);
        assert_eq!(
            (
                res.both_kept,
                res.both_set_aside,
                res.first_kept_only,
                res.second_kept_only
            ),
            (2, 1, 1, 0)
        );
        // p_o = 3/4 = 0.75; margins: first (3, 1), second (2, 2); p_e = (6+2)/16 = 0.5; kappa = 0.5.
        assert_eq!(res.agreement, Some(0.75));
        assert_eq!(res.kappa, Some(0.5));
        assert_eq!(res.disagreements.len(), 1);
        assert_eq!(res.disagreements[0].file_name, "doc-3.jpg");
        assert!(res.disagreements[0].first_keep && !res.disagreements[0].second_keep);
    }

    #[test]
    fn german_tsv_and_undefined_kappa_when_both_always_keep() {
        let entries = sample_entries(&[("eins.pdf", Some(true)), ("zwei.pdf", Some(true))]);
        let tsv = "Datei\tEntscheidung\neins.pdf\tBehalten\nzwei.pdf\tJa\n";
        let res = compare_sample_sheet(&entries, tsv).unwrap();
        assert_eq!(res.agreement, Some(1.0));
        assert_eq!(res.kappa, None);
    }

    #[test]
    fn typos_missing_columns_and_ambiguous_names_are_refused() {
        let entries = sample_entries(&[("page.jpg", Some(true)), ("page.jpg", Some(false))]);
        assert_eq!(
            compare_sample_sheet(&entries, "").unwrap_err(),
            SampleSheetError::Empty
        );
        assert_eq!(
            compare_sample_sheet(&entries, "foo,bar\na,b\n").unwrap_err(),
            SampleSheetError::MissingColumns
        );
        assert!(matches!(
            compare_sample_sheet(&entries, "file,decision\npage.jpg,kepe\n").unwrap_err(),
            SampleSheetError::UnknownDecision { row: 2, .. }
        ));
        assert!(matches!(
            compare_sample_sheet(&entries, "file,decision\npage.jpg,keep\n").unwrap_err(),
            SampleSheetError::AmbiguousFile { row: 2, .. }
        ));
        // Duplicate filename disambiguated by source_id succeeds.
        let csv = format!(
            "file,decision,source_id\npage.jpg,keep,{}\npage.jpg,set_aside,{}\n",
            entries[0].source_id, entries[1].source_id
        );
        let ok = compare_sample_sheet(&entries, &csv).unwrap();
        assert_eq!(ok.both, 2);
        assert_eq!(ok.agreement, Some(1.0));
        assert_eq!(ok.kappa, Some(1.0));
    }
}
