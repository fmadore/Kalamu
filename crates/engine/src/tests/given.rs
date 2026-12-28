//! What a saved pipeline has been given already (#589): known by what each file holds, in the
//! jobs made with it or that ask the same, and through the results Kalamu wrote from them.

use kalamu_core::{ExportFormat, JobId, JobSettings, OutputDestination, Timestamp};
use kalamu_prompts::Pipeline;

use super::*;
use crate::Given;

fn letters(id: &str, model: &str) -> Pipeline {
    Pipeline {
        id: id.into(),
        name: "Letters".into(),
        task: Task::TextExtraction,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: model.into(),
            preset_id: None,
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: JobSettings::default(),
        formats: vec![ExportFormat::Txt],
        destination: OutputDestination::BesideSources,
        updated_at: Timestamp(0),
    }
}

impl Fixture {
    /// The job that has each of these files of the test's folder for `pipeline`.
    fn given(&self, pipeline: &Pipeline, files: &[&str]) -> Vec<Option<Given>> {
        let paths: Vec<String> = files
            .iter()
            .map(|file| self.dir.path().join(file).display().to_string())
            .collect();
        self.engine
            .already_given(pipeline, &paths)
            .unwrap_or_else(|e| panic!("{e}"))
    }

    fn jobs_given(&self, pipeline: &Pipeline, files: &[&str]) -> Vec<Option<JobId>> {
        let given = self.given(pipeline, files);
        given.iter().map(|g| g.as_ref().map(|g| g.job)).collect()
    }

