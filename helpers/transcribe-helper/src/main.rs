//! Kalamu's Cohere Transcribe 2 and GigaAM Multilingual, through transcribe.cpp.
//!
//! The app starts this program beside itself (`crates/offline/src/transcribe_cpp/mod.rs`), sends it the
//! model to load, then each window to decode, over standard input and output. It speaks the same
//! length-prefixed JSON + float32 protocol as `whisper-vulkan` (the `kalamu-speech-protocol`
//! crate), so the app drives both with `speech_helper::Worker`. It answers each request in turn
//! and ends when the app closes its input.
//!
//! It runs on the processor only. transcribe.cpp links its own ggml, which shares 632 global
//! symbols with whisper.cpp's and therefore cannot share a process with the app.

use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use sha2::{Digest, Sha256};
use transcribe_cpp::{
    Backend, Model, ModelOptions, RunOptions, Session, SessionOptions, TimestampKind, Token,
    Transcript, Word,
};

use kalamu_speech_protocol::{self as speech_protocol, Decode, RawSegment, Request, Response};

/// The architectures transcribe.cpp names Cohere Transcribe 2 and GigaAM by. Any other model is
/// refused: the app pins the files it downloads, and this program decodes no other family.
const ARCHITECTURES: [&str; 2] = ["cohere_v2", GIGAAM];
const GIGAAM: &str = "gigaam";

fn main() -> ExitCode {
    // transcribe.cpp's own log is for its developers; the app reads only what fails.
    transcribe_cpp::disable_logging();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    match serve(&mut input, &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("transcribe-helper: {error}");
            ExitCode::FAILURE
        }
    }
}

struct Loaded {
    model: Model,
    /// Made on the first window, and again if the app asks for another number of threads.
    session: Option<(i32, Session)>,
}

/// Answer requests until the input ends. An error here is the stream itself breaking; a request
/// that fails is answered with `Failed`.
fn serve(input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let mut loaded: Option<Loaded> = None;
    while let Some(request) = speech_protocol::receive::<Request>(input)? {
        let response = match request {
            // A device named is for a graphics helper: this one runs on the processor.
            Request::Load {
                path,
                bytes,
                sha256,
                ..
            } => {
                // Release the previous model first: two large weights may not fit in memory.
                loaded = None;
                match load(&path, bytes, &sha256) {
                    Ok(model) => {
                        loaded = Some(model);
                        Response::Loaded {
                            device: "cpu".into(),
                            // No prompt: these models take neither a context nor a vocabulary.
                            text_context: 0,
                        }
                    }
                    Err(message) => Response::Failed { message },
                }
            }
            Request::Tokenize { .. } => Response::Tokens { tokens: None },
            Request::Detect { .. } => {
                // Drain the trailing samples frame so the stream stays in sync.
                let _ = samples(input)?;
                Response::Detected { language: None }
            }
            Request::Decode(decode) => {
                let samples = samples(input)?;
                match loaded.as_mut() {
                    None => Response::Failed {
                        message: "No model is loaded".into(),
                    },
                    Some(model) => match model.decode(&decode, &samples) {
                        Ok(segments) => Response::Decoded { segments },
                        Err(message) => Response::Failed { message },
                    },
                }
            }
        };
        speech_protocol::send(output, &response)?;
    }
    Ok(())
}

/// The samples frame that follows a `Detect` or `Decode` request.
fn samples(input: &mut impl Read) -> io::Result<Vec<f32>> {
    let bytes = speech_protocol::read_frame(input)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "a request without samples"))?;
    speech_protocol::bytes_to_samples(&bytes)
}

