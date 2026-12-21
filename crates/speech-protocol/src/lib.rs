//! What the offline speech providers (`whisper/mod.rs`, `cohere/mod.rs`) and their helper
//! programs (`helpers/whisper-vulkan`, `helpers/transcribe-helper`) share: how one window is
//! asked for, what each decoded line carries, and the framing over standard input and output.
//!
//! A crate of its own, used by `kalamu-offline` and by both helpers, with no dependency on
//! `whisper-rs` or `transcribe-cpp`, so the two ggml libraries never meet in one program and the
//! wire format cannot drift. It does no I/O of its own: it reads and writes the streams it is
//! handed.
//!
//! The messages are frames: a 32-bit little-endian length, then that many bytes. A request or a
//! response is JSON; `Detect` and `Decode` are followed by one more frame holding the samples as
//! 32-bit little-endian floats.

use std::io::{self, Read, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Longest line, as the subtitle export's cues, so a cue's times are the model's own.
pub const MAX_LINE_CHARS: i32 = 84;

/// Far more than a window can hold (two and a half minutes of samples is under 10 MiB).
const MAX_FRAME: usize = 64 << 20;

/// How one window is decoded. `language` is the language it was spoken in, or `None` to detect
/// it; `translate` writes English; `prompt` is the names and words to spell as tokens.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decode {
    pub language: Option<String>,
    pub translate: bool,
    pub threads: i32,
    pub prompt: Vec<i32>,
}

/// One line as a speech engine reported it, before Kalamu decides whether to keep it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawSegment {
    /// Lossy: a token boundary inside a multi-byte character costs one character.
    pub text: String,
    /// Centiseconds from the start of the audio decoded.
    pub start_cs: i64,
    pub end_cs: i64,
    /// One value for the whole window: whisper.cpp asks once, before decoding; 0 for engines
    /// that do not report one.
    pub no_speech: f32,
    /// Mean log-probability of the line's tokens; 0 for engines that do not report one.
    pub mean_logprob: f32,
}

/// What the app asks of a speech helper.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Request {
    /// Load the model at `path`, provided it is `bytes` long with this SHA-256; on the graphics
    /// processor named `device` when the helper may use it, else on its own choice. A helper
    /// that runs on the processor ignores `device`, and the app leaves it out when it has none.
    Load {
        path: PathBuf,
        bytes: u64,
        sha256: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        device: Option<String>,
    },
    /// The text as the model's tokens, for the names-and-words prompt.
    Tokenize { text: String },
    /// Detect the language of the samples in the frame that follows.
    Detect { threads: i32 },
    /// Decode the samples in the frame that follows.
    Decode(Decode),
}

/// The helper's answer to each request, in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Response {
    /// The model is loaded on `device`, as its driver names it (`"cpu"` for a processor helper).
    #[serde(rename_all = "camelCase")]
    Loaded {
        device: String,
        text_context: i32,
    },
    /// `None` when the model's tokenizer refused the text or the engine takes no prompt.
    Tokens {
        tokens: Option<Vec<i32>>,
    },
    Detected {
        language: Option<i32>,
    },
    Decoded {
        segments: Vec<RawSegment>,
    },
    /// The request failed; the helper is still running and can take another.
    Failed {
        message: String,
    },
}

/// What `whisper-vulkan --list-devices` prints, as one line of JSON: the graphics processors
/// it finds, the one it would use, and those it may use, best first (absent from a helper
/// older than the choice in Settings).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Devices {
    pub devices: Vec<String>,
    pub chosen: Option<String>,
    #[serde(default)]
    pub usable: Vec<String>,
}

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

/// Write one frame and flush it: the other side is waiting for it.
pub fn write_frame(output: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    let length = u32::try_from(bytes.len()).map_err(|_| invalid("frame too large"))?;
    output.write_all(&length.to_le_bytes())?;
    output.write_all(bytes)?;
    output.flush()
}

/// The next frame, or `None` once the other side has closed the stream between frames. A
/// stream closed inside a frame's length, as inside its bytes, is an error, not a clean end.
pub fn read_frame(input: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut length = [0u8; 4];
    let mut read = 0;
    while read < length.len() {
        match input.read(&mut length[read..]) {
            Ok(0) if read == 0 => return Ok(None),
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "the stream ended inside a frame's length",
                ));
            }
            Ok(n) => read += n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    let length = usize::try_from(u32::from_le_bytes(length)).unwrap_or(usize::MAX);
    if length > MAX_FRAME {
        return Err(invalid("frame too large"));
    }
    let mut bytes = vec![0; length];
    input.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}

/// Write `message` as a JSON frame.
pub fn send<T: Serialize>(output: &mut impl Write, message: &T) -> io::Result<()> {
    write_frame(output, &serde_json::to_vec(message).map_err(invalid)?)
}

/// Read a JSON frame as `T`; `None` once the stream has ended.
pub fn receive<T: for<'de> Deserialize<'de>>(input: &mut impl Read) -> io::Result<Option<T>> {
    read_frame(input)?
        .map(|bytes| serde_json::from_slice(&bytes).map_err(invalid))
        .transpose()
}

