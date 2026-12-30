//! The two networks the labels are made with, run by RTen: who speaks when in ten seconds of
//! sound (pyannote's), and what a voice is like (WeSpeaker's).

use std::path::Path;

use rten::op_types as op;
use rten_tensor::NdTensorView;
use rten_tensor::prelude::*;

use super::fbank::NUM_MEL_BINS;
use crate::onnx::{Network, Threads};

/// The voices the first network tells apart in one window, two of them at once at most.
pub(super) const LOCAL_SPEAKERS: usize = 3;

/// Which of them speak, for each of the seven answers the first network chooses from.
const POWERSET: [[bool; LOCAL_SPEAKERS]; 7] = [
    [false, false, false], // silence
    [true, false, false],
    [false, true, false],
    [false, false, true],
    [true, true, false],
    [true, false, true],
    [false, true, true],
];

pub(super) struct Networks {
    talk: Network,
    voice: Network,
}

impl Networks {
    /// The networks in the files at `talk` and `voice`.
    pub fn open(talk: &Path, voice: &Path) -> Result<Self, String> {
        let talk = Network::open(
            talk,
            &[
                &op::Abs,
                &op::Add,
                &op::Concat,
                &op::ConstantOfShape,
                &op::Conv,
                &op::Equal,
                &op::Gather,
                &op::If,
                &op::InstanceNormalization,
                &op::LSTM,
                &op::LeakyRelu,
                &op::LogSoftmax,
                &op::MatMul,
                &op::MaxPool,
                &op::Reshape,
                &op::Shape,
                &op::Slice,
                &op::Transpose,
                &op::Unsqueeze,
            ],
        )?;
        let voice = Network::open(
            voice,
            &[
                &op::Add,
                &op::Cast,
                &op::Concat,
                &op::Conv,
                &op::Div,
                &op::Flatten,
                &op::Gather,
                &op::Gemm,
                &op::Mul,
                &op::ReduceMean,
                &op::ReduceProd,
                &op::Relu,
                &op::Shape,
                &op::Sqrt,
                &op::Sub,
                &op::Transpose,
                &op::Unsqueeze,
            ],
        )?;
        Ok(Self { talk, voice })
    }

    /// Which voices speak in `window`, some seconds of sound: for each of its frames, a sixtieth
    /// of a second long.
    pub fn who_speaks(
        &self,
        window: &[f32],
        threads: &Threads,
    ) -> Result<Vec<[bool; LOCAL_SPEAKERS]>, String> {
        let input = NdTensorView::from_data([1, 1, window.len()], window);
        let scores = self.talk.answer::<3, 3>(input, threads)?;
        let [_, _, classes] = scores.shape();
        if classes != POWERSET.len() {
            return Err(format!("{classes} answers to choose from, not seven"));
        }
        let scores = scores.into_data();
        Ok(scores.chunks_exact(classes).map(best).collect())
    }

    /// What the voice is like whose features, `frames` rows of them, are `features`.
    pub fn voice(
        &self,
        frames: usize,
        features: &[f32],
        threads: &Threads,
    ) -> Result<Vec<f32>, String> {
        let input = NdTensorView::from_data([1, frames, NUM_MEL_BINS], features);
        Ok(self.voice.answer::<3, 2>(input, threads)?.to_vec())
    }
}

/// The voices that speak by the highest of the seven `scores`, the first of two as high.
fn best(scores: &[f32]) -> [bool; LOCAL_SPEAKERS] {
    let highest = (1..scores.len()).fold(0, |best, class| {
        if scores[class] > scores[best] {
            class
        } else {
            best
        }
    });
    POWERSET[highest]
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// What ONNX Runtime answers to the same sound and the same features
    /// (`fixtures/small-speaker-networks.py`).
    const SCORES: [[f32; 7]; 5] = [
        [-11.693, -13.098, -1.544, -3.638, -0.276, -6.523, -9.189],
        [-9.327, -10.787, -1.729, -4.364, -0.218, -5.839, -5.878],
        [-8.114, -8.503, -0.439, -3.541, -1.359, -2.703, -6.396],
        [-8.452, -7.330, -1.805, -7.369, -7.112, -0.185, -6.344],
        [-11.454, -12.721, -1.721, -3.498, -0.236, -6.894, -10.048],
    ];
    const VOICE: [f32; 6] = [0.192, -0.700, 0.140, -0.018, -0.709, 0.545];

    fn assert_close(answer: &[f32], expected: &[f32]) {
        assert_eq!(answer.len(), expected.len());
        for (value, expected) in answer.iter().zip(expected) {
            assert!((value - expected).abs() < 0.01, "{answer:?}");
        }
    }

    /// Two networks of a few hundred weights made of every operation of the two models: what runs
    /// them is checked on each system, where the models are not.
    #[test]
    fn every_operation_of_the_two_models_runs_and_answers_as_onnx_runtime_does() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        let small = |name: &str| fixtures.join(name);
        let networks =
            Networks::open(&small("small-talk.onnx"), &small("small-voice.onnx")).unwrap();
        let threads = Threads::new(1);

        let sound: Vec<f32> = (0..2_000)
            .map(|i| (i as f32 / 9.0).sin() * (i as f32 + 400.0) / 2_000.0)
            .collect();
        let input = NdTensorView::from_data([1, 1, sound.len()], sound.as_slice());
        let scores = networks.talk.answer::<3, 3>(input, &threads).unwrap();
        assert_close(&scores.into_data(), SCORES.as_flattened());
        let speaking = networks.who_speaks(&sound, &threads).unwrap();
        let (both, second, ends) = (
            [true, true, false],
            [false, true, false],
            [true, false, true],
        );
        assert_eq!(speaking, [both, both, second, ends, both]);

        let features: Vec<f32> = (0..20 * NUM_MEL_BINS)
            .map(|i| (i as f32 / 7.0).sin())
            .collect();
        let voice = networks.voice(20, &features, &threads).unwrap();
        assert_close(&voice, &VOICE);
    }

    #[test]
    fn the_first_of_two_answers_as_high_is_taken() {
        assert_eq!(best(&[0.0; 7]), [false; 3]);
        assert_eq!(
            best(&[-3.0, -3.0, -1.0, -2.0, -1.0, -3.0, -3.0]),
            [false, true, false]
        );
    }
}
