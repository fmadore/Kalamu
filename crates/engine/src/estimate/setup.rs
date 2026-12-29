//! One set-up of a job priced: how it reads the sources, what that costs at each pace, its texts
//! read in parts, and the row of the step after its own where it has one.

use kalamu_catalog::{
    Catalog, CostEstimate, ModelInfo, REFERENCES_OUTPUT_TOKENS_PER_PAGE, Workload,
};
use kalamu_core::bibliography::is_bibliography;
use kalamu_core::records::context;
use kalamu_core::{InputKind, MergeModel, SourceFile, Task};
use kalamu_prompts::Preset;

use super::read::{Read, read_of};
use super::{EstimateRequest, EstimateRow, PageBeforeCost};
use crate::batched::{Reads, at_once, in_batch};
use crate::{Engine, SetupRequest};

/// Instructions assumed for a preset that cannot be found.
const PROMPT_CHARS: usize = 2_000;
/// No price: the catalogue has none, or a length is not known.
const UNPRICED: CostEstimate = CostEstimate {
    usd: None,
    economy_usd: None,
};

/// What every set-up of a job is priced against.
pub(super) struct JobRead<'a> {
    catalog: &'a Catalog,
    request: &'a EstimateRequest,
    /// Of the pages, those already read under the same key, taken from the cache at no cost.
    cached: u32,
    /// Every text is read page by page, a set-up of the job reading bibliographies.
    in_pages: bool,
    /// The minutes of the recordings and videos whose length is known.
    minutes: f64,
    /// A length is not known. A YouTube video's is only once the provider has read it, and a
    /// recording's or a video's file whose length could not be read is priced at none rather
    /// than at no minutes: an estimate of nothing would let it pass any limit on spending.
    unknown_length: bool,
}

/// A set-up as it is priced.
struct SetupPriced<'a> {
    engine: &'a Engine,
    job: &'a JobRead<'a>,
    setup: &'a SetupRequest,
    /// The prompt it names, where it names one there is.
    preset: Option<Preset>,
    /// A records analysis (one row per entry) reads page by page, as the job will run it: known
    /// by the preset's fields, as `reads_by_page` knows it.
    records: bool,
    bibliography: bool,
    reads: Reads,
    /// The instructions sent with each page or text.
    prompt_chars: usize,
    cited_entries: u32,
    /// For a correction sent with the page, the pages that have a picture to send.
    with_page_images: u32,
}

/// The texts of a cited analysis some of which are too long for its model: how many parts those
/// are read in, the characters the parts send, and the sources read whole.
struct InParts<'a> {
    parts: u32,
    chars: u64,
    whole: Vec<&'a SourceFile>,
}

impl<'a> JobRead<'a> {
    pub(super) fn of(
        engine: &Engine,
        catalog: &'a Catalog,
        request: &'a EstimateRequest,
        cached: u32,
    ) -> Self {
        let recorded = |s: &SourceFile| matches!(s.kind, InputKind::Audio | InputKind::Video);
        let known = request.sources.iter().filter_map(|s| s.duration_ms);
        Self {
            catalog,
            request,
            cached,
            in_pages: engine.reads_references(request.task, &request.setups),
            minutes: known.map(|ms| ms as f64 / 60_000.0).sum(),
            unknown_length: request
                .sources
                .iter()
                .any(|s| s.kind == InputKind::YouTube || (recorded(s) && s.duration_ms.is_none())),
        }
    }
}

impl Engine {
    /// A set-up's rows: its own, then that of the step after it where it has one, a table of
    /// contents' or the one that brings a long text's parts together.
    pub(super) fn rows_of(&self, job: &JobRead<'_>, setup: &SetupRequest) -> Vec<EstimateRow> {
        SetupPriced::of(self, job, setup).rows()
    }

