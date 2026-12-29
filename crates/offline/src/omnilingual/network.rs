//! The model run by RTen, which is written in Rust: its file opened, and a passage of talk put
//! through it on threads of its own.

use std::path::Path;
use std::sync::Arc;

use rten::{Model, ModelOptions, OpRegistry, RunOptions, ThreadPool, op_types as op};
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, NdTensorView};

/// The runtime, for provenance: the version `Cargo.toml` asks for.
pub(super) const RUNTIME: &str = "rten-0.28.0";

pub(super) struct Network {
    model: Model,
    threads: Arc<ThreadPool>,
}

/// The model's answer: for each fiftieth of a second, a score for every character it writes.
pub(super) struct Scores {
    pub values: Vec<f32>,
    /// How many characters each fiftieth of a second has a score for.
    pub width: usize,
}

impl Network {
    /// The model in the ONNX file at `path`, to run on `threads` threads. Only the operations it
    /// is made of are kept in the app.
    pub fn open(path: &Path, threads: usize) -> Result<Self, String> {
        let operations = OpRegistry::with_ops(&[
            &op::Add,
            &op::Cast,
            &op::Concat,
            &op::Conv,
            &op::Div,
            &op::DynamicQuantizeLinear,
            &op::Erf,
            &op::MatMul,
            &op::MatMulInteger,
            &op::Mod,
            &op::Mul,
            &op::Pow,
            &op::ReduceMean,
            &op::Reshape,
            &op::Shape,
            &op::Slice,
            &op::Softmax,
            &op::Sqrt,
            &op::Sub,
            &op::Transpose,
            &op::Unsqueeze,
        ]);
        let model = ModelOptions::with_ops(operations)
            .load_file(path)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            model,
            threads: Arc::new(ThreadPool::with_num_threads(threads)),
        })
    }

    /// What the model hears in `samples`, at most forty seconds of them.
    pub fn run(&self, samples: &[f32]) -> Result<Scores, String> {
        let input = normalised(samples);
        let input = NdTensorView::from_data([1, input.len()], input.as_slice());
        let mut options = RunOptions::default();
        options.thread_pool = Some(self.threads.clone());
        let answer = self
            .model
            .run_one(input.into(), Some(options))
            .map_err(|e| e.to_string())?;
        let answer: NdTensor<f32, 3> = answer
            .try_into()
            .map_err(|_| "the model's answer is not a score for each character".to_string())?;
        let [_, _, width] = answer.shape();
        Ok(Scores {
            values: answer.into_data(),
            width,
        })
    }
}

/// The sound as the model was trained on it: its mean taken away, and as loud as any other.
fn normalised(samples: &[f32]) -> Vec<f32> {
    let count = samples.len().max(1) as f32;
    let mean = samples.iter().sum::<f32>() / count;
    let variance = samples.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / count;
    let scale = (variance + 1e-7).sqrt();
    samples.iter().map(|s| (s - mean) / scale).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// What ONNX Runtime answers to the same sound (`fixtures/small-network.py`).
    const EXPECTED: [[f32; 6]; 5] = [
        [0.249, 0.996, 0.470, 0.183, 0.292, -0.923],
        [1.005, -0.573, 2.386, 1.694, -2.823, 3.355],
        [-1.004, 0.165, -2.431, -1.776, 2.609, -2.893],
        [0.556, 0.991, 1.213, 0.723, -0.472, -0.101],
        [1.005, -0.579, 2.385, 1.693, -2.826, 3.361],
    ];

    /// A network of a few thousand weights made of every operation of the model's: what runs it is
    /// checked on each system, the model itself being too large to be.
    #[test]
    fn every_operation_of_the_model_runs_and_answers_as_onnx_runtime_does() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/small-network.onnx");
        let network = Network::open(Path::new(path), 2).unwrap();
        let sound: Vec<f32> = (0..1_600)
            .map(|i| (i as f32 / 9.0).sin() * (i as f32 + 400.0) / 2_000.0)
            .collect();
        let heard = network.run(&sound).unwrap();
        assert_eq!((heard.width, heard.values.len()), (6, 30));
        for (value, expected) in heard.values.iter().zip(EXPECTED.as_flattened()) {
            assert!((value - expected).abs() < 0.01, "{:?}", heard.values);
        }
    }

    #[test]
    fn a_file_that_is_no_network_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("model.onnx");
        std::fs::write(&path, b"not a network").unwrap();
        assert!(Network::open(&path, 1).is_err());
        assert!(Network::open(&dir.path().join("absent.onnx"), 1).is_err());
    }

    #[test]
    fn a_soft_and_a_loud_recording_read_the_same() {
        let soft: Vec<f32> = (0..1_000).map(|i| (i as f32 / 7.0).sin() * 0.01).collect();
        let loud: Vec<f32> = soft.iter().map(|s| s * 50.0 + 0.2).collect();
        for (a, b) in normalised(&soft).iter().zip(normalised(&loud)) {
            assert!((a - b).abs() < 0.01, "{a} {b}");
        }
        assert!(normalised(&[]).is_empty());
        assert!(normalised(&[0.0; 10]).iter().all(|s| s.abs() < 1e-3));
    }
}