/// The model at `path`, provided it is the pinned file.
fn load(path: &Path, bytes: u64, sha256: &str) -> Result<Loaded, String> {
    // Check size and stream-hash through Rust's filesystem API (which takes any Windows path)
    // before transcribe.cpp opens the file, without loading the ~1.4 GB model into RAM.
    verify_file(path, bytes, sha256)?;
    let model = Model::load_with(
        path,
        &ModelOptions {
            backend: Backend::Cpu,
            ..Default::default()
        },
    )
    .map_err(|e| format!("Could not load the model: {e}"))?;
    if !ARCHITECTURES.contains(&model.arch().as_ref()) {
        return Err(format!("Not a model this program runs: {}", model.arch()));
    }
    Ok(Loaded {
        model,
        session: None,
    })
}

/// Check the file's length first, then stream it into SHA-256 in 64 KiB chunks so an oversized
/// or corrupt file is rejected without allocating a multi-hundred-megabyte buffer.
fn verify_file(path: &Path, bytes: u64, sha256: &str) -> Result<(), String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Could not read the model: {e}"))?;
    let len = file
        .metadata()
        .map_err(|e| format!("Could not read the model: {e}"))?
        .len();
    if len != bytes {
        return Err("The model file is damaged".into());
    }
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Could not read the model: {e}"))?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > bytes {
            return Err("The model file is damaged".into());
        }
        hasher.update(&buf[..n]);
    }
    if total != bytes || hex::encode(hasher.finalize()) != sha256 {
        return Err("The model file is damaged".into());
    }
    Ok(())
}

impl Loaded {
    /// One window as segments in the shared speech protocol's terms.
    fn decode(&mut self, decode: &Decode, samples: &[f32]) -> Result<Vec<RawSegment>, String> {
        if decode.translate {
            return Err("This model does not translate".into());
        }
        let threads = decode.threads.max(1);
        if self.session.as_ref().is_none_or(|(n, _)| *n != threads) {
            self.session = None;
            let session = self
                .model
                .session_with(&SessionOptions {
                    n_threads: threads,
                    ..Default::default()
                })
                .map_err(|e| format!("Could not prepare the model: {e}"))?;
            self.session = Some((threads, session));
        }
        // Word times (10 ms) to split the window into timed sentences: aligning them costs little
        // beside the decoding itself. GigaAM times its tokens only, which `words` joins.
        let timestamps = if self.model.arch() == GIGAAM {
            TimestampKind::Token
        } else {
            TimestampKind::Word
        };
        let Some((_, session)) = self.session.as_mut() else {
            return Err("No session".into());
        };
        let mut transcript = match session.run(
            samples,
            &RunOptions {
                language: decode.language.clone(),
                timestamps,
                ..Default::default()
            },
        ) {
            Ok(transcript) => transcript,
            // A sub-chunk that hit its generation budget or repeated still returns the
            // remaining sub-chunks as `partial`: keep it so the caller's loop guard cleans any
            // repetition instead of discarding the whole piece.
            Err(
                transcribe_cpp::Error::OutputTruncated {
                    partial: Some(partial),
                    ..
                }
                | transcribe_cpp::Error::OutputRepetition {
                    partial: Some(partial),
                    ..
                },
            ) => *partial,
            Err(e) => return Err(format!("transcribe.cpp failed: {e}")),
        };
        if transcript.words.is_empty() {
            transcript.words = words(&transcript.tokens);
        }
        Ok(segments(&transcript, samples.len()))
    }
}

/// The words a model that times only its tokens wrote: SentencePiece pieces, a `▁` before each
/// word, joined from the first piece's start to the last one's end.
fn words(tokens: &[Token]) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut open = false;
    for token in tokens {
        for (i, part) in token.text.split('▁').enumerate() {
            // Every part but the first follows a `▁`, which closes the word before it.
            open &= i == 0;
            if part.is_empty() {
                continue;
            }
            match words.last_mut() {
                Some(word) if open => {
                    word.text.push_str(part);
                    word.t1_ms = token.t1_ms;
                }
                _ => words.push(Word {
                    text: part.to_owned(),
                    t0_ms: token.t0_ms,
                    t1_ms: token.t1_ms,
                    ..Default::default()
                }),
            }
            open = true;
        }
    }
    words
}

