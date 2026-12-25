//! The computer kept from going to sleep while the engine works, for the app and `kalamu-cli`
//! alike: one file per system with the same item, `keep_awake`, and when to call it ([`follow`]).

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::keep_awake;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::keep_awake;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::keep_awake;

use kalamu_engine::Engine;

/// Keeps the computer from sleeping while the engine runs work at once (a job's calls or an
/// offline model, the search by meaning's preparation), and lets it sleep again when none runs;
/// a job waiting for a batch keeps nothing awake. The screen may still turn off. Each shell runs
/// this beside its engine; it ends with the engine.
pub fn follow(engine: &Engine) -> impl Future<Output = ()> + Send + use<> {
    let mut awake = engine.awake();
    async move {
        let mut kept = false;
        loop {
            let wanted = *awake.borrow_and_update() > 0;
            if wanted != kept {
                keep_awake(wanted);
                kept = wanted;
            }
            if awake.changed().await.is_err() {
                break;
            }
        }
        if kept {
            keep_awake(false);
        }
    }
}
