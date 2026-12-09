//! A job on Ollama through the real provider, its answers streamed by a stand-in server on this
//! computer: a page paused between two lines of its answer is done again on resume, nothing
//! lost and nothing repeated; a page whose answer repeats itself is stopped, reported as failed
//! with its reason, never kept, and read when its failed pages are retried.

use std::sync::atomic::AtomicBool;

use kalamu_catalog::Catalog;
use kalamu_providers::own::{Dialect, ModelConfig, OwnServer, ServerConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

use super::own::{SERVER, servers};
use super::*;

/// What the stand-in answers, request after request.
#[derive(Clone)]
enum Answer {
    /// A whole answer, its last line included.
    Whole(String),
    /// These lines, then nothing until Kalamu closes the connection.
    Half(String),
}

/// A stand-in Ollama at an address of this computer.
struct StandIn {
    address: String,
    requests: Arc<AtomicUsize>,
    /// The head of a half answer was sent.
    half_sent: Arc<Notify>,
    /// Kalamu closed the connection of a half answer.
    closed: Arc<AtomicBool>,
}

/// Ollama's lines for an answer of `text`, a word a line, and its last line.
fn stream_of(text: &str) -> String {
    let mut lines: String = text
        .split_inclusive(' ')
        .map(|word| {
            format!(
                "{}\n",
                serde_json::json!({
                    "model": "pages-only",
                    "message": { "role": "assistant", "content": word },
                    "done": false,
                })
            )
        })
        .collect();
    lines.push_str(&format!(
        "{}\n",
        serde_json::json!({
            "model": "pages-only",
            "message": { "role": "assistant", "content": "" },
            "done": true, "done_reason": "stop",
            "prompt_eval_count": 1400, "eval_count": 12,
        })
    ));
    lines
}

/// The text of the answer to the `n`th request.
fn letter(n: usize) -> String {
    format!("Lettre {n}, première ligne. Seconde ligne de la lettre {n}.")
}

async fn stand_in(answers: Vec<Answer>) -> StandIn {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let address = format!(
        "http://{}",
        listener.local_addr().unwrap_or_else(|e| panic!("{e}"))
    );
    let s = StandIn {
        address,
        requests: Arc::new(AtomicUsize::new(0)),
        half_sent: Arc::new(Notify::new()),
        closed: Arc::new(AtomicBool::new(false)),
    };
    let (requests, half_sent, closed) = (s.requests.clone(), s.half_sent.clone(), s.closed.clone());
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            if !read_request(&mut socket).await {
                continue;
            }
            let n = requests.fetch_add(1, Ordering::SeqCst) + 1;
            let answer = answers
                .get(n - 1)
                .cloned()
                .unwrap_or_else(|| Answer::Whole(stream_of(&letter(n))));
            match answer {
                Answer::Whole(body) => {
                    let response = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/x-ndjson\r\n\
                         content-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = socket.write_all(response.as_bytes()).await;
                    let _ = socket.shutdown().await;
                }
                Answer::Half(head) => {
                    let response = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/x-ndjson\r\n\
                         transfer-encoding: chunked\r\n\r\n{:x}\r\n{head}\r\n",
                        head.len()
                    );
                    let _ = socket.write_all(response.as_bytes()).await;
                    half_sent.notify_one();
                    let mut buf = [0u8; 1024];
                    if matches!(socket.read(&mut buf).await, Ok(0) | Err(_)) {
                        closed.store(true, Ordering::SeqCst);
                    }
                }
            }
        }
    });
    s
}

/// Reads a request whole, headers and body; `false` when the connection ended first.
async fn read_request(socket: &mut TcpStream) -> bool {
    let mut request = Vec::new();
    let mut buf = [0u8; 16 * 1024];
    loop {
        let n = match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return false,
            Ok(n) => n,
        };
        request.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&request).to_lowercase();
        if let Some(end) = text.find("\r\n\r\n") {
            let length = text
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse::<usize>().ok())
                .unwrap_or(0);
            if request.len() >= end + 4 + length {
                return true;
            }
        }
    }
}

struct Bench {
    engine: Arc<Engine>,
    dir: tempfile::TempDir,
}

