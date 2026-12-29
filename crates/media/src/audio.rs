//! Recordings: split into pieces at pauses, converted for each provider, and checked before a
//! job starts.
//!
//! iwac-ai-pipelines cuts every twenty minutes exactly; here the cut moves to the longest
//! pause in the minute and a half before that mark, so no word is split. Only when there is
//! no pause at all is the cut made at the mark, and the next piece then starts two seconds
//! earlier so the word on the cut is heard whole once.

use std::path::{Path, PathBuf};

use kalamu_core::{InputKind, PieceRef, PreparedInput, SourceFile, StopSignal, WarningKind};

use crate::ffmpeg::{Ffmpeg, Probe};
use crate::{MediaError, Unprepared, wav};

/// Default length of a piece: what iwac-ai-pipelines found works for Gemini, and short
/// enough that a failed or interrupted piece costs little to redo.
pub const DEFAULT_PIECE_MS: u64 = 20 * 60_000;
/// How far before the target a cut may move to find a pause.
const SEARCH_MS: u64 = 90_000;
/// Repeated at a cut with no pause, so the word on it is heard whole.
pub const OVERLAP_MS: u64 = 2_000;
/// Mean loudness below which a recording is flagged as quiet; speech is usually -30 to -18 dB.
const QUIET_DB: f32 = -35.0;
/// Recordings longer than this get a note that they will be split.
const LONG_MS: u64 = 2 * 60 * 60_000;

pub struct AudioSource {
    path: PathBuf,
    /// The file's own MIME type, when a provider might take it as it is.
    mime: Option<&'static str>,
    duration_ms: u64,
    even_out: bool,
    ffmpeg: Option<Ffmpeg>,
    /// Raised when the job this recording is read for is paused or cancelled.
    stop: StopSignal,
}

/// The MIME type providers expect for an audio file, from its extension.
pub fn audio_mime(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "flac" => "audio/flac",
        "ogg" | "opus" => "audio/ogg",
        "webm" => "audio/webm",
        _ => return None,
    })
}

/// What the review view's player plays, which depends on the webview each operating system
/// gives the app. The app picks one profile and the engine asks it, so nothing here assumes a
/// browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Playback {
    /// Extensions of the recordings the player plays itself.
    plays: &'static [&'static str],
    /// The formats a converted copy may be written in, as MIME types.
    copy: &'static [&'static str],
}

impl Playback {
    /// Chromium, in WebView2 on Windows.
    pub const CHROMIUM: Self = Self {
        plays: &[
            "mp3", "m4a", "aac", "wav", "ogg", "oga", "opus", "flac", "webm", "mp4",
        ],
        copy: &["audio/ogg", "audio/wav"],
    };

    /// WebKit, on macOS. Ogg and WebM play only in its latest releases, so those recordings
    /// are converted, to FLAC, which it has long played, or else WAV.
    pub const WEBKIT: Self = Self {
        plays: &["mp3", "m4a", "aac", "wav", "flac", "mp4"],
        copy: &["audio/flac", "audio/wav"],
    };

    /// WebKitGTK, on Linux, which plays through GStreamer. Only what GStreamer's base and good
    /// plugins decode, which every distribution installs and the AppImage carries: MP3, WAV,
    /// FLAC, Ogg Vorbis and Opus. AAC (`.m4a`, `.aac`, `.mp4`) needs gst-libav, which
    /// distributions may leave out and the AppImage does not carry, so those are converted.
    pub const WEBKITGTK: Self = Self {
        plays: &["mp3", "wav", "flac", "ogg", "oga", "opus"],
        copy: &["audio/flac", "audio/wav"],
    };

    /// Whether the player plays this file itself, so a piece is heard straight from the
    /// recording, with nothing converted first. A file that turns out not to play (an unusual
    /// codec in a common container) falls back to a converted copy.
    pub fn plays(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| self.plays.contains(&ext.to_ascii_lowercase().as_str()))
    }
}

impl Default for Playback {
    /// The player Kalamu first shipped with.
    fn default() -> Self {
        Self::CHROMIUM
    }
}

