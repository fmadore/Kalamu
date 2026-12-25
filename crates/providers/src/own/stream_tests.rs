//! Ollama's streams read from the fixtures, the bytes cut where a network may cut them, and
//! the waits scripted on a paused clock: a silence of ten minutes takes no time.

use std::collections::VecDeque;

use kalamu_core::CutReason;

use super::*;
use crate::repetition::MIN_BYTES;

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap_or_default()
}

/// What the scripted server does when asked for its next bytes.
enum Step {
    /// Sends these bytes after this wait.
    After(Duration, Vec<u8>),
    /// The job is stopped (the researcher pressed Pause); the script goes on.
    Stop,
    /// Sends nothing, ever.
    Hang,
}

struct Script {
    steps: VecDeque<Step>,
    stop: StopSignal,
    /// How many times the reader asked for bytes.
    asked: usize,
}

impl Script {
    fn new(steps: impl IntoIterator<Item = Step>, stop: &StopSignal) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            stop: stop.clone(),
            asked: 0,
        }
    }

    /// A stream sent as it is, in chunks of `size` bytes that cut lines anywhere.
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
        self.asked += 1;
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

async fn read_all(script: &mut Script, stop: &StopSignal) -> Ended {
    read(script, stop, STREAMED_IDLE, "Office Mac")
        .await
        .unwrap_or_else(|e| panic!("{e}"))
}

#[tokio::test(start_paused = true)]
async fn a_whole_answer_is_its_content_without_the_thinking() {
    let stop = StopSignal::default();
    let stream = fixture("ollama_stream_page.ndjson");
    // Cut every 7 bytes: lines and characters arrive in pieces.
    let Ended::Done { content, last, .. } =
        read_all(&mut Script::chunks(&stream, 7, &stop), &stop).await
    else {
        panic!("not done");
    };
    assert_eq!(content, "Bamako, le 3 mai 1957\n\nMonsieur le Gouverneur,");
    let out = ollama::parse(&content, &last, "Office Mac").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, content);
    assert!(!out.truncated);
    assert_eq!((out.usage.input_tokens, out.usage.output_tokens), (812, 21));
}

#[tokio::test(start_paused = true)]
async fn an_answer_cut_at_its_length_is_marked_cut_off() {
    let stop = StopSignal::default();
    let stream = fixture("ollama_stream_length.ndjson");
    let Ended::Done { content, last, .. } =
        read_all(&mut Script::chunks(&stream, 64, &stop), &stop).await
    else {
        panic!("not done");
    };
    let out = ollama::parse(&content, &last, "Office Mac").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bamako, le 3 mai 1957\n\nMonsieur le");
    assert!(out.truncated);
    assert_eq!(out.cut_reason, CutReason::Limit);
}

