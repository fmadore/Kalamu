//! What a shell does at launch that needs no window: where the data folder is, the researcher's
//! settings and servers, the keychain's entries, the providers and the engine built from them.
//! Compiled into the app and, by path, into `kalamu-cli` (`crates/cli`), as
//! `helpers/whisper-vulkan` includes `offline`'s engine file, so that the two shells cannot
//! drift ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).
//!
//! Nothing here uses Tauri or names the crate it is compiled into: each item reaches the others
//! through `super::`. What differs between systems is in `folders/`, one file per system.

#![allow(dead_code, reason = "each shell uses its own part of what is shared")]

pub mod engine;
pub mod folders;
pub mod keychain;
pub mod providers;
pub mod servers;
pub mod settings;
