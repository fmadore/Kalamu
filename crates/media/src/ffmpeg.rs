//! FFmpeg and ffprobe, run as separate programs: audio and video are probed, analysed for
//! silences and loudness, and cut into pieces in the format a provider takes.
//!
//! The app ships its own LGPL-only build next to the executable (README, "Bundled conversion
//! tools"); FFmpeg is never linked into the app. Development builds also accept one on `PATH`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use kalamu_core::StopSignal;
use serde::Deserialize;

use crate::MediaError;
pub use crate::audio_format::AudioFormat;
use crate::bundled::{self, quiet};
use crate::program::{self, Ended, Finished};

/// How long FFmpeg may go without writing anything before it is taken to be stuck, as it is
/// when reading from a network share or a disk that went away.
///
/// A silence, not a cap on the whole run: decoding a recording of ten hours to find its pauses
/// is legitimate and may take minutes on a slow computer, so no length of run can be called too
/// long. What FFmpeg does not do while it works is stay silent: with `-progress` it reports
/// twice a second while it decodes, and a piece it writes arrives on its output as it goes. Two
/// minutes leave room for a drive waking up or a share slow to answer; ffprobe, which writes
/// only when done, reads no more than a file's headers in that time.
const SILENCE: Duration = Duration::from_secs(120);

/// Where the two programs are, once found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ffmpeg {
    ffmpeg: PathBuf,
    ffprobe: PathBuf,
    /// Whether this build has the Opus encoder; without it pieces fall back to FLAC.
    opus: bool,
    /// Whether this build can sample JPEG video frames (`mjpeg` encoder plus `fps` and `scale`
    /// filters). Kalamu's bundled audio-only LGPL build sets this to `false`, so video search
    /// falls back to the video's audio track without failing.
    video_frames: bool,
}

/// The JPEG pictures FFmpeg wrote one after the other on its standard output, each from its
/// start marker (`FF D8`) to its end marker (`FF D9`). Inside a picture's data an `FF` is always
/// followed by a zero or a restart marker, and FFmpeg embeds no thumbnail, so an end marker
/// followed by a start marker, or by nothing, ends a picture and nothing else does. What comes
/// before the first start marker or after the last end marker is dropped.
fn split_jpegs(stream: &[u8]) -> Vec<Vec<u8>> {
    const START: [u8; 2] = [0xFF, 0xD8];
    const END: [u8; 2] = [0xFF, 0xD9];
    let mut pictures = Vec::new();
    let mut rest = stream;
    while let Some(start) = rest.windows(2).position(|w| w == START) {
        rest = &rest[start..];
        let end = (2..rest.len().saturating_sub(1)).find(|&i| {
            rest[i..i + 2] == END && (i + 2 == rest.len() || rest[i + 2..].starts_with(&START))
        });
        let Some(end) = end else {
            break;
        };
        pictures.push(rest[..end + 2].to_vec());
        rest = &rest[end + 2..];
    }
    pictures
}

fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

fn has_video_filters(ffmpeg: &Path) -> bool {
    let mut command = Command::new(ffmpeg);
    command.args(["-hide_banner", "-filters"]);
    quiet(&mut command);
    let Ok(filters) = program::run(command, &StopSignal::default(), SILENCE) else {
        return false;
    };
    let out = String::from_utf8_lossy(&filters.stdout);
    out.contains(" fps ") && out.contains(" scale ")
}

impl Ffmpeg {
    /// Looks in `dirs` (the app's own folder); in development builds only, first in
    /// `KALAMU_FFMPEG_DIR` and last on `PATH`. A release build runs only the FFmpeg it ships
    /// with on the researcher's files, whatever the environment says.
    pub fn locate(dirs: &[PathBuf]) -> Option<Self> {
        bundled::folders("KALAMU_FFMPEG_DIR", dirs)
            .into_iter()
            .find_map(|dir| Self::in_dir(&dir))
    }

