//! A search: the results in scope chosen, the index brought up to date with them, the passages
//! holding the words found, and every match placed in the text shown.

use std::collections::{BTreeSet, HashMap, HashSet};

use kalamu_core::contents;
use kalamu_core::{
    DocumentId, Field, FieldKind, Job, JobId, ProjectId, SetupId, SourceId, Task, TiedResult,
    TiedResults,
};

use crate::fold::folded;
use crate::listing::Listing;
use crate::passages::searched;
use crate::terms::{listed, matches, parse};
use crate::{
    Coverage, DocumentHits, Hit, MAX_LISTED, ResultHits, ResultPolicy, ReviewFilter, Search,
    SearchError, SearchRequest, SearchView,
};

/// Whether a task's results are searched.
fn wanted_task(task: Task, request: &SearchRequest) -> bool {
    (task.yields_text() || request.generated) && request.task.is_none_or(|t| t == task)
}

/// Every field an analysis or a table of contents asks for, entries' fields included, by key.
fn field_labels(fields: &[Field], out: &mut HashMap<String, String>) {
    for f in fields {
        out.entry(f.key.clone()).or_insert_with(|| f.label.clone());
        if let FieldKind::Entries { fields } = &f.kind {
            field_labels(fields, out);
        }
    }
}

fn labels(job: &Job, setup: SetupId) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(schema) = job
        .setups
        .iter()
        .find(|s| s.id == setup)
        .and_then(|s| s.prompt.schema.as_ref())
    else {
        return out;
    };
    if job.task == Task::Contents {
        field_labels(&contents::merge_schema(schema).fields, &mut out);
    } else {
        field_labels(&schema.fields, &mut out);
    }
    out
}

/// Titles as a reader sorts them: capitals and accents set aside, then as written.
pub(crate) fn title_key(title: &str) -> (String, String) {
    (folded(title), title.to_string())
}

/// A result searched, with its job and its file's name there.
struct Ranked<'a> {
    result: &'a TiedResult,
    job: &'a Job,
    file_name: &'a str,
}

impl Ranked<'_> {
    /// The result as it is listed, with those of its matches that are.
    fn with(&self, hits: Vec<Hit>) -> ResultHits {
        let (r, job) = (self.result, self.job);
        let setup = job.setups.iter().find(|s| s.id == r.setup_id);
        ResultHits {
            job_id: r.job_id,
            job_name: job.name.clone(),
            setup_id: r.setup_id,
            setup_label: setup.map(|s| s.label.clone()).unwrap_or_default(),
            source_id: r.source_id,
            file_name: self.file_name.to_string(),
            task: job.task,
            preferred: r.preferred,
            generated: !job.task.yields_text(),
            stale: false,
            hits,
        }
    }
}

/// The results in the order their matches are listed: their documents by title, each document's
/// by task and when their job was made, and the files of one job as it holds them, as a document
/// another was merged into may have two.
fn ranked<'a>(
    chosen: &[&'a TiedResult],
    tied: &'a TiedResults,
    titles: &HashMap<DocumentId, &str>,
) -> Vec<Ranked<'a>> {
    let mut by_title: Vec<(&DocumentId, &&str)> = titles.iter().collect();
    by_title.sort_by_cached_key(|(id, title)| (title_key(title), **id));
    let document: HashMap<DocumentId, usize> = by_title
        .into_iter()
        .enumerate()
        .map(|(place, (id, _))| (*id, place))
        .collect();
    let jobs: BTreeSet<JobId> = chosen.iter().map(|c| c.job_id).collect();
    let files: HashMap<(JobId, SourceId), (usize, &str)> = jobs
        .into_iter()
        .filter_map(|id| tied.job(id))
        .flat_map(|job| {
            let named = job.sources.iter().enumerate();
            named.map(|(place, s)| ((job.id, s.id), (place, s.file_name.as_str())))
        })
        .collect();
    let mut out: Vec<(_, Ranked)> = chosen
        .iter()
        .filter_map(|r| {
            let job = tied.job(r.job_id)?;
            let (place, file_name) = files
                .get(&(r.job_id, r.source_id))
                .copied()
                .unwrap_or_default();
            let order = (
                document.get(&r.document_id).copied(),
                Task::ALL.iter().position(|t| *t == job.task),
                job.created_at,
                r.job_id,
                r.setup_id,
                place,
            );
            let ranked = Ranked {
                result: r,
                job,
                file_name,
            };
            Some((order, ranked))
        })
        .collect();
    out.sort_by_key(|(order, _)| *order);
    out.into_iter().map(|(_, ranked)| ranked).collect()
}

