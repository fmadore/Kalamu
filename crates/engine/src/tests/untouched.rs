//! The files a run leaves as they are: those of the documents it read nothing of, unless the
//! disk no longer holds what their pieces say (#584).

use super::*;

impl Fixture {
    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn holds(&self, name: &str) -> String {
        std::fs::read_to_string(self.path(name)).unwrap_or_default()
    }

    fn replace(&self, name: &str, bytes: impl AsRef<[u8]>) {
        std::fs::write(self.path(name), bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
    }

    /// A job of three documents, all of them read and written but the second page of `report`,
    /// which failed.
    async fn one_page_short(&self) -> Job {
        self.fake.fail(2, vec![ProviderError::blocked("refused")]);
        let sources = [("letter.pdf", 1), ("report.pdf", 2), ("sermon.pdf", 1)]
            .map(|(name, pages)| self.pdf(name, pages));
        let job = self.new_job(sources.into(), &["fake-model"]);
        let (status, written) = self.wrote(&job, Engine::start).await;
        assert_eq!(status, JobStatus::CompletedWithErrors);
        assert_eq!(written.len(), 9, "{written:?}");
        assert!(self.holds("report.txt").contains("[Not read: "));
        // The clock moves on before anything else is read.
        tokio::time::sleep(Duration::from_millis(5)).await;
        job
    }

    /// Runs the job as `start` starts it: how it ended, and the files it wrote, by name.
    async fn wrote(
        &self,
        job: &Job,
        start: impl FnOnce(&Arc<Engine>, JobId) -> Result<(), EngineError>,
    ) -> (JobStatus, Vec<String>) {
        let mut events = self.engine.subscribe();
        start(&self.engine, job.id).unwrap_or_else(|e| panic!("{e}"));
        let mut written = Vec::new();
        loop {
            match tokio::time::timeout(Duration::from_secs(10), events.recv()).await {
                Ok(Ok(ProgressEvent::SourceExported { files, .. })) => {
                    let name = |file: &String| Path::new(file).file_name().map(|n| n.to_owned());
                    let names = files.iter().filter_map(name);
                    written.extend(names.map(|n| n.to_string_lossy().into_owned()));
                }
                Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == job.id => {
                    written.sort();
                    return (status, written);
                }
                Ok(Ok(_)) => {}
                other => panic!("no JobFinished event: {other:?}"),
            }
        }
    }
}

const REPORT: [&str; 3] = ["report.json", "report.provenance.json", "report.txt"];
const SERMON: [&str; 3] = ["sermon.json", "sermon.provenance.json", "sermon.txt"];

#[tokio::test]
async fn a_page_retried_writes_its_document_alone() {
    let f = fixture();
    let job = f.one_page_short().await;
    // What the researcher made of a finished document's text since.
    f.replace("letter.txt", "as I corrected it in Word");

    let (status, written) = f.wrote(&job, Engine::retry_failed).await;
    assert_eq!(status, JobStatus::Completed);
    assert_eq!(written, REPORT);
    assert!(f.holds("report.txt").contains("fake-model page 2"));
    assert_eq!(f.holds("letter.txt"), "as I corrected it in Word");

    // And with nothing left to read, nothing is written.
    let (status, written) = f.wrote(&job, Engine::start).await;
    assert_eq!(status, JobStatus::Completed);
    assert!(written.is_empty(), "{written:?}");
}

/// A document with nothing left to read is not opened: its original may have been moved since.
#[tokio::test]
async fn a_finished_document_needs_its_original_no_more() {
    let f = fixture();
    let job = f.one_page_short().await;
    for name in ["letter.pdf", "sermon.pdf"] {
        std::fs::remove_file(f.path(name)).unwrap_or_else(|e| panic!("{e}"));
    }
    let (status, written) = f.wrote(&job, Engine::retry_failed).await;
    assert_eq!(status, JobStatus::Completed);
    assert_eq!(written, REPORT);
    assert!(
        f.engine
            .job(job.id)
            .is_ok_and(|j| j.status == JobStatus::Completed)
    );
}

#[tokio::test]
async fn a_document_whose_files_are_not_right_is_written_again() {
    let f = fixture();
    let job = f.one_page_short().await;
    let (_, written) = f.wrote(&job, Engine::retry_failed).await;
    assert_eq!(written, REPORT);
    let (setup, sermon) = (job.setups[0].id, job.sources[2].id);

    // One of its files is gone.
    std::fs::remove_file(f.path("sermon.json")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.wrote(&job, Engine::start).await.1, SERMON);

    // Its record is, or was written before a record listed its files.
    std::fs::remove_file(f.path("sermon.provenance.json")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.wrote(&job, Engine::start).await.1, SERMON);
    let record = f.holds("sermon.provenance.json");
    let mut record: serde_json::Value = serde_json::from_str(&record).unwrap_or_default();
    record.as_object_mut().and_then(|r| r.remove("files"));
    f.replace("sermon.provenance.json", record.to_string());
    assert_eq!(f.wrote(&job, Engine::start).await.1, SERMON);

    // A format could not be written.
    f.store
        .set_unwritten(job.id, setup, sermon, Some("the folder is full"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.wrote(&job, Engine::start).await.1, SERMON);

    // A correction waits to be written.
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: setup,
            source_id: sermon,
            index: 0,
            text: Some("The sermon, corrected.".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.wrote(&job, Engine::start).await.1, SERMON);
    assert!(f.holds("sermon.txt").contains("The sermon, corrected."));

    // Each was put right once.
    assert!(f.wrote(&job, Engine::start).await.1.is_empty());
}

/// Kalamu closed between a document's last page and its files: the next run writes them, even
/// when what their record says of the document was written again meanwhile.
#[tokio::test]
async fn pages_read_just_before_a_crash_reach_the_files_at_the_next_run() {
    let f = fixture();
    let job = f.one_page_short().await;
    let before = REPORT.map(|name| (name, std::fs::read(f.path(name)).unwrap_or_default()));
    let (_, written) = f.wrote(&job, Engine::retry_failed).await;
    assert_eq!(written, REPORT);
    for (name, bytes) in before {
        f.replace(name, bytes);
    }
    assert!(f.holds("report.txt").contains("[Not read: "));

    let told = f.engine.rewrite_provenance(job.id, job.sources[1].id);
    assert_eq!(told.map(|files| files.len()).ok(), Some(2));
    let (status, written) = f.wrote(&job, Engine::start).await;
    assert_eq!(status, JobStatus::Completed);
    assert_eq!(written, REPORT);
    assert!(f.holds("report.txt").contains("fake-model page 2"));
}
