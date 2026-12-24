//! Answers streamed, and what is made of one that is billed: kept when the connection is lost
//! after the provider said it was finished, counted when nothing of it can be kept.

use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, PreparedInput, ProcessOutput, ProcessRequest, Provider,
    ProviderError, SetupOptions, StopSignal, Task, Tuning, YOUTUBE_LINK,
};
use kalamu_providers::{Anthropic, Gemini, Mistral, OpenAi, client};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CLAUDE: &str = concat!(
    "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-opus-5-5\",\"content\":[],\"usage\":{\"input_tokens\":80,\"output_tokens\":1}}}\n\n",
    "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Bamako, 1958.\"}}\n\n",
    "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":5}}\n\n",
    "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
);
const OPENAI: &str = concat!(
    "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"Bamako, 1958.\"}\n\n",
    "event: response.completed\ndata: {\"type\":\"response.completed\",\"response\":{\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"content\":[{\"type\":\"output_text\",\"text\":\"Bamako, 1958.\"}]}],\"usage\":{\"input_tokens\":80,\"output_tokens\":5}}}\n\n",
);
const GEMINI: &str = concat!(
    "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Bamako, \"}]}}]}\n\n",
    "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"1958.\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":80,\"candidatesTokenCount\":5}}\n\n",
);
const MISTRAL: &str = concat!(
    "data: {\"model\":\"mistral-large-4-0\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Bamako, \"},\"finish_reason\":null}]}\n\n",
    "data: {\"model\":\"mistral-large-4-0\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"1958.\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":80,\"completion_tokens\":5,\"total_tokens\":85}}\n\n",
);

fn page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/jpeg".into(),
        bytes: vec![0xff, 0xd8, 0xff].into(),
        file_name: "lettre-p1.jpg".into(),
    }
}

/// What `provider` makes of a page asked of it.
async fn read(
    provider: &dyn Provider,
    input: &PreparedInput,
) -> Result<ProcessOutput, ProviderError> {
    let (languages, options) = (LanguageChoice::Auto, SetupOptions::default());
    let (tuning, stop) = (Tuning::default(), StopSignal::default());
    let request = ProcessRequest {
        task: Task::TextExtraction,
        model: "a-model",
        prompt: "Transcribe the page.",
        user_prompt: "Extract all the text.",
        input,
        languages: &languages,
        options: &options,
        tuning: &tuning,
        analysis: None,
        questions: None,
        stop: &stop,
    };
    provider.process(&ApiKey::new("k"), request).await
}

/// An address that streams `events` in answer to any request, then drops the connection without
/// ending the answer.
async fn dropped_after(events: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let address = listener.local_addr().unwrap_or_else(|e| panic!("{e}"));
    tokio::spawn(async move {
        let Ok((mut socket, _)) = listener.accept().await else {
            return;
        };
        // The whole request read first: closed on bytes unread, the connection would be reset and
        // the answer thrown away with it.
        let mut request = Vec::new();
        let mut buffer = [0_u8; 16 * 1024];
        loop {
            let n = socket.read(&mut buffer).await.unwrap_or(0);
            request.extend_from_slice(&buffer[..n]);
            if n == 0 || whole(&request) {
                break;
            }
        }
        let answer = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n{:x}\r\n{events}\r\n",
            events.len()
        );
        let _ = socket.write_all(answer.as_bytes()).await;
        let _ = socket.shutdown().await;
    });
    format!("http://{address}")
}

/// Whether a request's body has arrived in full.
fn whole(request: &[u8]) -> bool {
    let text = String::from_utf8_lossy(request);
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return false;
    };
    let length = head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length")
            .then(|| value.trim().parse::<usize>().ok())?
    });
    body.len() >= length.unwrap_or(0)
}

type Maker = fn(&str) -> Box<dyn Provider>;

/// The four that stream, with what each sends for the same answer.
fn streaming() -> [(&'static str, Maker, &'static str); 4] {
    [
        (
            "Claude",
            |url| Box::new(Anthropic::with_base_url(client(), url)),
            CLAUDE,
        ),
        (
            "OpenAI",
            |url| Box::new(OpenAi::with_base_url(client(), url)),
            OPENAI,
        ),
        (
            "Gemini",
            |url| Box::new(Gemini::with_base_url(client(), url)),
            GEMINI,
        ),
        (
            "Mistral",
            |url| Box::new(Mistral::with_base_url(client(), url)),
            MISTRAL,
        ),
    ]
}

