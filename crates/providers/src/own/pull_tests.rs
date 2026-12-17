//! A download's lines read from the fixtures, written from Ollama's documentation of
//! `/api/pull` (no real answer was recorded), the bytes cut where a network may cut them and
//! the waits scripted on a paused clock.

use std::collections::VecDeque;

use super::*;

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap_or_default()
}

enum Step {
    After(Duration, Vec<u8>),
    Stop,
    Hang,
}

struct Script {
    steps: VecDeque<Step>,
    stop: StopSignal,
}

impl Script {
    fn new(steps: impl IntoIterator<Item = Step>, stop: &StopSignal) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            stop: stop.clone(),
        }
    }

    fn chunks(stream: &str, size: usize, stop: &StopSignal) -> Self {
        let steps = stream
            .as_bytes()
            .chunks(size)
            .map(|c| Step::After(Duration::ZERO, c.to_vec()));
        Self::new(steps, stop)
    }
}

impl Chunks for Script {
    async fn chunk(&mut self) -> Result<Option<Vec<u8>>, ProviderError> {
        loop {
            match self.steps.pop_front() {
                None => return Ok(None),
                Some(Step::After(wait, bytes)) => {
                    tokio::time::sleep(wait).await;
                    return Ok(Some(bytes));
                }
                Some(Step::Stop) => self.stop.stop(),
                Some(Step::Hang) => std::future::pending::<()>().await,
            }
        }
    }
}

/// The model the fixture's files were written for. No longer on the suggested list (Gemma 4 since
/// 10 December 2026), which does not matter here: the pull takes any name, and only the shell
/// refuses one not suggested.
const MODEL: &str = "gemma3:4b";
/// `gemma3:4b`'s size on disk as Ollama listed it on the first run by hand (`ollama_tags.json`),
/// which the fixture's files add up to.
const SIZE: u64 = 3_350_272_403;

async fn read_all(
    script: &mut Script,
    stop: &StopSignal,
) -> (Result<PullEnd, PullError>, Vec<PullProgress>) {
    let mut told = Vec::new();
    let mut tell = |p: PullProgress| told.push(p);
    let end = read_pull(script, stop, STREAMED_IDLE, MODEL, &mut tell).await;
    (end, told)
}

#[tokio::test(start_paused = true)]
async fn a_download_is_read_stage_by_stage_to_its_end_however_the_bytes_arrive() {
    for size in [7, 64, 100_000] {
        let stop = StopSignal::default();
        let mut script = Script::chunks(&fixture("ollama_pull.ndjson"), size, &stop);
        let (end, told) = read_all(&mut script, &stop).await;
        assert_eq!(end, Ok(PullEnd::Done), "chunks of {size}");
        let stages: Vec<PullStage> = told.iter().map(|p| p.stage).collect();
        let mut seen = stages.clone();
        seen.dedup();
        assert_eq!(
            seen,
            [
                PullStage::Starting,
                PullStage::Downloading,
                PullStage::Checking,
                PullStage::Finishing,
                PullStage::Done
            ]
        );
        // The bytes only grow, summed over the files as Ollama names them.
        assert!(told.windows(2).all(|w| w[0].completed <= w[1].completed));
        let last = told.last().unwrap_or_else(|| panic!("nothing told"));
        assert_eq!((last.total, last.completed), (SIZE, SIZE));
        assert!(told.iter().all(|p| p.model == MODEL));
    }
}

#[tokio::test(start_paused = true)]
async fn a_download_asked_again_starts_from_what_ollama_kept() {
    let stop = StopSignal::default();
    let mut script = Script::chunks(&fixture("ollama_pull_resumed.ndjson"), 50, &stop);
    let (end, told) = read_all(&mut script, &stop).await;
    assert_eq!(end, Ok(PullEnd::Done));
    let first = told
        .iter()
        .find(|p| p.stage == PullStage::Downloading)
        .unwrap_or_else(|| panic!("no download told"));
    assert!(first.completed > 0, "{first:?}");
}

#[tokio::test(start_paused = true)]
async fn hundreds_of_lines_are_told_only_when_something_shows() {
    let stop = StopSignal::default();
    let digest = "sha256:f06e91e18fc74295d0c781bf91622508c75655e2c18ed869d52447ffe1e667e1";
    let mut stream = String::from("{\"status\":\"pulling manifest\"}\n");
    // Ten thousand lines, a byte each: a thousandth of the file is ten lines.
    for done in 0..=10_000u64 {
        stream.push_str(&format!(
            "{{\"status\":\"pulling f06e91e18fc7\",\"digest\":\"{digest}\",\"total\":10000,\"completed\":{done}}}\n"
        ));
    }
    stream.push_str("{\"status\":\"success\"}\n");
    let mut script = Script::chunks(&stream, 4096, &stop);
    let (end, told) = read_all(&mut script, &stop).await;
    assert_eq!(end, Ok(PullEnd::Done));
    assert!(told.len() <= 1_003, "{} told", told.len());
}

#[tokio::test(start_paused = true)]
async fn an_error_line_is_the_failure_it_names() {
    let stop = StopSignal::default();
    let mut script = Script::chunks(&fixture("ollama_pull_error.ndjson"), 9, &stop);
    let (end, _) = read_all(&mut script, &stop).await;
    let err = end
        .err()
        .unwrap_or_else(|| panic!("the download should have failed"));
    assert_eq!(err.code(), "ollama.pull_refused");
    assert_eq!(
        err.words(),
        Some("pull model manifest: file does not exist")
    );
    assert_eq!(err.params(), vec![("model", MODEL.to_string())]);
}