    fn made_with(&self, pipeline: &Pipeline, sources: Vec<SourceFile>) -> Job {
        self.engine
            .create_job(NewJob::from_pipeline(pipeline, sources))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    fn copy(&self, from: &str, to: &str) {
        let at = |name: &str| self.dir.path().join(name);
        std::fs::copy(at(from), at(to)).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// A file renamed, moved or copied is the file it was, and one written over is another.
#[tokio::test]
async fn a_file_is_known_by_what_it_holds() {
    let f = fixture();
    let pipeline = letters("pipeline-1", "fake-model");
    let letter = f.pdf("letter.pdf", 1);
    let job = f.made_with(&pipeline, vec![letter]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    f.copy("letter.pdf", "renamed.pdf");
    f.pdf("other.pdf", 2);
    // As long as the letter, and not the letter.
    let mut same_size = std::fs::read(f.dir.path().join("letter.pdf")).unwrap_or_default();
    if let Some(last) = same_size.last_mut() {
        *last ^= 1;
    }
    std::fs::write(f.dir.path().join("same-size.pdf"), same_size).unwrap_or_else(|e| panic!("{e}"));
    let asked = [
        "letter.pdf",
        "renamed.pdf",
        "other.pdf",
        "same-size.pdf",
        "missing.pdf",
    ];
    assert_eq!(
        f.jobs_given(&pipeline, &asked),
        [Some(job.id), Some(job.id), None, None, None]
    );

    f.pdf("letter.pdf", 3);
    assert_eq!(f.jobs_given(&pipeline, &["letter.pdf"]), [None]);

    f.engine
        .delete_job(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.jobs_given(&pipeline, &["renamed.pdf"]), [None]);
}

/// The pipeline changed since still has the files it was given; another one has not, unless it
/// asks the same of the same model, as a job made in the app does.
#[tokio::test]
async fn a_pipeline_keeps_its_files_when_it_changes() {
    let f = fixture();
    let pipeline = letters("pipeline-1", "fake-model");
    let job = f.made_with(&pipeline, vec![f.pdf("letter.pdf", 1)]);

    let changed = letters("pipeline-1", "other-model");
    assert_eq!(f.jobs_given(&changed, &["letter.pdf"]), [Some(job.id)]);
    let another = letters("pipeline-2", "other-model");
    assert_eq!(f.jobs_given(&another, &["letter.pdf"]), [None]);
    let alike = letters("pipeline-3", "fake-model");
    assert_eq!(f.jobs_given(&alike, &["letter.pdf"]), [Some(job.id)]);

    // Made in the app: the job does not say from which pipeline.
    let by_hand = f.new_job(vec![f.pdf("by-hand.pdf", 2)], &["fake-model"]);
    assert_eq!(by_hand.settings.pipeline, None);
    assert_eq!(
        f.jobs_given(&pipeline, &["by-hand.pdf"]),
        [Some(by_hand.id)]
    );
    assert_eq!(f.jobs_given(&another, &["by-hand.pdf"]), [None]);

    // Another task's job of the same file reads it for something else.
    let mut analysis = letters("pipeline-1", "fake-model");
    analysis.task = Task::TextCorrection;
    assert_eq!(f.jobs_given(&analysis, &["letter.pdf"]), [None]);
}

/// A sample read only its first pages: the file is still to be read. A pipeline that a job was
/// made with says so itself, whatever id its settings came with.
#[test]
fn a_sample_does_not_count_and_the_pipeline_is_its_own() {
    let f = fixture();
    let pipeline = letters("pipeline-1", "fake-model");
    let mut sample = NewJob::from_pipeline(&pipeline, vec![f.pdf("letter.pdf", 5)]);
    assert_eq!(sample.settings.pipeline.as_deref(), Some("pipeline-1"));
    sample.settings.sample_pages = Some(1);
    f.engine
        .create_job(sample)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.jobs_given(&pipeline, &["letter.pdf"]), [None]);

    let mut copied = letters("pipeline-2", "fake-model");
    copied.settings.pipeline = Some("pipeline-1".into());
    let made = NewJob::from_pipeline(&copied, Vec::new());
    assert_eq!(made.settings.pipeline.as_deref(), Some("pipeline-2"));
    copied.id = String::new();
    let made = NewJob::from_pipeline(&copied, Vec::new());
    assert_eq!(made.settings.pipeline, None);
}

/// Of several jobs that have a file, the one that finished with it is named, so that nothing is
/// said to be left to do.
#[tokio::test]
async fn the_job_that_finished_is_the_one_named() {
    let f = fixture();
    let pipeline = letters("pipeline-1", "fake-model");
    let letter = f.pdf("letter.pdf", 1);
    let done = f.made_with(&pipeline, vec![letter.clone()]);
    assert_eq!(f.run(done.id).await, JobStatus::Completed);
    let waiting = f.made_with(&pipeline, vec![letter]);
    let given = f.given(&pipeline, &["letter.pdf"]);
    let named = given[0].as_ref().map(|g| (g.job, g.status));
    assert_eq!(named, Some((done.id, JobStatus::Completed)));

    f.engine
        .delete_job(done.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let given = f.given(&pipeline, &["letter.pdf"]);
    let named = given[0].as_ref().map(|g| (g.job, g.status));
    assert_eq!(named, Some((waiting.id, JobStatus::Pending)));
}

/// The text written from a scan is not new to the pipeline that read the scan, and is to
/// another, which may read it.
#[tokio::test]
async fn a_result_is_not_new_to_the_pipeline_that_read_its_source() {
    let f = fixture();
    let mut pipeline = letters("pipeline-1", "fake-model");
    pipeline.formats.push(ExportFormat::Markdown);
    let job = f.made_with(&pipeline, vec![f.pdf("letter.pdf", 1)]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let given = f.given(&pipeline, &["letter.txt", "letter.md", "notes.txt"]);
    for result in &given[..2] {
        let from = result
            .as_ref()
            .map(|g| (g.job, g.written_from.as_deref().unwrap_or_default()));
        assert_eq!(from, Some((job.id, "letter.pdf")));
    }
    assert_eq!(given[2], None);

    let mut correct = letters("pipeline-2", "fake-model");
    correct.task = Task::TextCorrection;
    assert_eq!(f.jobs_given(&correct, &["letter.txt"]), [None]);
}

/// A job's set-up, made a pipeline for other files (#589), asks what the job asked of its own:
/// the files the job has are known to it, and a sample's few pages are the sample's.
#[tokio::test]
async fn a_job_s_set_up_reads_other_files_as_its_own() {
    let f = fixture();
    let mut asked = letters("pipeline-1", "fake-model");
    asked.settings.line_breaks = Some(kalamu_core::LineBreaks::AsOnPage);
    asked.formats = vec![ExportFormat::Docx, ExportFormat::Txt];
    asked.destination = OutputDestination::Folder(f.dir.path().join("out").display().to_string());
    let mut sample = NewJob::from_pipeline(&asked, vec![f.pdf("letter.pdf", 3)]);
    sample.settings.sample_pages = Some(1);
    let sample = f
        .engine
        .create_job(sample)
        .unwrap_or_else(|e| panic!("{e}"));

    let like = f
        .engine
        .pipeline_of(sample.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((like.id.as_str(), like.name.as_str()), ("", "Letters"));
    assert_eq!(like.settings.sample_pages, None);
    assert_eq!(like.settings.pipeline, None);
    assert_eq!(like.settings.line_breaks, asked.settings.line_breaks);
    assert_eq!(like.formats, asked.formats);
    assert_eq!(like.destination, asked.destination);
    assert_eq!(like.setups[0].preset_id, sample.setups[0].prompt.preset_id);

    let job = f.made_with(&like, vec![f.pdf("letter.pdf", 3), f.pdf("other.pdf", 1)]);
    assert_eq!(job.setups[0].prompt, sample.setups[0].prompt);
    assert_eq!(job.setups[0].options, sample.setups[0].options);
    f.pdf("new.pdf", 2);
    let has = f.jobs_given(&like, &["letter.pdf", "other.pdf", "new.pdf"]);
    assert_eq!(has, [Some(job.id), Some(job.id), None]);
    assert!(f.engine.pipeline_of(JobId::new()).is_err());
}
