//! The parts of the document exporters read, one per piece: its text as the researcher left
//! it, its lines' times, its regions; and the part that stands for a piece that failed.

use kalamu_core::captions::lines as cue_lines;
use kalamu_core::speakers::{rename_segments, text_as_left};
use kalamu_core::{ExportPart, PieceRef, PieceState, SourceFile, StoredResult, Task};

use super::timed::{absolute, overlaps_previous, trailing_text};
use super::{Read, Told};
use crate::Engine;
use crate::regions::export::ExportRegions;

impl Engine {
    /// The part that marks, in its place, a piece that failed after its retries.
    pub(super) fn failed_part(
        &self,
        source: &SourceFile,
        state: &PieceState,
        drawn: &mut ExportRegions,
    ) -> ExportPart {
        let (regions, researcher) = self.export_geometry(
            source,
            &state.piece,
            &[],
            None,
            None,
            &drawn.on(&state.piece),
        );
        ExportPart {
            decisions: Vec::new(),
            piece: state.piece.clone(),
            text: String::new(),
            segments: Vec::new(),
            corrected: false,
            reviewed: false,
            rows_corrected: Vec::new(),
            fields: Vec::new(),
            regions,
            failed: Some(state.error.clone().unwrap_or_default()),
            drawn_dpi: None,
            read_at: None,
            corrected_at: None,
            researcher,
        }
    }

