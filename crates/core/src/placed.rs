//! A placed OCR extraction corrected page by page so ALTO, PAGE XML and a searchable PDF keep
//! their text positions (#262).
//!
//! When the researcher chooses the *OCR correction keeping the layout* preset
//! (`text_correction.keep_layout`), each page's frozen lines (or blocks for a block-placed
//! extraction) are sent as numbered units, `[1] ...`, `[2] ...`, one per line, and the model
//! answers with the same numbers in one structured field ([`schema`]). The answer is accepted
//! only when it returns every number sent, once, and no other ([`read`]); otherwise the engine
//! retries as for any broken answer, mirroring timed-transcript translation ([`crate::aligned`]).

use crate::snapshot::SnapshotPageRegions;
use crate::{AnalysisSchema, Field, FieldAnswer, FieldKind, TextRegion};

/// The default preset that keeps every line in its place for ALTO / PAGE XML / searchable PDF.
pub const KEEP_LAYOUT_PRESET: &str = "text_correction.keep_layout";

/// The field that holds the corrected lines.
pub const LINES: &str = "lines";
/// A line's number, as sent.
pub const ID: &str = "id";
/// A line's corrected text.
pub const TEXT: &str = "text";

/// Added to the request of a page corrected line by line, after the prompt's own.
pub const REQUEST: &str = "The text below is one page, one numbered line at a time: the line's \
number in brackets, such as [12], then the text read on that line. Give back every line, \
corrected, as one entry with its number exactly as given and its corrected text, in the same \
order. Never join, split, leave out or add a line, and never write the line number in the text. \
If a line holds only scanner noise, return an empty string for that line.";

/// Added to the request when the page's image is sent alongside the text (*with the page*).
pub const WITH_PAGE_INTRO: &str = "The attached image is the original page; compare the OCR text \
below against the image and correct misread characters and words while keeping the original \
spelling, wording and layout.";

/// A line-by-line correction's answer: each line's number and its corrected text.
pub fn schema() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![Field {
            key: LINES.to_string(),
            label: "Corrected lines".to_string(),
            instructions: "Every numbered line of the page, corrected: one entry per line, in \
                           the same order."
                .to_string(),
            kind: FieldKind::Entries {
                fields: vec![
                    Field {
                        key: ID.to_string(),
                        label: "Number".to_string(),
                        instructions: "The line's number, exactly as given, without brackets."
                            .to_string(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                    },
                    Field {
                        key: TEXT.to_string(),
                        label: "Corrected line".to_string(),
                        instructions: "The corrected text of this line, and nothing else."
                            .to_string(),
                        kind: FieldKind::Text,
                        reason: false,
                        no_dictionary: false,
                    },
                ],
            },
            reason: false,
            no_dictionary: false,
        }],
    }
}

/// A line's words on one line, its spaces evened out.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The lines (or blocks) to send numbered for one page, and how many lines belong to each block
/// so paragraph breaks between blocks are preserved when the corrected lines are reassembled.
///
/// - For a word/line-placed page (Tesseract): one unit per `TextLine` in reading order.
/// - For a block-placed page (Mistral OCR, LightOnOCR-3): one unit per `TextRegion` block.
/// - Otherwise (unplaced text): every non-empty line of `fallback_text`.
pub fn page_lines(regions: &[TextRegion], fallback_text: &str) -> (Vec<String>, Vec<usize>) {
    if !regions.is_empty() && regions.iter().all(|r| !r.lines.is_empty()) {
        let mut lines = Vec::new();
        let mut blocks = Vec::new();
        for region in regions {
            let mut count = 0usize;
            for line in &region.lines {
                let text = one_line(&line.text());
                lines.push(text);
                count += 1;
            }
            if count > 0 {
                blocks.push(count);
            }
        }
        if !lines.is_empty() {
            return (lines, blocks);
        }
    } else if !regions.is_empty() {
        let lines: Vec<String> = regions
            .iter()
            .map(|r| one_line(&r.text))
            .filter(|t| !t.is_empty())
            .collect();
        if !lines.is_empty() {
            let blocks = vec![1; lines.len()];
            return (lines, blocks);
        }
    }
    let lines: Vec<String> = fallback_text
        .replace("\r\n", "\n")
        .lines()
        .map(one_line)
        .filter(|l| !l.is_empty())
        .collect();
    let count = lines.len();
    let blocks = if count > 0 { vec![count] } else { Vec::new() };
    (lines, blocks)
}

/// A page's lines numbered from 1 for the model: `[1] ...`, one per line.
pub fn units(lines: &[String]) -> String {
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| format!("[{}] {}", i + 1, line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Wraps OCR text in `<document>` tags so a vision request that carries the page image as
/// `input` can pass the OCR text cleanly in `user_prompt`.
pub fn tagged_ocr_text(text: &str) -> String {
    format!(
        "{WITH_PAGE_INTRO}\n\n<document>\n{}\n</document>",
        text.trim()
    )
}

/// A line's number as the model gave it, brackets and spaces allowed.
fn number(raw: &str) -> Option<usize> {
    raw.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim()
        .parse()
        .ok()
}

/// Reads the model's numbered lines back: refused unless every line `1..=count` came back once
/// and no other number appeared. An empty string is allowed for a line that held only scanner
/// noise.
pub fn read(answers: &[FieldAnswer], count: usize) -> Result<Vec<String>, String> {
    let entries = answers
        .iter()
        .find(|a| a.key == LINES)
        .map(|a| a.value.entries())
        .ok_or_else(|| "the answer has no corrected lines".to_string())?;
    let mut corrected: Vec<Option<String>> = vec![None; count];
    for entry in entries {
        let field = |key: &str| {
            entry
                .iter()
                .find(|a| a.key == key)
                .map(|a| a.value.joined())
                .unwrap_or_default()
        };
        let raw = field(ID);
        let at = number(&raw)
            .filter(|&n| n >= 1 && n <= count)
            .map(|n| n - 1)
            .ok_or_else(|| {
                format!(
                    "the answer gives a line \"{}\" that was not sent",
                    raw.trim()
                )
            })?;
        let text = one_line(&field(TEXT));
        if corrected[at].replace(text).is_some() {
            return Err(format!("line {} came back twice", at + 1));
        }
    }
    let missing: Vec<String> = corrected
        .iter()
        .enumerate()
        .filter(|(_, t)| t.is_none())
        .map(|(i, _)| (i + 1).to_string())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{} of {} lines did not come back corrected: {}",
            missing.len(),
            count,
            missing.join(", ")
        ));
    }
    Ok(corrected.into_iter().flatten().collect())
}