    /// How a cited set-up would read its text sources, when some are read in parts; `None` when
    /// every text is read whole.
    fn in_parts<'a>(&self, model: &ModelInfo, sources: &[&'a SourceFile]) -> Option<InParts<'a>> {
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
                        .flat_map(|&(first, last)| &sizes[first as usize - 1..last as usize])
                        .map(|&size| u64::from(size))
                        .sum::<u64>();
                    Some((plan.len() as u32, chars))
                });
            match parts {
                Some((parts, chars)) => {
                    read.parts += parts;
                    read.chars += chars;
                }
                None => read.whole.push(source),
            }
        }
        (read.parts > 0).then_some(read)
    }
}

impl<'a> SetupPriced<'a> {
    fn of(engine: &'a Engine, job: &'a JobRead<'a>, setup: &'a SetupRequest) -> Self {
        let task = job.request.task;
        let preset = setup
            .preset_id
            .as_ref()
            .and_then(|id| engine.with_prompts(|p| p.get(id)).ok());
        let schema = preset
            .as_ref()
            .and_then(|p| p.schema.as_ref())
            .filter(|_| task == Task::Analysis);
        let records = schema.is_some_and(kalamu_core::records::is_records);
        let bibliography = schema.is_some_and(is_bibliography);
        let corrects = task == Task::TextCorrection;
        let reads = Reads {
            cites: engine.request_cites(task, setup).unwrap_or(false),
            // Each page with the page before, which the engine keeps for records alone, and
            // reads a bibliography's with whatever is asked.
            page_before: records && (setup.options.page_before || bibliography),
            text_in_pages: bibliography,
            keep_layout: corrects
                && setup.preset_id.as_deref() == Some(kalamu_core::KEEP_LAYOUT_PRESET),
            with_page: corrects && setup.options.with_page,
        };
        // A quick decision sends its questions with each piece, and no prompt.
        let prompt_chars = match (task, setup.options.questions.as_ref()) {
            (Task::QuickDecision, Some(questions)) => {
                serde_json::to_string(questions).map_or(PROMPT_CHARS, |q| q.len())
            }
            // A model read in blocks is sent the prompt it was trained with, a long one.
            _ if crate::setup::reads_in_blocks(
                job.catalog,
                task,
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
        let cited_entries = cited_entries(preset.as_ref());
        let mut priced = Self {
            engine,
            job,
            setup,
            preset,
            records,
            bibliography,
            reads,
            prompt_chars,
            cited_entries,
            with_page_images: 0,
        };
        if reads.with_page {
            let sources = job.request.sources.iter();
            let with_pages = sources.filter(|s| crate::placed::source_has_pages(s));
            priced.with_page_images = priced.read_of(with_pages).pages.saturating_sub(job.cached);
        }
        priced
    }

    fn rows(&self) -> Vec<EstimateRow> {
        let (job, setup, task) = (self.job, self.setup, self.job.request.task);
        // An analysis's texts its model cannot read (a cited one's even in parts) are left out
        // of the price, as a job that leaves them out would cost.
        let unreadable = self.engine.unreadable_texts(
            job.catalog,
            task,
            setup,
            self.reads.cites,
            job.in_pages,
            &job.request.sources,
        );
        let sources: Vec<&SourceFile> = job
            .request
            .sources
            .iter()
            .enumerate()
            .filter(|(at, _)| !unreadable.iter().any(|(u, _)| u == at))
            .map(|(_, s)| s)
            .collect();
        let read = self.read_of(sources.iter().copied());
        // Economy mode only where Kalamu sends this model's work as a batch, source by source
        // as the run decides it: the sources whose work is sent at once anyway.
        let batches = task != Task::QuickDecision
            && self
                .engine
                .provider(&setup.provider)
                .is_ok_and(|p| p.batches(task, &setup.model));
        let (batched, sent_at_once): (Vec<&SourceFile>, Vec<&SourceFile>) = sources
            .iter()
            .partition(|s| in_batch(batches, task, s, self.reads));

        let row = |estimate| {
            let pages = read.pages.saturating_sub(job.cached);
            EstimateRow::of(&setup.provider, &setup.model, pages, estimate)
        };
        let model = job.catalog.model(&setup.provider, &setup.model);
        let mut own = row(UNPRICED);
        own.too_long = unreadable.into_iter().map(|(_, long)| long).collect();
        own.at_once = sent_at_once
            .iter()
            .find_map(|s| at_once(task, s, self.reads))
            .filter(|_| batches && batched.is_empty());
        if let Some(model) = model.filter(|_| !job.unknown_length) {
            own.page_before = self.page_before(model, read);
            own.estimate = self.price(model, read, job.cached);
            if batched.is_empty() {
                own.estimate.economy_usd = None;
            } else if !sent_at_once.is_empty() {
                // Some sources batched, the others sent at once: the discount taken back on
                // those, priced alone.
                let alone = self.price(model, self.read_of(sent_at_once), 0);
                own.estimate.economy_usd = own
                    .estimate
                    .economy_usd
                    .zip(alone.usd)
                    .zip(alone.economy_usd)
                    .map(|((economy, usd), discounted)| economy + usd - discounted);
            }
        }
        // Texts read in parts are priced part by part, and the step after them apart.
        let split = model
            .filter(|_| self.reads.cites)
            .and_then(|model| Some((model, self.engine.in_parts(model, &sources)?)));
        let mut rows = Vec::with_capacity(2);
        if let Some((model, split)) = split {
            own.parts = Some(split.parts);
            own.estimate = self.parts_priced(model, &split);
            let mut together = row(job.catalog.estimate_together(
                model,
                split.parts,
                self.prompt_chars,
                self.reasoning(),
                self.cited_entries,
            ));
            together.merge = true;
            rows.extend([own, together]);
        } else {
            rows.push(own);
        }
        if task == Task::Contents {
            rows.push(self.combined(read.pages));
        }
        rows
    }

    fn reasoning(&self) -> Option<&'a str> {
        self.setup.options.reasoning.as_deref()
    }

    /// What `sources` give this job to read, each up to the sample's pages.
    fn read_of<'s>(&self, sources: impl IntoIterator<Item = &'s SourceFile>) -> Read {
        let request = self.job.request;
        read_of(request.task, sources, request.sample_pages, |s| {
            self.engine.facts.text_bytes(s)
        })
    }