pub fn samples_to_bytes(samples: &[f32]) -> Vec<u8> {
    // Sized at once: a two-minute window is 7.7 MB, which growing by doubling would copy over.
    let mut bytes = Vec::with_capacity(samples.len().saturating_mul(4));
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

pub fn bytes_to_samples(bytes: &[u8]) -> io::Result<Vec<f32>> {
    let (samples, rest) = bytes.as_chunks::<4>();
    if !rest.is_empty() {
        return Err(invalid("samples are 4 bytes each"));
    }
    Ok(samples.iter().map(|b| f32::from_le_bytes(*b)).collect())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip_and_a_closed_stream_ends_between_them() {
        let mut stream = Vec::new();
        let request = Request::Decode(Decode {
            language: Some("fr".into()),
            translate: true,
            threads: 4,
            prompt: vec![50, 51],
        });
        send(&mut stream, &request).unwrap();
        write_frame(&mut stream, &samples_to_bytes(&[0.25, -1.0])).unwrap();
        let mut reader = stream.as_slice();
        assert_eq!(receive::<Request>(&mut reader).unwrap(), Some(request));
        let samples = read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(bytes_to_samples(&samples).unwrap(), [0.25, -1.0]);
        assert_eq!(read_frame(&mut reader).unwrap(), None);
    }

    #[test]
    fn broken_streams_are_errors_not_requests() {
        assert!(read_frame(&mut u32::MAX.to_le_bytes().as_slice()).is_err());
        let mut cut = Vec::new();
        write_frame(&mut cut, b"abcdef").unwrap();
        cut.truncate(7);
        assert!(read_frame(&mut cut.as_slice()).is_err());
        assert!(bytes_to_samples(&[0, 0, 0]).is_err());
    }

    /// One to three bytes of a length and then the end: a helper that died mid-write, not one
    /// that closed its output between answers.
    #[test]
    fn a_stream_ended_inside_a_length_is_an_error_not_a_clean_end() {
        assert_eq!(read_frame(&mut [].as_slice()).unwrap(), None);
        for cut in 1..4 {
            let error = read_frame(&mut &[6u8, 0, 0, 0][..cut]).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof, "{cut} bytes");
        }
        // A length that arrives a byte at a time is still read whole.
        struct Trickle<'a>(&'a [u8]);
        impl Read for Trickle<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                let Some((first, rest)) = self.0.split_first() else {
                    return Ok(0);
                };
                buf[0] = *first;
                self.0 = rest;
                Ok(1)
            }
        }
        let mut frame = Vec::new();
        write_frame(&mut frame, b"abc").unwrap();
        assert_eq!(
            read_frame(&mut Trickle(&frame)).unwrap().as_deref(),
            Some(&b"abc"[..])
        );
    }

    #[test]
    fn samples_are_written_as_four_bytes_each_in_one_allocation() {
        let bytes = samples_to_bytes(&[1.0, -0.5, 0.0]);
        assert_eq!(bytes.len(), 12);
        assert_eq!(bytes.capacity(), 12);
        assert_eq!(bytes_to_samples(&bytes).unwrap(), [1.0, -0.5, 0.0]);
    }

    #[test]
    fn the_messages_read_as_both_sides_write_them() {
        let json = serde_json::to_string(&Request::Detect { threads: 4 }).unwrap();
        assert_eq!(json, r#"{"type":"detect","threads":4}"#);
        let loaded: Response =
            serde_json::from_str(r#"{"type":"loaded","device":"NVIDIA","textContext":448}"#)
                .unwrap();
        assert_eq!(
            loaded,
            Response::Loaded {
                device: "NVIDIA".into(),
                text_context: 448
            }
        );
    }

    #[test]
    fn a_load_names_a_device_only_when_there_is_one() {
        let load = |device: Option<&str>| Request::Load {
            path: PathBuf::from("model.bin"),
            bytes: 3,
            sha256: "abc".into(),
            device: device.map(str::to_owned),
        };
        let plain = serde_json::to_string(&load(None)).unwrap();
        assert_eq!(
            plain,
            r#"{"type":"load","path":"model.bin","bytes":3,"sha256":"abc"}"#
        );
        assert_eq!(serde_json::from_str::<Request>(&plain).unwrap(), load(None));
        let named = serde_json::to_string(&load(Some("NVIDIA GeForce RTX 4070"))).unwrap();
        assert!(
            named.ends_with(r#""device":"NVIDIA GeForce RTX 4070"}"#),
            "{named}"
        );
        assert_eq!(
            serde_json::from_str::<Request>(&named).unwrap(),
            load(Some("NVIDIA GeForce RTX 4070"))
        );
    }

    #[test]
    fn a_device_list_without_the_usable_ones_still_reads() {
        let old: Devices = serde_json::from_str(
            r#"{"devices":["AMD Radeon RX 6600"],"chosen":"AMD Radeon RX 6600"}"#,
        )
        .unwrap();
        assert_eq!(old.chosen.as_deref(), Some("AMD Radeon RX 6600"));
        assert!(old.usable.is_empty());
        let new = Devices {
            devices: vec![
                "AMD Radeon RX 6600".into(),
                "NVIDIA GeForce RTX 4070".into(),
            ],
            chosen: Some("NVIDIA GeForce RTX 4070".into()),
            usable: vec![
                "NVIDIA GeForce RTX 4070".into(),
                "AMD Radeon RX 6600".into(),
            ],
        };
        let line = serde_json::to_string(&new).unwrap();
        assert_eq!(serde_json::from_str::<Devices>(&line).unwrap(), new);
    }
}