/// Reassembles corrected lines into page text, keeping `\n\n` between blocks and `\n` within a
/// block; empty lines (scanner noise removed) are dropped when joining.
pub fn join_lines(lines: &[String], block_counts: &[usize]) -> String {
    let mut blocks = Vec::new();
    let mut at = 0usize;
    for &count in block_counts {
        let end = (at + count).min(lines.len());
        let block_lines: Vec<&str> = lines[at..end]
            .iter()
            .map(String::as_str)
            .filter(|l| !l.is_empty())
            .collect();
        if !block_lines.is_empty() {
            blocks.push(block_lines.join("\n"));
        }
        at = end;
    }
    if at < lines.len() {
        let rest: Vec<&str> = lines[at..]
            .iter()
            .map(String::as_str)
            .filter(|l| !l.is_empty())
            .collect();
        if !rest.is_empty() {
            blocks.push(rest.join("\n"));
        }
    }
    blocks.join("\n\n")
}

/// Fingerprint of frozen page regions, carried by cache keys so answers read from another
/// extraction never collide.
pub fn fingerprint(pages: &[SnapshotPageRegions]) -> String {
    let material = serde_json::to_string(pages).unwrap_or_default();
    crate::fingerprint::sha256_hex(material.as_bytes())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{FieldValue, TextLine, TextWord};

    fn entry(id: &str, text: &str) -> Vec<FieldAnswer> {
        vec![
            FieldAnswer {
                key: ID.into(),
                value: FieldValue::Text(id.into()),
                reason: None,
                inferred: None,
                context: None,
            },
            FieldAnswer {
                key: TEXT.into(),
                value: FieldValue::Text(text.into()),
                reason: None,
                inferred: None,
                context: None,
            },
        ]
    }

    fn answer(entries: Vec<Vec<FieldAnswer>>) -> Vec<FieldAnswer> {
        vec![FieldAnswer {
            key: LINES.into(),
            value: FieldValue::Entries(entries),
            reason: None,
            inferred: None,
            context: None,
        }]
    }

    #[test]
    fn reads_every_line_and_refuses_missing_or_extra() {
        let ok = read(
            &answer(vec![entry("[1]", "Dakar, le 3 mai"), entry("2", "")]),
            2,
        )
        .unwrap();
        assert_eq!(ok, vec!["Dakar, le 3 mai", ""]);

        assert!(read(&answer(vec![entry("1", "Only one")]), 2).is_err());
        assert!(read(&answer(vec![entry("1", "a"), entry("1", "b")]), 2).is_err());
        assert!(read(&answer(vec![entry("1", "a"), entry("3", "b")]), 2).is_err());
    }

    #[test]
    fn extracts_lines_from_word_placed_and_block_placed_regions() {
        let word_region = TextRegion {
            x: 0.1,
            y: 0.1,
            width: 0.8,
            height: 0.2,
            text: "Ligne un\nLigne deux".into(),
            lines: vec![
                TextLine {
                    x: 0.1,
                    y: 0.1,
                    width: 0.4,
                    height: 0.05,
                    words: vec![
                        TextWord {
                            x: 0.1,
                            y: 0.1,
                            width: 0.2,
                            height: 0.05,
                            text: "Ligne".into(),
                            confidence: None,
                        },
                        TextWord {
                            x: 0.32,
                            y: 0.1,
                            width: 0.1,
                            height: 0.05,
                            text: "un".into(),
                            confidence: None,
                        },
                    ],
                },
                TextLine {
                    x: 0.1,
                    y: 0.18,
                    width: 0.4,
                    height: 0.05,
                    words: vec![TextWord {
                        x: 0.1,
                        y: 0.18,
                        width: 0.2,
                        height: 0.05,
                        text: "Ligne".into(),
                        confidence: None,
                    }],
                },
            ],
        };
        let (lines, blocks) = page_lines(&[word_region], "fallback");
        assert_eq!(lines, vec!["Ligne un", "Ligne"]);
        assert_eq!(blocks, vec![2]);
        assert_eq!(join_lines(&lines, &blocks), "Ligne un\nLigne");

        let blocks_only = vec![
            TextRegion::block(0.1, 0.1, 0.8, 0.2, "Premier bloc"),
            TextRegion::block(0.1, 0.4, 0.8, 0.2, "Second bloc"),
        ];
        let (b_lines, b_counts) = page_lines(&blocks_only, "fallback");
        assert_eq!(b_lines, vec!["Premier bloc", "Second bloc"]);
        assert_eq!(b_counts, vec![1, 1]);
        assert_eq!(
            join_lines(&b_lines, &b_counts),
            "Premier bloc\n\nSecond bloc"
        );
    }
}