    /// The part a finished piece gives: `result` as stored under `key`, with the researcher's
    /// correction, speaker names and regions applied, `previous` being the part before it. What
    /// it adds to the document's provenance goes into `told`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn read_part(
        &self,
        read: &Read<'_>,
        state: &PieceState,
        key: &str,
        result: &StoredResult,
        previous: Option<&ExportPart>,
        drawn: &mut ExportRegions,
        told: &mut Told,
    ) -> ExportPart {
        let Read {
            job,
            setup,
            source,
            rows,
            snapshot: source_snapshot,
            placed_correction,
            ..
        } = *read;
        let Told {
            detected,
            corrected,
            reviewed,
            listed_by_hand,
            cited,
            lines_changed,
            ..
        } = told;
        if let Some(lang) = &result.output.detected_language {
            detected.insert(lang.clone());
        }
        let correction = rows.corrections.of(state);
        let speaker_names = rows.names();
        // An analysis's corrected answers replace the model's, and its text is set out from
        // them again.
        let corrected_text = correction.and_then(|c| c.text_left(setup.prompt.schema.as_ref()));
        let corrected_fields = correction.and_then(|c| c.fields.clone());
        let is_corrected = correction.is_some_and(|c| c.changes());
        let fields = corrected_fields
            .clone()
            .unwrap_or_else(|| result.output.fields.clone());
        let is_reviewed = correction.is_some_and(|c| c.reviewed);
        // Records: which of the page's rows the researcher typed into or added.
        let rows_corrected = match (&corrected_fields, &setup.prompt.schema) {
            (Some(answers), Some(schema)) if kalamu_core::records::is_records(schema) => {
                kalamu_core::records::corrected_rows(schema, &result.output.fields, answers)
            }
            _ => Vec::new(),
        };
        let number = state.index + 1;
        if is_corrected {
            corrected.push(number);
        }
        if is_reviewed {
            reviewed.push(number);
        }
        // The items of the list answers the researcher wrote, not the model.
        if let Some(answers) = &corrected_fields {
            listed_by_hand.extend(
                kalamu_core::list_items::by_hand(&result.output.fields, answers)
                    .into_iter()
                    .map(|(field, items)| kalamu_core::provenance::ProvenanceListed {
                        part: number,
                        field,
                        items,
                    }),
            );
        }
        // The model's quotations, as they were checked against the text.
        if let Some(schema) = &setup.prompt.schema {
            cited.extend(
                kalamu_core::analysis::cited::counts(&schema.fields, &result.output.fields)
                    .into_iter()
                    .map(|(field, checked, left_out, dropped)| {
                        kalamu_core::provenance::ProvenanceCited {
                            part: number,
                            field,
                            checked,
                            left_out,
                            entries_left_out: dropped,
                        }
                    }),
            );
        }
        let mut text = text_as_left(
            corrected_text.as_deref(),
            &result.output.text,
            speaker_names,
        );
        // A correction replaces the text; the model's timings no longer match it. The lines of
        // a translated transcript, and an imported one's subtitles, keep theirs while the
        // correction keeps one paragraph per line; otherwise its times are lost, and said to be.
        let previous_audio = previous.and_then(|p: &ExportPart| match p.piece {
            PieceRef::Segment { end_ms, .. } => Some((end_ms, trailing_text(p))),
            PieceRef::Page { .. }
            | PieceRef::Whole
            | PieceRef::Passage { .. }
            | PieceRef::Turns { .. } => None,
        });
        let (previous_end, previous_text) = match &previous_audio {
            Some((end, text)) => (Some(*end), text.as_str()),
            None => (None, ""),
        };
        let lines = rename_segments(&result.output.segments, speaker_names);
        let segments = match &corrected_text {
            None => absolute(&state.piece, &lines, previous_end, previous_text),
            Some(corrected) => {
                let kept = if job.task == Task::Translation && !lines.is_empty() {
                    kalamu_core::aligned::as_corrected(&lines, corrected).ok()
                } else if cue_lines::are_cues(&lines) {
                    let left = cue_lines::as_corrected(&lines, &text).ok();
                    left.map(|lines| absolute(&state.piece, &lines, None, ""))
                } else {
                    Some(Vec::new())
                };
                kept.unwrap_or_else(|| {
                    lines_changed.push(number);
                    Vec::new()
                })
            }
        };
        if corrected_text.is_none()
            && overlaps_previous(&state.piece, previous_end)
            && !previous_text.is_empty()
        {
            let trimmed = kalamu_core::timed::trim_overlap(previous_text, text.trim(), true);
            text = trimmed.to_owned();
        }
        // A corrected page keeps its words' places where the engine placed each word;
        // otherwise its text stays searchable as one block over the page, also when the
        // engine read nothing there and the researcher typed the page. For a TextCorrection
        // derived from a placed extraction (#262), lay the final corrected text back onto
        // the frozen extraction's page regions.
        let (regions, researcher, drawn_dpi) = if placed_correction
            && let Some(frozen) = source_snapshot
                .as_ref()
                .and_then(|s| crate::placed::frozen_page_regions(&s.page_regions, &state.piece))
        {
            let (regions, researcher) = realign_frozen_page(frozen, &text);
            (regions, researcher, frozen.drawn_dpi)
        } else {
            // On a placed correction whose original extraction left this page empty (no frozen
            // regions), a vision model reading *with the page* may have recovered text for it:
            // pass that text so ALTO, PAGE XML and searchable PDF keep a whole-page block.
            let fallback_text = corrected_text.as_deref().or_else(|| {
                (placed_correction && !text.trim().is_empty()).then_some(text.as_str())
            });
            let (regions, researcher) = self.export_geometry(
                source,
                &state.piece,
                &result.output.regions,
                Some(key),
                fallback_text,
                &drawn.on(&state.piece),
            );
            (
                regions,
                researcher,
                kalamu_core::provenance::page_resolution(&result.request),
            )
        };
        ExportPart {
            // A quick decision's probabilities, as the model gave them: never corrected.
            decisions: result.output.decisions.clone(),
            piece: state.piece.clone(),
            text,
            segments,
            corrected: is_corrected,
            reviewed: is_reviewed,
            rows_corrected,
            fields,
            regions,
            failed: None,
            drawn_dpi,
            read_at: Some(result.created_at),
            corrected_at: correction.filter(|_| is_corrected).map(|c| c.updated_at),
            researcher,
        }
    }

    /// The parts of a long text that could not be read, named after the others.
    pub(super) fn unread_parts(
        &self,
        source: &SourceFile,
        unread: Vec<&PieceState>,
        parts: &mut Vec<ExportPart>,
    ) {
        let text = self.quotable_text(source).ok();
        for state in unread {
            let part = text
                .as_ref()
                .map_or_else(|| state.piece.label(), |t| t.part_name(&state.piece));
            let error = state.error.clone().unwrap_or_default();
            parts.push(ExportPart {
                decisions: Vec::new(),
                piece: state.piece.clone(),
                text: String::new(),
                segments: Vec::new(),
                corrected: false,
                reviewed: false,
                rows_corrected: Vec::new(),
                fields: Vec::new(),
                regions: Vec::new(),
                failed: Some(format!("{part}: {error}")),
                drawn_dpi: None,
                read_at: None,
                corrected_at: None,
                researcher: Default::default(),
            });
        }
    }
}