fn bench(address: &str) -> Bench {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let ollama = OwnServer::new(
        kalamu_providers::client(),
        ServerConfig {
            id: ProviderId::new(SERVER),
            name: "Office Mac".into(),
            address: address.into(),
            dialect: Dialect::Ollama,
            key: false,
            at_once: 1,
            models: vec![ModelConfig {
                id: "pages-only".into(),
                context: 16_384,
            }],
        },
    );
    let engine = Engine::new(
        store,
        vec![Arc::new(ollama)],
        Catalog::bundled().with_servers(&servers(address)),
        PromptLibrary::in_memory(),
        Arc::new(Keys),
        EngineConfig {
            concurrency: 1,
            max_attempts: 2,
            base_delay: Duration::from_millis(5),
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    Bench { engine, dir }
}

impl Bench {
    fn job(&self, pages: usize) -> Job {
        let path = self.dir.path().join("letters.pdf");
        let bytes = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write pdf"));
        let source = kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"));
        self.engine
            .create_job(NewJob {
                name: "Letters".into(),
                task: Task::TextExtraction,
                sources: vec![source],
                setups: vec![SetupRequest {
                    provider: ProviderId::new(SERVER),
                    model: "pages-only".into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt],
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("create job: {e}"))
    }

    /// Waits for the job started (or retried) before `events` was taken to finish.
    async fn finished(
        &self,
        id: JobId,
        events: &mut tokio::sync::broadcast::Receiver<ProgressEvent>,
    ) -> JobStatus {
        loop {
            match tokio::time::timeout(Duration::from_secs(20), events.recv()).await {
                Ok(Ok(ProgressEvent::JobFinished { job_id, status })) if job_id == id => {
                    return status;
                }
                Ok(Ok(_)) => {}
                other => panic!("no JobFinished event: {other:?}"),
            }
        }
    }

    async fn run(&self, id: JobId) -> JobStatus {
        let mut events = self.engine.subscribe();
        self.engine
            .start(id)
            .unwrap_or_else(|e| panic!("start: {e}"));
        self.finished(id, &mut events).await
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("letters.txt")).unwrap_or_default()
    }
}

#[tokio::test]
async fn a_page_paused_mid_answer_is_read_again_on_resume_nothing_lost_nothing_repeated() {
    // The second request is answered in part: its first words, then nothing.
    let half: String = stream_of("Lettre perdue, première")
        .lines()
        .take(2)
        .map(|l| format!("{l}\n"))
        .collect();
    let server = stand_in(vec![
        Answer::Whole(stream_of(&letter(1))),
        Answer::Half(half),
    ])
    .await;
    let b = bench(&server.address);
    let job = b.job(2);

    let mut events = b.engine.subscribe();
    b.engine
        .start(job.id)
        .unwrap_or_else(|e| panic!("start: {e}"));
    tokio::time::timeout(Duration::from_secs(20), server.half_sent.notified())
        .await
        .unwrap_or_else(|_| panic!("the second page was never answered in part"));
    b.engine.pause(job.id);
    assert_eq!(b.finished(job.id, &mut events).await, JobStatus::Paused);
    // The server was told to stop: the connection is closed.
    tokio::time::timeout(Duration::from_secs(5), async {
        while !server.closed.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the connection was left open"));
    let pieces = b.engine.store.pieces(job.id).unwrap_or_default();
    assert_eq!(count(&pieces, PieceStatus::Done), 1, "{pieces:?}");
    assert_eq!(count(&pieces, PieceStatus::Pending), 1, "{pieces:?}");
    assert_eq!(count(&pieces, PieceStatus::Failed), 0, "{pieces:?}");

    // Resumed: only the stopped page is asked again, and read whole.
    assert_eq!(b.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        server.requests.load(Ordering::SeqCst),
        3,
        "nothing repeated"
    );
    let text = b.text();
    assert!(text.contains(&letter(1)), "{text}");
    assert!(text.contains(&letter(3)), "nothing lost: {text}");
    assert!(
        !text.contains("perdue"),
        "nothing of the answer stopped: {text}"
    );
}

#[tokio::test]
async fn a_page_whose_answer_repeats_itself_fails_saying_so_and_is_read_on_retry() {
    let looping = std::fs::read_to_string(format!(
        "{}/../providers/tests/fixtures/own/ollama_stream_loop.ndjson",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("{e}"));
    let server = stand_in(vec![
        Answer::Whole(stream_of(&letter(1))),
        Answer::Whole(looping),
    ])
    .await;
    let b = bench(&server.address);
    let job = b.job(2);
    assert_eq!(b.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(
        server.requests.load(Ordering::SeqCst),
        2,
        "not asked again at once"
    );
    let pieces = b.engine.store.pieces(job.id).unwrap_or_default();
    let failed = pieces
        .iter()
        .find(|p| p.status == PieceStatus::Failed)
        .unwrap_or_else(|| panic!("the looping page was kept: {pieces:?}"));
    let error = failed.error.as_deref().unwrap_or_default();
    assert!(error.contains("same words over and over"), "{error}");
    assert!(error.contains("Retry failed pages"), "{error}");
    let text = b.text();
    assert!(!text.contains("assais"), "nothing of the loop kept: {text}");
    assert!(text.contains("[Not read: "), "{text}");

    // Retried, the page is read.
    let mut events = b.engine.subscribe();
    b.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(b.finished(job.id, &mut events).await, JobStatus::Completed);
    assert_eq!(server.requests.load(Ordering::SeqCst), 3);
    let text = b.text();
    assert!(
        text.contains(&letter(3)) && !text.contains("Not read"),
        "{text}"
    );
}