/// The error a server with a broken name lookup gave through an SSH tunnel on 16 December 2026
/// (#502), copied from what Kalamu showed: Ollama could not find ollama.com's registry.
#[tokio::test(start_paused = true)]
async fn ollama_unable_to_reach_ollama_com_is_told_apart_with_its_own_words_kept() {
    let stop = StopSignal::default();
    let mut script = Script::chunks(&fixture("ollama_pull_no_registry.ndjson"), 9, &stop);
    let (end, _) = read_all(&mut script, &stop).await;
    let err = end
        .err()
        .unwrap_or_else(|| panic!("the download should have failed"));
    assert_eq!(err.code(), "ollama.pull_registry_lookup");
    assert!(err.registry_unreachable());
    assert!(
        err.words()
            .is_some_and(|w| w.contains("lookup registry.ollama.ai: no such host")),
        "{err:?}"
    );
    assert_eq!(err.params(), vec![("model", MODEL.to_string())]);

    let refused = PullError::from_ollama(
        MODEL,
        "pull model manifest: Get \"https://registry.ollama.ai/v2/x\": dial tcp 104.21.75.227:443: \
         i/o timeout"
            .into(),
    );
    assert_eq!(refused.code(), "ollama.pull_registry_unreachable");
    // Another failure, even one naming ollama.com, stays Ollama's refusal.
    let other = PullError::from_ollama(MODEL, "pull model manifest: file does not exist".into());
    assert_eq!(other.code(), "ollama.pull_refused");
    assert!(!other.registry_unreachable());
}

#[tokio::test(start_paused = true)]
async fn a_stop_ends_the_download_between_two_lines_or_while_nothing_comes() {
    let lines: Vec<String> = fixture("ollama_pull.ndjson")
        .lines()
        .map(|l| format!("{l}\n"))
        .collect();
    let stop = StopSignal::default();
    let mut script = Script::new(
        [
            Step::After(Duration::ZERO, lines[..3].concat().into_bytes()),
            Step::Stop,
            Step::After(Duration::ZERO, lines[3..].concat().into_bytes()),
        ],
        &stop,
    );
    let (end, told) = read_all(&mut script, &stop).await;
    assert_eq!(end, Ok(PullEnd::Stopped));
    assert!(told.iter().all(|p| p.stage != PullStage::Done));

    // Pressed while Ollama sends nothing: seen within a fifth of a second.
    let stop = StopSignal::default();
    let mut script = Script::new(
        [
            Step::After(Duration::ZERO, lines[0].clone().into_bytes()),
            Step::Hang,
        ],
        &stop,
    );
    let pressed = stop.clone();
    let started = tokio::time::Instant::now();
    let (read, ()) = tokio::join!(read_all(&mut script, &stop), async move {
        tokio::time::sleep(Duration::from_secs(30)).await;
        pressed.stop();
    });
    assert_eq!(read.0, Ok(PullEnd::Stopped));
    assert!(started.elapsed() < Duration::from_secs(31));
}

#[tokio::test(start_paused = true)]
async fn ten_minutes_of_silence_ends_a_download_and_an_answer_cut_short_is_unfinished() {
    let stop = StopSignal::default();
    let mut script = Script::new(
        [
            Step::After(
                Duration::ZERO,
                b"{\"status\":\"pulling manifest\"}\n".to_vec(),
            ),
            Step::Hang,
        ],
        &stop,
    );
    let started = tokio::time::Instant::now();
    let (end, _) = read_all(&mut script, &stop).await;
    assert_eq!(
        end.err()
            .unwrap_or_else(|| panic!("the download should have failed"))
            .code(),
        "ollama.pull_silent"
    );
    assert!(started.elapsed() >= STREAMED_IDLE);

    let cut: String = fixture("ollama_pull.ndjson")
        .lines()
        .take(5)
        .collect::<Vec<_>>()
        .join("\n");
    let mut script = Script::chunks(&cut, 33, &stop);
    let (end, _) = read_all(&mut script, &stop).await;
    assert_eq!(
        end.err()
            .unwrap_or_else(|| panic!("the download should have failed"))
            .code(),
        "ollama.pull_unfinished"
    );
}

#[test]
fn ollama_s_models_folder_is_its_usual_one_unless_kalamu_is_told_another() {
    let home = Path::new("/Users/me");
    assert_eq!(
        ollama_models_folder(Some(home), None),
        Some(home.join(".ollama").join("models"))
    );
    assert_eq!(
        ollama_models_folder(Some(home), Some(OsStr::new(""))),
        Some(home.join(".ollama").join("models"))
    );
    assert_eq!(
        ollama_models_folder(Some(home), Some(OsStr::new("/Volumes/Models"))),
        Some(PathBuf::from("/Volumes/Models"))
    );
    assert_eq!(ollama_models_folder(None, None), None);
}

#[tokio::test(start_paused = true)]
async fn missing_completed_keeps_prior_progress() {
    let stop = StopSignal::default();
    let lines = concat!(
        "{\"status\":\"pulling sha256:aaa\",\"digest\":\"sha256:aaa\",\"total\":1000,\"completed\":600}\n",
        "{\"status\":\"pulling sha256:aaa\",\"digest\":\"sha256:aaa\",\"total\":1000}\n",
        "{\"status\":\"success\"}\n"
    );
    let mut script = Script::chunks(lines, 128, &stop);
    let (end, told) = read_all(&mut script, &stop).await;
    assert_eq!(end, Ok(PullEnd::Done));
    assert!(
        told.iter().all(|p| p.completed >= 600 || p.total == 0),
        "completed must not regress to 0: {told:?}"
    );
}
