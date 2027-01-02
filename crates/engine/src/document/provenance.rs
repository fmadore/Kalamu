//! A document's `provenance.json`: what its pieces' results say of their reading, added up
//! piece by piece ([`Told`]), and the record made from it.

use std::collections::BTreeSet;

use kalamu_core::provenance::{
    GeneratorInfo, ProvenanceDerived, ProvenanceDocument, ProvenanceImported,
    ProvenanceImportedOcr, ProvenanceMerge, ProvenancePage, ProvenancePrompt, ProvenanceRefused,
    ProvenanceSource,
};
use kalamu_core::speakers::renamed_labels;
use kalamu_core::{
    CutReason, InputKind, Job, PieceRef, PieceState, Provenance, Reach, RequestSetting,
    ServerRecord, Setup, SetupId, SourceFile, SourceId, StoredResult, Task, Timestamp, Usage,
    WrittenBy,
};

use super::Read;
use crate::output::preprocessing;
use crate::{Engine, EngineError};

/// What a document's pieces say of their reading, for its provenance.
#[derive(Default)]
pub(super) struct Told {
    pub(super) usage: Usage,
    pub(super) cost: Option<f64>,
    /// A table of contents' second step, as a share of both.
    pub(super) merge_usage: Usage,
    pub(super) merge_cost: Option<f64>,
    pub(super) versions: BTreeSet<String>,
    pub(super) merge_versions: BTreeSet<String>,
    /// Where each piece was read, as kept with its result (#372).
    pub(super) read_on: Vec<(u32, Option<kalamu_core::ReadOn>)>,
    pub(super) merge_read_on: Option<kalamu_core::ReadOn>,
    /// Where each page's time went, as its answer said (#375).
    pub(super) timings: Vec<kalamu_core::AnswerTiming>,
    pub(super) request: Vec<RequestSetting>,
    pub(super) merge_request: Vec<RequestSetting>,
    pub(super) detected: BTreeSet<kalamu_core::LanguageCode>,
    pub(super) first_read: Option<Timestamp>,
    pub(super) corrected: Vec<u32>,
    pub(super) reviewed: Vec<u32>,
    pub(super) truncated: Vec<u32>,
    pub(super) failed: Vec<u32>,
    pub(super) cut_by_filter: Vec<u32>,
    pub(super) lines_changed: Vec<u32>,
    pub(super) listed_by_hand: Vec<kalamu_core::provenance::ProvenanceListed>,
    pub(super) cited: Vec<kalamu_core::provenance::ProvenanceCited>,
}

impl Told {
    /// Counts a finished piece's result: its usage and cost, the settings its request carried,
    /// the model version that answered and where it was read. `combined` is the step that
    /// brings a table of contents' pages, or a long text's parts, together: counted in the
    /// whole, and as a share of it.
    pub(super) fn count(
        &mut self,
        setup: &Setup,
        state: &PieceState,
        result: &StoredResult,
        combined: bool,
    ) {
        self.usage.add(&result.output.usage);
        add_cost(&mut self.cost, result.cost_usd);
        if combined {
            self.merge_usage.add(&result.output.usage);
            add_cost(&mut self.merge_cost, result.cost_usd);
        }
        self.first_read = Some(
            self.first_read
                .map_or(result.created_at, |t| t.min(result.created_at)),
        );
        if result.output.truncated {
            self.truncated.push(state.index + 1);
            if result.output.cut_reason == CutReason::Filter {
                self.cut_by_filter.push(state.index + 1);
            }
        }
        gather(
            if combined {
                &mut self.merge_request
            } else {
                &mut self.request
            },
            &result.request,
        );
        if let Some(v) = &result.output.model_version {
            if combined {
                if setup.merge.as_ref().is_none_or(|m| &m.model != v) {
                    self.merge_versions.insert(v.clone());
                }
            } else if v != &setup.model {
                self.versions.insert(v.clone());
            }
        }
        if combined {
            self.merge_read_on = result.read_on.clone();
        } else {
            self.read_on.push((state.index + 1, result.read_on.clone()));
            self.timings.extend(result.output.timing);
        }
    }
}