    fn in_dir(dir: &Path) -> Option<Self> {
        let ffmpeg = dir.join(exe("ffmpeg"));
        let ffprobe = dir.join(exe("ffprobe"));
        if !ffmpeg.is_file() || !ffprobe.is_file() {
            return None;
        }
        let mut command = Command::new(&ffmpeg);
        command.args(["-hide_banner", "-encoders"]);
        quiet(&mut command);
        let encoders = program::run(command, &StopSignal::default(), SILENCE).ok()?;
        let encoders_out = String::from_utf8_lossy(&encoders.stdout);
        let opus = encoders_out.contains("libopus");
        let video_frames = encoders_out.contains(" mjpeg ") && has_video_filters(&ffmpeg);
        Some(Self {
            ffmpeg,
            ffprobe,
            opus,
            video_frames,
        })
    }

    /// Whether this FFmpeg build has the encoder and filters needed by
    /// [`Self::extract_video_frames`]. False for Kalamu's bundled audio-only LGPL build.
    pub fn supports_video_frames(&self) -> bool {
        self.video_frames
    }

    /// Runs one of the two programs to its end, unless `stop` is raised ([`MediaError::Stopped`])
    /// or it goes silent for [`SILENCE`].
    fn run(&self, tool: &Path, args: &[&str], stop: &StopSignal) -> Result<Finished, MediaError> {
        let mut command = Command::new(tool);
        command.args(args);
        quiet(&mut command);
        program::run(command, stop, SILENCE).map_err(|ended| ended_error(tool, ended))
    }

    /// Length and streams of an audio or video file. A file that states no length, as one a
    /// browser recorded, has it measured ([`Self::measure`]); 0 where that fails too.
    pub fn probe(&self, path: &Path) -> Result<Probe, MediaError> {
        let mut probe = self.stated(path)?;
        if probe.duration_ms == 0 && probe.has_audio {
            probe.duration_ms = self.measure(path).unwrap_or_else(|e| {
                tracing::warn!(error = %e, "a recording states no length, and none was measured");
                0
            });
        }
        Ok(probe)
    }

    /// How long the sound lasts, from its packets read to the end of the file without being
    /// decoded: an hour takes a few seconds.
    fn measure(&self, path: &Path) -> Result<u64, MediaError> {
        let path_text = path.to_string_lossy();
        let output = self.run(
            &self.ffmpeg,
            &[
                "-hide_banner",
                "-nostats",
                "-v",
                "error",
                "-progress",
                PROGRESS,
                "-i",
                &path_text,
                "-map",
                "0:a:0",
                "-vn",
                "-c",
                "copy",
                "-f",
                "null",
                "-",
            ],
            &StopSignal::default(),
        )?;
        if !output.status.success() {
            return Err(MediaError::Tool(last_line(&output.stderr)));
        }
        Ok(reached(&String::from_utf8_lossy(&output.stderr)).unwrap_or(0))
    }

    /// What the file's own header says.
    fn stated(&self, path: &Path) -> Result<Probe, MediaError> {
        let path_text = path.to_string_lossy();
        let output = self.run(
            &self.ffprobe,
            &[
                "-v",
                "error",
                "-print_format",
                "json",
                "-show_format",
                "-show_streams",
                &path_text,
            ],
            &StopSignal::default(),
        )?;
        if !output.status.success() {
            return Err(MediaError::Tool(last_line(&output.stderr)));
        }
        parse_probe(&output.stdout)
    }

    /// The build FFmpeg reports (`7.1.1`, `n7.1-12-gabc`), for the diagnostics file; `None`
    /// when it does not answer as expected.
    pub fn version(&self) -> Option<String> {
        let output = self
            .run(
                &self.ffmpeg,
                &["-hide_banner", "-version"],
                &StopSignal::default(),
            )
            .ok()?;
        parse_version(&String::from_utf8_lossy(&output.stdout))
    }

    /// Silences and loudness over the whole recording, in one decoding pass.
    pub fn analyse(&self, path: &Path) -> Result<Analysis, MediaError> {
        self.analyse_with_stop(path, &StopSignal::default())
    }

    /// [`Self::analyse`], ended as soon as `stop` is raised: a pass over a recording of several
    /// hours must not hold up a pause.
    pub fn analyse_with_stop(
        &self,
        path: &Path,
        stop: &StopSignal,
    ) -> Result<Analysis, MediaError> {
        let path_text = path.to_string_lossy();
        let output = self.run(
            &self.ffmpeg,
            &[
                "-hide_banner",
                "-nostats",
                "-progress",
                PROGRESS,
                "-i",
                &path_text,
                "-map",
                "0:a:0",
                "-vn",
                "-af",
                SILENCE_AND_VOLUME,
                "-f",
                "null",
                "-",
            ],
            stop,
        )?;
        if !output.status.success() {
            return Err(MediaError::Tool(last_line(&output.stderr)));
        }
        Ok(parse_analysis(&String::from_utf8_lossy(&output.stderr)))
    }

