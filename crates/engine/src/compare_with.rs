//! *Compare with another model*, from finished work (#361): a sample's pages (#215), or any
//! job that has read something, compared with another model, or with the same model asked
//! otherwise, on all of its documents or a few of them.
//!
//! The comparison is a job like any other, made here rather than from New job so that the
//! earlier job's set-ups are copied as they were frozen: the same provider, model, prompt and
//! options give the same cache keys ([`kalamu_core::CacheKey::compute`] leaves out the job and
//! the set-up's id), so their pages come from the cache at no cost, a model its provider no
//! longer serves included, and those that came in a project file with the earlier job
//! ([`crate::brought`]). Only the new set-up is checked as New job checks one, and only it
//! is paid. The earlier job's corrections are frozen as the comparison's reference
//! ([`crate::reference`]) when it is made, and its scores read them at once.

use std::collections::{HashMap, HashSet};

use kalamu_catalog::Catalog;
use kalamu_core::{
    InputKind, Job, JobId, PieceState, PieceStatus, ProviderId, Setup, SetupId, SetupOptions,
    SetupRequest, SourceFile, SourceId, StoreError, Task, Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::recorded::Recorded;
use crate::rest::request_of;
use crate::{Engine, EngineError, Estimate, EstimateRequest, NewJob};

/// What a comparison made from finished work asks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CompareRequest {
    /// The earlier job, whose set-ups are copied as they ran.
    pub job: JobId,
    /// The new set-up's provider and model: another model, or the same one with other options
    /// or another prompt.
    pub provider: ProviderId,
    pub model: String,
    /// The new set-up's prompt; absent, the earlier job's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preset_id: Option<String>,
    /// The new set-up's options; absent, the earlier job's first set-up's, its level of
    /// thinking left to the new model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub options: Option<SetupOptions>,
    /// The earlier job's documents to compare on, in its order whatever order they are given
    /// in; absent, all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sources: Option<Vec<SourceId>>,
    /// The comparison's name.
    pub name: String,
}

/// What a comparison made from finished work would cost before it is made: the new set-up
/// alone, the earlier set-ups' pieces taken from the cache at nothing.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct CompareEstimate {
    /// The new set-up over the documents chosen.
    pub estimate: Estimate,
    /// Pieces the earlier set-ups read on those documents whose answers the cache still holds.
    pub cached_pieces: u32,
    /// Pieces of the earlier set-ups on those documents that the cache does not serve (not
    /// read, failed, cleared since, or without something that would be read now): read again and
    /// paid when the comparison runs, or, for a model its provider no longer serves, left as they
    /// are, unread with a message saying why when there is no answer. Answers that lack something
    /// are not among them while their model may not be asked: they are taken as they are.
    pub read_again_pieces: u32,
    /// The earlier set-ups' models their provider no longer serves, by name: their results
    /// come from the cache alone.
    pub retired: Vec<String>,
    /// The new set-up is one of the earlier ones, its model asked the same thing:
    /// [`Engine::compare_job`] refuses it, so a shell says so before it is asked for.
    pub same_setup: bool,
}

impl Engine {
    /// The earlier job and the sources of it a comparison reads: those named, in the job's
    /// order, or all of them.
    fn compared_sources(
        &self,
        request: &CompareRequest,
    ) -> Result<(Job, Vec<SourceFile>), EngineError> {
        let earlier = self.store.job(request.job)?;
        crate::imported::read_by_a_model(&earlier)?;
        let sources: Vec<SourceFile> = match &request.sources {
            None => earlier.sources.clone(),
            Some(ids) => {
                let asked: HashSet<SourceId> = ids.iter().copied().collect();
                let held: HashSet<SourceId> = earlier.sources.iter().map(|s| s.id).collect();
                if !asked.is_subset(&held) {
                    return Err(EngineError::Store(StoreError::NotFound));
                }
                let of = |s: &&SourceFile| asked.contains(&s.id);
                earlier.sources.iter().filter(of).cloned().collect()
            }
        };
        if sources.is_empty() || earlier.setups.is_empty() {
            return Err(EngineError::EmptyJob);
        }
        Ok((earlier, sources))
    }

    /// The new set-up as New job would ask for it: the earlier prompt and options unless
    /// others are given, the reasoning level then left to the new model.
    fn new_setup(earlier: &Job, request: &CompareRequest) -> SetupRequest {
        let first_options = earlier
            .setups
            .first()
            .map(|s| s.options.clone())
            .unwrap_or_default();
        SetupRequest {
            question_set: None,
            provider: request.provider.clone(),
            model: request.model.clone(),
            // The prompt a set-up that takes one was given: a model that takes no prompt
            // records none.
            preset_id: request.preset_id.clone().or_else(|| {
                earlier
                    .setups
                    .iter()
                    .find_map(|s| s.prompt.preset_id.clone())
            }),
            label: None,
            options: request.options.clone().unwrap_or(SetupOptions {
                reasoning: None,
                ..first_options
            }),
            merge: None,
        }
    }

