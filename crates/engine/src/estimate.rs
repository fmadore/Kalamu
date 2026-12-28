//! What a job will cost before it starts: each set-up's pages or minutes priced from the
//! catalogue, a records analysis page by page, a table of contents' second step apart, and the
//! totals at each pace, economy mode's discount counted only on the sources the run batches;
//! and, for an analysis, a text too long for its model.

use kalamu_catalog::{CostEstimate, REFERENCES_OUTPUT_TOKENS_PER_PAGE};
use kalamu_core::bibliography::is_bibliography;
use kalamu_core::records::context;
use kalamu_core::{
    InputKind, MergeModel, Pace, PageSample, PagesRead, PreparedPage, ProviderId, Reach,
    SourceFile, Task, page_ranges,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::batched::{AtOnce, Reads, at_once, in_batch};
use crate::{Engine, SetupRequest, TextTooLong};

/// Characters in a page of text to correct, for a text file without pages.
const TEXT_PAGE_CHARS: u64 = 2_500;
/// Instructions assumed for a preset that cannot be found.
const PROMPT_CHARS: usize = 2_000;
/// Of a document whose pages were not chosen, one page in so many is taken for its
/// bibliography's, and one at least.
const PAGES_TO_A_BIBLIOGRAPHY: u32 = 10;

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct EstimateRequest {
    pub task: Task,
    pub sources: Vec<SourceFile>,
    pub setups: Vec<SetupRequest>,
    pub sample_pages: Option<u32>,
    /// A sample's pages spread through each document rather than its first
    /// ([`kalamu_core::PageSample`]); only the pages listed in the answer depend on it.
    #[serde(default)]
    #[ts(optional, as = "Option<bool>")]
    pub sample_spread: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct EstimateRow {
    pub provider: ProviderId,
    pub model: String,
    pub pages: u32,
    pub estimate: CostEstimate,
    /// A table of contents' second step, which combines the pages.
    pub merge: bool,
    /// An analysis's texts this model cannot read, in the order given: a cited analysis's one
    /// passage of which alone is too long even read in parts, any other's longer than the model
    /// reads at once, being sent whole. A job holding one is refused when created
    /// ([`crate::Engine::check_length`]), so this row prices the other sources only, as a job
    /// that leaves them out would cost; absent when every text can be read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<TextTooLong>>")]
    pub too_long: Vec<TextTooLong>,
    /// For a cited analysis of texts too long for this model to read at once, how many parts
    /// they will be read in, all texts together (this row prices the parts, the row after it,
    /// `merge`, the step that brings them together); absent when every text is read whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub parts: Option<u32>,
    /// Why none of this set-up's work goes in a batch in economy mode although its model has a
    /// batch service, as the run decides it ([`crate::batched`]): its economy price is then
    /// absent, as for a model without one. Absent when some of its work is batched, or its model
    /// has no batch service.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at_once: Option<AtOnce>,
    /// For records read with the page before (#54), what that adds to this row: the tokens each
    /// page sends and writes more, and their price over the job at the usual pace. Absent
    /// otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page_before: Option<PageBeforeCost>,
    /// Nothing to pay: the work stays on this computer and costs nothing, as for an engine
    /// inside Kalamu or a server of the researcher's own there given no price (#412). New job
    /// says so in words rather than as a price of nothing.
    pub nothing_to_pay: bool,
    /// How long a page took this model, from the newest pages it read for this task, where its
    /// answers say (a server of the researcher's own on Ollama, #375): New job says "about N s
    /// a page". Absent before it read any, and for every other provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pace: Option<kalamu_core::PagePace>,
}

/// What reading each page with the page before adds to a records job's price.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct PageBeforeCost {
    /// Tokens each page sends and writes more, about.
    pub tokens_per_page: u32,
    /// Their price over the job's pages, at the usual pace; `None` when the model has none.
    pub usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct Estimate {
    pub rows: Vec<EstimateRow>,
    /// The whole job at once; `None` when a row has no price, or a video's or a recording's
    /// length is not known.
    pub total_usd: Option<f64>,
    /// The whole job in economy mode: a model without a batch service, and the work the run
    /// sends at once whatever the pace ([`crate::batched`]), at the usual price.
    pub total_economy_usd: Option<f64>,
    /// The pages read of the first document, numbered from 1, when they are not all of them (a
    /// sample, or those chosen), for New job's diagram (#215): left out when every page is read,
    /// or the document's pages are not known.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<u32>>")]
    pub sample_page_numbers: Vec<u32>,
    /// How many pieces each recording is sent in with the set-ups chosen, for New job's note
    /// on a long recording and its diagram: the count the file's own note gave when it was
    /// added assumed twenty minutes a piece, before any model was chosen. Left out when there
    /// is no recording, or none whose length is known.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::RecordingPieces>>")]
    pub recording_pieces: Vec<crate::RecordingPieces>,
}

impl Estimate {
    /// The whole job's price at its pace: economy mode's batches cost less than the usual price.
    pub fn at(&self, pace: Pace) -> Option<f64> {
        match pace {
            Pace::Fast => self.total_usd,
            Pace::Economy => self.total_economy_usd.or(self.total_usd),
        }
    }
}

/// The texts of a cited analysis some of which are too long for its model: how many parts those
/// are read in, the characters the parts send, and the sources read whole.
#[derive(Debug, Clone)]
struct InParts {
    parts: u32,
    chars: u64,
    whole: Vec<SourceFile>,
}

/// What sources give an estimate to price, as the job reads them.
#[derive(Debug, Clone, Copy, Default)]
struct Read {
    /// Pages as New job counts them: a text's pages of [`TEXT_PAGE_CHARS`].
    pages: u32,
    /// For an analysis or a quick decision, the pages read as pictures, and the characters of
    /// the texts read as text; for any other task, every page, a text's included.
    picture_pages: u32,
    /// Of the pages read as pictures, those of small print as their text layer says
    /// ([`SourceFile::dense_pages`]).
    dense_pages: u32,
    /// Of the pages read as pictures, those of image files, sent as pictures of their own.
    image_pages: u32,
    /// Of the pages, those of a bibliography, should the set-up read one: those chosen, else a
    /// share of the document's.
    bibliography_pages: u32,
    text_chars: u64,
    documents: u32,
    audio_minutes: f64,
    video_minutes: f64,
}

/// The pages the job reads of the request's first document when it does not read them all: a
/// sample, or those chosen.
fn sampled(request: &EstimateRequest) -> Vec<u32> {
    let first = request.sources.first();
    let Some((source, count)) = first.and_then(|s| Some((s, s.page_count?))) else {
        return Vec::new();
    };
    let sample = match request.sample_pages {
        Some(n) if request.sample_spread => PageSample::Spread(n),
        Some(n) => PageSample::First(n),
        None => PageSample::All,
    };
    let read = PagesRead {
        chosen: source.chosen_pages.clone(),
        sample,
    };
    let pages = read.of(count);
    if pages.len() < count as usize {
        pages
    } else {
        Vec::new()
    }
}

/// The preparations of the pages a job reads of a source: of those chosen, when some were.
fn prepared(source: &SourceFile) -> Vec<&PreparedPage> {
    if source.chosen_pages.is_empty() {
        return source.prepared.iter().collect();
    }
    let chosen = |page: &u32| page_ranges::holds(&source.chosen_pages, *page);
    (1..=source.page_count.unwrap_or(1))
        .filter(chosen)
        .filter_map(|page| source.prepared_page(page))
        .collect()
}

/// What `sources` give `task` to read, each capped at `sample_pages` when the job tries a few
/// pages first, and a text as long as `text_bytes` says ([`crate::facts::Facts::text_bytes`]).
fn read_of(
    task: Task,
    sources: &[SourceFile],
    sample_pages: Option<u32>,
    text_bytes: impl Fn(&SourceFile) -> u64,
) -> Read {
    let mut read = Read::default();
    for s in sources {
        let n = match s.kind {
            InputKind::Text => s.pages_to_read().unwrap_or_else(|| {
                let pages = (text_bytes(s) / TEXT_PAGE_CHARS).max(1);
                // Of a text without pages, passages are chosen, each of several.
                let of_a_passage = kalamu_media::PASSAGE_CHARS as u64 / TEXT_PAGE_CHARS + 1;
                let passages = s
                    .chosen_pages
                    .iter()
                    .map(|r| u64::from(r.last - r.first) + 1);
                let chosen = passages.sum::<u64>().saturating_mul(of_a_passage);
                (if chosen > 0 { pages.min(chosen) } else { pages }) as u32
            }),
            // Spreads split: every page counted twice unless the researcher's preparation of it
            // keeps it whole (no fold). Otherwise each page whose preparation has a fold of its
            // own (#53) is two.
            _ if s.split_spreads => {
                let pages = s.pages_to_read().unwrap_or(1);
                let unsplit = prepared(s)
                    .into_iter()
                    .filter(|p| {
                        !p.by_file
                            && !p.preparation.is_as_photographed()
                            && p.preparation.fold.is_none()
                    })
                    .count() as u32;
                (pages * 2).saturating_sub(unsplit.min(pages))
            }
            _ => {
                let folded = prepared(s)
                    .into_iter()
                    .filter(|p| p.preparation.fold.is_some())
                    .count() as u32;
                s.pages_to_read().unwrap_or(1) + folded
            }
        };
        let n = sample_pages.map_or(n, |cap| n.min(cap));
        read.pages += n;
        read.bibliography_pages += if s.chosen_pages.is_empty() {
            n.div_ceil(PAGES_TO_A_BIBLIOGRAPHY)
        } else {
            n
        };
        // A quick decision asks each text, video or YouTube link whole, each recording in
        // pieces (counted as audio minutes), and each PDF/image page in a call of its own.
        if task == Task::QuickDecision {
            match s.kind {
                InputKind::Text => {
                    read.documents += 1;
                    read.text_chars += text_bytes(s);
                }
                InputKind::Audio => {
                    read.documents += 1;
                    read.audio_minutes += s.duration_ms.unwrap_or(0) as f64 / 60_000.0;
                }
                InputKind::Video => {
                    read.documents += 1;
                    read.video_minutes += s.duration_ms.unwrap_or(0) as f64 / 60_000.0;
                }
                InputKind::YouTube => {
                    read.documents += 1;
                }
                InputKind::Pdf | InputKind::Image => {
                    read.picture_pages += n;
                    read.dense_pages += s.dense_of(n);
                    if s.kind == InputKind::Image {
                        read.image_pages += n;
                    }
                }
            }
        } else {
            read.documents += 1;
            if task == Task::Analysis && s.kind == InputKind::Text {
                let cap = sample_pages.map_or(u64::MAX, |cap| u64::from(cap) * TEXT_PAGE_CHARS);
                read.text_chars += text_bytes(s).min(cap);
            } else {
                read.picture_pages += n;
                read.dense_pages += s.dense_of(n);
                if s.kind == InputKind::Image {
                    read.image_pages += n;
                }
            }
        }
    }
    read
}

/// An analysis's fields whose entries describe and quote the text (an interview's themes and
/// quotations), each of which makes its answer longer; a screening's passages, quotations
/// alone, do not count.
fn cited_entries(preset: Option<&kalamu_prompts::Preset>) -> u32 {
    use kalamu_core::FieldKind::Cited;
    preset.and_then(|p| p.schema.as_ref()).map_or(0, |schema| {
        schema
            .fields
            .iter()
            .filter(|f| matches!(&f.kind, Cited { fields, .. } if !fields.is_empty()))
            .count() as u32
    })
}

impl Engine {
    /// How a cited set-up would read its text sources, when some are read in parts; `None` when
    /// every text is read whole.
    fn in_parts(
        &self,
        catalog: &kalamu_catalog::Catalog,
        setup: &SetupRequest,
        sources: &[SourceFile],
    ) -> Option<InParts> {
        let model = catalog.model(&setup.provider, &setup.model)?;
        let windows = crate::windows::windows_for(model)?;
        let mut read = InParts {
            parts: 0,
            chars: 0,
            whole: Vec::new(),
        };
        for source in sources {
            let parts = (source.kind == InputKind::Text)
                .then(|| self.quotable_text(source).ok())
                .flatten()
                .and_then(|text| {
                    let sizes = text.sizes();
                    let plan =
                        kalamu_core::analysis::cited::windows::plan(&sizes, &windows).ok()??;
                    let chars = plan
                        .iter()
                        .map(|&(first, last)| {
                            sizes[first as usize - 1..last as usize]
                                .iter()
                                .map(|&s| u64::from(s))
                                .sum::<u64>()
                        })
                        .sum::<u64>();
                    Some((plan.len() as u32, chars))
                });
            match parts {
                Some((parts, chars)) => {
                    read.parts += parts;
                    read.chars += chars;
                }
                None => read.whole.push(source.clone()),
            }
        }
        (read.parts > 0).then_some(read)
    }

    pub fn estimate(&self, request: &EstimateRequest) -> Estimate {
        self.estimate_beyond(request, 0)
    }

    /// [`Engine::estimate`] of a job as it would be made.
    pub fn estimate_of(&self, new: &crate::NewJob) -> Estimate {
        self.estimate(&EstimateRequest {
            task: new.task,
            sources: new.sources.clone(),
            setups: new.setups.clone(),
            sample_pages: new.settings.sample_pages,
            sample_spread: new.settings.sample_spread,
        })
    }

    /// [`Engine::estimate`], with `cached` of the pages already read under the same key and
    /// taken from the cache at no cost: the rest of a sample ([`crate::rest`]). A table of
    /// contents still combines every page.
    pub(crate) fn estimate_beyond(&self, request: &EstimateRequest, cached: u32) -> Estimate {
        let catalog = self.current_catalog();
        // A YouTube video's length is known only once the provider has read it, and a recording's
        // or a video's file whose length could not be read is priced at none rather than at no
        // minutes: an estimate of nothing would let it pass any limit on spending.
        let unknown_length = request.sources.iter().any(|s| {
            s.kind == InputKind::YouTube
                || (matches!(s.kind, InputKind::Audio | InputKind::Video)
                    && s.duration_ms.is_none())
        });
        let minutes: f64 = request
            .sources
            .iter()
            .filter_map(|s| s.duration_ms)
            .map(|ms| ms as f64 / 60_000.0)
            .sum();
        let unpriced = CostEstimate {
            usd: None,
            economy_usd: None,
        };
        let read_of = |sources: &[SourceFile]| {
            read_of(request.task, sources, request.sample_pages, |s| {
                self.facts.text_bytes(s)
            })
        };
        let mut rows = Vec::new();
        // A set-up that reads bibliographies has every text read page by page.
        let in_pages = self.reads_references(request.task, &request.setups);
        for setup in &request.setups {
            // An analysis's texts its model cannot read (a cited one's even in parts) are left
            // out of the price, as a job that leaves them out would cost.
            let cites = self.request_cites(request.task, setup).unwrap_or(false);
            let preset = setup
                .preset_id
                .as_ref()
                .and_then(|id| self.with_prompts(|p| p.get(id)).ok());
            // A records analysis (one row per entry) reads page by page, as the job will run it:
            // known by the preset's fields, as `reads_by_page` knows it.
            let records = request.task == Task::Analysis
                && preset
                    .as_ref()
                    .and_then(|p| p.schema.as_ref())
                    .is_some_and(kalamu_core::records::is_records);
            let bibliography = preset
                .as_ref()
                .and_then(|p| p.schema.as_ref())
                .filter(|_| request.task == Task::Analysis)
                .is_some_and(is_bibliography);
            // Each page with the page before, which the engine keeps for records alone, and
            // reads a bibliography's with whatever is asked.
            let page_before = records && (setup.options.page_before || bibliography);
            let keep_layout = request.task == Task::TextCorrection
                && setup.preset_id.as_deref() == Some(kalamu_core::KEEP_LAYOUT_PRESET);
            let with_page = request.task == Task::TextCorrection && setup.options.with_page;
            let reads = Reads {
                cites,
                page_before,
                text_in_pages: bibliography,
                keep_layout,
                with_page,
            };
            let unreadable = self.unreadable_texts(
                &catalog,
                request.task,
                setup,
                cites,
                in_pages,
                &request.sources,
            );
            let sources: Vec<SourceFile> = request
                .sources
                .iter()
                .enumerate()
                .filter(|(at, _)| !unreadable.iter().any(|(u, _)| u == at))
                .map(|(_, s)| s.clone())
                .collect();
            let too_long: Vec<TextTooLong> = unreadable.into_iter().map(|(_, l)| l).collect();
            let read = read_of(&sources);
            let all_pages = read.pages;
            let pages = all_pages.saturating_sub(cached);
            // A quick decision sends its questions with each piece, and no prompt.
            let prompt_chars = match (request.task, setup.options.questions.as_ref()) {
                (Task::QuickDecision, Some(questions)) => {
                    serde_json::to_string(questions).map_or(PROMPT_CHARS, |q| q.len())
                }
                // A model read in blocks is sent the prompt it was trained with, a long one.
                _ if crate::setup::reads_in_blocks(
                    &catalog,
                    request.task,
                    &setup.provider,
                    &setup.model,
                ) =>
                {
                    kalamu_core::page_blocks::SYSTEM_PROMPT.len()
                }
                _ => preset
                    .as_ref()
                    .map_or(PROMPT_CHARS, |p| p.instructions.len()),
            };
            let reasoning = setup.options.reasoning.as_deref();
            // What the set-up reads, the pages already read taken from the cache left out.
            let cited_entries = cited_entries(preset.as_ref());
            let with_page_images = if with_page {
                let page_sources: Vec<SourceFile> = sources
                    .iter()
                    .filter(|s| crate::placed::source_has_pages(s))
                    .cloned()
                    .collect();
                read_of(&page_sources).pages.saturating_sub(cached)
            } else {
                0
            };
            let work = |read: Read, cached: u32| {
                let pages = read.picture_pages.saturating_sub(cached);
                let image_pages = if with_page {
                    with_page_images.min(pages)
                } else {
                    read.image_pages.min(pages)
                };
                kalamu_catalog::Workload {
                    pages,
                    text_chars: read.text_chars,
                    documents: read.documents,
                    audio_minutes: if request.task == Task::QuickDecision {
                        read.audio_minutes
                    } else {
                        minutes
                    },
                    video_minutes: read.video_minutes,
                    prompt_chars,
                    // Pages full of small print hold far more text, and take far more thought,
                    // as the prompt says or their text layer shows.
                    dense: preset.as_ref().is_some_and(|p| p.is_dense()),
                    dense_pages: read.dense_pages.min(pages),
                    image_pages,
                    region: None,
                    cited_entries,
                    reasoning,
                    resolution: setup.options.resolution.as_deref(),
                }
            };
            // Economy mode only where Kalamu sends this model's work as a batch, source by
            // source as the run decides it: the sources whose work is sent at once anyway.
            let batches = self
                .provider(&setup.provider)
                .is_ok_and(|p| p.batches(request.task, &setup.model))
                && request.task != Task::QuickDecision;
            let (in_batches, sent_at_once): (Vec<SourceFile>, Vec<SourceFile>) = sources
                .iter()
                .cloned()
                .partition(|s| in_batch(batches, request.task, s, reads));
            let why_at_once = sent_at_once
                .iter()
                .find_map(|s| at_once(request.task, s, reads))
                .filter(|_| batches && in_batches.is_empty());
            // What the page before adds to each page, sent and written.
            let before = if page_before {
                (
                    context::PAGE_BEFORE_INPUT_TOKENS,
                    context::PAGE_BEFORE_OUTPUT_TOKENS,
                )
            } else {
                (0, 0)
            };
            // What a bibliography's pages write, shared among all those read.
            let listed = |read: &Read| {
                let pages = if bibliography {
                    read.bibliography_pages
                } else {
                    0
                };
                let tokens = u64::from(pages) * u64::from(REFERENCES_OUTPUT_TOKENS_PER_PAGE);
                (tokens / u64::from(read.pages.max(1))) as u32
            };
            let mut before_cost = None;
            let estimate = match catalog.model(&setup.provider, &setup.model) {
                Some(model) if !unknown_length => {
                    let price = |read: Read, cached: u32| {
                        if records {
                            let pages = read.pages.saturating_sub(cached);
                            catalog.estimate_records_with(
                                model,
                                pages,
                                read.image_pages.min(pages),
                                prompt_chars,
                                reasoning,
                                (before.0, before.1 + listed(&read)),
                            )
                        } else {
                            catalog.estimate(model, request.task, &work(read, cached))
                        }
                    };
                    if page_before {
                        let pages = read.pages.saturating_sub(cached);
                        let alone = catalog.estimate_records_with(
                            model,
                            pages,
                            read.image_pages.min(pages),
                            prompt_chars,
                            reasoning,
                            (0, listed(&read)),
                        );
                        before_cost = Some(PageBeforeCost {
                            tokens_per_page: before.0 + before.1,
                            usd: price(read, cached)
                                .usd
                                .zip(alone.usd)
                                .map(|(with, without)| with - without),
                        });
                    }
                    let mut estimate = price(read, cached);
                    if in_batches.is_empty() {
                        estimate.economy_usd = None;
                    } else if !sent_at_once.is_empty() {
                        // Some sources batched, the others sent at once: the discount taken
                        // back on those, priced alone.
                        let alone = price(read_of(&sent_at_once), 0);
                        estimate.economy_usd = estimate
                            .economy_usd
                            .zip(alone.usd)
                            .zip(alone.economy_usd)
                            .map(|((economy, usd), discounted)| economy + usd - discounted);
                    }
                    estimate
                }
                _ => unpriced.clone(),
            };
            // Texts read in parts are priced part by part, and the step after them apart.
            let in_parts = cites
                .then(|| self.in_parts(&catalog, setup, &sources))
                .flatten();
            let model = catalog.model(&setup.provider, &setup.model);
            let parts = in_parts.as_ref().map(|r| r.parts);
            let (estimate, together) = match (in_parts, model) {
                (Some(split), Some(model)) => {
                    // The texts that fit, read whole as any analysis is.
                    let whole = if split.whole.is_empty() {
                        Some(0.0)
                    } else {
                        let whole = read_of(&split.whole);
                        catalog.estimate(model, request.task, &work(whole, 0)).usd
                    };
                    let parts = catalog.estimate_parts(
                        model,
                        split.parts,
                        split.chars,
                        prompt_chars,
                        reasoning,
                        cited_entries,
                    );
                    let usd = whole.zip(parts.usd).map(|(a, b)| a + b);
                    (
                        CostEstimate {
                            usd,
                            economy_usd: None,
                        },
                        Some(catalog.estimate_together(
                            model,
                            split.parts,
                            prompt_chars,
                            reasoning,
                            cited_entries,
                        )),
                    )
                }
                _ => (estimate, None),
            };
            rows.push(EstimateRow {
                provider: setup.provider.clone(),
                model: setup.model.clone(),
                pages,
                estimate,
                merge: false,
                too_long,
                parts,
                at_once: why_at_once,
                page_before: before_cost,
                nothing_to_pay: false,
                pace: None,
            });
            if let Some(estimate) = together {
                rows.push(EstimateRow {
                    provider: setup.provider.clone(),
                    model: setup.model.clone(),
                    pages,
                    estimate,
                    merge: true,
                    too_long: Vec::new(),
                    parts: None,
                    at_once: None,
                    page_before: None,
                    nothing_to_pay: false,
                    pace: None,
                });
            }
            // A table of contents' second step, on its own model and never in a batch.
            if request.task == Task::Contents {
                let merge = setup.merge.clone().unwrap_or_else(|| MergeModel {
                    provider: setup.provider.clone(),
                    model: setup.model.clone(),
                });
                let merge_chars = preset
                    .as_ref()
                    .and_then(|p| p.merge_instructions.as_ref())
                    .map_or(PROMPT_CHARS, String::len);
                let estimate = catalog.model(&merge.provider, &merge.model).map_or_else(
                    || unpriced.clone(),
                    |m| catalog.estimate_merge(m, all_pages, merge_chars),
                );
                rows.push(EstimateRow {
                    provider: merge.provider,
                    model: merge.model,
                    pages: all_pages,
                    estimate,
                    merge: true,
                    too_long: Vec::new(),
                    parts: None,
                    at_once: None,
                    page_before: None,
                    nothing_to_pay: false,
                    pace: None,
                });
            }
        }
        for row in &mut rows {
            row.nothing_to_pay = row.estimate.usd == Some(0.0)
                && self
                    .provider(&row.provider)
                    .is_ok_and(|p| p.reach() == Reach::ThisComputer);
            // How long a page took this model, where its answers kept their timing (#375).
            if !row.merge && matches!(request.task, Task::TextExtraction | Task::Contents) {
                row.pace = self.page_pace(&row.provider, &row.model, request.task);
            }
        }
        let total = |economy: bool| {
            rows.iter().try_fold(0.0, |sum, r| {
                let usd = if economy {
                    r.estimate.economy_usd.or(r.estimate.usd)
                } else {
                    r.estimate.usd
                };
                usd.map(|usd| sum + usd)
            })
        };
        Estimate {
            total_usd: total(false),
            total_economy_usd: total(true),
            rows,
            sample_page_numbers: sampled(request),
            recording_pieces: self.recording_pieces_for(request),
        }
    }
}

#[cfg(test)]
mod prepared_tests {
    use kalamu_core::{Preparation, PreparedPage, Task};

    use super::read_of;

    /// A page split at a fold of its own (#53) is priced as two pages.
    #[test]
    fn a_page_split_by_its_preparation_is_two_pages() {
        let mut photos = kalamu_core::SourceFile::image_document("Box", Vec::new());
        photos.page_count = Some(3);
        let pages = |s: &kalamu_core::SourceFile| {
            let one = std::slice::from_ref(s);
            read_of(Task::TextExtraction, one, None, |s| s.size_bytes).pages
        };
        assert_eq!(pages(&photos), 3);
        photos.prepared = vec![PreparedPage {
            sha256: "aa".into(),
            frame: 1,
            preparation: Preparation {
                fold: Some(4_500),
                ..Preparation::default()
            },
            by_file: false,
        }];
        assert_eq!(pages(&photos), 4);
        photos.split_spreads = true;
        assert_eq!(pages(&photos), 6);
        // A prepared page kept whole (no fold) counts as one page even when spreads are split.
        photos.prepared.push(PreparedPage {
            sha256: "bb".into(),
            frame: 1,
            preparation: Preparation {
                keep_whole: true,
                ..Preparation::default()
            },
            by_file: false,
        });
        assert_eq!(pages(&photos), 5);
    }
}
