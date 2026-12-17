//! llama.cpp's multimodal command-line program (`llama-mtmd-cli`), shipped next to the app and
//! run once per page as a separate program, never linked in: whisper.cpp already links one copy
//! of ggml into the app, and llama.cpp brings its own, of another version, whose symbols would
//! clash with it (docs/decisions/2026-11-06-ocr-vision-models.md). A separate program also gives
//! its memory back after each page and cannot take the app down if a page crashes it.
//!
//! Beside each build sits its text program (`llama-completion`, with the same suffix), which the
//! offline language models read texts with: the multimodal program answers once only about an
//! image, and takes its request on the command line, which Windows limits to about 32,000
//! characters; the text program reads the instructions, the document and the answer's schema
//! from files (docs/decisions/2026-11-07-offline-language-models.md).
//!
//! Beside the processor build sits also its embedding program (`llama-embedding`), which the
//! offline embedding model for the search by meaning runs in (`embed/`): it reads several texts
//! from one file, separated by a marker, and prints their vectors, the model loaded once.
//!
//! Beside the processor build sits last llama.cpp's server (`llama-server`), which the offline
//! decision model for quick decisions runs in (`decide/`): it answers System One's questions
//! with probabilities, a thing only the server does, and stays loaded for a job's pieces.
//!
//! The program is built for the same processors as Whisper (`.cargo/config.toml`), on the
//! processor on Windows and Linux and on the graphics processor with Metal on a Mac, by
//! `.github/workflows/llama.yml`, and pinned in `scripts/llama.json`. On Windows and Linux a
//! second build, `llama-mtmd-cli-vulkan`, uses the graphics processor through Vulkan; it is run
//! only when it lists a device (`device.rs`), since it needs the Vulkan loader graphics drivers
//! install.

mod files;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use kalamu_core::{ProviderError, StopSignal};
use kalamu_media::bundled::{self, quiet};
use kalamu_media::program::{self, Ended, Limits, Unfinished};

use crate::diagnostics;

pub(crate) use files::sweep_scratch;
pub use files::{PageFile, Scratch, page_image};

/// The program's name, without the system's executable suffix.
pub const PROGRAM: &str = "llama-mtmd-cli";

/// The text program's name; each build's has the same suffix as its multimodal program.
pub const TEXT_PROGRAM: &str = "llama-completion";

/// The embedding program's name; only the processor build (Metal on a Mac) has one.
pub const EMBEDDING_PROGRAM: &str = "llama-embedding";

/// The server's name; only the processor build (Metal on a Mac) has one.
pub const SERVER_PROGRAM: &str = "llama-server";

/// The Windows and Linux build that uses the graphics processor through Vulkan.
pub const VULKAN_PROGRAM: &str = "llama-mtmd-cli-vulkan";

/// The Windows ARM64 build for Snapdragon's Adreno through OpenCL.
pub const OPENCL_PROGRAM: &str = "llama-mtmd-cli-opencl";

/// How long the program may take to list its devices: a graphics driver that hangs must not
/// keep the OCR models from running on the processor.
const LIST_DEVICES_LIMIT: Duration = Duration::from_secs(30);

/// How long the program may take to say which build it is: it loads no model to do so.
const VERSION_LIMIT: Duration = Duration::from_secs(30);

/// How long a run may write nothing on either pipe before it is taken to be hung and ended, as
/// a graphics driver that stopped answering leaves it: holding the host's turn, every later
/// page and request would wait behind it until the researcher cancelled.
///
/// A silence, not a bound on the whole run, because the program is rarely silent for long
/// while it works: it writes a line for each step of loading (with a dot for each percent of
/// the model read), and the answer token by token on its standard output. What it does in
/// silence is a single step of computation: encoding the page image (49 s and 73 s on an Intel
/// laptop's processor, 42 to 44 s on a Snapdragon's, more on CI's small runners, which take two
/// to three minutes for a whole page), reading one batch of a text's tokens (up to 2,048 for
/// the language models, a few minutes on a weak processor) or the image's (one batch of up to
/// 4,096), and, with the model's file mapped rather than read, the first touch of five
/// gigabytes on a slow disk. None of these is known to pass three or four minutes on a
/// computer the models run on at all; ten leave room for a computer two or three times slower
/// than the slowest measured, and a hang is still ended rather than waited on for ever. No
/// overall bound: the output limit (`-n`) already bounds how much is written, and a slow
/// computer that keeps writing is working (docs/decisions/2026-11-10-offline-robustness.md).
pub(crate) const SILENCE: Duration = Duration::from_secs(600);