impl Engine {
    /// The provenance of a document, from what its pieces `told`.
    pub(super) fn provenance(
        &self,
        read: &Read<'_>,
        told: Told,
    ) -> Result<Provenance, EngineError> {
        let Read {
            job,
            setup,
            source,
            rows,
            snapshot: source_snapshot,
            windowed,
            ..
        } = *read;
        let (setup_id, source_id) = (setup.id, source.id);
        let states = rows.states.as_slice();
        let Told {
            usage,
            cost,
            merge_usage,
            merge_cost,
            versions,
            merge_versions,
            read_on,
            merge_read_on,
            timings,
            request,
            merge_request,
            detected,
            first_read,
            corrected,
            reviewed,
            truncated,
            failed,
            cut_by_filter,
            lines_changed,
            listed_by_hand,
            cited,
        } = told;
        let imported = source.imported.as_deref();
        let imported_ocr = source.imported_ocr.as_deref();
        let is_imported = imported.is_some() || imported_ocr.is_some();
        let (engine, server) = if is_imported {
            ("imported", None)
        } else {
            self.where_read(&setup.provider)
        };
        let online = source.kind == InputKind::YouTube;
        let preprocessing = done_to(job, source, self.sends_text(job, setup), states);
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
                pseudonymised: source.pseudonymised(),
                derived_from: source_snapshot.map(|s| ProvenanceDerived {
                    pieces: s.parts.len() as u32,
                    reviewed: s.parts.iter().filter(|p| p.reviewed).count() as u32,
                    corrected: s.parts.iter().filter(|p| p.corrected).count() as u32,
                    snapshot_id: s.id.clone(),
                    job_id: s.job_id,
                    setup_id: s.setup_id,
                    source_id: s.source_id,
                    task: s.task,
                    original_path: (!source.pseudonymised()).then(|| s.original_path.clone()),
                    frozen_at: s.created_at,
                    missing: s.missing.clone(),
                    unit: source.derived_from.as_ref().and_then(|d| d.unit.clone()),
                }),
                pages: ProvenancePage::of(&source.pages),
            },
            documents: self.source_documents(job, source),
            engine: engine.into(),
            imported: imported.map(ProvenanceImported::of),
            imported_ocr: imported_ocr.map(ProvenanceImportedOcr::of),
            provider: setup.provider.clone(),
            server,
            model: setup.model.clone(),
            model_versions: versions.into_iter().collect(),
            read_on: kalamu_core::ProvenanceReadOn::grouped(read_on),
            request,
            timing: kalamu_core::ProvenanceTiming::of(&timings),
            prompt: if is_imported {
                ProvenancePrompt::default()
            } else {
                ProvenancePrompt::from_snapshot(&setup.prompt)
            },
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
            renamed_speakers: renamed_labels(rows.names()),
            listed_by_hand,
            cited,
            references: None,
            passages: self.passages_accepted(job, setup_id, source_id, states)?,
            regions: self.regions_recorded(job, source_id, states)?,
            region_readings: self.readings_accepted(job, setup_id, source_id, states)?,
            prepared: prepared_pages(source, states),
            usage,
            cost_usd: cost,
            refused: self.refused(job, setup_id, source_id)?,
            workflow: self.workflow_provenance(job.id)?,
            reference: self.reference_provenance(job.id, source_id)?,
            // Listed as they are written.
            files: Vec::new(),
        };
        Ok(provenance)
    }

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

    /// The server that gave an answer asked from the review, as it stood then (`written_by`); as
    /// it stands now for an answer that did not keep it, one made before Kalamu did.
    pub(crate) fn server_then(
        &self,
        written_by: Option<&WrittenBy>,
        provider: &kalamu_core::ProviderId,
    ) -> Option<ServerRecord> {
        written_by
            .and_then(|w| w.server.clone())
            .or_else(|| self.server_of(provider))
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

    /// The project documents a source is, as they stand; those of a pseudonymised copy without
    /// what names them. A project that cannot be read leaves them out rather than the files
    /// unwritten.
    pub(crate) fn source_documents(
        &self,
        job: &Job,
        source: &SourceFile,
    ) -> Vec<ProvenanceDocument> {
        let Some(documents) = self.documents.get() else {
            return Vec::new();
        };
        let documents = documents.documents(job.id, source.id).unwrap_or_else(|e| {
            tracing::warn!(job = %job.id, error = %e, "documents left out of provenance");
            Vec::new()
        });
        if source.pseudonymised() {
            return documents
                .into_iter()
                .map(ProvenanceDocument::unnamed)
                .collect();
        }
        documents
    }
}

/// The pages of a source read after the researcher's preparation (#53), or turned upright as
/// their file says, once each, in order.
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
            let prepared = source.prepared_page(page)?;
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
                preparation: prepared.preparation,
                by_file: prepared.by_file,
            })
        })
        .collect()
}

/// The fixes provenance lists: of those the source's settings ask for (which its cache key
/// carries all the same), only what was done to it. A spread is split only where one was
/// found, the volume evened out only in a recording, and a sample taken only of a document cut
/// into more pages than it keeps (its first pages, or pages spread through it, of those chosen).
fn done_to(job: &Job, source: &SourceFile, text: bool, states: &[PieceState]) -> Vec<String> {
    let mut done: Vec<String> = preprocessing(source, text)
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
    let cut = states.iter().any(|s| {
        matches!(
            s.piece,
            PieceRef::Page { .. } | PieceRef::Passage { .. } | PieceRef::Chapter { .. }
        )
    });
    if !source.chosen_pages.is_empty() {
        let pages = kalamu_core::page_ranges::written(&source.chosen_pages);
        done.push(format!("chosen_pages:{pages}"));
    }
    let sample = job.settings.page_sample();
    if cut
        && source
            .pages_to_read()
            .is_none_or(|pages| sample.cuts(pages))
    {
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
