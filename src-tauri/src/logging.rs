//! The app's logs: a daily file in the logs folder, the last month of them kept, and
//! `panic.log`, written before a crash ends the process. Started by `setup` as soon as the logs
//! folder is known.

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::prelude::*;

/// How many days of logs are kept; older daily files are deleted.
const LOG_DAYS: usize = 30;

/// Removes the daily logs last written more than [`LOG_DAYS`] days ago. The appender keeps
/// [`LOG_DAYS`] files, one for each day Kalamu ran, so on a computer it does not run on every
/// day they reached back further than the month Settings promises (1.13.0-rc2, A4).
fn remove_old_logs(dir: &std::path::Path) {
    let Some(cutoff) = std::time::SystemTime::now().checked_sub(std::time::Duration::from_secs(
        LOG_DAYS as u64 * 24 * 60 * 60,
    )) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at < cutoff);
        if old && name.to_string_lossy().starts_with("kalamu.log.") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Starts the daily log in `dir`, and the record of panics beside it. The guard is kept for the
/// life of the process, so buffered lines are written out.
pub(crate) fn init(dir: &std::path::Path) -> Option<WorkerGuard> {
    remove_old_logs(dir);
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "kalamu=info,kalamu_lib=info,kalamu_engine=info,warn".into());
    // Release builds have no console, and long batch jobs need a record: log to a daily file
    // (`kalamu.log.2026-11-10`), the last month of them kept.
    let appender = match tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("kalamu.log")
        .max_log_files(LOG_DAYS)
        .build(dir)
    {
        Ok(appender) => appender,
        Err(e) => {
            eprintln!("no log file in {}: {e}", dir.display());
            record_panics(dir);
            return None;
        }
    };
    let (file, guard) = tracing_appender::non_blocking(appender);
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(file),
        )
        .with(tracing_subscriber::fmt::layer())
        .try_init();
    record_panics(dir);
    Some(guard)
}

/// Writes a panic to `panic.log` before the process ends. A panic in a command aborts the app
/// (it cannot unwind through the webview), and the daily log is written from a background thread
/// that may not get to it.
///
/// Bounded (#288): past [`kalamu_diagnostics::PANIC_LOG_LIMIT`] the file is moved to
/// `panic.log.old`, replacing the one before, and each crash's record is cut to
/// [`kalamu_diagnostics::PANIC_RECORD_LIMIT`], so a crash repeated at every launch cannot fill
/// the disk. The diagnostics file carries both.
///
/// The backtrace is written in full (`{:#}`): each frame's address beside its name, and the
/// address this very function was loaded at, its anchor. On a Mac the names are in the app
/// (`strip = "debuginfo"` keeps its symbol table). On Windows they are in `kalamu.pdb`, kept
/// with each release rather than shipped: the anchor gives where the program was loaded, so the
/// maintainer names each address from that release's PDB
/// ([decision](../../docs/decisions/2026-11-28-diagnostics-file.md)).
fn record_panics(dir: &std::path::Path) {
    let [current, earlier] = kalamu_diagnostics::PANIC_LOGS;
    let path = dir.join(current);
    let old = dir.join(earlier);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write;
        if std::fs::metadata(&path).is_ok_and(|meta| kalamu_diagnostics::panic_log_full(meta.len()))
        {
            let _ = std::fs::rename(&path, &old);
        }
        let thread = std::thread::current();
        let anchor = record_panics as fn(&std::path::Path);
        let line = format!(
            "{} panic in thread '{}': {info}
Kalamu {} ({}), anchor kalamu_lib::logging::record_panics at {anchor:p}
{:#}
",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or_default(),
            thread.name().unwrap_or("unnamed"),
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH,
            std::backtrace::Backtrace::force_capture(),
        );
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let mut record =
                kalamu_diagnostics::cut_to_bytes(&line, kalamu_diagnostics::PANIC_RECORD_LIMIT)
                    .to_owned();
            if record.len() < line.len() {
                record.push_str("\n(cut)\n");
            }
            let _ = file.write_all(record.as_bytes());
        }
        tracing::error!("{info}");
        previous(info);
    }));
}