/// The most of the program's diagnostics kept, from the end: enough for the error it ends with
/// and the timing it prints.
const STDERR_KEPT: usize = 64 * 1024;

/// The bundled program, once found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Llama {
    program: PathBuf,
    /// The same build's text program, when it was shipped.
    text: Option<PathBuf>,
    /// The same build's embedding program, when it was shipped.
    embedding: Option<PathBuf>,
    /// The same build's server, when it was shipped.
    server: Option<PathBuf>,
    /// Given before a run's own arguments: empty but in tests, where the program is the test
    /// executable started again and these choose the test that plays it.
    prefix: Vec<String>,
    /// Set for each run: where the OpenCL build keeps the kernels it compiles.
    env: Vec<(String, PathBuf)>,
}

/// Why a run gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    /// The job was paused or cancelled: the program was ended.
    Stopped,
    /// It wrote nothing for this long ([`SILENCE`]) and was ended: a driver or the program
    /// hung.
    Hung(Duration),
    /// It could not start or ended with an error, and why, as the researcher reads it.
    Failed(String),
    /// This copy of the app does not carry the program asked for.
    Missing(String),
    /// It ended short of memory, most often the graphics processor's: the engine's line that
    /// says so, for the log.
    OutOfMemory(String),
}

impl From<RunError> for ProviderError {
    fn from(e: RunError) -> Self {
        match e {
            RunError::OutOfMemory(line) => Self::OutOfMemory(line),
            RunError::Stopped => Self::Interrupted,
            RunError::Hung(after) => Self::Other(format!(
                "The offline model's engine made no progress for {} minutes and was stopped",
                after.as_secs() / 60
            )),
            RunError::Failed(reason) => Self::Other(reason),
            RunError::Missing(reason) => Self::Unsupported(reason),
        }
    }
}

/// What one run wrote.
#[derive(Debug)]
pub struct Run {
    /// The model's answer, as the program prints it.
    pub text: String,
    /// The tokens the model wrote, from the timing the program prints last; `None` when it
    /// printed none.
    pub generated: Option<u32>,
    /// The tokens the model read (the instructions, the text or the image), from the same
    /// timing; `None` when it printed none.
    pub read: Option<u32>,
    pub elapsed: Duration,
}

/// A device the program can run a model on besides the processor, as `--list-devices` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    /// The program's name for it, given back with `--device`: `Vulkan0`.
    pub id: String,
    /// What the driver calls it: `NVIDIA GeForce RTX 4060 Laptop GPU`.
    pub name: String,
    /// Its memory in MiB, 0 when the driver reports none.
    pub memory_mib: u64,
}

impl Llama {
    /// The processor build: looks in `dirs` (the app's own folder); in development builds only,
    /// first in `KALAMU_LLAMA_DIR` and last on `PATH`.
    pub fn locate(dirs: &[PathBuf]) -> Option<Self> {
        Self::locate_program(PROGRAM, dirs)
    }

    /// The Vulkan build, looked for in the same places. Only the Windows and Linux packages ship
    /// it (`tauri.ffmpeg.windows-*.conf.json`, `tauri.ffmpeg.linux.conf.json`), so on a Mac it is
    /// simply not found.
    pub fn locate_vulkan(dirs: &[PathBuf]) -> Option<Self> {
        Self::locate_program(VULKAN_PROGRAM, dirs)
    }

