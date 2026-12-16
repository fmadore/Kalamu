//! The document exporters read: a source's stored results under one set-up, in reading order,
//! with the researcher's corrections and speaker names applied, and its `provenance.json`.

use std::collections::BTreeSet;

use kalamu_core::provenance::{
    GeneratorInfo, ProvenanceDerived, ProvenanceDocument, ProvenanceMerge, ProvenancePage,
    ProvenancePrompt, ProvenanceRefused, ProvenanceSource,
};
use kalamu_core::speakers::{rename_segments, renamed_labels, text_as_left};
use kalamu_core::{
    CacheKey, CutReason, ExportDocument, ExportPart, InputKind, Job, PieceRef, PieceState,
    PieceStatus, Provenance, Reach, RequestSetting, Segment, ServerRecord, SetupId, SourceFile,
    SourceId, Task, Timestamp, Usage,
};

use crate::output::preprocessing;
use crate::{Engine, EngineError};

impl Engine {
    /// The document exporters read: stored results in reading order, corrections applied.
    pub fn export_document(
        &self,
        job: &Job,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<ExportDocument, EngineError> {
        let setup = job
            .setups
            .iter()
            .find(|s| s.id == setup_id)
            .cloned()
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        let source = job
            .sources
            .iter()
            .find(|s| s.id == source_id)
            .cloned()
            .ok_or(EngineError::Store(kalamu_core::StoreError::NotFound))?;
        // Only this source's rows are read: a job of thousands of sources writes each one's
        // files without reading the others'.
        let corrections = self.store.source_corrections(job.id, setup_id, source_id)?;
        // The researcher's names for this recording's speakers, applied to every part.
        let speakers = kalamu_core::SpeakerIndex::new(
            self.store
                .source_speaker_names(job.id, setup_id, source_id)?,
        );
        let speaker_names = speakers.of(setup_id, source_id);
        let states = self.store.source_pieces(job.id, setup_id, source_id)?;
        // The researcher's regions this set-up's files carry, handed to each page's part.
        let mut drawn = self.export_regions(job, source_id, &states)?;
        // A snapshot from an earlier placed extraction carries frozen page regions and its
        // original scan/PDF so a correction can still write ALTO, PAGE XML and searchable PDF (#262).
        let source_snapshot = self.snapshot_of(&source);
        let placed_correction = job.task == Task::TextCorrection
            && source_snapshot
                .as_ref()
                .is_some_and(|s| !s.page_regions.is_empty());
        // Keep the original scan/PDF across chained TextCorrection steps even when the initial
        // extraction was unplaced (e.g. Gemini OCR), so a downstream `with_page` step still has
        // page images to read.
        let layout_source = (job.task == Task::TextCorrection)
            .then(|| {
                source_snapshot
                    .as_ref()
                    .and_then(|s| s.original_source.clone())
            })
            .flatten();

        let mut parts = Vec::new();
        let mut usage = Usage::default();
        let mut cost: Option<f64> = None;
        // A table of contents' second step, as a share of both.
        let mut merge_usage = Usage::default();
        let mut merge_cost: Option<f64> = None;
        let mut versions = BTreeSet::new();
        let mut merge_versions = BTreeSet::new();
        // Where each piece was read, as kept with its result (#372).
        let (mut read_on, mut merge_read_on) = (Vec::new(), None);
        // Where each page's time went, as its answer said (#375).
        let mut timings = Vec::new();
        let (mut request, mut merge_request) = (Vec::new(), Vec::new());
        let mut detected = BTreeSet::new();
        let mut first_read: Option<Timestamp> = None;
        let (mut corrected, mut reviewed, mut truncated) = (Vec::new(), Vec::new(), Vec::new());
        let (mut failed, mut cut_by_filter) = (Vec::new(), Vec::new());
        let mut lines_changed = Vec::new();
        let mut listed_by_hand = Vec::new();
        let mut cited = Vec::new();
        // A long text read in parts writes what brought them together, and names the parts
        // that could not be read after it.
        let windowed = states.iter().any(|s| s.piece.is_window());
        let mut unread = Vec::new();
        for state in &states {
            if state.piece.is_window() && state.status == PieceStatus::Failed {
                failed.push(state.index + 1);
                unread.push(state);
                continue;
            }
            // A piece that failed after its retries is marked in its place, so the rest of the
            // document still reaches the researcher (a table of contents has only its entries).
            if state.status == PieceStatus::Failed && job.task != Task::Contents {
                failed.push(state.index + 1);
                let (regions, researcher) = self.export_geometry(
                    &source,
                    &state.piece,
                    &[],
                    None,
                    None,
                    &drawn.on(&state.piece),
                );
                parts.push(ExportPart {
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
                });
                continue;
            }
            let Some(key) = &state.cache_key else {
                continue;
            };
            if !state.status.is_finished() {
                continue;
            }
            let Some(result) = self.store.cached_result(&CacheKey(key.clone()))? else {
                continue;
            };
            // A table of contents exports its combined entries; its pages count in the usage,
            // the cost and the model versions, as the reading they are.
            let stepped = job.task == Task::Contents || windowed;
            let combined = stepped && state.piece == PieceRef::Whole;
            usage.add(&result.output.usage);
            add_cost(&mut cost, result.cost_usd);
            if combined {
                merge_usage.add(&result.output.usage);
                add_cost(&mut merge_cost, result.cost_usd);
            }
            first_read = Some(first_read.map_or(result.created_at, |t| t.min(result.created_at)));
            if result.output.truncated {
                truncated.push(state.index + 1);
                if result.output.cut_reason == CutReason::Filter {
                    cut_by_filter.push(state.index + 1);
                }
            }
            gather(
                if combined {
                    &mut merge_request
                } else {
                    &mut request
                },
                &result.request,
            );
            if let Some(v) = &result.output.model_version {
                if combined {
                    if setup.merge.as_ref().is_none_or(|m| &m.model != v) {
                        merge_versions.insert(v.clone());
                    }
                } else if v != &setup.model {
                    versions.insert(v.clone());
                }
            }
            if combined {
                merge_read_on = result.read_on.clone();
            } else {
                read_on.push((state.index + 1, result.read_on.clone()));
                timings.extend(result.output.timing);
            }
            if stepped && !combined {
                continue;
            }
            if let Some(lang) = &result.output.detected_language {
                detected.insert(lang.clone());
            }
            let correction = kalamu_core::Correction::of(&corrections, state);
            // An analysis's corrected answers replace the model's, and its text is set out from
            // them again.
            let corrected_text = correction.and_then(|c| c.text_left(setup.prompt.schema.as_ref()));
            let corrected_fields = correction.and_then(|c| c.fields.clone());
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
            if corrected_text.is_some() {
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
            // A correction replaces the text; the model's timings no longer match it. A
            // translated transcript's lines keep theirs while the correction keeps one
            // paragraph per line; otherwise its times are lost, and said to be.
            let previous_audio = parts.last().and_then(|p: &ExportPart| match p.piece {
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
            let segments = if let Some(text) = &corrected_text {
                if job.task == Task::Translation && !result.output.segments.is_empty() {
                    let lines = rename_segments(&result.output.segments, speaker_names);
                    kalamu_core::aligned::as_corrected(&lines, text).unwrap_or_else(|_| {
                        lines_changed.push(number);
                        Vec::new()
                    })
                } else {
                    Vec::new()
                }
            } else {
                let renamed = rename_segments(&result.output.segments, speaker_names);
                absolute(&state.piece, &renamed, previous_end, previous_text)
            };
            let mut text = text_as_left(
                corrected_text.as_deref(),
                &result.output.text,
                speaker_names,
            );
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
                    &source,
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
            parts.push(ExportPart {
                // A quick decision's probabilities, as the model gave them: never corrected.
                decisions: result.output.decisions.clone(),
                piece: state.piece.clone(),
                text,
                segments,
                corrected: corrected_text.is_some(),
                reviewed: is_reviewed,
                rows_corrected,
                fields,
                regions,
                failed: None,
                drawn_dpi,
                read_at: Some(result.created_at),
                corrected_at: correction
                    .filter(|_| corrected_text.is_some())
                    .map(|c| c.updated_at),
                researcher,
            });
        }

        if !unread.is_empty() {
            let text = self.quotable_text(&source).ok();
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

        let (engine, server) = self.where_read(&setup.provider);
        let online = source.kind == InputKind::YouTube;
        let preprocessing = done_to(job, &source, &states);
        let provenance = Provenance {
            schema_version: 1,
            generator: GeneratorInfo {
                name: "Kalamu".into(),
                version: self.config.app_version.clone(),
                interface: self.config.interface.clone(),
            },
            created_at: Timestamp::now(),
            task: job.task,
            source: ProvenanceSource {
                file_name: source.file_name.clone(),
                sha256: source.sha256.clone(),
                size_bytes: source.size_bytes,
                url: online
                    .then(|| source.path.clone())
                    .or_else(|| source.library_manifest().map(str::to_string)),
                title: source.title.clone(),
                read_at: first_read.filter(|_| online),
                derived_from: source_snapshot.map(|s| ProvenanceDerived {
                    pieces: s.parts.len() as u32,
                    reviewed: s.parts.iter().filter(|p| p.reviewed).count() as u32,
                    corrected: s.parts.iter().filter(|p| p.corrected).count() as u32,
                    snapshot_id: s.id,
                    job_id: s.job_id,
                    setup_id: s.setup_id,
                    source_id: s.source_id,
                    task: s.task,
                    original_path: s.original_path,
                    frozen_at: s.created_at,
                    missing: s.missing,
                    unit: source.derived_from.as_ref().and_then(|d| d.unit.clone()),
                }),
                pages: ProvenancePage::of(&source.pages),
            },
            documents: self.source_documents(job, source_id),
            engine: engine.into(),
            provider: setup.provider.clone(),
            server,
            model: setup.model.clone(),
            model_versions: versions.into_iter().collect(),
            read_on: kalamu_core::ProvenanceReadOn::grouped(read_on),
            request,
            timing: kalamu_core::ProvenanceTiming::of(&timings),
            prompt: ProvenancePrompt::from_snapshot(&setup.prompt),
            merge: setup
                .merge
                .as_ref()
                .filter(|_| job.task == Task::Contents || windowed)
                .map(|m| ProvenanceMerge {
                    provider: m.provider.clone(),
                    server: self.server_of(&m.provider),
                    model: m.model.clone(),
                    model_versions: merge_versions.into_iter().collect(),
                    read_on: merge_read_on,
                    request: merge_request,
                    prompt: ProvenancePrompt::from_snapshot(&m.prompt),
                    usage: merge_usage,
                    cost_usd: merge_cost,
                }),
            languages: job.settings.languages.clone(),
            detected_languages: detected.into_iter().collect(),
            options: setup.options.clone(),
            pieces: states.len() as u32,
            corrected,
            reviewed,
            truncated,
            cut_by_filter,
            failed,
            lines_changed,
            preprocessing,
            renamed_speakers: renamed_labels(speaker_names),
            listed_by_hand,
            cited,
            passages: self.passages_accepted(job, setup_id, source_id, &states)?,
            regions: self.regions_recorded(job, source_id, &states)?,
            region_readings: self.readings_accepted(job, setup_id, source_id, &states)?,
            prepared: prepared_pages(&source, &states),
            usage,
            cost_usd: cost,
            refused: self.refused(job, setup_id, source_id)?,
            workflow: self.workflow_provenance(job.id)?,
            reference: self.reference_provenance(job.id, source_id)?,
        };
        Ok(ExportDocument {
            task: job.task,
            source,
            setup,
            parts,
            provenance,
            options: job.output.options.clone(),
            layout_source,
        })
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

impl Engine {
    /// Where a provider reads, as provenance names it: `own` for a server of the researcher's
    /// own, with its name and address as they stand now; `offline` for an engine inside Kalamu;
    /// `cloud` for a company's service, and for a provider no longer registered, as before
    /// servers of one's own.
    pub(crate) fn where_read(
        &self,
        provider: &kalamu_core::ProviderId,
    ) -> (&'static str, Option<ServerRecord>) {
        match self.provider(provider) {
            Ok(p) => match p.server() {
                Some(server) => ("own", Some(server)),
                None if p.reach() == Reach::ThisComputer => ("offline", None),
                None => ("cloud", None),
            },
            Err(_) => ("cloud", None),
        }
    }

    /// The server of the researcher's own a provider is, as it stands now, for provenance.
    pub(crate) fn server_of(&self, provider: &kalamu_core::ProviderId) -> Option<ServerRecord> {
        self.provider(provider).ok().and_then(|p| p.server())
    }

    /// The answers billed for this document but refused for breaking its fields.
    fn refused(
        &self,
        job: &Job,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<Option<ProvenanceRefused>, EngineError> {
        let mut refused: Option<ProvenanceRefused> = None;
        for charge in self.store.source_charges(job.id, setup_id, source_id)? {
            let entry = refused.get_or_insert_with(|| ProvenanceRefused {
                answers: 0,
                usage: Usage::default(),
                cost_usd: None,
            });
            entry.answers += 1;
            entry.usage.add(&charge.usage);
            add_cost(&mut entry.cost_usd, charge.cost_usd);
        }
        Ok(refused)
    }
}

/// The pages of a source read after the researcher's preparation (#53), once each, in order.
fn prepared_pages(
    source: &SourceFile,
    states: &[PieceState],
) -> Vec<kalamu_core::provenance::ProvenancePrepared> {
    let mut pages: Vec<u32> = states
        .iter()
        .filter_map(|s| match s.piece {
            PieceRef::Page { number, .. } => Some(number),
            PieceRef::Whole if source.kind == InputKind::Image => Some(1),
            _ => None,
        })
        .collect();
    pages.sort_unstable();
    pages.dedup();
    pages
        .into_iter()
        .filter_map(|page| {
            let preparation = *source.preparation(page)?;
            let (sha256, at) = source.cache_identity(&PieceRef::page(page));
            let PieceRef::Page { number: frame, .. } = at else {
                return None;
            };
            let file_name = source
                .page_file(page)
                .map_or_else(|| source.file_name.clone(), |(p, _)| p.file_name.clone());
            Some(kalamu_core::provenance::ProvenancePrepared {
                page,
                file_name,
                sha256: sha256.to_string(),
                frame,
                preparation,
            })
        })
        .collect()
}

/// The fixes provenance lists: of those the source's settings ask for (which its cache key
/// carries all the same), only what was done to it. A spread is split only where one was
/// found, the volume evened out only in a recording, and a sample taken only of a document cut
/// into more pages than it keeps (its first pages, or pages spread through it).
fn done_to(job: &Job, source: &SourceFile, states: &[PieceState]) -> Vec<String> {
    let mut done: Vec<String> = preprocessing(source)
        .into_iter()
        .filter(|step| match step.as_str() {
            "split_spreads" => states
                .iter()
                .any(|s| matches!(s.piece, PieceRef::Page { half: Some(_), .. })),
            "even_out_volume" => matches!(source.kind, InputKind::Audio | InputKind::Video),
            _ => true,
        })
        .collect();
    if !prepared_pages(source, states).is_empty() {
        done.push("prepared_pages".to_string());
    }
    let cut = states
        .iter()
        .any(|s| matches!(s.piece, PieceRef::Page { .. } | PieceRef::Passage { .. }));
    let sample = job.settings.page_sample();
    if cut && source.page_count.is_none_or(|pages| sample.cuts(pages)) {
        match sample {
            kalamu_core::PageSample::First(n) => done.push(format!("sample_first_{n}_pages")),
            kalamu_core::PageSample::Spread(n) => done.push(format!("sample_spread_{n}_pages")),
            kalamu_core::PageSample::All => {}
        }
    }
    done
}

/// Adds a cost to a total that stays unknown until one is known.
fn add_cost(total: &mut Option<f64>, cost: Option<f64>) {
    if let Some(c) = cost {
        *total = Some(total.unwrap_or(0.0) + c);
    }
}

/// Adds a piece's request settings to those gathered, each name and value once, in the order
/// first seen.
fn gather(into: &mut Vec<RequestSetting>, settings: &[RequestSetting]) {
    for setting in settings {
        if !into.contains(setting) {
            into.push(setting.clone());
        }
    }
}

/// Whether an audio piece starts before the previous piece ended (a cut with no pause, where
/// the next piece repeats two seconds so the word on the cut is heard whole).
fn overlaps_previous(piece: &PieceRef, previous_end: Option<u64>) -> bool {
    match (piece, previous_end) {
        (PieceRef::Segment { start_ms, .. }, Some(end)) => end > *start_ms,
        _ => false,
    }
}

/// The words at the end of a transcribed audio piece, for trimming any repeated opening of the
/// next piece at a cut without a pause. Joins the trailing segments within ten seconds of the
/// piece's end (or the last non-empty segment if all ended earlier) so a two-second overlap split
/// across short subtitle lines is still matched whole.
fn trailing_text(part: &ExportPart) -> String {
    if part.segments.is_empty() {
        return part.text.trim().to_owned();
    }
    let piece_end = match part.piece {
        PieceRef::Segment { end_ms, .. } => end_ms,
        _ => 0,
    };
    let tail_from = piece_end.saturating_sub(10_000);
    let recent: Vec<&str> = part
        .segments
        .iter()
        .filter(|s| s.end_ms >= tail_from)
        .map(|s| s.text.trim())
        .filter(|t| !t.is_empty())
        .collect();
    if !recent.is_empty() {
        return recent.join(" ");
    }
    part.segments
        .iter()
        .rev()
        .map(|s| s.text.trim())
        .find(|t| !t.is_empty())
        .unwrap_or_default()
        .to_owned()
}

/// Segment times from a provider are relative to the piece; exports want the recording's clock.
/// Where a piece starts before the previous one ended (a cut with no pause, repeated so the
/// word on it is heard whole), segments that end inside the repeat were already transcribed; a
/// segment that straddles the boundary has any repeated opening trimmed against `previous_text`
/// and its start clamped so timestamps never move backwards.
fn absolute(
    piece: &PieceRef,
    segments: &[Segment],
    previous_end: Option<u64>,
    previous_text: &str,
) -> Vec<Segment> {
    let offset = match piece {
        PieceRef::Segment { start_ms, .. } => *start_ms,
        PieceRef::Page { .. }
        | PieceRef::Whole
        | PieceRef::Passage { .. }
        | PieceRef::Turns { .. } => 0,
    };
    let repeated_until = previous_end.filter(|end| *end > offset);
    let mut out = Vec::with_capacity(segments.len());
    for s in segments {
        let mut start_ms = s.start_ms + offset;
        let end_ms = s.end_ms + offset;
        let mut text = s.text.clone();
        if let Some(end) = repeated_until {
            if end_ms <= end {
                continue;
            }
            if start_ms < end {
                if !previous_text.is_empty() {
                    let trimmed =
                        kalamu_core::timed::trim_overlap(previous_text, text.trim(), true);
                    if trimmed.is_empty() {
                        continue;
                    }
                    text = trimmed.to_owned();
                }
                start_ms = end;
            }
        }
        out.push(Segment {
            start_ms,
            end_ms: end_ms.max(start_ms),
            speaker: s.speaker.clone(),
            text,
        });
    }
    out
}

impl Engine {
    /// The project documents a source is, as they stand. A project that cannot be read leaves
    /// them out rather than the files unwritten.
    fn source_documents(&self, job: &Job, source_id: SourceId) -> Vec<ProvenanceDocument> {
        let Some(documents) = self.documents.get() else {
            return Vec::new();
        };
        documents.documents(job.id, source_id).unwrap_or_else(|e| {
            tracing::warn!(job = %job.id, error = %e, "documents left out of provenance");
            Vec::new()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(start_ms: u64, end_ms: u64, text: &str) -> Segment {
        Segment {
            start_ms,
            end_ms,
            speaker: None,
            text: text.to_owned(),
        }
    }

    #[test]
    fn straddling_segment_trims_repeated_words_and_clamps_start() {
        // Piece 0 ended at 60_000 ms; piece 1 starts 2 s early at 58_000 ms (no pause at cut).
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 58_000,
            end_ms: 120_000,
        };
        let segments = vec![
            // Wholly inside the 2 s overlap -> dropped.
            seg(0, 1_500, "et puis nous"),
            // Straddles 60_000 ms (59_500..63_000) -> opening overlap trimmed, start clamped.
            seg(1_500, 5_000, "sommes allés au marché hier."),
            // Wholly after 60_000 ms -> kept as is.
            seg(5_000, 8_000, "Il faisait beau."),
        ];
        let kept = absolute(
            &piece1,
            &segments,
            Some(60_000),
            "et puis nous sommes allés au marché.",
        );
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].start_ms, 60_000);
        assert_eq!(kept[0].end_ms, 63_000);
        assert_eq!(kept[0].text, "hier.");
        assert_eq!(kept[1].start_ms, 63_000);
        assert_eq!(kept[1].end_ms, 66_000);
        assert_eq!(kept[1].text, "Il faisait beau.");
    }

    #[test]
    fn straddling_segment_wholly_repeated_is_dropped() {
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 58_000,
            end_ms: 120_000,
        };
        let segments = vec![
            seg(1_000, 2_500, "au marché."),
            seg(2_500, 5_000, "Ensuite nous sommes rentrés."),
        ];
        let kept = absolute(
            &piece1,
            &segments,
            Some(60_000),
            "nous sommes allés au marché",
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].start_ms, 60_500);
        assert_eq!(kept[0].text, "Ensuite nous sommes rentrés.");
    }

    #[test]
    fn straddling_segment_in_unspaced_script_trims_by_characters() {
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 58_000,
            end_ms: 120_000,
        };
        let segments = vec![seg(1_000, 4_000, "世界朋友再见")];
        let kept = absolute(&piece1, &segments, Some(60_000), "你好世界朋友。");
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].start_ms, 60_000);
        assert_eq!(kept[0].end_ms, 62_000);
        assert_eq!(kept[0].text, "再见");
    }

    #[test]
    fn touching_cut_with_no_overlap_keeps_repeated_speech() {
        let piece1 = PieceRef::Segment {
            index: 1,
            start_ms: 60_000,
            end_ms: 120_000,
        };
        let segments = vec![seg(0, 2_000, "oui oui")];
        let kept = absolute(&piece1, &segments, Some(60_000), "oui oui");
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].start_ms, 60_000);
        assert_eq!(kept[0].text, "oui oui");
    }
}