/// The transcript as segments, in centiseconds from the window's start: one a sentence, timed by
/// its words. Each sentence's text is the transcript's own, spaces included: the words come
/// without them. Without word times, or with words the text does not hold in order, the whole
/// text is one segment over the whole window.
fn segments(transcript: &Transcript, samples: usize) -> Vec<RawSegment> {
    let end_cs = i64::try_from(samples / 160).unwrap_or(i64::MAX);
    let sentences = sentences(transcript, end_cs);
    if !sentences.is_empty() {
        return sentences;
    }
    let text = transcript.text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    vec![RawSegment {
        text: text.to_owned(),
        start_cs: 0,
        end_cs,
        no_speech: 0.0,
        mean_logprob: 0.0,
    }]
}

/// The transcript's sentences timed by their words; empty when the words cannot be placed
/// without skipping unaligned text (e.g. a sub-chunk whose CTC alignment failed).
fn sentences(transcript: &Transcript, end_cs: i64) -> Vec<RawSegment> {
    let text = transcript.text.as_str();
    // Each word's place in the text, in order: (start, end) in bytes, and its times.
    let mut placed = Vec::new();
    let mut cursor = 0;
    for word in &transcript.words {
        let found = word.text.trim();
        if found.is_empty() {
            continue;
        }
        let Some(at) = text[cursor..].find(found) else {
            return Vec::new();
        };
        let start = cursor + at;
        // Standalone punctuation omitted by CTC alignment is fine; any unaligned word chars
        // mean part of the window failed alignment, so fall back to the full text.
        if text[cursor..start].chars().any(char::is_alphanumeric) {
            return Vec::new();
        }
        cursor = start + found.len();
        placed.push((start, cursor, word.t0_ms, word.t1_ms));
    }
    if placed.is_empty() || text[cursor..].chars().any(char::is_alphanumeric) {
        return Vec::new();
    }
    let mut sentences = Vec::new();
    let mut first = 0;
    // Start at byte 0 (and at each previous sentence's cut) so leading/closing punctuation
    // omitted from `transcript.words` (guillemets, quotes, spaced `?`/`!`, CJK `。`/`「`/`」`)
    // is never dropped.
    let mut seg_start = 0;
    for (i, &(start, end, _, t1_ms)) in placed.iter().enumerate() {
        let last = i + 1 == placed.len();
        let next_start = placed.get(i + 1).map_or(text.len(), |w| w.0);
        let to = if last {
            text.len()
        } else {
            end + trailing_punct_len(&text[end..next_start])
        };
        if !ends_sentence(&text[start..to]) && !last {
            continue;
        }
        let (_, _, t0_ms, _) = placed[first];
        let start_cs = (t0_ms / 10).clamp(0, end_cs);
        let slice = text[seg_start..to].trim();
        if !slice.is_empty() {
            sentences.push(RawSegment {
                text: slice.to_owned(),
                start_cs,
                end_cs: (t1_ms / 10).min(end_cs).max(start_cs),
                no_speech: 0.0,
                mean_logprob: 0.0,
            });
        }
        seg_start = to;
        first = i + 1;
    }
    sentences
}

/// Bytes at the start of the inter-word `gap` that belong to the preceding word (sentence-ending
/// or closing punctuation, including spaced French `?`/`!`/`»` and CJK `。`/`」`), stopping before
/// opening quotes or brackets that belong to the following word.
fn trailing_punct_len(gap: &str) -> usize {
    let mut end = 0;
    let mut saw_space = false;
    for (idx, ch) in gap.char_indices() {
        if ch.is_whitespace() {
            saw_space = true;
            continue;
        }
        if matches!(ch, '«' | '“' | '‘' | '「' | '『' | '(' | '[' | '¡' | '¿') {
            break;
        }
        // An ASCII quote preceded by whitespace and immediately attached to the next word opens
        // that word rather than closing the previous one.
        if matches!(ch, '"' | '\'') && saw_space && !gap[idx..].chars().any(char::is_whitespace) {
            break;
        }
        end = idx + ch.len_utf8();
        saw_space = false;
    }
    end
}

