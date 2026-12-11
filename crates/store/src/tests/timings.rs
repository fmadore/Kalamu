//! How long a model's answers took, read from its results (#375): the newest first, a job's
//! task only, answers kept without a timing passed over.

use kalamu_core::AnswerTiming;

use super::*;

fn timed(total_ms: u64) -> AnswerTiming {
    AnswerTiming {
        total_ms,
        load_ms: 0,
        reading_ms: 0,
        writing_ms: total_ms,
    }
}

fn result(key: &str, model: &str, timing: Option<AnswerTiming>, at: i64) -> StoredResult {
    StoredResult {
        cache_key: key.into(),
        provider: ProviderId::new("own-1"),
        model: model.into(),
        output: ProcessOutput {
            text: "Bamako".into(),
            timing,
            ..ProcessOutput::default()
        },
        request: Vec::new(),
        cost_usd: None,
        duration_ms: 1_200,
        created_at: Timestamp(at),
        read_on: None,
    }
}

#[test]
fn a_model_s_timings_are_read_newest_first_for_the_task_asked() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let mut job = job();
    job.setups[0].provider = ProviderId::new("own-1");
    job.setups[0].model = "gemma3:4b".into();
    store.create_job(&job)?;
    let pieces: Vec<PieceState> = (0..4).map(|i| piece(&job, i, PieceStatus::Done)).collect();
    store.upsert_pieces(&pieces)?;
    store.put_result(&result("key-0", "gemma3:4b", Some(timed(40_000)), 1))?;
    store.put_result(&result("key-1", "gemma3:4b", Some(timed(30_000)), 3))?;
    // Kept before timings were: passed over.
    store.put_result(&result("key-2", "gemma3:4b", None, 4))?;
    store.put_result(&result("key-3", "gemma3:4b", Some(timed(20_000)), 2))?;
    // Another model's, and an answer no job of this task holds.
    store.put_result(&result("other", "gemma3:12b", Some(timed(9_000)), 5))?;
    store.put_result(&result("loose", "gemma3:4b", Some(timed(9_000)), 6))?;

    let provider = ProviderId::new("own-1");
    let read = |task, most| store.answer_timings(&provider, "gemma3:4b", task, most);
    assert_eq!(
        read(Task::TextExtraction, 10)?,
        vec![timed(30_000), timed(20_000), timed(40_000)]
    );
    assert_eq!(read(Task::TextExtraction, 2)?.len(), 2);
    assert!(read(Task::Analysis, 10)?.is_empty());
    assert!(
        store
            .answer_timings(&provider, "qwen3:4b", Task::TextExtraction, 10)?
            .is_empty()
    );
    Ok(())
}

#[test]
fn untimed_text_mentioning_timing_does_not_starve_real_timings() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let mut job = job();
    job.setups[0].provider = ProviderId::new("own-1");
    job.setups[0].model = "gemma3:4b".into();
    store.create_job(&job)?;
    let pieces: Vec<PieceState> = (0..4).map(|i| piece(&job, i, PieceStatus::Done)).collect();
    store.upsert_pieces(&pieces)?;
    store.put_result(&result("key-0", "gemma3:4b", Some(timed(12_000)), 1))?;
    store.put_result(&result("key-1", "gemma3:4b", Some(timed(15_000)), 2))?;
    // Two newer untimed answers whose OCR text literally contains `"timing"`.
    for (idx, at) in [(2, 10), (3, 11)] {
        let mut untimed = result(&format!("key-{idx}"), "gemma3:4b", None, at);
        untimed.output.text = r#"The JSON had a "timing" field in the appendix."#.into();
        store.put_result(&untimed)?;
    }

    let provider = ProviderId::new("own-1");
    assert_eq!(
        store.answer_timings(&provider, "gemma3:4b", Task::TextExtraction, 2)?,
        vec![timed(15_000), timed(12_000)]
    );
    Ok(())
}
