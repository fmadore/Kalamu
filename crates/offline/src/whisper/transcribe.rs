//! One piece decoded window by window, in the app or in the Vulkan helper alike: each window's
//! speech, its language detected or reused, the names to spell as the prompt, and the lines
//! Whisper invents cut.

use kalamu_core::{Segment, StopSignal};
use whisper_rs::{FullParams, WhisperContext, WhisperState};

use crate::cpu::threads;
use crate::speech_helper as helper;
use crate::transcription::SAMPLE_RATE;
use crate::transcription::audio::{WINDOW, loudest_stretch, windows};
use crate::transcription::text::without_loops;
use crate::transcription::vad::Vad;
use crate::transcription::window::{padded, preview, push_lines, speech_in};

use super::engine::{self, RawSegment};
use super::language;
use super::prompt::{Prompt, initial_prompt, is_silence};

/// How much of a window its language is detected on: what Whisper's encoder reads at once.
const DETECT: usize = 30 * SAMPLE_RATE;

/// whisper.cpp's abort callback, without `unsafe`, which this workspace forbids. whisper-rs
/// 0.16's `set_abort_callback_safe` gives its trampoline a pointer to a `Box<dyn FnMut() ->
/// bool>` but reads it as the closure's own type: correct only when that type is the boxed one,
/// as here, never for a bare closure. It also never frees the box: a few bytes, and one
/// `StopSignal` handle, per window.
fn stop_when(params: &mut FullParams<'_, '_>, stop: &StopSignal) {
    let stop = stop.clone();
    let callback: Box<dyn FnMut() -> bool> = Box::new(move || stop.is_stopped());
    params.set_abort_callback_safe::<_, Box<dyn FnMut() -> bool>>(Some(callback));
}

/// Where the windows of one piece are decoded.
pub(super) enum Runner<'a> {
    InProcess {
        context: &'a WhisperContext,
        state: WhisperState,
    },
    Helper(&'a mut helper::Worker),
}

impl Runner<'_> {
    fn text_context(&self) -> i32 {
        match self {
            Self::InProcess { context, .. } => context.n_text_ctx(),
            Self::Helper(worker) => worker.text_context,
        }
    }

    fn tokenize(
        &mut self,
        text: &str,
        stop: &StopSignal,
    ) -> Result<Option<Vec<i32>>, helper::Failure> {
        match self {
            // Every token stands for at least one byte, so the text's length is room enough:
            // whisper-rs mishandles whisper.cpp's "needs more room" answer.
            Self::InProcess { context, .. } => Ok(context.tokenize(text, text.len() + 1).ok()),
            Self::Helper(worker) => worker.tokenize(text, stop),
        }
    }

    fn detect(
        &mut self,
        samples: &[f32],
        threads: usize,
        stop: &StopSignal,
    ) -> Result<Option<i32>, helper::Failure> {
        match self {
            Self::InProcess { state, .. } => engine::detect_language(state, samples, threads)
                .map_err(|e| helper::Failure::Failed(e.to_string())),
            Self::Helper(worker) => {
                worker.detect(samples, i32::try_from(threads).unwrap_or(1), stop)
            }
        }
    }

    fn decode(
        &mut self,
        decode: &engine::Decode,
        samples: &[f32],
        stop: &StopSignal,
    ) -> Result<Vec<RawSegment>, helper::Failure> {
        match self {
            Self::InProcess { state, .. } => {
                let mut params = engine::params(decode);
                stop_when(&mut params, stop);
                match state.full(params, samples) {
                    Ok(()) => Ok(engine::segments(state)),
                    Err(_) if stop.is_stopped() => Err(helper::Failure::Stopped),
                    Err(error) => Err(helper::Failure::Failed(error.to_string())),
                }
            }
            Self::Helper(worker) => worker.decode(decode, samples, stop),
        }
    }
}

pub(super) struct Transcript {
    pub segments: Vec<Segment>,
    pub detected: Option<String>,
}

/// What a transcription asks beside the audio.
#[derive(Debug, Default)]
pub(super) struct Job {
    /// The language chosen; detected window by window when `None`.
    pub language: Option<String>,
    /// The names and words to spell.
    pub terms: Vec<String>,
    /// Write English rather than the language spoken.
    pub translate: bool,
}

/// Transcribe `samples` with `runner`, decoding only the speech when `vad` is given. The caller
/// turns a failure into the error the engine needs: a helper's sends the piece to the processor.
pub(super) fn transcribe(
    runner: &mut Runner<'_>,
    samples: &[f32],
    job: &Job,
    mut vad: Option<&mut Vad>,
    stop: &StopSignal,
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
) -> Result<Transcript, helper::Failure> {
    let threads = usize::try_from(threads(
        std::thread::available_parallelism().map_or(2, usize::from),
    ))
    .unwrap_or(1);
    let budget = usize::try_from(runner.text_context() / 2 - 1).unwrap_or(0);
    let prompt = Prompt::try_fit(&job.terms, budget, |text| runner.tokenize(text, stop))?;
    if initial_prompt(&job.terms).is_some_and(|offered| offered != prompt.text) {
        tracing::warn!(
            kept = prompt.len(),
            "Whisper's prompt holds only the first names and words; provenance lists all those offered"
        );
    }
    let mut segments = Vec::new();
    // How long each language detected was spoken, to name the recording's.
    let mut heard: Vec<(&'static str, usize)> = Vec::new();
    let mut languages = language::Languages::new(job.language.as_deref());
    let spans = windows(samples, WINDOW);
    let total = spans.len();
    for (window_index, (start, end)) in spans.into_iter().enumerate() {
        if stop.is_stopped() {
            return Err(helper::Failure::Stopped);
        }
        // No speech in this window: nothing to decode.
        let Some(speech) = speech_in(&samples[start..end], vad.as_deref_mut()) else {
            continue;
        };
        let speech_ms = (speech.samples.len() * 1000 / SAMPLE_RATE) as u64;
        let audio = padded(&speech);
        let asked = languages.for_window(speech_ms);
        let detected = match asked {
            Some(_) => None,
            None => {
                let (from, to) = loudest_stretch(&audio, DETECT);
                let mut stretch = audio[from..to].to_vec();
                stretch.resize(stretch.len().max(SAMPLE_RATE), 0.0);
                runner
                    .detect(&stretch, threads, stop)?
                    .and_then(whisper_rs::get_lang_str)
            }
        };
        // Detection is a pass of its own, which whisper.cpp cannot stop midway.
        if stop.is_stopped() {
            return Err(helper::Failure::Stopped);
        }
        let decode = engine::Decode {
            language: asked.map(str::to_owned).or(detected.map(str::to_owned)),
            translate: job.translate,
            threads: i32::try_from(threads).unwrap_or(1),
            prompt: prompt.tokens.clone(),
        };
        let before = segments.len();
        let lines = runner.decode(&decode, &audio, stop)?;
        push_lines(&mut segments, lines, start, &speech, |line, text| {
            !is_silence(line) && !prompt.is_echo(text)
        });
        let kept_speech = segments.len() > before;
        if kept_speech && let Some(lang) = detected {
            match heard.iter_mut().find(|(l, _)| *l == lang) {
                Some((_, length)) => *length += speech.samples.len(),
                None => heard.push((lang, speech.samples.len())),
            }
        }
        languages.observe(speech_ms, asked, kept_speech, detected);
        preview(on_preview, window_index, total, &segments);
    }
    let detected = heard
        .iter()
        .max_by_key(|(_, length)| *length)
        .map(|(lang, _)| (*lang).to_owned());
    Ok(Transcript {
        segments: without_loops(segments),
        detected,
    })
}