    /// Mean loudness from up to three one-minute excerpts (start, middle, end): enough to warn
    /// about a quiet recording without decoding all of it while files are being added.
    pub fn sample_loudness(&self, path: &Path, duration_ms: u64) -> Result<f32, MediaError> {
        let path_text = path.to_string_lossy();
        let starts: Vec<u64> = if duration_ms <= 180_000 {
            vec![0]
        } else {
            vec![0, duration_ms / 2 - 30_000, duration_ms - 60_000]
        };
        let mut means = Vec::new();
        for start in starts {
            let start = seconds(start);
            let output = self.run(
                &self.ffmpeg,
                &[
                    "-hide_banner",
                    "-nostats",
                    "-progress",
                    PROGRESS,
                    "-ss",
                    &start,
                    "-t",
                    "60",
                    "-i",
                    &path_text,
                    "-map",
                    "0:a:0",
                    "-vn",
                    "-af",
                    "volumedetect",
                    "-f",
                    "null",
                    "-",
                ],
                &StopSignal::default(),
            )?;
            if let Some(mean) = parse_analysis(&String::from_utf8_lossy(&output.stderr)).mean_db {
                means.push(mean);
            }
        }
        if means.is_empty() {
            return Err(MediaError::Tool("no audio to measure".into()));
        }
        Ok(means.iter().sum::<f32>() / means.len() as f32)
    }

    /// The span from `start_ms` to before `end_ms`, or to the end of the file without one, as
    /// mono 16 kHz audio in `format`, optionally with the volume evened out. Read into memory: a
    /// twenty-minute piece is a few megabytes.
    pub fn extract(
        &self,
        path: &Path,
        start_ms: u64,
        end_ms: Option<u64>,
        format: AudioFormat,
        even_out: bool,
    ) -> Result<Vec<u8>, MediaError> {
        let stop = StopSignal::default();
        self.extract_with_stop(path, start_ms, end_ms, format, even_out, &stop)
    }

    /// [`Self::extract`], ended as soon as `stop` is raised.
    pub fn extract_with_stop(
        &self,
        path: &Path,
        start_ms: u64,
        end_ms: Option<u64>,
        format: AudioFormat,
        even_out: bool,
        stop: &StopSignal,
    ) -> Result<Vec<u8>, MediaError> {
        let encoder = format.encoder_args();
        self.extract_with(path, (start_ms, end_ms), &encoder, even_out, stop)
    }

    /// The same span to listen to in the review view: like [`Self::extract`],
    /// at the encoder's fastest setting, which for Opus gives the same size in a third of the
    /// time. Never for what is sent to a provider.
    pub fn extract_to_listen(
        &self,
        path: &Path,
        start_ms: u64,
        end_ms: Option<u64>,
        format: AudioFormat,
    ) -> Result<Vec<u8>, MediaError> {
        let stop = StopSignal::default();
        self.extract_with(
            path,
            (start_ms, end_ms),
            &format.listening_args(),
            false,
            &stop,
        )
    }

    fn extract_with(
        &self,
        path: &Path,
        (start_ms, end_ms): (u64, Option<u64>),
        encoder_args: &[&str],
        even_out: bool,
        stop: &StopSignal,
    ) -> Result<Vec<u8>, MediaError> {
        let path_text = path.to_string_lossy();
        let start = seconds(start_ms);
        let length = end_ms.map(|end| seconds(end.saturating_sub(start_ms)));
        // Input seeking (`-ss` before `-i`) is fast and, for audio, exact.
        let mut args = vec![
            "-hide_banner",
            "-nostats",
            "-v",
            "error",
            "-progress",
            PROGRESS,
            "-ss",
            &start,
        ];
        if let Some(length) = &length {
            args.extend(["-t", length]);
        }
        args.extend([
            "-i", &path_text, "-map", "0:a:0", "-vn", "-ac", "1", "-ar", "16000",
        ]);
        if even_out {
            // Dynamic normalisation: a quiet interviewee and a loud interviewer both end up
            // audible, which is what speech recognition needs (unlike loudnorm, which keeps
            // the gap and resamples to 192 kHz).
            args.extend(["-af", "dynaudnorm"]);
        }
        args.extend(encoder_args);
        args.push("pipe:1");
        let output = self.run(&self.ffmpeg, &args, stop)?;
        if !output.status.success() || output.stdout.is_empty() {
            return Err(MediaError::Tool(last_line(&output.stderr)));
        }
        Ok(output.stdout)
    }

