//! Downloading a model: one at a time, from its pinned URL, written under a temporary name and
//! installed only once its size and SHA-256 match. Ported from Live Translation.
//!
//! What was received is kept under that name when a download stops (a stalled or dropped
//! connection, a cancel, the app closed), and the next download of the same file asks only for
//! the rest (`Range: bytes=N-`): Gemma 4 E4B is 5.15 GB with a 0.99 GB encoder, and starting
//! over from zero after a cut at 90 % on a slow connection is hours lost. Every URL is pinned to
//! a commit, so the rest belongs to the same file; the bytes kept are hashed again before the
//! rest is added, so the whole file is checked exactly as a download in one go is. A part
//! longer than the file, a server that answers with something else, or a whole file whose hash
//! fails, and the part is deleted and the file downloaded once more from the start.

mod partial;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::header::{CONTENT_RANGE, RANGE};
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use crate::OfflineError;
use crate::host::lock;
use crate::models::{ModelFile, ModelManager, io};

use partial::{Partial, remove_stale_partials};

/// No overall deadline: Large is a gigabyte, and a slow or proxied network is still a network.
/// A connection that stops delivering is what fails, after this long without a byte.
const STALL: Duration = Duration::from_secs(60);

/// Free space left on the models' drive once a download is done, beyond the files themselves:
/// a drive filled to its last byte breaks the system's own writes, and the app's.
const RESERVE: u64 = 256 << 20;

/// Where a download comes from and what it must turn out to be. Always the pinned Hugging Face
/// file in the app; the tests point it at a local server with a small payload.
struct Transfer {
    url: String,
    bytes: u64,
    sha256: String,
    stall: Duration,
}

impl Transfer {
    fn pinned(model: &ModelFile) -> Self {
        Self {
            url: format!("{}/{}", model.source, model.file),
            bytes: model.bytes,
            sha256: model.sha256.to_owned(),
            stall: STALL,
        }
    }
}

/// How one attempt at a file ended, short of an error to report.
enum Attempt {
    Installed,
    /// What was kept could not be continued (the server sent another file's length, refused
    /// the range, or the whole file's hash failed after a resume): deleted, to start over.
    StartOver,
}

/// Free space on the drive holding `dir`, as the system reports it to the user.
fn system_free_space(dir: &Path) -> std::io::Result<u64> {
    fs4::available_space(dir)
}