/// Whether a word closes its sentence: a full stop, question or exclamation mark, in Latin,
/// Greek, Arabic or East Asian punctuation, with any closing quote after it.
fn ends_sentence(word: &str) -> bool {
    word.trim_end_matches(|c: char| {
        c.is_whitespace() || matches!(c, '"' | '\'' | '»' | '”' | '’' | '」' | '』' | ')')
    })
    .ends_with(['.', '?', '!', '…', ';', '。', '？', '！', '؟'])
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// Requests that need no model, through the real loop: decoding before any model is loaded
    /// fails and leaves the helper running for the next request, Detect drains its samples and
    /// answers None, and Tokenize answers None.
    #[test]
    fn requests_before_a_model_is_loaded_are_answered_not_fatal() {
        let mut input = Vec::new();
        speech_protocol::send(&mut input, &Request::Decode(Decode::default())).unwrap();
        speech_protocol::write_frame(&mut input, &speech_protocol::samples_to_bytes(&[0.0; 16]))
            .unwrap();
        speech_protocol::send(&mut input, &Request::Detect { threads: 2 }).unwrap();
        speech_protocol::write_frame(&mut input, &speech_protocol::samples_to_bytes(&[0.0; 16]))
            .unwrap();
        speech_protocol::send(
            &mut input,
            &Request::Tokenize {
                text: "IWAC".into(),
            },
        )
        .unwrap();
        let mut output = Vec::new();
        serve(&mut input.as_slice(), &mut output).unwrap();
        let mut answers = output.as_slice();
        assert!(matches!(
            speech_protocol::receive::<Response>(&mut answers).unwrap(),
            Some(Response::Failed { .. })
        ));
        assert_eq!(
            speech_protocol::receive::<Response>(&mut answers).unwrap(),
            Some(Response::Detected { language: None })
        );
        assert_eq!(
            speech_protocol::receive::<Response>(&mut answers).unwrap(),
            Some(Response::Tokens { tokens: None })
        );
        assert_eq!(
            speech_protocol::receive::<Response>(&mut answers).unwrap(),
            None
        );
    }

    #[test]
    fn a_model_that_is_not_the_pinned_file_is_refused_before_transcribe_reads_it() {
        let dir = std::env::temp_dir().join(format!("transcribe-helper-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("model.gguf");
        std::fs::write(&path, b"not a model").unwrap();
        let wrong_size = load(&path, 999, "0000").err().unwrap();
        assert!(wrong_size.contains("damaged"), "{wrong_size}");
        let refused = load(&path, 11, "0000").err().unwrap();
        assert!(refused.contains("damaged"), "{refused}");
        // The right digest of a file that is not a model reaches transcribe.cpp, which refuses it.
        let digest = hex::encode(Sha256::digest(b"not a model"));
        assert!(load(&path, 11, &digest).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn timed_tokens_are_joined_into_timed_words() {
        let token = |text: &str, t0_ms: i64| Token {
            text: text.into(),
            t0_ms,
            t1_ms: t0_ms + 40,
            ..Default::default()
        };
        let joined = words(&[
            token("С", 1_440),
            token("пект", 1_600),
            token("▁", 2_280),
            token("баш", 2_400),
            token("ка.", 2_520),
            token("▁Ал", 3_000),
        ]);
        let told: Vec<_> = joined
            .iter()
            .map(|w| (w.text.as_str(), w.t0_ms, w.t1_ms))
            .collect();
        assert_eq!(
            told,
            [
                ("Спект", 1_440, 1_640),
                ("башка.", 2_400, 2_560),
                ("Ал", 3_000, 3_040)
            ]
        );
        assert!(words(&[]).is_empty());
    }

    #[test]
    fn a_transcript_is_one_segment_over_the_window() {
        let transcript = Transcript {
            text: " Bonjour à tous. ".into(),
            ..Default::default()
        };
        let one = segments(&transcript, 32_000);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].text, "Bonjour à tous.");
        assert_eq!((one[0].start_cs, one[0].end_cs), (0, 200));
        assert!(segments(&Transcript::default(), 32_000).is_empty());
    }

    #[test]
    fn timed_words_become_one_segment_a_sentence_with_the_text_s_own_spaces() {
        let word = |text: &str, t0_ms: i64, t1_ms: i64| transcribe_cpp::Word {
            text: text.into(),
            t0_ms,
            t1_ms,
            ..Default::default()
        };
        let transcript = Transcript {
            text: "Bonjour à tous. Ça va ? Oui".into(),
            words: vec![
                word("Bonjour", 100, 500),
                word("à", 500, 600),
                word("tous.", 600, 1_000),
                word("Ça", 1_500, 1_700),
                word("va", 1_700, 1_900),
                word("?", 1_900, 2_000),
                word("Oui", 2_000, 2_600),
            ],
            ..Default::default()
        };
        let timed = segments(&transcript, 32_000);
        let spans: Vec<(&str, i64, i64)> = timed
            .iter()
            .map(|s| (s.text.as_str(), s.start_cs, s.end_cs))
            .collect();
        // The last word's end is held to the window's two seconds.
        assert_eq!(
            spans,
            [
                ("Bonjour à tous.", 10, 100),
                ("Ça va ?", 150, 200),
                ("Oui", 200, 200)
            ]
        );
        // Words the text does not hold, in order: the whole text over the window.
        let mut shuffled = transcript.clone();
        shuffled.words.swap(0, 2);
        let whole = segments(&shuffled, 32_000);
        assert_eq!(whole.len(), 1);
        assert_eq!((whole[0].start_cs, whole[0].end_cs), (0, 200));
        // Greek's question mark is a semicolon; Arabic's and Chinese's have their own.
        assert!(ends_sentence("τι;") && ends_sentence("كيف؟") && ends_sentence("好。"));
        assert!(ends_sentence("«oui.»") && !ends_sentence("M,"));

        // Leading/closing quotes and spaced French `?` omitted from `words` are preserved.
        let french = Transcript {
            text: "« Bonjour. » Ça va ? « Oui ! »".into(),
            words: vec![
                word("Bonjour.", 100, 500),
                word("Ça", 600, 700),
                word("va", 700, 900),
                word("Oui", 1_000, 1_400),
            ],
            ..Default::default()
        };
        let fr_spans: Vec<String> = segments(&french, 32_000)
            .into_iter()
            .map(|s| s.text)
            .collect();
        assert_eq!(fr_spans, ["« Bonjour. »", "Ça va ?", "« Oui ! »"]);

        // CJK punctuation omitted from `words` still splits sentences and keeps quotes.
        let cjk = Transcript {
            text: "「你好。」谢谢。".into(),
            words: vec![word("你好", 100, 500), word("谢谢", 600, 1_000)],
            ..Default::default()
        };
        let cjk_texts: Vec<String> = segments(&cjk, 32_000).into_iter().map(|s| s.text).collect();
        assert_eq!(cjk_texts, ["「你好。」", "谢谢。"]);

        // Partial CTC alignment failure (missing middle chunk in `words`) falls back to the
        // complete text rather than silently deleting the unaligned chunk.
        let unaligned = Transcript {
            text: "First chunk. Unaligned middle chunk. Third chunk.".into(),
            words: vec![
                word("First", 0, 500),
                word("chunk.", 500, 1_000),
                word("Third", 35_000, 35_500),
                word("chunk.", 35_500, 36_000),
            ],
            ..Default::default()
        };
        let whole_unaligned = segments(&unaligned, 640_000);
        assert_eq!(whole_unaligned.len(), 1);
        assert_eq!(
            whole_unaligned[0].text,
            "First chunk. Unaligned middle chunk. Third chunk."
        );
    }
}