/// Pieces of at most `target_ms` (plus a quarter for the last one rather than leaving a
/// scrap), cut at the longest pause before each mark. Returns `(start_ms, end_ms)` pairs that
/// cover the whole recording; consecutive pieces touch, or overlap by [`OVERLAP_MS`] where no
/// pause was found.
pub fn plan(duration_ms: u64, silences: &[(u64, u64)], target_ms: u64) -> Vec<(u64, u64)> {
    let target_ms = target_ms.max(60_000);
    let mut pieces = Vec::new();
    let mut start = 0;
    while duration_ms.saturating_sub(start) > target_ms + target_ms / 4 {
        let mark = start + target_ms;
        let pause = silences
            .iter()
            .filter(|(s, e)| *s >= mark.saturating_sub(SEARCH_MS) && *e <= mark && e > s)
            .max_by_key(|(s, e)| e - s);
        match pause {
            Some((s, e)) => {
                let cut = (s + e) / 2;
                pieces.push((start, cut));
                start = cut;
            }
            None => {
                pieces.push((start, mark));
                start = mark - OVERLAP_MS;
            }
        }
    }
    pieces.push((start, duration_ms));
    pieces
}

impl AudioSource {
    pub fn open(source: &SourceFile, ffmpeg: Option<&Ffmpeg>) -> Result<Self, MediaError> {
        Self::open_with_stop(source, ffmpeg, &StopSignal::default())
    }

    /// [`Self::open`], with FFmpeg's runs on it ended as soon as `stop` is raised.
    pub fn open_with_stop(
        source: &SourceFile,
        ffmpeg: Option<&Ffmpeg>,
        stop: &StopSignal,
    ) -> Result<Self, MediaError> {
        let path = PathBuf::from(&source.path);
        let mime = match source.kind {
            InputKind::Audio => audio_mime(&path),
            _ => None,
        };
        if mime.is_none() && ffmpeg.is_none() {
            return Err(MediaError::NeedsConversion(Unprepared::ReadingNeedsFfmpeg));
        }
        Ok(Self {
            path,
            mime,
            duration_ms: source.duration_ms.unwrap_or(0),
            even_out: source.even_out_volume,
            ffmpeg: ffmpeg.cloned(),
            stop: stop.clone(),
        })
    }

    /// Analyses the recording (one decoding pass) and plans its pieces. Without FFmpeg, the
    /// recording is one piece sent as it is. Empty when the pass was stopped.
    pub fn pieces(&self, target_ms: u64) -> Vec<PieceRef> {
        self.try_pieces(target_ms).unwrap_or_default()
    }

    /// [`Self::pieces`], or [`MediaError::Stopped`] when the pass was stopped: then no plan is
    /// made, since cuts at fixed marks would be kept for good once recorded. A pass that fails
    /// otherwise cuts at fixed marks.
    pub fn try_pieces(&self, target_ms: u64) -> Result<Vec<PieceRef>, MediaError> {
        let spans = match &self.ffmpeg {
            Some(ffmpeg) if self.duration_ms > target_ms + target_ms / 4 => {
                let silences = match ffmpeg.analyse_with_stop(&self.path, &self.stop) {
                    Ok(analysis) => analysis.silences,
                    Err(MediaError::Stopped) => return Err(MediaError::Stopped),
                    Err(e) => {
                        tracing::warn!(error = %e, "no silence analysis; cutting at fixed marks");
                        Vec::new()
                    }
                };
                plan(self.duration_ms, &silences, target_ms)
            }
            _ => vec![(0, self.duration_ms)],
        };
        Ok(spans
            .into_iter()
            .enumerate()
            .map(|(index, (start_ms, end_ms))| PieceRef::Segment {
                index: index as u32,
                start_ms,
                end_ms,
            })
            .collect())
    }

    /// One piece in a format the provider takes: the file itself when it is a single piece in
    /// an accepted format with nothing to fix and no heavier than `most_bytes` (the model's
    /// request limit, when it has one), otherwise cut and converted by FFmpeg, which writes a
    /// recording far smaller than a WAV or a FLAC.
    pub fn prepare(
        &self,
        piece: &PieceRef,
        accepted: &[&str],
        file_stem: &str,
        most_bytes: Option<u64>,
    ) -> Result<PreparedInput, MediaError> {
        let PieceRef::Segment {
            index,
            start_ms,
            end_ms,
        } = piece
        else {
            return Err(MediaError::NoSuchPage(piece.label()));
        };
        let whole = *start_ms == 0 && (*end_ms >= self.duration_ms || self.duration_ms == 0);
        if let Some(mime) = self.mime
            && whole
            && !self.even_out
            && accepted.contains(&mime)
            && most_bytes
                .is_none_or(|most| std::fs::metadata(&self.path).is_ok_and(|m| m.len() <= most))
        {
            let bytes = std::fs::read(&self.path).map_err(|e| MediaError::Read {
                path: self.path.display().to_string(),
                message: e.to_string(),
            })?;
            let ext = self
                .path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("mp3");
            return Ok(PreparedInput {
                piece: piece.clone(),
                file_name: format!("{file_stem}.{ext}"),
                mime: mime.to_owned(),
                bytes: bytes.into(),
            });
        }
        let ffmpeg = self.ffmpeg.as_ref().ok_or(MediaError::NeedsConversion(
            Unprepared::ConvertingNeedsFfmpeg,
        ))?;
        let format = ffmpeg
            .choose(accepted)
            .ok_or(MediaError::NeedsConversion(Unprepared::NoAudioFormat))?;
        let bytes = ffmpeg.extract_with_stop(
            &self.path,
            *start_ms,
            self.end(*end_ms),
            format,
            self.even_out,
            &self.stop,
        )?;
        Ok(PreparedInput {
            piece: piece.clone(),
            file_name: format!("{file_stem}-{:02}.{}", index + 1, format.extension()),
            mime: format.mime().to_owned(),
            bytes: bytes.into(),
        })
    }