    /// The OpenCL build, looked for in the same places. Only the Windows ARM64 package ships it,
    /// so elsewhere it is simply not found.
    pub fn locate_opencl(dirs: &[PathBuf]) -> Option<Self> {
        Self::locate_program(OPENCL_PROGRAM, dirs)
    }

    /// The same program with `key` set to `value` for every run.
    #[must_use]
    pub fn with_env(mut self, key: &str, value: PathBuf) -> Self {
        self.env.push((key.to_owned(), value));
        self
    }

    /// Whether this build also has its text program.
    pub fn reads_text(&self) -> bool {
        self.text.is_some()
    }

    /// Whether this build also has its embedding program.
    pub fn embeds(&self) -> bool {
        self.embedding.is_some()
    }

    /// Whether this build also has its server.
    pub fn serves(&self) -> bool {
        self.server.is_some()
    }

    /// The command that starts the server, with this build's environment and no console, its
    /// own arguments still to give; `None` when this build has no server.
    pub(crate) fn server_command(&self) -> Option<(PathBuf, Command)> {
        let server = self.server.as_ref()?;
        Some((server.clone(), self.command_for(server)))
    }

    fn command(&self) -> Command {
        self.command_for(&self.program)
    }

    fn command_for(&self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command.args(&self.prefix);
        command.envs(self.env.iter().map(|(k, v)| (k, v)));
        quiet(&mut command);
        command
    }

    fn locate_program(name: &str, dirs: &[PathBuf]) -> Option<Self> {
        let exe = std::env::consts::EXE_SUFFIX;
        bundled::folders("KALAMU_LLAMA_DIR", dirs)
            .into_iter()
            .find_map(|dir| {
                let program = dir.join(format!("{name}{exe}"));
                let beside = |other: &str| {
                    let path = dir.join(format!("{}{exe}", name.replacen(PROGRAM, other, 1)));
                    path.is_file().then_some(path)
                };
                program.is_file().then(|| Self {
                    text: beside(TEXT_PROGRAM),
                    embedding: beside(EMBEDDING_PROGRAM),
                    server: beside(SERVER_PROGRAM),
                    program,
                    env: Vec::new(),
                    prefix: Vec::new(),
                })
            })
    }

    #[cfg(test)]
    pub(crate) fn at(program: PathBuf) -> Self {
        Self {
            program,
            text: None,
            embedding: None,
            server: None,
            env: Vec::new(),
            prefix: Vec::new(),
        }
    }

    /// A build whose embedding program is `program`, started with `prefix` before each run's
    /// arguments: the test executable itself, playing the program.
    #[cfg(test)]
    pub(crate) fn embedding_at(program: PathBuf, prefix: Vec<String>) -> Self {
        Self {
            program: program.clone(),
            text: None,
            embedding: Some(program),
            server: None,
            env: Vec::new(),
            prefix,
        }
    }

    /// A build whose server is `program`, started with `prefix` before its arguments: the test
    /// executable itself, playing the server.
    #[cfg(test)]
    pub(crate) fn server_at(program: PathBuf, prefix: Vec<String>) -> Self {
        Self {
            program: program.clone(),
            text: None,
            embedding: None,
            server: Some(program),
            env: Vec::new(),
            prefix,
        }
    }

    /// The program's build, as it reports it (`version: 1.2.0 (build 13368, commit 7b923e6)`:
    /// llama.cpp's release, then its own build number and commit, which the workflow gives the
    /// build), for provenance.
    /// Given [`VERSION_LIMIT`]: it is asked from an export, which must not wait on a program
    /// that hangs.
    pub fn version(&self) -> Option<String> {
        let mut command = self.command();
        command.arg("--version");
        let limits = Limits {
            overall: Some(VERSION_LIMIT),
            stderr_kept: STDERR_KEPT,
            ..Limits::silence(VERSION_LIMIT)
        };
        let output = program::run_with(command, &StopSignal::default(), limits).ok()?;
        let text = String::from_utf8_lossy(&output.stderr).into_owned()
            + &String::from_utf8_lossy(&output.stdout);
        text.lines()
            .find_map(|line| line.trim().strip_prefix("version:"))
            .map(|v| v.trim().to_owned())
    }