/// Lays a `TextCorrection` page's final text back onto the frozen regions of the extraction it
/// derived from (#262):
/// - Word-placed regions (Tesseract): aligned line by line when line counts match, else word by
///   word across the page; falls back to one whole-page estimated block if rewritten past
///   `MOST_PER_BOX`.
/// - Block-placed regions (Mistral OCR, LightOnOCR-3): block boxes kept when the paragraph count
///   matches; otherwise falls back to one whole-page estimated block.
fn realign_frozen_page(
    frozen: &kalamu_core::snapshot::SnapshotPageRegions,
    corrected_text: &str,
) -> (
    Vec<kalamu_core::TextRegion>,
    kalamu_core::export::ResearcherGeometry,
) {
    let whole_page = |text: &str| {
        if text.trim().is_empty() {
            Vec::new()
        } else {
            vec![kalamu_core::TextRegion::block(0.05, 0.05, 0.9, 0.9, text)]
        }
    };
    if frozen.regions.is_empty() {
        return (whole_page(corrected_text), frozen.researcher.clone());
    }
    // A block-placed page whose lines were estimated to host a researcher's line box is still
    // block-placed: never promote estimated lines to measured words.
    let word_placed = frozen.researcher.estimated.is_empty()
        && frozen.regions.iter().all(|r| !r.lines.is_empty());
    if word_placed {
        if let Some(mut realigned) =
            crate::realign::realign_lines_traced(&frozen.regions, corrected_text)
        {
            let mut researcher = kalamu_core::export::ResearcherGeometry {
                adjusted: Vec::new(),
                estimated: Vec::new(),
                drawn: frozen.researcher.drawn.clone(),
            };
            for adj in &frozen.researcher.adjusted {
                for place in realigned.places(adj.at) {
                    // Restore researcher-adjusted line boxes that realign's `fit_line` refitted
                    // to the words, and widen the parent block to contain the line.
                    if adj.kind == kalamu_core::export::BoxKind::Researcher
                        && let (Some(old_l), None, Some(new_l), None) =
                            (adj.at.line, adj.at.word, place.line, place.word)
                        && let Some(orig_line) = frozen
                            .regions
                            .get(adj.at.block)
                            .and_then(|r| r.lines.get(old_l))
                        && let Some(region) = realigned.regions.get_mut(place.block)
                        && let Some(line) = region.lines.get_mut(new_l)
                    {
                        (line.x, line.y, line.width, line.height) =
                            (orig_line.x, orig_line.y, orig_line.width, orig_line.height);
                        let x0 = region.x.min(line.x);
                        let y0 = region.y.min(line.y);
                        let x1 = (region.x + region.width).max(line.x + line.width);
                        let y1 = (region.y + region.height).max(line.y + line.height);
                        (region.x, region.y, region.width, region.height) =
                            (x0, y0, x1 - x0, y1 - y0);
                    }
                    researcher.adjusted.push(kalamu_core::export::AdjustedBox {
                        at: place,
                        id: adj.id.clone(),
                        kind: adj.kind,
                        updated_at: adj.updated_at,
                    });
                }
            }
            return (realigned.regions, researcher);
        }
    } else if let Some(matched) =
        crate::realign::realign_blocks_traced(&frozen.regions, corrected_text)
    {
        let mut researcher = kalamu_core::export::ResearcherGeometry {
            adjusted: Vec::new(),
            estimated: Vec::new(),
            drawn: frozen.researcher.drawn.clone(),
        };
        for adj in &frozen.researcher.adjusted {
            if adj.at.line.is_some() {
                continue;
            }
            if let Some(new_b) = matched.iter().position(|(old_b, _)| *old_b == adj.at.block) {
                researcher.adjusted.push(kalamu_core::export::AdjustedBox {
                    at: kalamu_core::export::RegionPath {
                        block: new_b,
                        line: None,
                        word: None,
                    },
                    id: adj.id.clone(),
                    kind: adj.kind,
                    updated_at: adj.updated_at,
                });
            }
        }
        let blocks = matched.into_iter().map(|(_, r)| r).collect();
        return (blocks, researcher);
    }
    let researcher = kalamu_core::export::ResearcherGeometry {
        adjusted: Vec::new(),
        estimated: Vec::new(),
        drawn: frozen.researcher.drawn.clone(),
    };
    (whole_page(corrected_text), researcher)
}
