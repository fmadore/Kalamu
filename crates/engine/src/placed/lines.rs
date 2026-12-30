//! A placed OCR extraction corrected page by page so ALTO, PAGE XML and a searchable PDF keep
//! their text positions (#262).
//!
//! When the researcher chooses the *OCR correction keeping the layout* preset
//! (`text_correction.keep_layout`), each page's frozen lines (or blocks for a block-placed
//! extraction) are sent as numbered units, `[1] ...`, `[2] ...`, one per line, and the model
//! answers with the same numbers in one structured field ([`schema`]), taken only when it gives
//! every number back, once, and no other ([`kalamu_core::numbered`]), as a transcript translated
//! line by line is.

use kalamu_core::snapshot::SnapshotPageRegions;
use kalamu_core::{AnalysisSchema, FieldAnswer, TextRegion, numbered, one_line};

/// Added to the request of a page corrected line by line, after the prompt's own.
pub(crate) const REQUEST: &str = "The text below is one page, one numbered line at a time: the line's \
number in brackets, such as [12], then the text read on that line. Give back every line, \
corrected, as one entry with its number exactly as given and its corrected text, in the same \
order. Never join, split, leave out or add a line, and never write the line number in the text. \
If a line holds only scanner noise, return an empty string for that line.";

/// Added to the request when the page's image is sent alongside the text (*with the page*).
pub(crate) const WITH_PAGE_INTRO: &str = "The attached image is the original page; compare the OCR text \
below against the image and correct misread characters and words while keeping the original \
spelling, wording and layout.";

/// A line-by-line correction's answer: each line's number and its corrected text.
pub(crate) fn schema() -> AnalysisSchema {
    numbered::schema(
        (
            "Corrected lines",
            "Every numbered line of the page, corrected: one entry per line, in the same order.",
        ),
        (
            "Corrected line",
            "The corrected text of this line, and nothing else.",
        ),
    )
}

/// The lines (or blocks) to send numbered for one page, and how many lines belong to each block
/// so paragraph breaks between blocks are preserved when the corrected lines are reassembled.
///
/// - For a word/line-placed page (Tesseract): one unit per `TextLine` in reading order.
/// - For a block-placed page (Mistral OCR, LightOnOCR-3): one unit per `TextRegion` block.
/// - Otherwise (unplaced text): every non-empty line of `fallback_text`.
pub(crate) fn page_lines(regions: &[TextRegion], fallback_text: &str) -> (Vec<String>, Vec<usize>) {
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
        let lines: Vec<String> = regions.iter().map(|r| one_line(&r.text)).collect();
        if lines.iter().any(|t| !t.is_empty()) {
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
pub(crate) fn units(lines: &[String]) -> String {
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| numbered::unit(i + 1, line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Wraps OCR text in `<document>` tags so a vision request that carries the page image as
/// `input` can pass the OCR text cleanly in `user_prompt`.
pub(crate) fn tagged_ocr_text(text: &str) -> String {
    format!(
        "{WITH_PAGE_INTRO}\n\n<document>\n{}\n</document>",
        text.trim()
    )
}

/// The page's `count` lines as corrected ([`numbered::read`]). An empty one is allowed: a line
/// that held only scanner noise.
pub(crate) fn read(answers: &[FieldAnswer], count: usize) -> Result<Vec<String>, String> {
    numbered::read(answers, 1..count + 1, "corrected", false)
}

/// Reassembles corrected lines into page text, keeping `\n\n` between blocks and `\n` within a
/// block; empty lines (scanner noise removed) are dropped when joining.
pub(crate) fn join_lines(lines: &[String], block_counts: &[usize]) -> String {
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
pub(crate) fn fingerprint(pages: &[SnapshotPageRegions]) -> String {
    let material = serde_json::to_string(pages).unwrap_or_default();
    kalamu_core::fingerprint::sha256_hex(material.as_bytes())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use kalamu_core::numbered::{ID, LINES, TEXT};
    use kalamu_core::{FieldValue, TextLine, TextWord};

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