    /// The earlier set-ups' pieces on `sources` the cache holds, and those it does not.
    fn cached_earlier(
        &self,
        earlier: &Job,
        sources: &[SourceFile],
    ) -> Result<(u32, u32), EngineError> {
        let read = Recorded::new(self.store.pieces(earlier.id)?);
        let held = self.held_whole(earlier, sources, &read)?;
        let (mut cached, mut again) = (0, 0);
        for setup in &earlier.setups {
            let whole = held.contains_key(&setup.id);
            for piece in sources.iter().flat_map(|s| read.of(setup.id, s.id)) {
                if whole
                    || (piece.status.is_finished() && self.holds(earlier.task, setup, piece)?)
                {
                    cached += 1;
                } else {
                    again += 1;
                }
            }
        }
        Ok((cached, again))
    }

    /// What [`Engine::compare_job`] would cost before it is made.
    pub fn compare_estimate(
        &self,
        request: &CompareRequest,
    ) -> Result<CompareEstimate, EngineError> {
        let (earlier, sources) = self.compared_sources(request)?;
        let (cached_pieces, read_again_pieces) = self.cached_earlier(&earlier, &sources)?;
        let catalog = self.current_catalog();
        let asked = Self::new_setup(&earlier, request);
        // What cannot be made into a set-up is refused when the comparison is made, with why.
        let same_setup = self
            .freeze_new(&catalog, &earlier, &asked)
            .is_ok_and(|added| already_in(&catalog, &earlier, &added));
        let retired = earlier
            .setups
            .iter()
            .filter_map(|s| catalog.model(&s.provider, &s.model))
            .filter(|m| m.retired)
            .map(|m| m.name.clone())
            .collect();
        let estimate = self.estimate(&EstimateRequest {
            task: earlier.task,
            sources,
            setups: vec![asked],
            sample_pages: earlier.settings.sample_pages,
            sample_spread: earlier.settings.sample_spread,
        });
        Ok(CompareEstimate {
            estimate,
            cached_pieces,
            read_again_pieces,
            retired,
            same_setup,
        })
    }

    /// The new set-up as the comparison's job keeps it.
    fn freeze_new(
        &self,
        catalog: &Catalog,
        earlier: &Job,
        asked: &SetupRequest,
    ) -> Result<Setup, EngineError> {
        self.freeze_setups(
            catalog,
            earlier.task,
            &earlier.settings,
            std::slice::from_ref(asked),
        )?
        .pop()
        .ok_or(EngineError::EmptyJob)
    }

    /// The earlier set-ups whose answers on all of `sources` are kept: nothing is sent for them,
    /// not even when the server they were asked of has been removed since (#497). Each with how
    /// its pieces start in the comparison: waiting, for the cache to serve them when it runs; or
    /// read already, their answers taken as they are, when the cache would have some asked again
    /// for what they lack ([`crate::served`]) of a model that may not be asked now.
    fn held_whole(
        &self,
        earlier: &Job,
        sources: &[SourceFile],
        read: &Recorded,
    ) -> Result<HashMap<SetupId, PieceStatus>, EngineError> {
        let every = |setup: &Setup, held: &dyn Fn(&PieceState) -> bool| {
            sources.iter().all(|source| {
                let own = read.of(setup.id, source.id);
                !own.is_empty() && own.iter().all(|p| p.status.is_finished() && held(p))
            })
        };
        let mut whole = HashMap::new();
        for setup in &earlier.setups {
            if every(setup, &|p| {
                self.holds(earlier.task, setup, p).unwrap_or(false)
            }) {
                whole.insert(setup.id, PieceStatus::Pending);
            } else if every(setup, &|p| self.answered(p).unwrap_or(false))
                && !self.may_ask_again(earlier, setup, sources)?
            {
                whole.insert(setup.id, PieceStatus::Cached);
            }
        }
        Ok(whole)
    }