impl Search {
    /// Every place the project's documents hold `request.query`, in the text as the researcher
    /// corrected it. `stop` is asked between steps: true when a newer search has begun.
    /// `progress` is told how many pieces of how many have had their text prepared, when any
    /// needed it.
    pub fn search(
        &self,
        project: ProjectId,
        request: &SearchRequest,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<SearchView, SearchError> {
        self.check_project(project)?;
        let query = parse(&request.query, request.mode);
        if query.terms.is_empty() {
            return Err(SearchError::TooShort);
        }
        let documents = self.documents_in(project, request.collection, request.tag.as_deref())?;
        let titles: HashMap<DocumentId, &str> =
            documents.iter().map(|d| (d.id, d.title.as_str())).collect();
        let mut coverage = Coverage {
            documents: documents.len() as u32,
            ..Coverage::default()
        };

        // The results of each document, by task, and the preferred one where it is chosen. A
        // job deleted since it was tied has nothing to search; any other failure is the
        // database's, said as such rather than counted as text not read.
        let tied = TiedResults::read(
            &self.projects.links(project)?,
            &self.projects.preferred(project)?,
            |d| titles.contains_key(&d),
            |id| self.jobs.job(id),
        )
        .map_err(SearchError::Jobs)?;
        let mut chosen: Vec<&TiedResult> = Vec::new();
        let mut without_preference = HashSet::new();
        for ((document, _), results) in tied.by_document_and_task() {
            let results: Vec<&TiedResult> = results
                .into_iter()
                .filter(|r| wanted_task(r.task, request))
                .collect();
            let has_preferred = results.iter().any(|c| c.preferred);
            if request.results == ResultPolicy::Preferred && has_preferred {
                chosen.extend(results.into_iter().filter(|c| c.preferred));
            } else {
                if !has_preferred && results.len() > 1 {
                    without_preference.insert(document);
                }
                chosen.extend(results);
            }
        }
        coverage.without_preference = without_preference.len() as u32;

        // The index brought up to date with every result chosen, job by job.
        let mut wanted: HashMap<JobId, HashSet<(SetupId, SourceId)>> = HashMap::new();
        for c in &chosen {
            wanted
                .entry(c.job_id)
                .or_default()
                .insert((c.setup_id, c.source_id));
        }
        let mut read: HashSet<(JobId, SetupId, SourceId)> = HashSet::new();
        let to_refresh: Vec<(&Job, &HashSet<(SetupId, SourceId)>)> = wanted
            .iter()
            .filter_map(|(id, results)| Some((tied.job(*id)?, results)))
            .collect();
        let refreshed = self.refresh(&to_refresh, stop, progress)?;
        for ((job, results), pieces) in to_refresh.iter().zip(refreshed) {
            for piece in pieces {
                if !results.contains(&(piece.setup_id, piece.source_id))
                    || !searched(job.task, &piece.piece)
                {
                    continue;
                }
                if piece.status.is_finished() {
                    coverage.pieces += 1;
                    read.insert((piece.job_id, piece.setup_id, piece.source_id));
                } else {
                    coverage.pieces_unread += 1;
                }
            }
        }
        let searched_documents: HashSet<DocumentId> = chosen
            .iter()
            .filter(|c| read.contains(&(c.job_id, c.setup_id, c.source_id)))
            .map(|c| c.document_id)
            .collect();
        coverage.searched = searched_documents.len() as u32;
        coverage.unread = coverage.documents - coverage.searched;

        // The results in the order their matches are listed, and those that read each passage.
        let ranked = ranked(&chosen, &tied, &titles);
        let mut by_result: HashMap<(JobId, SetupId, SourceId), Vec<usize>> = HashMap::new();
        for (place, r) in ranked.iter().enumerate() {
            let c = r.result;
            by_result
                .entry((c.job_id, c.setup_id, c.source_id))
                .or_default()
                .push(place);
        }
        let jobs: BTreeSet<JobId> = by_result.keys().map(|(job, _, _)| *job).collect();
        let jobs: Vec<JobId> = jobs.into_iter().collect();

        // The passages holding the words: every match counted, the first ones kept.
        let mut matched = 0usize;
        let mut documents_matched: HashSet<DocumentId> = HashSet::new();
        let mut listing = Listing::new(MAX_LISTED);
        let mut label_cache: HashMap<(JobId, SetupId), HashMap<String, String>> = HashMap::new();
        let mut stopped = false;
        self.index
            .visit(&query.index_terms(), &jobs, &mut |passage| {
                if stop() {
                    stopped = true;
                    return false;
                }
                let k = passage.key;
                let Some(places) = by_result.get(&(k.job_id, k.setup_id, k.source_id)) else {
                    return true;
                };
                let wanted = match request.review {
                    ReviewFilter::Any => true,
                    ReviewFilter::Reviewed => passage.reviewed,
                    ReviewFilter::NotReviewed => !passage.reviewed,
                };
                if !wanted {
                    return true;
                }
                let mut found = matches(&passage, &query, request.mode, request.near);
                if found.is_empty() {
                    return true;
                }
                matched += found.len() * places.len();
                documents_matched.extend(places.iter().map(|p| ranked[*p].result.document_id));
                let places: Vec<usize> = places
                    .iter()
                    .copied()
                    .filter(|place| listing.takes(*place))
                    .collect();
                if let Some(first) = places.first() {
                    let labels = label_cache
                        .entry((k.job_id, k.setup_id))
                        .or_insert_with(|| labels(ranked[*first].job, k.setup_id));
                    found.truncate(MAX_LISTED);
                    let hits = listed(&passage, &query, found, labels);
                    for place in places {
                        listing.add(place, hits.iter().cloned());
                    }
                }
                true
            })?;
        if stopped {
            return Err(SearchError::Stopped);
        }

        let listed = listing.len() as u32;
        let mut documents: Vec<DocumentHits> = Vec::new();
        for (place, hits) in listing.into_results() {
            let result = ranked[place].with(hits);
            let document_id = ranked[place].result.document_id;
            match documents.last_mut() {
                Some(last) if last.document_id == document_id => last.results.push(result),
                _ => documents.push(DocumentHits {
                    document_id,
                    title: titles
                        .get(&document_id)
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                    results: vec![result],
                }),
            }
        }
        Ok(SearchView {
            documents,
            matches: matched as u32,
            documents_matched: documents_matched.len() as u32,
            listed,
            terms: query.terms.into_iter().map(|t| t.typed).collect(),
            ignored: query.ignored,
            coverage,
        })
    }

    /// Prepares the text of every result tied to the project's documents, read or generated,
    /// so that its searches need not: what a search would otherwise do first, done ahead of
    /// it. `stop` and `progress` as for [`Search::search`]. Returns how many pieces it
    /// prepared.
    pub fn prepare(
        &self,
        project: ProjectId,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<u32, SearchError> {
        self.check_project(project)?;
        let tied = TiedResults::read(
            &self.projects.links(project)?,
            &[],
            |_| true,
            |id| self.jobs.job(id),
        )
        .map_err(SearchError::Jobs)?;
        let mut wanted: HashMap<JobId, HashSet<(SetupId, SourceId)>> = HashMap::new();
        for r in tied.all() {
            wanted
                .entry(r.job_id)
                .or_default()
                .insert((r.setup_id, r.source_id));
        }
        let to_refresh: Vec<(&Job, &HashSet<(SetupId, SourceId)>)> = wanted
            .iter()
            .filter_map(|(id, results)| Some((tied.job(*id)?, results)))
            .collect();
        let prepared = std::cell::Cell::new(0);
        self.refresh(&to_refresh, stop, &|done, total| {
            prepared.set(done);
            progress(done, total);
        })?;
        Ok(prepared.get())
    }
}