    /// The price of what was read, `cached` of its pages left out.
    fn price(&self, model: &ModelInfo, read: Read, cached: u32) -> CostEstimate {
        if self.records {
            self.records_priced(model, read, cached, self.page_before_tokens())
        } else {
            let (catalog, task) = (self.job.catalog, self.job.request.task);
            catalog.estimate(model, task, &self.work(read, cached))
        }
    }

    /// What the set-up reads as the catalogue prices it, the pages taken from the cache left
    /// out.
    fn work(&self, read: Read, cached: u32) -> Workload<'a> {
        let pages = read.picture_pages.saturating_sub(cached);
        let pictures = if self.reads.with_page {
            self.with_page_images
        } else {
            read.image_pages
        };
        Workload {
            pages,
            text_chars: read.text_chars,
            documents: read.documents,
            audio_minutes: if self.job.request.task == Task::QuickDecision {
                read.audio_minutes
            } else {
                self.job.minutes
            },
            video_minutes: read.video_minutes,
            prompt_chars: self.prompt_chars,
            // Pages full of small print hold far more text, and take far more thought, as the
            // prompt says or their text layer shows.
            dense: self.preset.as_ref().is_some_and(Preset::is_dense),
            dense_pages: read.dense_pages.min(pages),
            image_pages: pictures.min(pages),
            region: None,
            cited_entries: self.cited_entries,
            reasoning: self.reasoning(),
            resolution: self.setup.options.resolution.as_deref(),
        }
    }

    /// A records analysis's pages, each sending and writing so many tokens `more`, in that
    /// order, beside what a bibliography's pages write, shared among all those read.
    fn records_priced(
        &self,
        model: &ModelInfo,
        read: Read,
        cached: u32,
        more: (u32, u32),
    ) -> CostEstimate {
        let listed = if self.bibliography {
            let tokens =
                u64::from(read.bibliography_pages) * u64::from(REFERENCES_OUTPUT_TOKENS_PER_PAGE);
            (tokens / u64::from(read.pages.max(1))) as u32
        } else {
            0
        };
        let pages = read.pages.saturating_sub(cached);
        self.job.catalog.estimate_records_with(
            model,
            pages,
            read.image_pages.min(pages),
            self.prompt_chars,
            self.reasoning(),
            (more.0, more.1 + listed),
        )
    }

    /// The tokens the page before adds to each page, sent and written.
    fn page_before_tokens(&self) -> (u32, u32) {
        if self.reads.page_before {
            (
                context::PAGE_BEFORE_INPUT_TOKENS,
                context::PAGE_BEFORE_OUTPUT_TOKENS,
            )
        } else {
            (0, 0)
        }
    }

    /// What reading each page with the page before adds to the price, where the set-up does.
    fn page_before(&self, model: &ModelInfo, read: Read) -> Option<PageBeforeCost> {
        let (sent, written) = self.page_before_tokens();
        self.reads.page_before.then(|| {
            let cached = self.job.cached;
            let with = self.records_priced(model, read, cached, (sent, written));
            let without = self.records_priced(model, read, cached, (0, 0));
            PageBeforeCost {
                tokens_per_page: sent + written,
                usd: with
                    .usd
                    .zip(without.usd)
                    .map(|(with, without)| with - without),
            }
        })
    }

    /// The texts read in parts, and those that fit read whole as any analysis is.
    fn parts_priced(&self, model: &ModelInfo, split: &InParts<'_>) -> CostEstimate {
        let catalog = self.job.catalog;
        let whole = if split.whole.is_empty() {
            Some(0.0)
        } else {
            let whole = self.read_of(split.whole.iter().copied());
            let work = self.work(whole, 0);
            catalog.estimate(model, self.job.request.task, &work).usd
        };
        let parts = catalog.estimate_parts(
            model,
            split.parts,
            split.chars,
            self.prompt_chars,
            self.reasoning(),
            self.cited_entries,
        );
        CostEstimate {
            usd: whole.zip(parts.usd).map(|(a, b)| a + b),
            economy_usd: None,
        }
    }

    /// A table of contents' second step over every page, on its own model and never in a batch.
    fn combined(&self, pages: u32) -> EstimateRow {
        let merge = self.setup.merge.clone().unwrap_or_else(|| MergeModel {
            provider: self.setup.provider.clone(),
            model: self.setup.model.clone(),
        });
        let chars = self
            .preset
            .as_ref()
            .and_then(|p| p.merge_instructions.as_ref())
            .map_or(PROMPT_CHARS, String::len);
        let catalog = self.job.catalog;
        let estimate = catalog
            .model(&merge.provider, &merge.model)
            .map_or(UNPRICED, |m| catalog.estimate_merge(m, pages, chars));
        EstimateRow {
            merge: true,
            ..EstimateRow::of(&merge.provider, &merge.model, pages, estimate)
        }
    }
}

/// An analysis's fields whose entries describe and quote the text (an interview's themes and
/// quotations), each of which makes its answer longer; a screening's passages, quotations
/// alone, do not count.
fn cited_entries(preset: Option<&Preset>) -> u32 {
    use kalamu_core::FieldKind::Cited;
    preset.and_then(|p| p.schema.as_ref()).map_or(0, |schema| {
        schema
            .fields
            .iter()
            .filter(|f| matches!(&f.kind, Cited { fields, .. } if !fields.is_empty()))
            .count() as u32
    })
}
