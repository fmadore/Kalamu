//! A `llama-server` kept warm for one feature (the OCR models, the language models, the decision
//! models, the multimodal embeddings): started for the first piece that needs it, kept with its
//! model loaded for the pieces after it, and ended when another model or device is wanted, when
//! a request fails, once nothing has asked it for [`IDLE_UNLOAD`], when one of its files is
//! removed in Settings, and when another feature's model needs its memory (`LlamaHost`'s
//! residents). Written once, as the two speech engines' slot is (`transcription/slot.rs`): what
//! differs between the features (the server's arguments, the endpoint, the request) stays with
//! each of them.

use std::sync::{Arc, Mutex, MutexGuard, Weak};

use crate::device::Placement;
use crate::host::{self, IDLE_UNLOAD, LlamaHost, Resident, lock};
use crate::models::{ModelFile, ModelLease, ModelManager, Release};

use super::Server;

/// The server a request needs: which model, where, the files it holds open and the memory it
/// takes.
pub(crate) struct Wanted {
    /// The model, by its catalogue id.
    pub model: &'static str,
    pub placement: Placement,
    /// The ids of the files the server opens: removing any of them ends it first.
    pub files: Vec<&'static str>,
    /// Its working memory in GiB, when its model states it.
    pub memory_gib: Option<f64>,
}

impl Wanted {
    /// `model` run on `placement` from the files `leases` hold.
    pub fn of(model: &'static ModelFile, leases: &[ModelLease], placement: Placement) -> Self {
        Self {
            model: model.id,
            placement,
            files: leases.iter().map(|lease| lease.model.id).collect(),
            memory_gib: model.memory.map(|memory| memory.working_memory_gib),
        }
    }
}

struct Held<X> {
    wanted: Wanted,
    server: Server,
    /// What the feature learnt of this start (the embeddings' media marker).
    extra: X,
}

/// One feature's warm server, `X` being what the feature keeps of each start.
pub(crate) struct Warm<X = ()> {
    core: Arc<Core<X>>,
}

struct Core<X> {
    /// The engine, as the log names it: `offline OCR model's engine`.
    what: &'static str,
    host: Arc<LlamaHost>,
    held: Mutex<Option<Held<X>>>,
    janitor: Mutex<bool>,
}

impl<X: Send + 'static> Warm<X> {
    /// An empty slot on `host`, told by `models` when one of its files is removed.
    pub fn new(host: &Arc<LlamaHost>, models: &ModelManager, what: &'static str) -> Self {
        let core = Arc::new(Core {
            what,
            host: host.clone(),
            held: Mutex::new(None),
            janitor: Mutex::new(false),
        });
        let releaser: Weak<dyn Release> = Arc::downgrade(&core) as _;
        models.on_remove(releaser);
        let resident: Weak<dyn Resident> = Arc::downgrade(&core) as _;
        host.resident(resident);
        Self { core }
    }

    /// Starts, once, the task that ends a server left unused. Called from the runtime.
    pub fn keep_swept(&self) {
        host::sweep_idle(&self.core, &self.core.janitor, Core::sweep);
    }

    /// Asks the server `wanted` describes, under the host's turn (`_turn`): the one kept when it
    /// holds that model there, else a new one from `start`, any other ended first and the other
    /// features' servers too when memory is short. A failure of `start` or of `ask` leaves no
    /// server: it ended, or is not to be asked again, and the next piece starts a clean one.
    pub fn with<T, E>(
        &self,
        _turn: &MutexGuard<'_, ()>,
        wanted: Wanted,
        start: impl FnOnce() -> Result<(Server, X), E>,
        ask: impl FnOnce(&mut Server, &X) -> Result<T, E>,
    ) -> Result<T, E> {
        let core = &self.core;
        let mut held = lock(&core.held);
        if held.as_ref().is_some_and(|h| {
            h.wanted.model != wanted.model || h.wanted.placement != wanted.placement
        }) {
            // Another model, or another device: ended, its memory given back first.
            drop(held.take());
        }
        let running = match held.as_mut() {
            Some(running) => running,
            None => {
                core.host.make_room(core.as_ref(), wanted.memory_gib);
                let (server, extra) = start()?;
                held.insert(Held {
                    wanted,
                    server,
                    extra,
                })
            }
        };
        let asked = ask(&mut running.server, &running.extra);
        if asked.is_err() {
            drop(held.take());
        }
        asked
    }

    /// As the sweep finds a server nothing has asked for [`IDLE_UNLOAD`].
    #[cfg(test)]
    pub fn sweep_as_if_unused(&self) {
        if let Some(held) = lock(&self.core.held).as_mut() {
            held.server.last_used -= IDLE_UNLOAD;
        }
        self.core.sweep();
    }

    /// Whether a server is kept now.
    #[cfg(test)]
    pub fn is_running(&self) -> bool {
        lock(&self.core.held).is_some()
    }
}

