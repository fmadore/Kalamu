//! Kaldi-compatible 80-bin log-Mel filterbank features for WeSpeaker ResNet34-LM, in pure Rust.
//!
//! Matches `torchaudio.compliance.kaldi.fbank` defaults used when training WeSpeaker on VoxCeleb:
//! 16 kHz mono audio scaled by `32768.0`, 25 ms frame length (400 samples), 10 ms frame shift
//! (160 samples), 512-point FFT, Povey window (`hann^0.85`), per-frame DC offset removal,
//! 0.97 pre-emphasis, 80 triangular Mel bins between 20 Hz and 8,000 Hz, natural log energy,
//! and per-utterance cepstral mean normalisation (CMN).

use std::f32::consts::PI;

use rustfft::{FftPlanner, num_complex::Complex};

use crate::transcription::SAMPLE_RATE;

/// Number of Mel frequency bins expected by WeSpeaker ResNet34-LM.
pub(super) const NUM_MEL_BINS: usize = 80;
/// 25 ms at 16 kHz.
const FRAME_LEN: usize = 400;
/// 10 ms at 16 kHz.
const FRAME_SHIFT: usize = 160;
const FFT_SIZE: usize = 512;
const NUM_FFT_BINS: usize = FFT_SIZE / 2 + 1;
const PREEMPH: f32 = 0.97;
const LOW_FREQ_HZ: f32 = 20.0;
const HIGH_FREQ_HZ: f32 = 8_000.0;
/// `torchaudio.compliance.kaldi.fbank` expects 16-bit PCM amplitude scaling.
const PCM_SCALE: f32 = 32_768.0;

fn hz_to_mel(hz: f32) -> f32 {
    1127.0 * (1.0 + hz / 700.0).ln()
}

/// Precomputed Povey window and Mel triangular filterbank, reused across every embedding in a run.
pub(super) struct FbankExtractor {
    window: Vec<f32>,
    filters: Vec<Vec<(usize, f32)>>,
}

impl FbankExtractor {
    pub(super) fn new() -> Self {
        let window: Vec<f32> = (0..FRAME_LEN)
            .map(|i| {
                let h = 0.5 - 0.5 * (2.0 * PI * i as f32 / (FRAME_LEN - 1) as f32).cos();
                h.powf(0.85)
            })
            .collect();

        let mel_low = hz_to_mel(LOW_FREQ_HZ);
        let mel_high = hz_to_mel(HIGH_FREQ_HZ);
        let mel_delta = (mel_high - mel_low) / (NUM_MEL_BINS + 1) as f32;
        let fft_bin_width = SAMPLE_RATE as f32 / FFT_SIZE as f32;

        // Store only non-zero weights per Mel bin so each frame takes a few hundred multiply-adds.
        let mut filters = Vec::with_capacity(NUM_MEL_BINS);
        for bin in 0..NUM_MEL_BINS {
            let left = mel_low + bin as f32 * mel_delta;
            let center = mel_low + (bin + 1) as f32 * mel_delta;
            let right = mel_low + (bin + 2) as f32 * mel_delta;
            let mut weights = Vec::new();
            for k in 0..(NUM_FFT_BINS - 1) {
                let mel = hz_to_mel(k as f32 * fft_bin_width);
                let up = (mel - left) / (center - left);
                let down = (right - mel) / (right - center);
                let weight = up.min(down).max(0.0);
                if weight > 0.0 {
                    weights.push((k, weight));
                }
            }
            filters.push(weights);
        }

        Self { window, filters }
    }

    /// Computes `(num_frames, flattened [num_frames * 80])` mean-normalised log-Mel features from
    /// 16 kHz mono `f32` samples in `[-1, 1]`. Returns `(0, [])` when `samples` is shorter than
    /// one frame (25 ms).
    pub(super) fn extract(&self, samples: &[f32]) -> (usize, Vec<f32>) {
        if samples.len() < FRAME_LEN {
            return (0, Vec::new());
        }
        let num_frames = (samples.len() - FRAME_LEN) / FRAME_SHIFT + 1;
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let mut buf = vec![Complex::new(0.0f32, 0.0f32); FFT_SIZE];
        let mut out = vec![0.0f32; num_frames * NUM_MEL_BINS];

        for frame_idx in 0..num_frames {
            let offset = frame_idx * FRAME_SHIFT;
            let frame = &samples[offset..offset + FRAME_LEN];
            let mean = frame.iter().map(|&s| s * PCM_SCALE).sum::<f32>() / FRAME_LEN as f32;
            for i in 0..FRAME_LEN {
                let cur = frame[i] * PCM_SCALE - mean;
                let prev = if i == 0 {
                    cur
                } else {
                    frame[i - 1] * PCM_SCALE - mean
                };
                let emphasized = cur - PREEMPH * prev;
                buf[i] = Complex::new(emphasized * self.window[i], 0.0);
            }
            for c in &mut buf[FRAME_LEN..FFT_SIZE] {
                *c = Complex::new(0.0, 0.0);
            }
            fft.process(&mut buf);

            let row = &mut out[frame_idx * NUM_MEL_BINS..(frame_idx + 1) * NUM_MEL_BINS];
            for (bin, weights) in self.filters.iter().enumerate() {
                let mut energy = 0.0f32;
                for &(k, w) in weights {
                    let c = buf[k];
                    energy += w * (c.re * c.re + c.im * c.im);
                }
                row[bin] = energy.max(f32::EPSILON).ln();
            }
        }

        // Per-utterance cepstral mean normalisation (subtract each bin's mean across frames).
        for bin in 0..NUM_MEL_BINS {
            let sum: f32 = (0..num_frames).map(|f| out[f * NUM_MEL_BINS + bin]).sum();
            let mean = sum / num_frames as f32;
            for f in 0..num_frames {
                out[f * NUM_MEL_BINS + bin] -= mean;
            }
        }

        (num_frames, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_audio_returns_no_frames() {
        let ext = FbankExtractor::new();
        assert_eq!(ext.extract(&[]), (0, Vec::new()));
        assert_eq!(ext.extract(&vec![0.0; FRAME_LEN - 1]), (0, Vec::new()));
    }

    #[test]
    fn features_have_expected_shape_are_finite_and_zero_mean_per_bin() {
        let ext = FbankExtractor::new();
        // 1 second of 440 Hz tone at 16 kHz -> (16000 - 400) / 160 + 1 = 98 frames.
        let samples: Vec<f32> = (0..SAMPLE_RATE)
            .map(|i| (2.0 * PI * 440.0 * i as f32 / SAMPLE_RATE as f32).sin() * 0.25)
            .collect();
        let (frames, data) = ext.extract(&samples);
        assert_eq!(frames, 98);
        assert_eq!(data.len(), 98 * NUM_MEL_BINS);
        assert!(data.iter().all(|v| v.is_finite()));
        for bin in 0..NUM_MEL_BINS {
            let mean: f32 = (0..frames)
                .map(|f| data[f * NUM_MEL_BINS + bin])
                .sum::<f32>()
                / frames as f32;
            assert!(mean.abs() < 1e-4, "bin {bin} mean {mean}");
        }
    }

    #[test]
    fn pure_silence_remains_finite() {
        let ext = FbankExtractor::new();
        let (frames, data) = ext.extract(&vec![0.0; 1_600]);
        assert!(frames > 0);
        assert!(data.iter().all(|v| v.is_finite()));
    }
}