    /// The devices besides the processor this build can run on: none for the processor build,
    /// the graphics processors its Vulkan driver offers for the Vulkan build. An error when the
    /// program does not start (no Vulkan loader on this system), fails or takes too long.
    pub fn devices(&self) -> Result<Vec<Device>, String> {
        let mut command = self.command();
        command.arg("--list-devices");
        let limits = Limits {
            overall: Some(LIST_DEVICES_LIMIT),
            stderr_kept: STDERR_KEPT,
            ..Limits::silence(LIST_DEVICES_LIMIT)
        };
        let listed = match program::run_with(command, &StopSignal::default(), limits) {
            Ok(listed) => listed,
            Err(Unfinished {
                ended: Ended::NotStarted(e),
                ..
            }) => return Err(format!("could not start: {e}")),
            Err(Unfinished { ended, stderr }) => {
                diagnostics::warn(&self.program, "listing its devices", &stderr);
                return Err(match ended {
                    Ended::Silent(_) | Ended::TooLong(_) => {
                        "took too long to list its devices".to_owned()
                    }
                    other => format!("{other:?}"),
                });
            }
        };
        if !listed.status.success() {
            diagnostics::warn(&self.program, "listing its devices", &listed.stderr);
            let stderr = String::from_utf8_lossy(&listed.stderr);
            return Err(format!("{}: {}", listed.status, last_error(&stderr)));
        }
        Ok(parse_devices(&String::from_utf8_lossy(&listed.stdout)))
    }

    /// Runs the program with `args` until it ends, until `stop` is raised, when it is ended at
    /// once and the page counts as interrupted, or until it has written nothing for
    /// [`SILENCE`]. Nothing is kept from a run that did not end on its own.
    pub fn run(&self, args: &[String], stop: &StopSignal) -> Result<Run, RunError> {
        self.run_program(&self.program, args, stop)
    }

    /// Runs the text program the same way.
    pub fn run_text(&self, args: &[String], stop: &StopSignal) -> Result<Run, RunError> {
        let text = self.text.as_ref().ok_or_else(|| {
            RunError::Missing(
                "This copy of Kalamu has no engine for offline language models to read texts with"
                    .into(),
            )
        })?;
        self.run_program(text, args, stop)
    }

    /// Runs the embedding program the same way.
    pub fn run_embedding(&self, args: &[String], stop: &StopSignal) -> Result<Run, RunError> {
        let embedding = self.embedding.as_ref().ok_or_else(|| {
            RunError::Missing(
                "This copy of Kalamu has no engine for the offline search by meaning".into(),
            )
        })?;
        self.run_program(embedding, args, stop)
    }

    fn run_program(
        &self,
        program: &Path,
        args: &[String],
        stop: &StopSignal,
    ) -> Result<Run, RunError> {
        let started = Instant::now();
        let mut command = self.command_for(program);
        command.args(args);
        let limits = Limits {
            stderr_kept: STDERR_KEPT,
            ..Limits::silence(SILENCE)
        };
        let finished = program::run_with(command, stop, limits).map_err(|unfinished| {
            let Unfinished { ended, stderr } = unfinished;
            match ended {
                Ended::Stopped => RunError::Stopped,
                Ended::NotStarted(e) => {
                    RunError::Failed(format!("The offline model's engine could not start: {e}"))
                }
                Ended::Silent(after) | Ended::TooLong(after) => {
                    diagnostics::warn(program, "a run that made no progress", &stderr);
                    RunError::Hung(after)
                }
                Ended::Lost(e) => {
                    diagnostics::warn(program, "a run it lost track of", &stderr);
                    RunError::Failed(format!(
                        "The offline model's engine stopped responding: {e}"
                    ))
                }
            }
        })?;
        let text = String::from_utf8_lossy(&finished.stdout).into_owned();
        let diagnostics = String::from_utf8_lossy(&finished.stderr).into_owned();
        if !finished.status.success() {
            diagnostics::warn(program, "a failed run", &finished.stderr);
            if let Some(line) = out_of_memory(&diagnostics) {
                tracing::warn!(%line, "an offline engine ran short of memory");
                return Err(RunError::OutOfMemory(line));
            }
            return Err(RunError::Failed(format!(
                "The offline model's engine failed: {}",
                last_error(&diagnostics)
            )));
        }
        Ok(Run {
            text,
            generated: generated_tokens(&diagnostics),
            read: prompt_tokens(&diagnostics),
            elapsed: started.elapsed(),
        })
    }
}

