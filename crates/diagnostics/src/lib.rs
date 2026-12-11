//! Kalamu's diagnostics file (#289): one zip the researcher saves from Settings › About and
//! may attach to a report. Kalamu sends nothing.
//!
//! The shell gathers what goes in (the logs, `panic.log`, the versions, the engines, the
//! settings) and writes the zip where the researcher chose; this crate decides what the file
//! holds and cuts every text down before it goes in, so that the file says where Kalamu failed
//! and nothing of who the researcher is or what they read. No I/O beyond the writer it is
//! handed.

mod layout;
mod scrub;
mod servers;
mod system;

pub use layout::{
    DiagnosticsEntry, DiagnosticsError, DiagnosticsPart, Inputs, LOG_BYTES, LOG_FILES, LOG_PREFIX,
    NamedText, PANIC_LOG_LIMIT, PANIC_LOGS, PANIC_RECORD_LIMIT, Prepared, cut_to_bytes,
    panic_log_full, prepare, recent_logs, text_from_tail,
};
pub use scrub::{LINE_MAX, Scrubber};
pub use servers::{LoadedModel, SERVERS_RUNNING, ServerRunning};
pub use system::{linux_version, macos_version, windows_version};