impl ModelManager {
    /// Downloads a model, and first the file every model of its engine needs if it is missing
    /// (Whisper's voice-activity model) and the file it is paired with (a vision model's image
    /// encoder). What earlier downloads of these files kept is continued.
    pub async fn download(&self, id: &str) -> Result<(), OfflineError> {
        let model = self
            .find(id)
            .ok_or_else(|| OfflineError::UnknownModel(id.to_owned()))?;
        let companion = self.set.companion.filter(|c| !self.is_installed(c));
        let pair = model.pair.filter(|p| !self.is_installed(p));
        let files: Vec<(&'static ModelFile, Transfer)> = companion
            .into_iter()
            .chain(pair)
            .chain([model])
            .map(|file| (file, Transfer::pinned(file)))
            .collect();
        self.download_all(&files, system_free_space).await
    }

    /// Downloads `files` in turn, once the drive is known to have room for what is still to
    /// come of all of them (`free_space` asks the system; the tests answer for it).
    async fn download_all(
        &self,
        files: &[(&'static ModelFile, Transfer)],
        free_space: fn(&Path) -> std::io::Result<u64>,
    ) -> Result<(), OfflineError> {
        // The model asked for is claimed from the first file to the last: its row reads as
        // downloading while the file it needs first comes (Whisper's voice-activity model, an
        // encoder), and a second download is refused at once rather than between two files.
        let Some((wanted, _)) = files.last() else {
            return Ok(());
        };
        {
            let mut state = lock(&self.state);
            if state.wanted.is_some() || state.download.is_some() || !state.removing.is_empty() {
                return Err(OfflineError::Busy);
            }
            state.wanted = Some(wanted.id);
        }
        let _claim = WantedGuard(self.clone());
        // On a blocking thread: the folder may be on a slow or network drive.
        let dir = self.dir.clone();
        let parts: Vec<(PathBuf, u64)> = files
            .iter()
            .map(|(model, transfer)| (self.dir.join(model.partial()), transfer.bytes))
            .collect();
        let (to_come, free) = tokio::task::spawn_blocking(move || {
            fs::create_dir_all(&dir).map_err(io)?;
            let to_come: u64 = parts
                .iter()
                .map(|(part, bytes)| {
                    let kept = fs::metadata(part).map_or(0, |m| m.len());
                    let kept = if kept > *bytes { 0 } else { kept };
                    bytes - kept
                })
                .fold(0, u64::saturating_add);
            Ok::<_, OfflineError>((to_come, free_space(&dir)))
        })
        .await
        .map_err(io)??;
        let needed = to_come.saturating_add(RESERVE);
        match free {
            Ok(available) if available < needed => {
                return Err(OfflineError::NoSpace { needed, available });
            }
            Ok(_) => {}
            // A drive the system cannot measure (some network shares) is not refused: a full
            // drive still fails the download, with the system's own error, and keeps the part.
            Err(e) => tracing::warn!(error = %e, "free space on the models' drive unknown"),
        }
        for (model, transfer) in files {
            self.download_from(model, transfer).await?;
        }
        Ok(())
    }

    async fn download_from(
        &self,
        model: &'static ModelFile,
        transfer: &Transfer,
    ) -> Result<(), OfflineError> {
        let token = CancellationToken::new();
        {
            let mut state = lock(&self.state);
            if state.download.is_some() {
                return Err(OfflineError::Busy);
            }
            if state.leases.contains(&model.id) {
                return Err(OfflineError::InUse);
            }
            state.download = Some((model.id, token.clone(), 0));
        }
        // Clears the download on every way out, including an error or an unwind.
        let _operation = DownloadGuard(self.clone());
        let client = reqwest::Client::builder()
            // Plain HTTP exists only for the local test server.
            .https_only(cfg!(not(test)))
            .connect_timeout(Duration::from_secs(15));
        #[cfg(test)]
        let client = client.no_proxy();
        let client = client
            .build()
            .map_err(|e| OfflineError::Download(e.to_string()))?;
        let dir = self.dir.clone();
        let set = self.set;
        let partial = tokio::task::spawn_blocking(move || {
            fs::create_dir_all(&dir).map_err(io)?;
            remove_stale_partials(&dir, set);
            Partial::open(&dir, model)
        })
        .await
        .map_err(io)??;
        match self.attempt(&client, partial, transfer, &token).await? {
            Attempt::Installed => {
                self.installed(model);
                Ok(())
            }
            // Once only: a fresh download that fails is reported.
            Attempt::StartOver => {
                let partial = Partial::create(&self.dir, model).await?;
                match self.attempt(&client, partial, transfer, &token).await? {
                    Attempt::Installed => {
                        self.installed(model);
                        Ok(())
                    }
                    Attempt::StartOver => Err(OfflineError::Integrity),
                }
            }
        }
    }

    /// One attempt at the file, from what `partial` holds. An error keeps the part (a stall, a
    /// network error, a cancel) unless it is the file's own (too long, the wrong hash).
    async fn attempt(
        &self,
        client: &reqwest::Client,
        mut partial: Partial,
        transfer: &Transfer,
        token: &CancellationToken,
    ) -> Result<Attempt, OfflineError> {
        let mut kept = partial.len().await?;
        if kept > transfer.bytes {
            partial.discard().await;
            return Ok(Attempt::StartOver);
        }
        self.progress(kept);
        // The bytes kept, hashed again so the whole file is checked in one pass.
        let mut hash = partial.hash(token).await?;
        if kept == transfer.bytes {
            // Whole already (the app closed between the last byte and the install): checked
            // and installed without asking for anything.
            if hex::encode(hash.finalize()) == transfer.sha256 {
                let destination = self.dir.join(&partial.final_name);
                partial.install(destination).await?;
                return Ok(Attempt::Installed);
            }
            partial.discard().await;
            return Ok(Attempt::StartOver);
        }
        let mut request = client.get(&transfer.url);
        if kept > 0 {
            request = request.header(RANGE, format!("bytes={kept}-"));
        }
        let response = tokio::select! {
            () = token.cancelled() => return Err(OfflineError::Cancelled),
            response = tokio::time::timeout(transfer.stall, request.send()) =>
                response
                    .map_err(|_| OfflineError::Stalled)?
                    .map_err(|e| OfflineError::Download(e.to_string()))?,
        };
        let status = response.status();
        if kept > 0 && status == StatusCode::RANGE_NOT_SATISFIABLE {
            // The file is shorter than what was kept: not the file that was being received.
            partial.discard().await;
            return Ok(Attempt::StartOver);
        }
        let mut response = response
            .error_for_status()
            .map_err(|e| OfflineError::Download(e.to_string()))?;
        if kept > 0 {
            if status == StatusCode::PARTIAL_CONTENT {
                let (start, total) = content_range(
                    response
                        .headers()
                        .get(CONTENT_RANGE)
                        .and_then(|v| v.to_str().ok()),
                );
                if start != Some(kept) || total.is_some_and(|t| t != transfer.bytes) {
                    partial.discard().await;
                    return Ok(Attempt::StartOver);
                }
            } else {
                // A server that ignores ranges sends the whole file: from the start.
                partial.truncate().await?;
                hash = Sha256::new();
                kept = 0;
                self.progress(0);
            }
        }
        if response
            .content_length()
            // An untrusted header: a length near the largest number must not wrap around.
            .is_some_and(|length| kept.saturating_add(length) > transfer.bytes)
        {
            partial.discard().await;
            return if kept > 0 {
                Ok(Attempt::StartOver)
            } else {
                Err(OfflineError::Integrity)
            };
        }
        let resumed = kept > 0;
        let mut total = kept;
        let received = loop {
            // Cancellation also interrupts a stalled connection, not only a successful read.
            let chunk = tokio::select! {
                () = token.cancelled() => break Err(OfflineError::Cancelled),
                chunk = tokio::time::timeout(transfer.stall, response.chunk()) => chunk,
            };
            let chunk = match chunk {
                Err(_) => break Err(OfflineError::Stalled),
                Ok(Err(e)) => break Err(OfflineError::Download(e.to_string())),
                Ok(Ok(None)) => break Ok(()),
                Ok(Ok(Some(chunk))) => chunk,
            };
            total += chunk.len() as u64;
            if total > transfer.bytes {
                partial.discard().await;
                return if resumed {
                    Ok(Attempt::StartOver)
                } else {
                    Err(OfflineError::Integrity)
                };
            }
            hash.update(&chunk);
            if let Err(e) = partial.write(&chunk).await {
                break Err(e);
            }
            self.progress(total);
        };
        if let Err(e) = received {
            // What arrived is kept for the next download, written out first.
            let _ = partial.flush().await;
            return Err(e);
        }
        if token.is_cancelled() {
            let _ = partial.flush().await;
            return Err(OfflineError::Cancelled);
        }
        if total < transfer.bytes {
            // The connection closed early without an error: the rest next time.
            let _ = partial.flush().await;
            return Err(OfflineError::Download(format!(
                "the connection closed after {total} of {} bytes",
                transfer.bytes
            )));
        }
        if hex::encode(hash.finalize()) != transfer.sha256 {
            partial.discard().await;
            return if resumed {
                Ok(Attempt::StartOver)
            } else {
                Err(OfflineError::Integrity)
            };
        }
        let destination = self.dir.join(&partial.final_name);
        partial.install(destination).await?;
        Ok(Attempt::Installed)
    }

    /// The bytes of the file being downloaded that are on disk, for the interface: on a
    /// resumed download it starts at what was kept, not at zero.
    fn progress(&self, bytes: u64) {
        if let Some(download) = &mut lock(&self.state).download {
            download.2 = bytes;
        }
    }
}

/// The first byte and the whole length of a `Content-Range: bytes 100-999/1000` answer.
fn content_range(header: Option<&str>) -> (Option<u64>, Option<u64>) {
    let Some(range) = header.and_then(|h| h.trim().strip_prefix("bytes ")) else {
        return (None, None);
    };
    let (span, total) = range.split_once('/').unwrap_or((range, "*"));
    let start = span
        .split_once('-')
        .and_then(|(s, _)| s.trim().parse().ok());
    (start, total.trim().parse().ok())
}

struct DownloadGuard(ModelManager);

struct WantedGuard(ModelManager);

impl Drop for WantedGuard {
    fn drop(&mut self) {
        lock(&self.0.state).wanted = None;
    }
}

impl Drop for DownloadGuard {
    fn drop(&mut self) {
        lock(&self.0.state).download = None;
    }
}

#[cfg(test)]
mod tests;