/// What llama.cpp's builds write when memory runs out, lower-cased: Metal's command buffer
/// (`error: Insufficient Memory (00000008:kIOGPUCommandBufferCallbackErrorOutOfMemory)`),
/// Vulkan's results (`ErrorOutOfDeviceMemory`, `ErrorOutOfHostMemory`), CUDA's and the
/// allocators' (`cudaMalloc failed: out of memory`, `failed to allocate Vulkan0 buffer`).
const OUT_OF_MEMORY: [&str; 6] = [
    "outofmemory",
    "insufficient memory",
    "erroroutofdevicememory",
    "erroroutofhostmemory",
    "out of memory",
    "failed to allocate",
];

/// The last line of a failed run's standard error that says memory ran out, or `None` when none
/// does. Only lines shaped like a diagnostic are read, cut short, as for the log
/// ([`diagnostics::tail`]), so no text of the request can reach it.
pub(crate) fn out_of_memory(stderr: &str) -> Option<String> {
    diagnostics::tail(stderr)
        .lines()
        .rev()
        .find(|line| {
            let line = line.to_ascii_lowercase();
            OUT_OF_MEMORY.iter().any(|marker| line.contains(marker))
        })
        .map(str::to_owned)
}

/// The last line that reads as an error, or the last line at all.
pub(crate) fn last_error(diagnostics: &str) -> String {
    let lines: Vec<&str> = diagnostics
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines
        .iter()
        .rev()
        .find(|l| {
            let l = l.to_ascii_lowercase();
            l.contains("error")
                || l.contains("failed")
                || l.contains("too long")
                || l.contains("exceeds")
        })
        .or(lines.last())
        .map_or_else(|| "no message".to_owned(), |l| (*l).to_owned())
}

/// The devices `--list-devices` prints after `Available devices:`, one a line:
/// `  Vulkan0: NVIDIA GeForce RTX 3060 (12288 MiB, 11873 MiB free)`, or `  (none)`. A name may
/// hold brackets of its own (`Intel(R) Arc(TM) Graphics`), so the memory is read from the end.
fn parse_devices(listed: &str) -> Vec<Device> {
    listed
        .lines()
        .skip_while(|line| !line.trim_start().starts_with("Available devices"))
        .skip(1)
        .filter_map(|line| {
            let (id, rest) = line.trim().split_once(": ")?;
            if id.is_empty() || id.contains(' ') {
                return None;
            }
            let (name, memory) = match rest.rsplit_once(" (") {
                Some((name, memory)) if memory.contains("MiB") => (name, memory),
                _ => (rest, ""),
            };
            let memory_mib = memory
                .split_whitespace()
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            Some(Device {
                id: id.to_owned(),
                name: name.trim().to_owned(),
                memory_mib,
            })
        })
        .collect()
}

/// The tokens written, from llama.cpp's closing timing line,
/// `llama_perf_context_print:        eval time =  … ms /   812 runs   (…)`: one run per token
/// after the first, which the prompt's evaluation gives.
fn generated_tokens(diagnostics: &str) -> Option<u32> {
    diagnostics.lines().rev().find_map(|line| {
        let rest = line.split_once("llama_perf_context_print:")?.1.trim_start();
        let rest = rest.strip_prefix("eval time")?;
        let runs = rest.split_once('/')?.1.split_whitespace().next()?;
        runs.parse::<u32>().ok().map(|n| n + 1)
    })
}

