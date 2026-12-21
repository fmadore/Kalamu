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

    /// Length and streams of an audio or video file.
    pub fn probe(&self, path: &Path) -> Result<Probe, MediaError> {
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

    /// The span `[start_ms, end_ms)` as mono 16 kHz audio in `format`, optionally with the
    /// volume evened out. Read into memory: a twenty-minute piece is a few megabytes.
    pub fn extract(
        &self,
        path: &Path,
        start_ms: u64,
        end_ms: u64,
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
        end_ms: u64,
        format: AudioFormat,
        even_out: bool,
        stop: &StopSignal,
    ) -> Result<Vec<u8>, MediaError> {
        let encoder = format.encoder_args();
        self.extract_with(path, (start_ms, end_ms), &encoder, even_out, stop)
    }

    /// The span `[start_ms, end_ms)` to listen to in the review view: like [`Self::extract`],
    /// at the encoder's fastest setting, which for Opus gives the same size in a third of the
    /// time. Never for what is sent to a provider.
    pub fn extract_to_listen(
        &self,
        path: &Path,
        start_ms: u64,
        end_ms: u64,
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
        (start_ms, end_ms): (u64, u64),
        encoder_args: &[&str],
        even_out: bool,
        stop: &StopSignal,
    ) -> Result<Vec<u8>, MediaError> {
        let path_text = path.to_string_lossy();
        let (start, length) = (seconds(start_ms), seconds(end_ms.saturating_sub(start_ms)));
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
            "-t",
            &length,
            "-i",
            &path_text,
            "-map",
            "0:a:0",
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
        ];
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
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn reads_length_and_streams_and_ignores_cover_art() {
        let json = br#"{"streams":[{"codec_type":"audio"},{"codec_type":"video","disposition":{"attached_pic":1}}],
            "format":{"duration":"3725.480000"}}"#;
        let probe = parse_probe(json).unwrap();
        assert_eq!(probe.duration_ms, 3_725_480);
        assert!(probe.has_audio);
        assert!(!probe.has_video);
    }

    #[test]
    fn reads_the_version_from_its_first_line() {
        let output = "ffmpeg version n7.1-12-g1234abc Copyright (c) 2000-2025 the FFmpeg developers\n\
                      built with clang version 19.1.0\n";
        assert_eq!(parse_version(output).as_deref(), Some("n7.1-12-g1234abc"));
        assert_eq!(parse_version("something else\n"), None);
    }

    #[test]
    fn reads_silences_and_loudness_from_the_log() {
        let log = "[silencedetect @ 0x1] silence_start: 12.5\n\
                   [silencedetect @ 0x1] silence_end: 14.25 | silence_duration: 1.75\n\
                   [silencedetect @ 0x1] silence_start: -0.01\n\
                   [silencedetect @ 0x1] silence_end: 0.8 | silence_duration: 0.81\n\
                   [Parsed_volumedetect_1 @ 0x2] mean_volume: -27.4 dB\n\
                   [Parsed_volumedetect_1 @ 0x2] max_volume: -3.1 dB\n";
        let analysis = parse_analysis(log);
        assert_eq!(analysis.silences, [(12_500, 14_250), (0, 800)]);
        assert_eq!(analysis.mean_db, Some(-27.4));
        assert_eq!(analysis.max_db, Some(-3.1));
    }

    #[test]
    fn picks_compressed_formats_the_provider_takes() {
        let with_opus = Ffmpeg {
            ffmpeg: PathBuf::new(),
            ffprobe: PathBuf::new(),
            opus: true,
            video_frames: false,
        };
        let without = Ffmpeg {
            opus: false,
            ..with_opus.clone()
        };
        let openai = ["audio/webm", "audio/mpeg", "audio/mp4", "audio/wav"];
        assert_eq!(with_opus.choose(&openai), Some(AudioFormat::WebmOpus));
        assert_eq!(without.choose(&openai), Some(AudioFormat::Wav));
        let gemini = ["audio/flac", "audio/ogg", "audio/mpeg"];
        assert_eq!(with_opus.choose(&gemini), Some(AudioFormat::OggOpus));
        assert_eq!(without.choose(&gemini), Some(AudioFormat::Flac));
        assert_eq!(
            without.choose(&[kalamu_core::PCM_16K_MONO]),
            Some(AudioFormat::Pcm16k)
        );
        assert_eq!(with_opus.choose(&["audio/mpeg"]), None);
    }

    #[test]
    fn pictures_written_one_after_the_other_are_told_apart() {
        let one = [0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 0xFF, 0x00, 3, 0xFF, 0xD9];
        // An end marker's bytes inside a segment, not followed by a start: not an end.
        let two = [0xFF, 0xD8, 0xFF, 0xD9, 7, 7, 0xFF, 0xD9];
        let stream = [&one[..], &two[..]].concat();
        assert_eq!(split_jpegs(&stream), [one.to_vec(), two.to_vec()]);
        assert_eq!(split_jpegs(&one), [one.to_vec()]);
        assert!(split_jpegs(&[]).is_empty());
        assert!(split_jpegs(b"no picture").is_empty());
        // A picture cut short is dropped, those before it kept.
        let cut = [&one[..], &two[..5]].concat();
        assert_eq!(split_jpegs(&cut), [one.to_vec()]);
    }

    /// With a real FFmpeg that can sample video (on PATH in development; skipped where there
    /// is none, as with the bundled audio-only build): frames come back as pictures of the
    /// size asked, and nothing is written beside the video or in the temporary folder.
    #[test]
    fn frames_of_a_real_video_come_through_the_pipe_and_leave_nothing_on_disk() {
        let Some(ffmpeg) = Ffmpeg::locate(&[]).filter(Ffmpeg::supports_video_frames) else {
            eprintln!("no FFmpeg that samples video found; skipped");
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let video = dir.path().join("test.avi");
        let made = quiet(Command::new(&ffmpeg.ffmpeg).args([
            "-hide_banner",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=4:size=320x240:rate=5",
            "-c:v",
            "mjpeg",
        ]))
        .arg(&video)
        .status();
        if !made.is_ok_and(|status| status.success()) {
            eprintln!("this FFmpeg cannot make the test video; skipped");
            return;
        }
        let frames = ffmpeg
            .extract_video_frames(&video, 0, 4000, 3, 160, &StopSignal::default())
            .unwrap();
        assert_eq!(frames.len(), 3);
        for frame in &frames {
            let picture = image::load_from_memory(frame).unwrap();
            assert_eq!((picture.width(), picture.height()), (160, 120));
        }
        let left: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, ["test.avi"]);
    }

    /// With a real FFmpeg (on PATH in development; skipped where there is none): a recording
    /// with a pause in the middle is measured, its pause found, and pieces written in every
    /// format.
    #[test]
    fn probes_analyses_and_converts_a_real_recording() {
        let Some(ffmpeg) = Ffmpeg::locate(&[]) else {
            eprintln!("no FFmpeg found; skipped");
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let wav = dir.path().join("pause.wav");
        let tone = "aevalsrc='if(between(t,3,5),0,0.5*sin(2*PI*440*t))':s=44100:d=8";
        let made = quiet(Command::new(&ffmpeg.ffmpeg).args([
            "-hide_banner",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            tone,
            "-ac",
            "2",
        ]))
        .arg(&wav)
        .status()
        .unwrap();
        assert!(made.success());

        let probe = ffmpeg.probe(&wav).unwrap();
        assert!((7_900..=8_100).contains(&probe.duration_ms), "{probe:?}");
        assert!(probe.has_audio && !probe.has_video);

        let analysis = ffmpeg.analyse(&wav).unwrap();
        assert!(
            analysis
                .silences
                .iter()
                .any(|(s, e)| (2_900..3_200).contains(s) && (4_800..5_100).contains(e)),
            "{analysis:?}"
        );

        let pcm = ffmpeg
            .extract(&wav, 1_000, 3_000, AudioFormat::Pcm16k, false)
            .unwrap();
        assert_eq!(
            pcm.len(),
            2 * 16_000 * 2,
            "two seconds of 16 kHz mono samples"
        );
        for format in [AudioFormat::Flac, AudioFormat::Wav] {
            assert!(
                !ffmpeg
                    .extract(&wav, 0, 8_000, format, true)
                    .unwrap()
                    .is_empty()
            );
        }
        if ffmpeg.opus {
            let ogg = ffmpeg
                .extract(&wav, 0, 8_000, AudioFormat::OggOpus, false)
                .unwrap();
            assert!(ogg.starts_with(b"OggS"));
        }
    }

    #[test]
    fn an_error_is_read_past_the_progress_reports() {
        let log = b"[in#0 @ 0x1] Error opening input: No such file or directory\n\
                    out_time_us=0\nspeed=N/A\nprogress=end\n";
        assert_eq!(
            last_line(log),
            "[in#0 @ 0x1] Error opening input: No such file or directory"
        );
        assert!(!is_progress(
            "size=N/A time=00:00:02.99 bitrate=N/A speed= 317x"
        ));
    }

    /// With a real FFmpeg: a run asked to stop ends as stopped, not as failed, and writes
    /// nothing.
    #[test]
    fn a_stopped_run_is_not_a_failure() {
        let Some(ffmpeg) = Ffmpeg::locate(&[]) else {
            eprintln!("no FFmpeg found; skipped");
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let wav = dir.path().join("tone.wav");
        let mut command = Command::new(&ffmpeg.ffmpeg);
        command
            .args(["-hide_banner", "-v", "error", "-f", "lavfi", "-i"])
            .arg("sine=d=600")
            .arg(&wav);
        assert!(quiet(&mut command).status().unwrap().success());
        let stop = StopSignal::default();
        stop.stop();
        assert!(matches!(
            ffmpeg.analyse_with_stop(&wav, &stop),
            Err(MediaError::Stopped)
        ));
        assert!(matches!(
            ffmpeg.extract_with_stop(&wav, 0, 600_000, AudioFormat::Wav, false, &stop),
            Err(MediaError::Stopped)
        ));
        // Unstopped, the progress reports are not taken for the log.
        let analysis = ffmpeg.analyse(&wav).unwrap();
        assert!(analysis.mean_db.is_some(), "{analysis:?}");
    }

    #[test]
    fn times_are_written_as_seconds_with_milliseconds() {
        assert_eq!(seconds(1_234_567), "1234.567");
        assert_eq!(seconds(5), "0.005");
    }
}
