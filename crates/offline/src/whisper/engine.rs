//! What Whisper in the app (`whisper/mod.rs`) and the Vulkan helper (`helpers/whisper-vulkan`)
//! share: how a window is decoded, how its language is detected, and what whisper.cpp reports of
//! each line. Compiled into both from this one file (the helper includes it by path), so a window
//! decoded on the graphics processor is asked for exactly as one decoded on the processor. Ported
//! from Live Translation's `whisper-vulkan/src/engine.rs`, with Kalamu's decoding: beam search,
//! subtitle-length lines.
//!
//! The wire framing and message types live in the `kalamu-speech-protocol` crate (no `whisper-rs`
//! dependency) so `helpers/transcribe-helper` shares them without linking whisper.cpp.

use whisper_rs::{FullParams, SamplingStrategy, WhisperError, WhisperSegment, WhisperState};

#[allow(
    unused_imports,
    reason = "re-exported for helpers/whisper-vulkan which includes this file by path"
)]
pub use kalamu_speech_protocol::{
    Decode, Devices, MAX_LINE_CHARS, RawSegment, Request, Response, bytes_to_samples, read_frame,
    receive, samples_to_bytes, send, write_frame,
};

/// whisper.cpp's own command-line default for file transcription.
pub const BEAM_SIZE: i32 = 5;

/// whisper.cpp's parameters for `decode`.
pub fn params(decode: &Decode) -> FullParams<'_, '_> {
    let mut params = FullParams::new(SamplingStrategy::BeamSearch {
        beam_size: BEAM_SIZE,
        patience: -1.0,
    });
    params.set_language(decode.language.as_deref());
    params.set_translate(decode.translate);
    params.set_n_threads(decode.threads);
    // Each window starts fresh: carrying text over is what lets Whisper fall into repeating
    // itself for minutes. The names to spell are given to every window, as tokens: whisper.cpp
    // clears the earlier text first, then puts them in front of each decoding pass.
    params.set_no_context(true);
    if !decode.prompt.is_empty() {
        params.set_tokens(&decode.prompt);
    }
    // Lines of subtitle length, cut between words at the tokens' own times.
    params.set_token_timestamps(true);
    params.set_split_on_word(true);
    params.set_max_len(MAX_LINE_CHARS);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_print_special(false);
    params.set_suppress_blank(true);
    params.set_suppress_nst(true);
    params
}

/// The language spoken in `samples`, as whisper.cpp's id; `None` when it cannot tell.
pub fn detect_language(
    state: &mut WhisperState,
    samples: &[f32],
    threads: usize,
) -> Result<Option<i32>, WhisperError> {
    state.pcm_to_mel(samples, threads)?;
    let (id, _) = state.lang_detect(0, threads)?;
    Ok((id >= 0).then_some(id))
}

/// Every line of the window `state` last decoded.
pub fn segments(state: &WhisperState) -> Vec<RawSegment> {
    state.as_iter().filter_map(|s| raw_segment(&s)).collect()
}

fn raw_segment(segment: &WhisperSegment<'_>) -> Option<RawSegment> {
    let text = segment.to_str_lossy().ok()?.into_owned();
    let tokens = segment.n_tokens();
    let mean_logprob = if tokens > 0 {
        (0..tokens)
            .filter_map(|i| segment.get_token(i))
            .map(|token| token.token_data().plog)
            .sum::<f32>()
            / tokens as f32
    } else {
        0.0
    };
    Some(RawSegment {
        text,
        start_cs: segment.start_timestamp(),
        end_cs: segment.end_timestamp(),
        no_speech: segment.no_speech_probability(),
        mean_logprob,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_decoding_asked_for_is_kalamus() {
        // whisper-rs exposes no getters; its Debug output shows the native parameters.
        let decode = Decode {
            language: Some("fr".into()),
            translate: false,
            threads: 4,
            prompt: vec![1, 2, 3],
        };
        let shown = format!("{:?}", params(&decode));
        for expected in [
            "beam_size: 5,",
            "no_context: true,",
            "token_timestamps: true,",
            "split_on_word: true,",
            "max_len: 84,",
            "prompt_n_tokens: 3,",
            "n_threads: 4,",
        ] {
            assert!(shown.contains(expected), "{expected} not in {shown}");
        }
    }
}
