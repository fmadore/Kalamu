//! One transcription at a time, and the model kept in memory between pieces, as every speech
//! engine and the speaker labels keep them: a model released after [`IDLE_UNLOAD`] unused, when
//! its file is deleted in Settings, and as the app exits.

use std::sync::{Arc, Mutex, MutexGuard, TryLockError, Weak};
use std::time::{Duration, Instant};

use crate::host::{self, IDLE_UNLOAD, lock};
use crate::models::{ModelFile, ModelManager, Release};

use super::vad::Vad;

/// The model kept in memory between pieces, `engine` being what holds it (Whisper's context or
/// helper, Cohere's helper). It holds no lease on its file: the file is leased only while a
/// piece is transcribed, so Settings shows a model idle after a job as installed, not in use,
/// and may delete it, which drops what was loaded from it ([`Release`]).
pub(crate) struct Loaded<E> {
    pub engine: E,
    pub model: &'static ModelFile,
    pub last_used: Instant,
}

/// An engine's slot: its loaded model, its voice-activity model and its turn.
pub(crate) struct Slot<E> {
    /// What the log says when the model goes unused for [`IDLE_UNLOAD`], and when its file is
    /// deleted, naming the engine.
    idle: &'static str,
    deleted: &'static str,
    loaded: Mutex<Option<Loaded<E>>>,
    /// The voice-activity model, loaded with the first piece after it was downloaded.
    vad: Mutex<Option<Vad>>,
    /// One transcription at a time: ggml's workers busy-wait, so two passes side by side take
    /// longer than taking turns, and the interface needs a core.
    turn: Mutex<()>,
    janitor: Mutex<bool>,
}

impl<E: Send + 'static> Slot<E> {
    /// An empty slot, told by `models` when one of its files is deleted.
    pub fn new(models: &ModelManager, idle: &'static str, deleted: &'static str) -> Arc<Self> {
        let slot = Arc::new(Self {
            idle,
            deleted,
            loaded: Mutex::new(None),
            vad: Mutex::new(None),
            turn: Mutex::new(()),
            janitor: Mutex::new(false),
        });
        let releaser: Weak<dyn Release> = Arc::downgrade(&slot) as _;
        models.on_remove(releaser);
        slot
    }

    /// Starts, once, the task that releases a model left unused.
    pub fn start_janitor(self: &Arc<Self>) {
        host::sweep_idle(self, &self.janitor, Self::sweep);
    }

    /// Releases the model when it has gone unused for [`IDLE_UNLOAD`].
    fn sweep(&self) {
        // Never while a transcription holds the turn.
        let Ok(_turn) = self.turn.try_lock() else {
            return;
        };
        let expired = {
            let mut loaded = lock(&self.loaded);
            loaded
                .as_ref()
                .is_some_and(|l| l.last_used.elapsed() > IDLE_UNLOAD)
                .then(|| loaded.take())
                .flatten()
        };
        // Stopped (a helper waited for, a graphics context freed) outside the lock, on the
        // blocking thread the sweep runs on (`host::sweep_idle`).
        if let Some(expired) = expired {
            tracing::info!("{}", self.idle);
            drop(expired);
        }
    }

    /// Releases the loaded model and the voice-activity model, waiting at most `limit` for a
    /// transcription that still holds the turn; whether they were released.
    pub fn release(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        let _turn = loop {
            match self.turn.try_lock() {
                Ok(turn) => break turn,
                Err(TryLockError::Poisoned(e)) => break e.into_inner(),
                Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(TryLockError::WouldBlock) => return false,
            }
        };
        *lock(&self.loaded) = None;
        *lock(&self.vad) = None;
        true
    }

    /// The turn, waited for: held for the whole of a piece's transcription.
    pub fn turn(&self) -> MutexGuard<'_, ()> {
        lock(&self.turn)
    }

    /// The model kept loaded. Locked after the piece's lease is taken, the order
    /// `ModelManager::remove` relies on.
    #[cfg(test)]
    pub fn loaded(&self) -> MutexGuard<'_, Option<Loaded<E>>> {
        lock(&self.loaded)
    }

    /// Take the kept model out for the current turn, releasing `self.loaded` immediately so
    /// deleting another model in Settings never waits for this piece to finish.
    pub fn take(&self) -> Option<Loaded<E>> {
        lock(&self.loaded).take()
    }

    /// Put the model back into the slot at the end of a turn.
    pub fn put(&self, loaded: Loaded<E>) {
        *lock(&self.loaded) = Some(loaded);
    }

    /// The voice-activity model, loaded from `path` when it is not yet. With no `path` its file
    /// was deleted: the one loaded goes too, so a piece is decoded as provenance says it was
    /// (`voice_detection`, which asks for the same path).
    pub fn vad(&self, path: Option<String>) -> MutexGuard<'_, Option<Vad>> {
        let mut vad = lock(&self.vad);
        match path {
            Some(path) if vad.is_none() => *vad = Vad::load(&path),
            Some(_) => {}
            None => *vad = None,
        }
        vad
    }
}