#[tokio::test(start_paused = true)]
async fn an_error_line_ends_the_answer_with_its_words() {
    let stop = StopSignal::default();
    let stream = fixture("ollama_stream_error.ndjson");
    let ended = read_all(&mut Script::chunks(&stream, 50, &stop), &stop).await;
    assert!(
        matches!(&ended, Ended::Error(words) if words.starts_with("model runner has unexpectedly stopped")),
        "{ended:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_stream_gone_silent_ends_after_ten_minutes_not_before() {
    let stop = StopSignal::default();
    let stream = fixture("ollama_stream_page.ndjson");
    let first = stream.lines().next().unwrap_or_default();
    // A model being loaded sends nothing for nine minutes: still waited for.
    let mut slow = Script::new(
        [
            Step::After(Duration::from_secs(9 * 60), stream.as_bytes().to_vec()),
            Step::Hang,
        ],
        &stop,
    );
    assert!(matches!(
        read_all(&mut slow, &stop).await,
        Ended::Done { .. }
    ));

    let started = Instant::now();
    let mut silent = Script::new(
        [
            Step::After(Duration::ZERO, format!("{first}\n").into_bytes()),
            Step::Hang,
        ],
        &stop,
    );
    assert!(matches!(read_all(&mut silent, &stop).await, Ended::Silent));
    assert_eq!(started.elapsed().as_secs(), STREAMED_IDLE.as_secs());
}

#[tokio::test(start_paused = true)]
async fn a_stop_between_two_lines_ends_the_reading_at_once() {
    let stop = StopSignal::default();
    let stream = fixture("ollama_stream_page.ndjson");
    let mut lines = stream.lines().map(|l| format!("{l}\n").into_bytes());
    let (Some(first), Some(second)) = (lines.next(), lines.next()) else {
        panic!("a short fixture");
    };
    let rest: Vec<u8> = lines.flatten().collect();
    // Paused after the first line arrived, the second already on its way.
    let mut script = Script::new(
        [
            Step::After(Duration::from_millis(10), first.clone()),
            Step::Stop,
            Step::After(Duration::from_millis(10), second),
            Step::After(Duration::from_millis(10), rest),
        ],
        &stop,
    );
    assert!(matches!(read_all(&mut script, &stop).await, Ended::Stopped));
    assert_eq!(script.asked, 2, "the rest of the answer is never asked for");
    assert_eq!(script.steps.len(), 1);

    // Paused while the server sends nothing: seen within a fifth of a second.
    let stop = StopSignal::default();
    let mut script = Script::new(
        [Step::After(Duration::ZERO, first), Step::Stop, Step::Hang],
        &stop,
    );
    let started = Instant::now();
    assert!(matches!(read_all(&mut script, &stop).await, Ended::Stopped));
    assert!(started.elapsed() <= STOP_CHECK);
}

#[tokio::test(start_paused = true)]
async fn the_loop_of_the_first_run_is_stopped_before_its_end() {
    let stop = StopSignal::default();
    let stream = fixture("ollama_stream_loop.ndjson");
    let total = stream.lines().count();
    let mut script = Script::new(
        stream
            .lines()
            .map(|l| Step::After(Duration::from_millis(100), format!("{l}\n").into_bytes())),
        &stop,
    );
    let ended = read_all(&mut script, &stop).await;
    let Ended::Looping { found, lines } = ended else {
        panic!("{ended:?}");
    };
    // Found in whatever phase the last line left it.
    assert_eq!(found.stretch.len(), 9);
    assert!("\"assais. \"assais. ".contains(&found.stretch), "{found:?}");
    assert!(script.asked < total, "stopped before the last line");
    assert!(
        lines as usize * 4 >= MIN_BYTES && (lines as usize) < total,
        "{lines}"
    );
    assert!(script.steps.len() > 10, "{} lines left", script.steps.len());
}

#[tokio::test(start_paused = true)]
async fn a_line_cut_short_at_the_end_or_an_answer_without_its_end_are_told_apart() {
    let stop = StopSignal::default();
    let stream = fixture("ollama_stream_page.ndjson");
    // The last line without its line break is still the last line.
    let trimmed = stream.trim_end();
    assert!(matches!(
        read_all(&mut Script::chunks(trimmed, 100, &stop), &stop).await,
        Ended::Done { .. }
    ));
    // Without it, the answer is unfinished.
    let unfinished: String = stream
        .lines()
        .filter(|l| !l.contains("\"done\":true"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(matches!(
        read_all(&mut Script::chunks(&unfinished, 100, &stop), &stop).await,
        Ended::Unfinished
    ));
    // A line that is not JSON is said to be.
    let err = read(
        &mut Script::chunks("{\"model\":\n", 100, &stop),
        &stop,
        STREAMED_IDLE,
        "Office Mac",
    )
    .await;
    assert!(
        matches!(&err, Err(ProviderError::Other(m)) if m.starts_with("Office Mac sent a line")),
        "{err:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn thinking_loops_and_buffered_whole_loops_are_stopped() {
    let stop = StopSignal::default();
    let repeated = "Wait let me think. ".repeat(220);
    // Streamed thinking-only loop: stopped before done.
    let ndjson: String = (0..220)
        .map(|_| {
            "{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"thinking\":\"Wait let me think. \"},\"done\":false}\n"
        })
        .collect();
    let ended = read_all(&mut Script::chunks(&ndjson, 80, &stop), &stop).await;
    assert!(matches!(ended, Ended::Looping { .. }), "{ended:?}");

    // Buffered whole response with `done: true` still catches repetition.
    let whole = serde_json::json!({
        "message": { "role": "assistant", "content": repeated },
        "done": true
    })
    .to_string();
    let ended = read_whole(&mut Script::chunks(&whole, 256, &stop), &stop, "Office Mac")
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(ended, Ended::Looping { .. }), "{ended:?}");
}