/// The tokens read, from `llama_perf_context_print: prompt eval time = … ms /  1290 tokens (…)`.
fn prompt_tokens(diagnostics: &str) -> Option<u32> {
    diagnostics.lines().rev().find_map(|line| {
        let rest = line.split_once("llama_perf_context_print:")?.1.trim_start();
        let rest = rest.strip_prefix("prompt eval time")?;
        rest.split_once('/')?
            .1
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_tokens_written_come_from_the_closing_timing() {
        let stderr = "load time = 812.4 ms\n\
llama_perf_context_print:        load time =     812.40 ms\n\
llama_perf_context_print: prompt eval time =   10432.11 ms /  1290 tokens (    8.09 ms per token)\n\
llama_perf_context_print:        eval time =   20514.55 ms /   811 runs   (   25.30 ms per token)\n\
llama_perf_context_print:       total time =   31120.02 ms /  2101 tokens\n";
        assert_eq!(generated_tokens(stderr), Some(812));
        assert_eq!(prompt_tokens(stderr), Some(1290));
        assert_eq!(generated_tokens("nothing here"), None);
    }

    #[test]
    fn devices_are_read_from_the_listing() {
        let listed = "ggml_vulkan: Found 2 Vulkan devices:\n\
Available devices:\n\
  Vulkan0: NVIDIA GeForce RTX 4060 Laptop GPU (8188 MiB, 7900 MiB free)\n\
  Vulkan1: Intel(R) Arc(TM) Graphics (16384 MiB, 16000 MiB free)\n";
        assert_eq!(
            parse_devices(listed),
            [
                Device {
                    id: "Vulkan0".into(),
                    name: "NVIDIA GeForce RTX 4060 Laptop GPU".into(),
                    memory_mib: 8188,
                },
                Device {
                    id: "Vulkan1".into(),
                    name: "Intel(R) Arc(TM) Graphics".into(),
                    memory_mib: 16384,
                },
            ]
        );
        assert!(parse_devices("Available devices:\n  (none)\n").is_empty());
        assert!(parse_devices("").is_empty());
        // Mesa's names on Linux end in brackets of their own, which stay in the name Settings
        // saves.
        let linux = "Available devices:\n  Vulkan0: AMD Radeon RX 6600 (RADV NAVI23) (8176 MiB, 7990 MiB free)\n";
        assert_eq!(
            parse_devices(linux)[0].name,
            "AMD Radeon RX 6600 (RADV NAVI23)"
        );
        assert_eq!(parse_devices(linux)[0].memory_mib, 8176);
    }

    #[test]
    fn memory_running_out_is_recognised_on_each_system() {
        // Metal on an 8 GB Mac (#380).
        let metal = "encoding image slice...\n\
1:09.557.654 E error: Insufficient Memory (00000008:kIOGPUCommandBufferCallbackErrorOutOfMemory)\n";
        assert_eq!(
            out_of_memory(metal).as_deref(),
            Some(
                "1:09.557.654 E error: Insufficient Memory \
                 (00000008:kIOGPUCommandBufferCallbackErrorOutOfMemory)"
            )
        );
        let vulkan = "ggml_vulkan: Device memory allocation of size 2147483648 failed.\n\
ggml_vulkan: vk::Device::allocateMemory: ErrorOutOfDeviceMemory\n\
main: exiting\n";
        assert_eq!(
            out_of_memory(vulkan).as_deref(),
            Some("ggml_vulkan: vk::Device::allocateMemory: ErrorOutOfDeviceMemory")
        );
        let allocator = "ggml_gallocr_reserve_n: failed to allocate Vulkan0 buffer of size 812\n";
        assert!(out_of_memory(allocator).is_some());
        let cuda = "ggml_backend_cuda_buffer_type_alloc_buffer: allocating 900 MiB on device 0: \
cudaMalloc failed: out of memory\n";
        assert!(out_of_memory(cuda).is_some());
        // Other failures, and prose that only mentions memory, are not taken for it.
        assert_eq!(
            out_of_memory("clip_init: failed to load image encoder\n"),
            None
        );
        assert_eq!(
            out_of_memory("The town ran out of memory of its past.\n"),
            None
        );
        assert_eq!(out_of_memory(""), None);
    }

    #[test]
    fn memory_running_out_reaches_the_researcher_as_what_to_do() {
        let line = "ggml_vulkan: ErrorOutOfDeviceMemory".to_owned();
        let error = ProviderError::from(RunError::OutOfMemory(line.clone()));
        assert_eq!(error, ProviderError::OutOfMemory(line));
        assert_eq!(error.code(), "provider.out_of_memory");
        let said = error.to_string();
        assert!(said.contains("Close other apps"), "{said}");
        assert!(said.contains("Retry failed pages"), "{said}");
        assert!(!said.contains("ErrorOutOfDeviceMemory"), "{said}");
        assert!(!error.is_retryable());
    }

    #[test]
    fn a_failure_reports_its_last_error_line() {
        let stderr = "loading model\nclip_init: failed to load image encoder\nmain: exiting\n";
        assert_eq!(
            last_error(stderr),
            "clip_init: failed to load image encoder"
        );
        assert_eq!(last_error(""), "no message");
        let long = "load
main: prompt is too long (40210 tokens, max 32764)
exiting
";
        assert_eq!(
            last_error(long),
            "main: prompt is too long (40210 tokens, max 32764)"
        );
    }

    #[test]
    fn the_text_program_is_found_beside_its_build() {
        let dir = tempfile::tempdir().unwrap();
        let exe = std::env::consts::EXE_SUFFIX;
        std::fs::write(dir.path().join(format!("llama-mtmd-cli-vulkan{exe}")), b"").unwrap();
        let without = Llama::locate_program(VULKAN_PROGRAM, &[dir.path().to_owned()]).unwrap();
        assert!(!without.reads_text());
        std::fs::write(
            dir.path().join(format!("llama-completion-vulkan{exe}")),
            b"",
        )
        .unwrap();
        let with = Llama::locate_program(VULKAN_PROGRAM, &[dir.path().to_owned()]).unwrap();
        assert!(with.reads_text());
        // Only the processor build ships an embedding program.
        assert!(!with.embeds());
        std::fs::write(dir.path().join(format!("llama-mtmd-cli{exe}")), b"").unwrap();
        std::fs::write(dir.path().join(format!("llama-embedding{exe}")), b"").unwrap();
        let processor = Llama::locate_program(PROGRAM, &[dir.path().to_owned()]).unwrap();
        assert!(processor.embeds());
        assert!(!processor.reads_text());
        assert_eq!(
            with.text.unwrap(),
            dir.path().join(format!("llama-completion-vulkan{exe}"))
        );
    }

    #[test]
    fn a_program_that_does_not_start_fails_its_run() {
        let llama = Llama::at(PathBuf::from("no-such-llama-program"));
        let ran = llama.run(&[], &StopSignal::default());
        assert!(
            matches!(&ran, Err(RunError::Failed(m)) if m.contains("could not start")),
            "{ran:?}"
        );
        assert!(matches!(
            llama.run_text(&[], &StopSignal::default()),
            Err(RunError::Missing(_))
        ));
        assert!(matches!(
            llama.run_embedding(&[], &StopSignal::default()),
            Err(RunError::Missing(_))
        ));
        assert_eq!(llama.version(), None);
        assert!(llama.devices().unwrap_err().starts_with("could not start"));
    }

    #[test]
    fn a_missing_program_is_not_found() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            Llama::locate(&[dir.path().to_owned()]).filter(|l| l.program.starts_with(dir.path())),
            None
        );
    }
}
