//! What a saved pipeline has been given already, for a folder it reads again and again
//! (`kalamu-cli watch`, `run --only-new`, #589): a file is known by what it holds, so one moved
//! or renamed is not read twice, and a result Kalamu wrote from a file the pipeline has is not
//! read as if it were new.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use kalamu_catalog::Catalog;
use kalamu_core::{Job, JobContent, JobId, JobStatus, Setup, SourceFile, StoreError, Timestamp};
use kalamu_prompts::Pipeline;

use crate::compare_with::already_in;
use crate::{Engine, EngineError, written_from};

/// Why a file is not new to a pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Given {
    /// The job that has it: one that finished with it, if any did, else the newest.
    pub job: JobId,
    pub status: JobStatus,
    /// For a result Kalamu wrote, the name of the file it was written from, which is the one the
    /// job has.
    pub written_from: Option<String>,
}

impl Engine {
    /// For each file at `paths` (or video, by its link), why it is not new to `pipeline`; `None`
    /// for one that is, or that cannot be read, which its job says.
    ///
    /// A job has been given a file for this pipeline when it was made with it, whatever was
    /// changed in the pipeline since, or when it asks the same models the same thing (a job
    /// started in the app, or made before a job kept its pipeline). A sample read only some
    /// pages, and does not count; a file read in the pages chosen in it does, those being the
    /// ones wanted of it. A job deleted leaves its files new.
    pub fn already_given(
        &self,
        pipeline: &Pipeline,
        paths: &[String],
    ) -> Result<Vec<Option<Given>>, EngineError> {
        let held = Held::of(self.store.job_contents()?);
        let catalog = self.current_catalog();
        // A pipeline that cannot be made into a job now (its model gone, a prompt deleted) is
        // still known by its id; the job says what is missing.
        let setups = self
            .freeze_setups(
                &catalog,
                pipeline.task,
                &pipeline.settings,
                &pipeline.setups,
            )
            .unwrap_or_default();
        let mut jobs = Jobs {
            engine: self,
            catalog: &catalog,
            pipeline,
            setups,
            known: HashMap::new(),
        };
        paths
            .iter()
            .map(|path| {
                let video = SourceFile::youtube(path).map(|video| video.sha256);
                let path = Path::new(path);
                if let Some(sha256) = video.or_else(|| held.content(path))
                    && let Some(given) = jobs.given(held.jobs(&sha256), None)?
                {
                    return Ok(Some(given));
                }
                match written_from(path) {
                    Some(from) => {
                        let has = held.jobs(&from.sha256);
                        Ok(jobs.given(has, Some(from.file_name))?)
                    }
                    None => Ok(None),
                }
            })
            .collect()
    }
}

/// The files jobs were given, looked up by what they hold.
struct Held {
    jobs: HashMap<String, Vec<JobId>>,
    /// What each file held when it was added, with its size and date then.
    there: HashMap<String, Vec<(u64, i64, String)>>,
    sizes: HashSet<u64>,
}

impl Held {
    fn of(contents: Vec<JobContent>) -> Self {
        let mut held = Self {
            jobs: HashMap::new(),
            there: HashMap::new(),
            sizes: HashSet::new(),
        };
        for content in contents {
            held.sizes.insert(content.size_bytes);
            held.jobs
                .entry(content.sha256.clone())
                .or_default()
                .push(content.job_id);
            if let Some(modified) = content.modified_ms {
                let stood = (content.size_bytes, modified, content.sha256);
                held.there.entry(content.path).or_default().push(stood);
            }
        }
        held
    }

    /// The hash of the file at `path`, when a job may have been given it. A large folder is
    /// looked at each time it is read, so a file is hashed only when it must be: not when no
    /// job has one of its size, nor when it still stands where a job read it, with the size and
    /// date it had then.
    fn content(&self, path: &Path) -> Option<String> {
        let metadata = std::fs::metadata(path).ok()?;
        let size = metadata.len();
        if !self.sizes.contains(&size) {
            return None;
        }
        let as_it_stood = kalamu_media::modified_ms(&metadata).and_then(|modified| {
            let stood = self.there.get(path.to_str()?)?;
            stood
                .iter()
                .find(|(s, m, _)| (*s, *m) == (size, modified))
                .map(|(_, _, sha256)| sha256.clone())
        });
        as_it_stood.or_else(|| kalamu_media::hash_file(path).ok())
    }

    fn jobs(&self, sha256: &str) -> &[JobId] {
        self.jobs.get(sha256).map_or(&[], Vec::as_slice)
    }
}

/// The jobs asked about, each read once: how it stands when it was given its files for the
/// pipeline.
struct Jobs<'a> {
    engine: &'a Engine,
    catalog: &'a Catalog,
    pipeline: &'a Pipeline,
    setups: Vec<Setup>,
    known: HashMap<JobId, Option<(JobStatus, Timestamp)>>,
}

impl Jobs<'_> {
    fn given(
        &mut self,
        jobs: &[JobId],
        written_from: Option<String>,
    ) -> Result<Option<Given>, StoreError> {
        let mut best: Option<(JobId, JobStatus, Timestamp)> = None;
        for id in jobs {
            let Some((status, made)) = self.standing(*id)? else {
                continue;
            };
            let rank = |status: JobStatus, made: Timestamp| (status == JobStatus::Completed, made);
            if best.is_none_or(|(_, s, m)| rank(status, made) > rank(s, m)) {
                best = Some((*id, status, made));
            }
        }
        Ok(best.map(|(job, status, _)| Given {
            job,
            status,
            written_from,
        }))
    }

    fn standing(&mut self, id: JobId) -> Result<Option<(JobStatus, Timestamp)>, StoreError> {
        if let Some(known) = self.known.get(&id) {
            return Ok(*known);
        }
        let standing = match self.engine.store.job(id) {
            Ok(job) => self.is_its(&job).then_some((job.status, job.created_at)),
            // Deleted meanwhile.
            Err(StoreError::NotFound) => None,
            Err(e) => return Err(e),
        };
        self.known.insert(id, standing);
        Ok(standing)
    }

    /// Whether the job reads its files as the pipeline would.
    fn is_its(&self, job: &Job) -> bool {
        let made_with_it = || job.settings.pipeline.as_deref() == Some(self.pipeline.id.as_str());
        let asks_the_same = || {
            !self.setups.is_empty()
                && self
                    .setups
                    .iter()
                    .all(|setup| already_in(self.catalog, job, setup))
        };
        job.task == self.pipeline.task
            && job.settings.sample_pages.is_none()
            && (made_with_it() || asks_the_same())
    }
}