impl<E: Send> Release for Slot<E> {
    /// A model deleted in Settings while it sat loaded after a job: what was loaded from it goes.
    fn release(&self, id: &'static str) {
        let released = {
            let mut loaded = lock(&self.loaded);
            loaded
                .as_ref()
                .is_some_and(|l| l.model.id == id)
                .then(|| loaded.take())
                .flatten()
        };
        // Stopped outside the lock, before `ModelManager::remove` deletes the file.
        if let Some(released) = released {
            tracing::info!("{}", self.deleted);
            drop(released);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::models;

    fn slot(dir: &std::path::Path) -> (ModelManager, Arc<Slot<()>>) {
        let models = ModelManager::new(dir.to_owned(), &models::WHISPER);
        let slot = Slot::new(&models, "idle", "deleted");
        (models, slot)
    }

    fn loaded(model: &'static ModelFile, last_used: Instant) -> Option<Loaded<()>> {
        Some(Loaded {
            engine: (),
            model,
            last_used,
        })
    }

    /// Released as the app exits, but never from under a transcription: past the limit the
    /// model is left to it.
    #[test]
    fn release_waits_for_the_turn_and_no_longer() {
        let dir = tempfile::tempdir().unwrap();
        let (_models, slot) = slot(dir.path());
        let base = models::find("whisper-base").unwrap();
        *slot.loaded() = loaded(base, Instant::now());
        assert!(slot.release(Duration::ZERO));
        assert!(slot.loaded().is_none());

        *slot.loaded() = loaded(base, Instant::now());
        let turn = slot.turn();
        let started = Instant::now();
        assert!(!slot.release(Duration::from_millis(200)));
        assert!(started.elapsed() >= Duration::from_millis(200));
        assert!(slot.loaded().is_some());
        drop(turn);
        assert!(slot.release(Duration::ZERO));
        assert!(slot.loaded().is_none());
    }

    /// A deleted model's loaded copy goes; another model's stays.
    #[test]
    fn a_deleted_model_is_released_and_another_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let (_models, slot) = slot(dir.path());
        let base = models::find("whisper-base").unwrap();
        *slot.loaded() = loaded(base, Instant::now());
        Release::release(slot.as_ref(), "whisper-large-v3-turbo");
        assert!(slot.loaded().is_some());
        Release::release(slot.as_ref(), base.id);
        assert!(slot.loaded().is_none());
    }

    /// Only a model unused for [`IDLE_UNLOAD`] is swept, and never while a piece holds the turn.
    #[test]
    fn only_an_idle_model_is_swept_and_never_during_a_turn() {
        let dir = tempfile::tempdir().unwrap();
        let (_models, slot) = slot(dir.path());
        let base = models::find("whisper-base").unwrap();
        *slot.loaded() = loaded(base, Instant::now());
        slot.sweep();
        assert!(slot.loaded().is_some());

        let long_ago = Instant::now()
            .checked_sub(IDLE_UNLOAD + Duration::from_secs(1))
            .unwrap();
        *slot.loaded() = loaded(base, long_ago);
        let turn = slot.turn();
        slot.sweep();
        assert!(slot.loaded().is_some());
        drop(turn);
        slot.sweep();
        assert!(slot.loaded().is_none());
    }

    /// Without the voice-activity model's file nothing is loaded.
    #[test]
    fn no_voice_activity_model_without_its_file() {
        let dir = tempfile::tempdir().unwrap();
        let (models, slot) = slot(dir.path());
        assert!(slot.vad(models.vad_path()).is_none());
    }

    /// Taking the model for a turn does not hold `loaded`, so removing another model returns at
    /// once instead of blocking on the active transcription.
    #[test]
    fn releasing_another_model_does_not_block_during_a_turn() {
        let dir = tempfile::tempdir().unwrap();
        let (_models, slot) = slot(dir.path());
        let base = models::find("whisper-base").unwrap();
        slot.put(Loaded {
            engine: (),
            model: base,
            last_used: Instant::now(),
        });
        let _turn = slot.turn();
        let held = slot.take();
        assert!(held.is_some());
        Release::release(slot.as_ref(), "whisper-large-v3-turbo");
        slot.put(held.unwrap());
        assert!(slot.loaded().is_some());
    }
}
