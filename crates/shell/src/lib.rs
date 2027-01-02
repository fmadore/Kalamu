//! What a shell does that needs no window: at launch, where the data folder is, the researcher's
//! settings and servers, the keychain's entries, the providers and the engine built from them;
//! while the engine works, the computer kept awake (`awake`);
//! then what both do alike: around a project's calls (`projects`), a table export written, with
//! the list of files exports wrote, and a pipeline's or a workflow's record (`exports`), the
//! room on a disk asked (`disk`), a key checked and saved (`keychain`), the model list checked
//! for an update (`catalog`), the diagnostics file gathered (`diagnostics`); a project's search
//! index, vectors and embedders opened (`search`); its theme matrix and what a synthesis or a
//! brief sends (`themes`); a project's dictionary asked for proposals (`dictionary`), a
//! document's pseudonymised copy (`pseudonyms`), a bibliography file read against a project's
//! documents and its descriptions filled and undone (`references`); the works a job's
//! publications cite, written as one file for a reference manager (`bibliographies`); a project
//! or an analysis written for qualitative analysis software (`qda`); export profiles kept,
//! shared and imported (`profiles`); a quick decision's question sets kept, found, shared and
//! imported (`questions`); a server of the researcher's own found, tried, saved and removed
//! (`servers`),
//! the offline engines' model files (`offline`), Ollama on this computer and a suggested model
//! downloaded (`ollama`), the second place of the safety copies (`second_place`); an interview's
//! analysis and a screening made into jobs with Settings' usual formats, and a project's
//! documents frozen for a screening (`starts`); a volume's pages fetched from a library's IIIF
//! manifest and made one document (`library`); Keep and Set aside given to a project's
//! documents by hand or by a quick decision at a threshold, in every interface language's words
//! (`decided`); a reviewed selection shown as a saved pipeline would read it, then approved,
//! made into a job and recorded (`handoff`); a project's analyses compared document by document,
//! with what changed since each was made (`matrix`, `changed`); what is new in a project's
//! folders (`new_files`);
//! the researcher's consent to send their files to a provider, as the engine asks it of the
//! settings and as the command line asks before it agrees for one run (`consent`).
//! A crate of its own that the app (`src-tauri`) and `kalamu-cli` (`crates/cli`) both depend on,
//! so that the two shells cannot drift and hold one set of types
//! ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).
//!
//! Nothing here uses Tauri. What differs between systems is in `folders/` and `awake/`, one file
//! per system in each.

pub mod awake;
pub mod bibliographies;
pub mod catalog;
mod changed;
mod collate;
pub mod consent;
pub mod decided;
pub mod diagnostics;
pub mod dictionary;
pub mod disk;
pub mod engine;
pub mod exports;
pub mod folders;
pub mod handoff;
pub mod keychain;
pub mod launch;
pub mod library;
pub mod matrix;
pub mod new_files;
pub mod offline;
pub mod ollama;
pub mod profiles;
pub mod projects;
pub mod providers;
pub mod pseudonyms;
pub mod qda;
pub mod questions;
pub mod quotations;
pub mod references;
pub mod register_checks;
pub mod search;
pub mod second_place;
pub mod servers;
pub mod settings;
pub mod starts;
pub mod themes;