    /// Where a piece ending at `end_ms` is cut: nowhere for the recording's last, which runs to
    /// the end of the file, whose length may be unknown (0) or stated a little short.
    fn end(&self, end_ms: u64) -> Option<u64> {
        let last = end_ms == 0 || (self.duration_ms > 0 && end_ms >= self.duration_ms);
        (!last).then_some(end_ms)
    }

    /// One piece converted to listen to in the review view, for a recording the player cannot
    /// play itself: in the first of the player's formats this FFmpeg writes, at the encoder's
    /// fastest setting, as recorded, without the volume evened out.
    pub fn listening_copy(
        &self,
        piece: &PieceRef,
        playback: &Playback,
    ) -> Result<PreparedInput, MediaError> {
        let PieceRef::Segment {
            index,
            start_ms,
            end_ms,
        } = piece
        else {
            return Err(MediaError::NoSuchPage(piece.label()));
        };
        let ffmpeg = self
            .ffmpeg
            .as_ref()
            .ok_or(MediaError::NeedsConversion(Unprepared::PlayingNeedsFfmpeg))?;
        let format = ffmpeg
            .choose(playback.copy)
            .ok_or(MediaError::NeedsConversion(Unprepared::NoPlayingFormat))?;
        let bytes = ffmpeg.extract_to_listen(&self.path, *start_ms, self.end(*end_ms), format)?;
        Ok(PreparedInput {
            piece: piece.clone(),
            file_name: format!("listen-{:02}.{}", index + 1, format.extension()),
            mime: format.mime().to_owned(),
            bytes: bytes.into(),
        })
    }
}

/// Length and streams, for a source being added.
pub fn probe(path: &Path, ffmpeg: Option<&Ffmpeg>) -> Option<Probe> {
    ffmpeg?.probe(path).ok()
}

/// How long the recording at `path` lasts, as it was probed. A length FFmpeg does not give (none
/// found, or a file whose container does not say it) is left unknown, never zero, so that a
/// recording is never priced as lasting no time; a WAV file's header gives its own.
pub(crate) fn length(path: &Path, probe: Option<&Probe>) -> Option<u64> {
    let probed = probe.map(|p| p.duration_ms).filter(|&ms| ms > 0);
    probed.or_else(|| wav::duration_ms(path))
}

