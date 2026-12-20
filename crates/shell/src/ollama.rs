//! A suggested model downloaded by Ollama on this computer (#374), or by a server the
//! researcher said leads to another computer through an address on this one, such as an SSH
//! tunnel's (#502), as both shells ask it (Settings › *Ollama and other servers*,
//! `kalamu-cli ollama pull`): the suggestions offered, and the checks made before anything is
//! asked. The list is the catalogue's (`ollama_suggested.json`, shipped with the app), chosen
//! for a memory by its one rule (`kalamu_catalog::fits_memory`); the download the providers'
//! (`own::pull`, refused for any address but this computer's); the download is Ollama's, from
//! ollama.com ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md),
//! [decision](../../../docs/decisions/2026-12-16-a-server-reached-through-a-tunnel.md)).

use std::path::Path;

use kalamu_catalog::{OllamaSuggestions, OwnServer, SuggestedModel, ollama_suggestion};
use kalamu_core::address::{checked_address, on_this_computer};
use kalamu_core::disk::TooLittleRoom;
use kalamu_providers::own::{self, PullError};

/// Why a download was not asked of Ollama.
#[derive(Debug)]
pub enum PullRefused {
    /// The model is not among those Kalamu suggests (`ollama.pull_not_suggested`).
    NotSuggested { model: String },
    /// The address is not this computer, or Ollama refused or failed.
    Pull(PullError),
    /// The disk where Ollama keeps its models has too little room for it.
    Room(TooLittleRoom),
}

impl std::fmt::Display for PullRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotSuggested { model } => write!(
                f,
                "{model} is not among the models Kalamu suggests to download with Ollama"
            ),
            Self::Pull(e) => write!(f, "{e}"),
            Self::Room(e) => write!(
                f,
                "the disk where Ollama keeps its models has {} bytes free, and the model needs {}",
                e.free, e.needed
            ),
        }
    }
}

/// The models suggested to a server holding `present`: for a server on another computer
/// (`another_computer`), chosen for the memory the researcher typed (`memory_gb`), or listed
/// with nothing recommended when none is typed, since Ollama's API does not report a server's
/// memory; for Ollama on this computer, listed as before, Kalamu never reading this computer's
/// memory. Both shells offer exactly these.
pub fn suggestions(
    present: &[String],
    another_computer: bool,
    memory_gb: Option<u32>,
) -> OllamaSuggestions {
    kalamu_catalog::ollama_suggestions(present, another_computer, memory_gb)
}

/// The suggestions for a saved server, by its box and its memory as saved.
pub fn suggestions_for(server: &OwnServer, present: &[String]) -> OllamaSuggestions {
    suggestions(present, server.another_computer, server.memory())
}

/// A download of `model` asked of Ollama at `address`, checked as Settings checks it before
/// anything is asked: the model on the suggested list, the address this computer's (an SSH
/// tunnel's end included), and, for Ollama on this computer, room for it on the disk where
/// Ollama keeps its models by default (`.ollama` in `home`), or where `OLLAMA_MODELS` in Kalamu's
/// own environment says. Ollama may have been started with another, which no check here can
/// know, and then its own failure says the disk is full. For a server on another computer
/// (`another_computer`), the room is on that computer's disk, which nothing here can see: it is
/// not checked. Gives the address as checked and the model as suggested.
pub fn checked_pull(
    address: &str,
    model: &str,
    home: Option<&Path>,
    another_computer: bool,
) -> Result<(String, SuggestedModel), PullRefused> {
    let Some(suggested) = ollama_suggestion(model) else {
        return Err(PullRefused::NotSuggested {
            model: model.to_string(),
        });
    };
    // Refused before the disk is looked at; `own::pull` refuses again. The address alone: a
    // plain network address is someone else's disk, refused as before; a tunnel's `localhost`
    // the researcher marked leads to their own account there.
    let Some(address) = checked_address(address)
        .ok()
        .filter(|a| on_this_computer(a))
    else {
        let host = own::host_of(address);
        return Err(PullRefused::Pull(PullError::NotThisComputer { host }));
    };
    if let Some(bytes) = suggested.download_bytes.filter(|_| !another_computer) {
        let setting = std::env::var_os("OLLAMA_MODELS");
        if let Some(folder) = own::ollama_models_folder(home, setting.as_deref()) {
            super::disk::room_at(&folder, kalamu_core::disk::room_to_write(bytes))
                .map_err(PullRefused::Room)?;
        }
    }
    Ok((address, suggested))
}