    /// Whether the models of the earlier job's `setup` may be asked about `sources` once more. A
    /// server removed, a key, a model or consent missing, or a project kept on this computer
    /// since keep them from it.
    fn may_ask_again(
        &self,
        earlier: &Job,
        setup: &Setup,
        sources: &[SourceFile],
    ) -> Result<bool, EngineError> {
        if !self.could_send(earlier, setup) {
            return Ok(false);
        }
        let merged_by = setup.merge.as_ref().map(|m| &m.provider);
        let providers: Vec<ProviderId> = std::iter::once(&setup.provider)
            .chain(merged_by)
            .cloned()
            .collect();
        let project = self.job_project(earlier.id)?;
        match self
            .refuse_leaving(project, Some(earlier.id), sources, &providers)
            .and_then(|()| self.check_consent(&providers))
        {
            Ok(()) => Ok(true),
            Err(EngineError::KeptHere { .. } | EngineError::Consent { .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Whom the comparison sends to: the new set-up's provider, and those of the earlier set-ups
    /// that are read again, not being `held` whole. One whose server was removed cannot be, and
    /// is refused before there is a job that could never start.
    fn compared_by(
        &self,
        new: &ProviderId,
        earlier: &Job,
        held: &HashMap<SetupId, PieceStatus>,
    ) -> Result<Vec<ProviderId>, EngineError> {
        let mut providers = vec![new.clone()];
        for setup in earlier.setups.iter().filter(|s| !held.contains_key(&s.id)) {
            let merged_by = setup.merge.as_ref().map(|m| &m.provider);
            for provider in std::iter::once(&setup.provider).chain(merged_by) {
                self.provider(provider)?;
                if !providers.contains(provider) {
                    providers.push(provider.clone());
                }
            }
        }
        Ok(providers)
    }

    /// The comparison's set-ups: the earlier job's as they were frozen, under ids of their own,
    /// then the one asked for, which must be none of them and read as they do.
    fn side_by_side(
        &self,
        catalog: &Catalog,
        earlier: &Job,
        asked: &SetupRequest,
    ) -> Result<Vec<Setup>, EngineError> {
        let mut added = self.freeze_new(catalog, earlier, asked)?;
        if already_in(catalog, earlier, &added) {
            return Err(EngineError::SameSetup(added.label.clone()));
        }
        let mut setups = earlier.setups.clone();
        for setup in &mut setups {
            setup.id = SetupId::new();
        }
        // Analyses read alike, as the fields frozen say: one row per entry page by page, or
        // once per document.
        if earlier.task == Task::Analysis {
            let records = |s: &Setup| {
                s.prompt
                    .schema
                    .as_ref()
                    .is_some_and(kalamu_core::records::is_records)
            };
            if setups.iter().any(records) != records(&added) {
                return Err(EngineError::MixedReading);
            }
        }
        added.label = distinct(&added.label, &setups);
        setups.push(added);
        Ok(setups)
    }

    /// A comparison, not started: the earlier job's documents chosen (all by default), its
    /// set-ups as frozen beside the new one, its settings, outputs and destination; and its
    /// corrections and reviewed pages on those documents frozen as the reference the
    /// comparison is scored against. Refused when the earlier job has read nothing there, when
    /// the new set-up is one of the earlier ones, and as New job refuses the new set-up.
    pub fn compare_job(&self, request: CompareRequest) -> Result<Job, EngineError> {
        let (earlier, sources) = self.compared_sources(&request)?;
        let read = Recorded::new(self.store.pieces(earlier.id)?);
        let held = self.held_whole(&earlier, &sources, &read)?;
        let providers = self.compared_by(&request.provider, &earlier, &held)?;
        let project = self.job_project(earlier.id)?;
        self.refuse_leaving(project, Some(earlier.id), &sources, &providers)?;
        // Consent to the model added, as the job is made; to the earlier set-ups whose pages
        // are not all in the cache, when it is started ([`Engine::check_consent_job`]).
        self.check_consent(std::slice::from_ref(&request.provider))?;
        let nothing_read = |source: &SourceFile| {
            let mut own = earlier.setups.iter().flat_map(|s| read.of(s.id, source.id));
            !own.any(|p| p.status.is_finished())
        };
        if sources.iter().all(nothing_read) {
            return Err(EngineError::NothingRead);
        }
        let asked = Self::new_setup(&earlier, &request);
        // The new set-up checked as New job checks one: the files the task reads, a model
        // still served that does it and reads them, a text it can read at once. The earlier
        // ones ran as they are, and need no check to come from the cache.
        let new = NewJob {
            name: request.name.clone(),
            task: earlier.task,
            sources: sources.clone(),
            setups: vec![asked.clone()],
            settings: earlier.settings.clone(),
            output: earlier.output.clone(),
        };
        let catalog = self.current_catalog();
        self.check_new(&catalog, &new)?;
        self.check_length(&catalog, &new)?;
        let setups = self.side_by_side(&catalog, &earlier, &asked)?;
        let mut output = earlier.output.clone();
        let requests: Vec<SetupRequest> =
            setups.iter().map(|s| request_of(earlier.task, s)).collect();
        crate::rules::writable_formats(
            &catalog,
            earlier.task,
            &earlier.sources,
            &requests,
            setups
                .iter()
                .any(|s| crate::references::of_bibliography(&s.prompt)),
            &mut output.formats,
        );
        let planned = self.reference_plan(&earlier, &sources)?;
        let settings = kalamu_core::JobSettings {
            answers_of: self.answers_of(earlier.id)?,
            ..earlier.settings.clone()
        };
        let job = self.insert_job(
            request.name,
            earlier.task,
            sources.clone(),
            setups,
            settings,
            output,
        )?;
        let known = known_pieces(&job, &earlier, &read, &held);
        let kept = if known.is_empty() {
            Ok(())
        } else {
            self.store.upsert_pieces(&known).map_err(EngineError::from)
        };
        // A comparison without those pieces, or without the reference it was made with, is not
        // kept.
        if let Err(e) = kept.and_then(|()| self.keep_reference(job.id, &earlier, planned)) {
            if let Err(gone) = self.store.delete_job(job.id) {
                tracing::warn!(job = %job.id, error = %gone, "a comparison left half made");
            }
            return Err(e);
        }
        // Price only the new set-up for `pause_past_estimate`: earlier set-ups come from cache.
        let new_estimate = self.estimate(&EstimateRequest {
            task: earlier.task,
            sources,
            setups: vec![asked],
            sample_pages: earlier.settings.sample_pages,
            sample_spread: earlier.settings.sample_spread,
        });
        let _ = self.preset_estimate(job.id, earlier.settings.pace, &new_estimate);
        Ok(job)
    }
}

/// What is known of the comparison's pieces before it runs. An earlier set-up `held` whole has
/// all of its own with the keys of their answers, so that starting the comparison knows nothing
/// will be sent for it, though its server may be gone (#497): waiting like any other, and scores
/// stay empty until it runs, but for answers taken as they are. A recording read again by another
/// keeps the cuts it was read in: a new set-up whose pieces are of another length then neither
/// moves them nor has what is already read paid again.
fn known_pieces(
    job: &Job,
    earlier: &Job,
    read: &Recorded,
    held: &HashMap<SetupId, PieceStatus>,
) -> Vec<PieceState> {
    let now = Timestamp::now();
    let mut known = Vec::new();
    for (old, new) in earlier.setups.iter().zip(&job.setups) {
        for source in &job.sources {
            let own = read.of(old.id, source.id);
            let waiting = |index, piece, cache_key, alone| PieceState {
                job_id: job.id,
                setup_id: new.id,
                source_id: source.id,
                index,
                piece,
                status: PieceStatus::Pending,
                cache_key,
                error: None,
                reason: None,
                attempts: 0,
                updated_at: now,
                alone,
            };
            if let Some(&status) = held.get(&old.id) {
                let as_read = |p: &PieceState| PieceState {
                    status,
                    ..waiting(p.index, p.piece.clone(), p.cache_key.clone(), p.alone)
                };
                known.extend(own.iter().map(as_read));
            } else if matches!(source.kind, InputKind::Audio | InputKind::Video) {
                let cuts = crate::plan::gapless_segments(own, source);
                let cut = |(index, piece)| waiting(index as u32, piece, None, false);
                known.extend(cuts.into_iter().enumerate().map(cut));
            }
        }
    }
    known
}

/// Whether `added` is one of `earlier`'s set-ups, whichever id the catalogue gave their model
/// when the job was made.
pub(crate) fn already_in(catalog: &Catalog, earlier: &Job, added: &Setup) -> bool {
    earlier
        .setups
        .iter()
        .any(|s| catalog.canonical_id(&s.provider, &s.model) == added.model && same_setup(s, added))
}

/// Whether two set-ups would ask the same thing of the same model: the same cache keys, so a
/// comparison of one with the other would compare a model with itself.
pub(crate) fn same_setup(a: &Setup, b: &Setup) -> bool {
    let merge = |s: &Setup| {
        s.merge
            .as_ref()
            .map(|m| (m.provider.clone(), m.model.clone(), m.prompt.fingerprint()))
    };
    a.provider == b.provider
        && a.prompt.fingerprint() == b.prompt.fingerprint()
        && a.options == b.options
        && merge(a) == merge(b)
}

/// `label`, or `label-2`, `label-3`… when another set-up has it: labels name files.
fn distinct(label: &str, setups: &[Setup]) -> String {
    let taken = |l: &str| setups.iter().any(|s| s.label == l);
    let mut out = label.to_string();
    let mut n = 2;
    while taken(&out) {
        out = format!("{label}-{n}");
        n += 1;
    }
    out
}
