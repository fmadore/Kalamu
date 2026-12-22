//! The file a download is written to until it is whole and verified: its `.part`, continued by
//! the next download, emptied, deleted or installed; and those left by models no longer listed.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use crate::OfflineError;
use crate::models::{ModelFile, io};

/// How much of the body is gathered before it is written: one blocking-pool round trip per
/// mebibyte instead of one per network chunk.
const WRITE_BATCH: usize = 1 << 20;

/// Deletes the `.part` files no file of this engine is downloaded under, those of models
/// dropped from the list by an update; only this manager writes `.part` files, and only one
/// download runs at a time. The others are kept, to be continued.
pub(super) fn remove_stale_partials(dir: &Path, set: &crate::models::ModelSet) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let ours: Vec<String> = set
        .files
        .iter()
        .flat_map(|m| std::iter::once(m).chain(m.pair))
        .chain(set.companion)
        .map(ModelFile::partial)
        .collect();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".part")
            && !ours.contains(&name)
            && entry.file_type().is_ok_and(|t| t.is_file())
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The download in progress, under the file's `.part` name: kept when the download stops,
/// deleted when what it holds turns out wrong, renamed once verified. File work runs on the
/// blocking pool: writes and the final `sync_all` can stall for seconds on a slow disk or
/// under an antivirus scan.
pub(super) struct Partial {
    path: PathBuf,
    pub(super) final_name: String,
    file: Option<Arc<File>>,
    pending: Vec<u8>,
}

impl Partial {
    /// The part an earlier download left, its end ready for what follows, or a new one.
    pub(super) fn open(dir: &Path, model: &ModelFile) -> Result<Self, OfflineError> {
        let path = dir.join(model.partial());
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(io)?;
        file.seek(SeekFrom::End(0)).map_err(io)?;
        Ok(Self {
            path,
            final_name: model.file.to_owned(),
            file: Some(Arc::new(file)),
            pending: Vec::with_capacity(WRITE_BATCH),
        })
    }

    /// An empty part, whatever was there.
    pub(super) async fn create(
        dir: &Path,
        model: &'static ModelFile,
    ) -> Result<Self, OfflineError> {
        let dir = dir.to_owned();
        tokio::task::spawn_blocking(move || {
            let mut partial = Self::open(&dir, model)?;
            partial.truncate_now()?;
            Ok(partial)
        })
        .await
        .map_err(io)?
    }

    fn handle(&self) -> Result<Arc<File>, OfflineError> {
        self.file.clone().ok_or_else(|| io("already closed"))
    }

    /// The bytes on disk.
    pub(super) async fn len(&self) -> Result<u64, OfflineError> {
        let file = self.handle()?;
        tokio::task::spawn_blocking(move || file.metadata().map(|m| m.len()))
            .await
            .map_err(io)?
            .map_err(io)
    }

    /// The SHA-256 state after the bytes on disk, read from the start; a gigabyte takes a few
    /// seconds, and a cancel ends it.
    pub(super) async fn hash(&self, token: &CancellationToken) -> Result<Sha256, OfflineError> {
        let path = self.path.clone();
        let token = token.clone();
        tokio::task::spawn_blocking(move || {
            let mut hash = Sha256::new();
            let mut file = File::open(&path).map_err(io)?;
            let mut buffer = vec![0u8; WRITE_BATCH];
            loop {
                if token.is_cancelled() {
                    return Err(OfflineError::Cancelled);
                }
                let n = file.read(&mut buffer).map_err(io)?;
                if n == 0 {
                    return Ok(hash);
                }
                hash.update(&buffer[..n]);
            }
        })
        .await
        .map_err(io)?
    }

    fn truncate_now(&mut self) -> Result<(), OfflineError> {
        self.pending.clear();
        let file = self.handle()?;
        file.set_len(0).map_err(io)?;
        (&*file).seek(SeekFrom::Start(0)).map_err(io)?;
        Ok(())
    }

    /// Empties the part, to receive the file from its start.
    pub(super) async fn truncate(&mut self) -> Result<(), OfflineError> {
        self.pending.clear();
        let file = self.handle()?;
        tokio::task::spawn_blocking(move || {
            file.set_len(0)?;
            (&*file).seek(SeekFrom::Start(0)).map(|_| ())
        })
        .await
        .map_err(io)?
        .map_err(io)
    }

    pub(super) async fn write(&mut self, bytes: &[u8]) -> Result<(), OfflineError> {
        self.pending.extend_from_slice(bytes);
        if self.pending.len() >= WRITE_BATCH {
            self.flush().await?;
        }
        Ok(())
    }

    pub(super) async fn flush(&mut self) -> Result<(), OfflineError> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let file = self.handle()?;
        let bytes = std::mem::replace(&mut self.pending, Vec::with_capacity(WRITE_BATCH));
        tokio::task::spawn_blocking(move || (&*file).write_all(&bytes))
            .await
            .map_err(io)?
            .map_err(io)
    }

    /// Deletes the part: what it holds cannot be part of the file.
    pub(super) async fn discard(mut self) {
        let file = self.file.take();
        let path = self.path.clone();
        let _ = tokio::task::spawn_blocking(move || {
            // Close first: Windows only finishes deleting a file once its last handle is gone.
            drop(file);
            let _ = fs::remove_file(path);
        })
        .await;
    }

    /// Write what is left, flush, close, then rename over the final name: a reader sees either
    /// no model or a complete, verified one.
    pub(super) async fn install(mut self, destination: PathBuf) -> Result<(), OfflineError> {
        self.flush().await?;
        let file = self.file.take();
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || {
            let file = file.ok_or_else(|| io("already closed"))?;
            file.sync_all().map_err(io)?;
            drop(file);
            fs::rename(&path, destination).map_err(io)
        })
        .await
        .map_err(io)?
    }
}