impl<X> Core<X> {
    /// Ends the server once nothing has asked it for [`IDLE_UNLOAD`], to give its memory back.
    fn sweep(&self) {
        let mut held = lock(&self.held);
        if held
            .as_ref()
            .is_some_and(|h| h.server.last_used.elapsed() >= IDLE_UNLOAD)
        {
            drop(held.take());
            tracing::info!("{} stopped after it was left unused", self.what);
        }
    }
}

impl<X: Send> Release for Core<X> {
    /// A file removed in Settings: the server that holds it open ends first, so the file can go
    /// (Windows refuses to delete a file open elsewhere) and its memory comes back at once. A
    /// server that holds other files stays.
    fn release(&self, id: &'static str) {
        let mut held = lock(&self.held);
        if held.as_ref().is_some_and(|h| h.wanted.files.contains(&id)) {
            drop(held.take());
        }
    }
}

impl<X: Send> Resident for Core<X> {
    fn loaded(&self) -> Option<Option<f64>> {
        lock(&self.held).as_ref().map(|h| h.wanted.memory_gib)
    }

    fn end(&self) {
        if lock(&self.held).take().is_some() {
            tracing::info!("{} stopped to make room for another model", self.what);
        }
    }
}

/// Two features' slots on one host, their servers played by the decision models' stand-in
/// (`decide::tests::fake_server`).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use kalamu_core::StopSignal;

    use super::*;
    use crate::llama::RunError;

    struct Setup {
        dir: tempfile::TempDir,
        host: Arc<LlamaHost>,
        ocr: Warm,
        llm: Warm,
    }

    fn setup() -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let seen = dir.path().join("seen");
        std::fs::create_dir_all(&seen).unwrap();
        let host = Arc::new(LlamaHost::new(
            Some(crate::decide::tests::fake("ok", &seen)),
            Vec::new(),
            false,
            None,
            std::path::PathBuf::new(),
            dir.path().join("scratch"),
        ));
        let models = ModelManager::new(dir.path().join("models"), &crate::decide::DECISION);
        let ocr = Warm::new(&host, &models, "offline OCR model's engine");
        let llm = Warm::new(&host, &models, "offline language model's engine");
        Setup {
            dir,
            host,
            ocr,
            llm,
        }
    }

    fn lines(dir: &Path, name: &str) -> usize {
        std::fs::read_to_string(dir.join("seen").join(name)).map_or(0, |text| text.lines().count())
    }

    fn wanted(model: &'static str, memory_gib: Option<f64>) -> Wanted {
        Wanted {
            model,
            placement: Placement::built_in(),
            files: vec![model, "its-encoder"],
            memory_gib,
        }
    }

    /// One request to `warm`'s server for `wanted`, started when none is kept; `fails` for a
    /// request that does.
    fn ask(s: &Setup, warm: &Warm, wanted: Wanted, fails: bool) -> Result<u16, RunError> {
        let stop = StopSignal::default();
        let turn = s.host.turn();
        let model = wanted.model;
        warm.with(
            &turn,
            wanted,
            || {
                let (program, command) = s.host.llama().unwrap().server_command().unwrap();
                let limit = Duration::from_secs(60);
                Server::start(program, command, model, "test engine", &stop, limit)
                    .map(|server| (server, ()))
            },
            |server, ()| {
                if fails {
                    return Err(RunError::Failed("unreadable".into()));
                }
                server
                    .get("/health", &stop, Duration::from_secs(30))
                    .map(|reply| reply.status)
            },
        )
    }

    #[test]
    fn a_server_is_kept_for_its_model_and_ended_for_another_or_after_a_failure() {
        let s = setup();
        assert_eq!(
            ask(&s, &s.ocr, wanted("glm-ocr", Some(2.5)), false),
            Ok(200)
        );
        assert_eq!(
            ask(&s, &s.ocr, wanted("glm-ocr", Some(2.5)), false),
            Ok(200)
        );
        assert_eq!(lines(s.dir.path(), "starts"), 1, "kept between requests");
        // Another model: the first one's server is ended before the next starts.
        assert_eq!(ask(&s, &s.ocr, wanted("soma", Some(3.6)), false), Ok(200));
        assert_eq!(lines(s.dir.path(), "starts"), 2);
        assert_eq!(lines(s.dir.path(), "ended"), 1);
        // A request that fails leaves no server: the next piece starts a clean one.
        assert!(ask(&s, &s.ocr, wanted("soma", Some(3.6)), true).is_err());
        assert!(!s.ocr.is_running());
        assert_eq!(ask(&s, &s.ocr, wanted("soma", Some(3.6)), false), Ok(200));
        assert_eq!(lines(s.dir.path(), "starts"), 3);
    }

    /// An OCR job then an analysis: the language model starting ends the OCR model's server
    /// when the two would not fit in memory together, and leaves it when they do.
    #[test]
    fn starting_another_features_model_ends_the_first_unless_both_fit() {
        let s = setup();
        s.host.set_resident_budget(12.0);
        assert_eq!(ask(&s, &s.ocr, wanted("ocr", Some(3.0)), false), Ok(200));
        assert_eq!(ask(&s, &s.llm, wanted("llm", Some(9.5)), false), Ok(200));
        assert!(!s.ocr.is_running(), "12.5 GiB do not fit in 12");
        assert!(s.llm.is_running());
        // A request to the model already loaded moves nothing.
        s.host.set_resident_budget(1.0);
        assert_eq!(ask(&s, &s.llm, wanted("llm", Some(9.5)), false), Ok(200));
        assert!(s.llm.is_running());
        // Room for both: each stays loaded for the other's next piece.
        s.host.set_resident_budget(16.0);
        assert_eq!(ask(&s, &s.ocr, wanted("ocr", Some(3.0)), false), Ok(200));
        assert!(s.ocr.is_running() && s.llm.is_running());
        // A model that does not state its memory is never counted as fitting.
        s.host.set_resident_budget(1000.0);
        assert_eq!(ask(&s, &s.ocr, wanted("unmeasured", None), false), Ok(200));
        assert!(s.ocr.is_running() && !s.llm.is_running());
        assert_eq!(ask(&s, &s.llm, wanted("llm", Some(9.5)), false), Ok(200));
        assert!(!s.ocr.is_running() && s.llm.is_running());
    }

    #[test]
    fn removing_a_file_ends_the_server_that_holds_it_and_no_other() {
        let s = setup();
        s.host.set_resident_budget(1000.0);
        assert_eq!(ask(&s, &s.ocr, wanted("ocr", Some(3.0)), false), Ok(200));
        assert_eq!(ask(&s, &s.llm, wanted("llm", Some(9.5)), false), Ok(200));
        s.ocr.core.release("another-model");
        s.llm.core.release("ocr");
        assert!(s.ocr.is_running() && s.llm.is_running());
        // Its encoder goes: the server holds it open.
        s.llm.core.release("its-encoder");
        assert!(s.ocr.is_running() && !s.llm.is_running());
        s.ocr.core.release("ocr");
        assert!(!s.ocr.is_running());
    }

    #[test]
    fn a_server_left_unused_is_ended() {
        let s = setup();
        assert_eq!(ask(&s, &s.ocr, wanted("ocr", Some(3.0)), false), Ok(200));
        s.ocr.core.sweep();
        assert!(s.ocr.is_running(), "asked a moment ago");
        s.ocr.sweep_as_if_unused();
        assert!(!s.ocr.is_running());
    }
}