    /// Samples up to `max_frames` JPEG frames evenly across `[start_ms, end_ms)` of a video file,
    /// each scaled to fit within `max_side` pixels on its longest edge, for multimodal search by
    /// meaning (#475). Never modifies the original file. The frames come through FFmpeg's
    /// standard output, as a converted recording does, and are never written to disk: nothing
    /// of the researcher's video is left in a temporary folder when the app is killed mid-run.
    pub fn extract_video_frames(
        &self,
        path: &Path,
        start_ms: u64,
        end_ms: u64,
        max_frames: u32,
        max_side: u32,
        stop: &StopSignal,
    ) -> Result<Vec<Vec<u8>>, MediaError> {
        let max_frames = max_frames.max(1);
        let span_ms = end_ms.saturating_sub(start_ms).max(1_000);
        let fps = (f64::from(max_frames) / (span_ms as f64 / 1000.0)).clamp(0.01, 2.0);
        let path_text = path.to_string_lossy();
        let (start, length) = (seconds(start_ms), seconds(span_ms));
        let filter = format!(
            "fps={fps:.4},scale='min({max_side},iw)':'min({max_side},ih)':force_original_aspect_ratio=decrease"
        );
        let frames_str = max_frames.to_string();
        let args = [
            "-hide_banner",
            "-nostats",
            "-v",
            "error",
            "-progress",
            PROGRESS,
            "-ss",
            &start,
            "-t",
            &length,
            "-i",
            &path_text,
            "-an",
            "-vf",
            &filter,
            "-frames:v",
            &frames_str,
            "-q:v",
            "4",
            "-c:v",
            "mjpeg",
            "-f",
            "image2pipe",
            "pipe:1",
        ];
        let output = self.run(&self.ffmpeg, &args, stop)?;
        if !output.status.success() {
            return Err(MediaError::Tool(last_line(&output.stderr)));
        }
        Ok(split_jpegs(&output.stdout))
    }

    /// The best format among `accepted` (in the provider's order) that this build can write.
    pub fn choose(&self, accepted: &[&str]) -> Option<AudioFormat> {
        // Compressed formats first: Opus is a tenth of FLAC's size at the 16 kHz providers
        // keep anyway, then lossless, then uncompressed.
        let preference = [
            AudioFormat::Pcm16k,
            AudioFormat::OggOpus,
            AudioFormat::WebmOpus,
            AudioFormat::Flac,
            AudioFormat::Wav,
        ];
        preference
            .into_iter()
            .filter(|f| self.opus || !f.is_opus())
            .find(|f| accepted.contains(&f.mime()))
    }
}

/// Where FFmpeg reports its progress: its error output, read with its log, so the watchdog
/// hears it however quiet the log is set. The reports are `key=value` lines, which
/// [`last_line`] passes over and the log's readers do not match.
const PROGRESS: &str = "pipe:2";

const SILENCE_AND_VOLUME: &str = "silencedetect=noise=-35dB:duration=0.5,volumedetect";

/// A run that gave no result, as the researcher reads it.
fn ended_error(tool: &Path, ended: Ended) -> MediaError {
    match ended {
        Ended::NotStarted(e) => {
            MediaError::Tool(format!("could not start {}: {e}", tool.display()))
        }
        Ended::Stopped => MediaError::Stopped,
        Ended::Silent(after) => MediaError::Tool(format!(
            "it made no progress for {} minutes and was stopped. If the file is on a network or \
             external drive, check that it is still connected",
            after.as_secs() / 60
        )),
        // FFmpeg's runs have no overall limit; kept for the match to be complete.
        Ended::TooLong(after) => MediaError::Tool(format!(
            "it ran for more than {} minutes and was stopped",
            after.as_secs() / 60
        )),
        Ended::Lost(e) => MediaError::Tool(format!("it stopped responding: {e}")),
    }
}