/// How long the recording at `path` lasts, when that can be told, without reading it whole for
/// its fingerprint as adding it does.
pub fn recording_length(path: &Path, ffmpeg: Option<&Ffmpeg>) -> Result<Option<u64>, MediaError> {
    std::fs::metadata(path).map_err(|e| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    Ok(length(path, probe(path, ffmpeg).as_ref()))
}

/// Checks on a recording before a job: no FFmpeg to read it, no sound track, very quiet, very
/// long. Loudness is sampled, not measured over the whole file, to keep adding files quick.
pub fn warnings(
    path: &Path,
    kind: InputKind,
    probe: Option<&Probe>,
    ffmpeg: Option<&Ffmpeg>,
) -> Vec<WarningKind> {
    let mut out = Vec::new();
    let Some(ffmpeg) = ffmpeg else {
        if kind == InputKind::Video || audio_mime(path).is_none() {
            out.push(WarningKind::ToolMissing);
        }
        return out;
    };
    let Some(probe) = probe else {
        return out;
    };
    if !probe.has_audio {
        out.push(WarningKind::NoSoundTrack);
        return out;
    }
    if probe.duration_ms > LONG_MS {
        out.push(WarningKind::LongRecording {
            minutes: (probe.duration_ms / 60_000) as u32,
            pieces: plan(probe.duration_ms, &[], DEFAULT_PIECE_MS).len() as u32,
        });
    }
    if let Ok(mean) = ffmpeg.sample_loudness(path, probe.duration_ms)
        && mean < QUIET_DB
    {
        out.push(WarningKind::QuietRecording {
            mean_db: mean.round() as i32,
        });
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    #[test]
    fn the_player_plays_common_recordings_itself() {
        for name in [
            "a.mp3", "b.M4A", "c.wav", "d.ogg", "e.opus", "f.flac", "g.webm", "h.mp4",
        ] {
            assert!(Playback::CHROMIUM.plays(Path::new(name)), "{name}");
        }
        for name in [
            "a.wma",
            "b.amr",
            "c.mkv",
            "d.avi",
            "e.mov",
            "f.3gp",
            "no-extension",
        ] {
            assert!(!Playback::CHROMIUM.plays(Path::new(name)), "{name}");
            assert!(!Playback::WEBKIT.plays(Path::new(name)), "{name}");
            assert!(!Playback::WEBKITGTK.plays(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn webkitgtk_hears_aac_through_a_copy_it_plays() {
        for name in ["a.mp3", "b.WAV", "c.flac", "d.ogg", "e.oga", "f.opus"] {
            assert!(Playback::WEBKITGTK.plays(Path::new(name)), "{name}");
        }
        for name in ["a.m4a", "b.aac", "c.mp4", "d.webm"] {
            assert!(!Playback::WEBKITGTK.plays(Path::new(name)), "{name}");
        }
        assert_eq!(Playback::WEBKITGTK.copy, ["audio/flac", "audio/wav"]);
    }

    #[test]
    fn webkit_hears_ogg_and_webm_through_a_copy_it_plays() {
        for name in ["a.mp3", "b.M4A", "c.wav", "d.flac", "e.mp4"] {
            assert!(Playback::WEBKIT.plays(Path::new(name)), "{name}");
        }
        for name in ["a.ogg", "b.opus", "c.oga", "d.webm"] {
            assert!(!Playback::WEBKIT.plays(Path::new(name)), "{name}");
        }
        assert_eq!(Playback::WEBKIT.copy, ["audio/flac", "audio/wav"]);
        assert!(Playback::WEBKIT.copy.iter().all(|m| !m.contains("ogg")));
    }

    #[test]
    fn short_recordings_are_one_piece() {
        assert_eq!(plan(10 * MIN, &[], DEFAULT_PIECE_MS), [(0, 10 * MIN)]);
        // Up to a quarter over the target stays whole rather than leaving a scrap.
        assert_eq!(plan(25 * MIN, &[], DEFAULT_PIECE_MS), [(0, 25 * MIN)]);
    }

    #[test]
    fn cuts_fall_in_the_longest_pause_before_each_mark() {
        let silences = [
            (19 * MIN, 19 * MIN + 600),
            (19 * MIN + 30_000, 19 * MIN + 32_000),
            // After the mark: never used, so a piece never exceeds the target.
            (20 * MIN + 1_000, 20 * MIN + 9_000),
        ];
        let pieces = plan(50 * MIN, &silences, DEFAULT_PIECE_MS);
        assert_eq!(pieces[0], (0, 19 * MIN + 31_000));
        assert_eq!(pieces[1].0, pieces[0].1, "pieces touch at a pause");
        assert_eq!(pieces.last().unwrap().1, 50 * MIN);
        assert!(
            pieces
                .iter()
                .all(|(s, e)| e - s <= DEFAULT_PIECE_MS + DEFAULT_PIECE_MS / 4)
        );
    }

    #[test]
    fn without_a_pause_the_next_piece_repeats_two_seconds() {
        let pieces = plan(60 * MIN, &[], DEFAULT_PIECE_MS);
        assert_eq!(pieces[0], (0, 20 * MIN));
        assert_eq!(pieces[1].0, 20 * MIN - OVERLAP_MS);
        assert_eq!(pieces.last().unwrap().1, 60 * MIN);
    }

    #[test]
    fn a_shorter_target_for_a_stricter_model_makes_more_pieces() {
        assert!(plan(60 * MIN, &[], 10 * MIN).len() > plan(60 * MIN, &[], DEFAULT_PIECE_MS).len());
    }
}
