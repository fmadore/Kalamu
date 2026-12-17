//! A job on Ollama through the real provider, its answers streamed by a stand-in server on this
//! computer: a page paused between two lines of its answer is waited for, and one then stopped
//! at once is done again on resume, nothing lost and nothing repeated; a page whose answer
//! repeats itself is stopped, reported as failed with its reason, never kept, and read when its
//! failed pages are retried; every page's request reads in the model's one context, its picture
//! no larger than the model's side.

use std::sync::atomic::AtomicBool;

use base64::Engine as _;
use kalamu_catalog::{Catalog, DEFAULT_IMAGE_SIDE};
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
    /// The body of each request, in order.
    bodies: Arc<Mutex<Vec<serde_json::Value>>>,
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
        bodies: Arc::new(Mutex::new(Vec::new())),
        half_sent: Arc::new(Notify::new()),
        closed: Arc::new(AtomicBool::new(false)),
    };
    let (requests, half_sent, closed) = (s.requests.clone(), s.half_sent.clone(), s.closed.clone());
    let bodies = s.bodies.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let Some((line, body)) = read_request(&mut socket).await else {
                continue;
            };
            // What the engine asks of the model at a run's start (#372) is not known here:
            // only the pages' requests are answered and counted.
            if !line.contains("/api/chat") {
                let _ = socket
                    .write_all(
                        b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                    )
                    .await;
                let _ = socket.shutdown().await;
                continue;
            }
            bodies
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(serde_json::from_slice(&body).unwrap_or_default());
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

/// Reads a request whole, headers and body, and returns its first line and its body; none when
/// the connection ended first.
async fn read_request(socket: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    let mut request = Vec::new();
    let mut buf = [0u8; 16 * 1024];
    loop {
        let n = match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return None,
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
                let line = text.lines().next().unwrap_or_default().to_string();
                return Some((line, request.split_off(end + 4)));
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
            another_computer: false,
        },
    );
    let engine = Engine::new(
        store,
        vec![Arc::new(ollama)],
        // The side a model is given by default, so these pages are made smaller as a
        // researcher's are; the other tests' pages go as drawn.
        Catalog::bundled().with_servers(&{
            let mut servers = servers(address);
            for model in &mut servers.servers[0].models {
                model.image_max_side = DEFAULT_IMAGE_SIDE;
            }
            servers
        }),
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
        // Small pages, 1,500 by 2,083 pixels at 300 dpi: just past the model's largest side, so
        // each is made smaller, at a third of what an A4 page takes a debug build.
        let bytes = kalamu_media::sample_pdf(&vec![(360.0, 500.0); pages], false);
        std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write pdf"));
        let source = kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"));
        self.engine
            .create_job(NewJob {
                name: "Letters".into(),
                task: Task::TextExtraction,
                sources: vec![source],
                setups: vec![SetupRequest {
                    question_set: None,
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
async fn a_page_stopped_mid_answer_is_read_again_on_resume_nothing_lost_nothing_repeated() {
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
    // Paused: the answer under way is waited for, the connection left open.
    b.engine.pause(job.id);
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(
        !server.closed.load(Ordering::SeqCst),
        "a pause lets the page finish"
    );
    assert!(b.engine.is_running(job.id));
    // Pause pressed again stops it at once.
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

/// One context for a whole job, and pictures that fit: every page's request carries the
/// model's *Reads up to* and a picture no larger than its largest side (the pages here are
/// drawn 2,083 pixels high), and each result records both.
#[tokio::test]
async fn every_page_is_sent_in_the_model_s_context_and_no_larger_than_its_side() {
    let server = stand_in(Vec::new()).await;
    let b = bench(&server.address);
    let job = b.job(3);
    assert_eq!(b.run(job.id).await, JobStatus::Completed);
    let bodies = server
        .bodies
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert_eq!(bodies.len(), 3);
    for body in &bodies {
        assert_eq!(body["options"]["num_ctx"], serde_json::json!(16_384));
        let picture = body["messages"][1]["images"][0]
            .as_str()
            .unwrap_or_default();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(picture)
            .unwrap_or_else(|e| panic!("{e}"));
        let page = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .unwrap_or_else(|e| panic!("a PNG: {e}"));
        assert_eq!(page.width().max(page.height()), DEFAULT_IMAGE_SIDE);
    }
    let pieces = b.engine.store.pieces(job.id).unwrap_or_default();
    assert_eq!(pieces.len(), 3);
    for piece in &pieces {
        let key = CacheKey(piece.cache_key.clone().unwrap_or_default());
        let result = b
            .engine
            .store
            .cached_result(&key)
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("no result for piece {}", piece.index));
        let setting = |name: &str| {
            result
                .request
                .iter()
                .find(|s| s.name == name)
                .map(|s| s.value.clone())
        };
        assert_eq!(setting("options.num_ctx").as_deref(), Some("16384"));
        assert_eq!(setting("image_max_side").as_deref(), Some("2048"));
    }
}