/// The provider has said that its answer is finished, and bills it: the answer is kept though the
/// connection is lost before the stream's own end, even part-way through one more event.
#[tokio::test]
async fn an_answer_finished_before_the_connection_dropped_is_kept() {
    for (name, make, events) in streaming() {
        for after in ["", "data: {\"half\":"] {
            let url = dropped_after(format!("{events}{after}")).await;
            let out = read(make(&url).as_ref(), &page()).await;
            let out = out.unwrap_or_else(|e| panic!("{name}, then {after:?}: {e:?}"));
            assert_eq!(out.text, "Bamako, 1958.", "{name}");
            assert_eq!(
                (out.usage.input_tokens, out.usage.output_tokens),
                (80, 5),
                "{name}"
            );
        }
    }
}

/// The same connection lost before the answer was finished: tried again, never kept as if whole.
#[tokio::test]
async fn an_answer_cut_by_the_connection_is_not_kept() {
    for (name, make, events) in streaming() {
        let last = events.trim_end().rfind("\n\n").unwrap_or_default();
        let url = dropped_after(events[..last + 2].to_string()).await;
        let out = read(make(&url).as_ref(), &page()).await;
        assert!(
            matches!(&out, Err(e) if e.is_retryable()),
            "{name}: {out:?}"
        );
    }
}

/// Mistral's chat is asked for a streamed answer, so that a long analysis is not stopped after a
/// quarter of an hour, and it reads as one answered whole.
#[tokio::test]
async fn mistral_streams_its_chat() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(header("accept", "text/event-stream"))
        .and(body_partial_json(serde_json::json!({ "stream": true })))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(format!("{MISTRAL}data: [DONE]\n\n"), "text/event-stream"),
        )
        .expect(1)
        .mount(&server)
        .await;
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let out = read(&mistral, &page())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bamako, 1958.");
    assert_eq!((out.usage.input_tokens, out.usage.output_tokens), (80, 5));
    assert_eq!(out.model_version.as_deref(), Some("mistral-large-4-0"));
}

/// An answer with no text is billed: what it consumed comes with the refusal, for the job's cost
/// to count it, and it is not asked again at once.
#[tokio::test]
async fn an_answer_with_no_text_says_what_it_consumed() {
    let empty = |events: &str| {
        events
            .replace("Bamako, 1958.", "")
            .replace("Bamako, ", "")
            .replace("1958.", "")
    };
    for (name, make, events) in streaming() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200).set_body_raw(empty(events), "text/event-stream"),
            )
            .mount(&server)
            .await;
        let out = read(make(&server.uri()).as_ref(), &page()).await;
        // Gemini's empty answer is kept as a page with no text, its cost with it.
        if let Ok(out) = &out {
            assert_eq!((name, out.text.as_str()), ("Gemini", ""));
            assert_eq!(out.usage.input_tokens, 80);
            continue;
        }
        let err = out.err().unwrap_or(ProviderError::Interrupted);
        assert!(
            matches!(&err, ProviderError::Unusable { reason, .. } if reason.contains("no text")),
            "{name}: {err:?}"
        );
        assert_eq!(
            err.billed().map(|u| (u.input_tokens, u.output_tokens)),
            Some((80, 5)),
            "{name}"
        );
        assert!(!err.is_retryable() && !err.is_fatal_for_job(), "{name}");
    }
}

/// A video too long for one answer is refused after Gemini wrote, and billed, all it could.
#[tokio::test]
async fn a_video_too_long_for_one_answer_says_what_it_consumed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(GEMINI.replace("STOP", "MAX_TOKENS"), "text/event-stream"),
        )
        .mount(&server)
        .await;
    let video = PreparedInput {
        piece: PieceRef::Whole,
        mime: YOUTUBE_LINK.into(),
        bytes: b"https://www.youtube.com/watch?v=abc".to_vec().into(),
        file_name: "video".into(),
    };
    let out = read(&Gemini::with_base_url(client(), &server.uri()), &video).await;
    let Err(ProviderError::Unusable { reason, usage }) = out else {
        panic!("{out:?}");
    };
    assert!(reason.contains("too long"), "{reason}");
    assert_eq!((usage.input_tokens, usage.output_tokens), (80, 5));
}
