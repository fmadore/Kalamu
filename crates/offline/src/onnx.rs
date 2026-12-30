//! An ONNX network run on the processor by RTen, which is written in Rust: nothing native to
//! bundle, and the same on every system. Only the operations an engine names are kept in the app.

use std::path::Path;
use std::sync::Arc;

use rten::{Model, ModelOptions, OpRegistry, RegisterOp, RunOptions, ThreadPool};
use rten_tensor::{NdTensor, NdTensorView};

/// The runtime, for provenance: the version `Cargo.toml` asks for.
pub(crate) const RUNTIME: &str = "rten-0.28.0";

/// The threads a network is run on, one run at a time.
pub(crate) struct Threads(Arc<ThreadPool>);

impl Threads {
    pub fn new(count: usize) -> Self {
        Self(Arc::new(ThreadPool::with_num_threads(count)))
    }
}

pub(crate) struct Network(Model);

impl Network {
    /// The network in the ONNX file at `path`, made of `operations` and no other.
    pub fn open(path: &Path, operations: &[&dyn RegisterOp]) -> Result<Self, String> {
        ModelOptions::with_ops(OpRegistry::with_ops(operations))
            .load_file(path)
            .map(Self)
            .map_err(|e| e.to_string())
    }

    /// What it answers to `input`, worked out on `threads`. The answer may lie in a buffer that the
    /// run used for something far larger: what is kept of it is copied out.
    pub fn answer<const IN: usize, const OUT: usize>(
        &self,
        input: NdTensorView<'_, f32, IN>,
        threads: &Threads,
    ) -> Result<NdTensor<f32, OUT>, String> {
        let mut options = RunOptions::default();
        options.thread_pool = Some(threads.0.clone());
        let answer = self.0.run_one(input.into(), Some(options));
        answer
            .map_err(|e| e.to_string())?
            .try_into()
            .map_err(|_| format!("the network's answer does not have {OUT} dimensions"))
    }
}