fn seconds(ms: u64) -> String {
    format!("{}.{:03}", ms / 1000, ms % 1000)
}

/// The last line of FFmpeg's log that is not a progress report.
fn last_line(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty() && !is_progress(l.trim()))
        .unwrap_or("FFmpeg failed")
        .trim()
        .to_owned()
}

/// A line of `-progress`'s report: `out_time_us=2995374`, `progress=continue`.
fn is_progress(line: &str) -> bool {
    line.split_once('=').is_some_and(|(key, value)| {
        !key.is_empty()
            && key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && !value.contains(char::is_whitespace)
    })
}

/// How far `-progress`'s last report says FFmpeg had come, in milliseconds.
fn reached(log: &str) -> Option<u64> {
    log.lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("out_time_us="))
        .and_then(|us| us.parse::<u64>().ok())
        .map(|us| us / 1000)
}

/// What ffprobe says about a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Probe {
    pub duration_ms: u64,
    pub has_audio: bool,
    pub has_video: bool,
}

#[derive(Deserialize)]
struct ProbeJson {
    #[serde(default)]
    streams: Vec<StreamJson>,
    format: Option<FormatJson>,
}

#[derive(Deserialize)]
struct StreamJson {
    codec_type: Option<String>,
    disposition: Option<Disposition>,
}

#[derive(Deserialize)]
struct Disposition {
    #[serde(default)]
    attached_pic: u8,
}

#[derive(Deserialize)]
struct FormatJson {
    duration: Option<String>,
}

/// The version on the first line `ffmpeg -version` prints:
/// `ffmpeg version 7.1.1 Copyright (c) 2000-2025 the FFmpeg developers`.
fn parse_version(output: &str) -> Option<String> {
    output
        .lines()
        .find_map(|line| line.trim().strip_prefix("ffmpeg version "))
        .and_then(|rest| rest.split_whitespace().next())
        .map(str::to_owned)
}

fn parse_probe(json: &[u8]) -> Result<Probe, MediaError> {
    let probe: ProbeJson =
        serde_json::from_slice(json).map_err(|e| MediaError::Tool(format!("ffprobe: {e}")))?;
    let duration_ms = probe
        .format
        .and_then(|f| f.duration)
        .and_then(|d| d.parse::<f64>().ok())
        .map_or(0, |s| (s * 1000.0).round() as u64);
    let kind = |k: &str| {
        probe.streams.iter().any(|s| {
            s.codec_type.as_deref() == Some(k)
                // Cover art in an MP3 or M4A is a "video" stream; it is not a video.
                && s.disposition.as_ref().is_none_or(|d| d.attached_pic == 0)
        })
    };
    Ok(Probe {
        duration_ms,
        has_audio: kind("audio"),
        has_video: kind("video"),
    })
}

/// Silences and loudness, from FFmpeg's log.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Analysis {
    /// `(start_ms, end_ms)` of each pause of half a second or more.
    pub silences: Vec<(u64, u64)>,
    pub mean_db: Option<f32>,
    pub max_db: Option<f32>,
}

fn parse_analysis(log: &str) -> Analysis {
    let mut analysis = Analysis::default();
    let mut open: Option<u64> = None;
    let value = |line: &str, key: &str| -> Option<f64> {
        let rest = &line[line.find(key)? + key.len()..];
        rest.trim_start()
            .split(|c: char| c.is_whitespace() || c == '|')
            .next()?
            .parse()
            .ok()
    };
    for line in log.lines() {
        if let Some(start) = value(line, "silence_start:") {
            open = Some((start.max(0.0) * 1000.0) as u64);
        } else if let Some(end) = value(line, "silence_end:") {
            let end = (end * 1000.0) as u64;
            analysis.silences.push((open.take().unwrap_or(0), end));
        } else if let Some(mean) = value(line, "mean_volume:") {
            analysis.mean_db = Some(mean as f32);
        } else if let Some(max) = value(line, "max_volume:") {
            analysis.max_db = Some(max as f32);
        }
    }
    analysis
}

#[cfg(test)]
mod tests;
