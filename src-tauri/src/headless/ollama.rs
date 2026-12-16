//! A suggested model downloaded by Ollama on this computer (#374), as both shells ask it
//! (Settings › *Ollama and other servers*, `kalamu-cli ollama pull`): the checks made before
//! anything is asked. The list is the catalogue's (`ollama_suggested.json`, shipped with the
//! app), the download the providers' (`own::pull`, refused for any address but this computer);
//! the download is Ollama's, from ollama.com
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).

use std::path::Path;

use kalamu_catalog::{SuggestedModel, ollama_suggestion};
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

/// A download of `model` asked of Ollama at `address`, checked as Settings checks it before
/// anything is asked: the model on the suggested list, the address this computer, and room for
/// it on the disk where Ollama keeps its models by default (`.ollama` in `home`), or where
/// `OLLAMA_MODELS` in Kalamu's own environment says. Ollama may have been started with another,
/// which no check here can know, and then its own failure says the disk is full. Gives the
/// address as checked and the model as suggested.
pub fn checked_pull(
    address: &str,
    model: &str,
    home: Option<&Path>,
) -> Result<(String, SuggestedModel), PullRefused> {
    let Some(suggested) = ollama_suggestion(model) else {
        return Err(PullRefused::NotSuggested {
            model: model.to_string(),
        });
    };
    // Refused before the disk is looked at; `own::pull` refuses again.
    let Some(address) = checked_address(address)
        .ok()
        .filter(|a| on_this_computer(a))
    else {
        let host = own::host_of(address);
        return Err(PullRefused::Pull(PullError::NotThisComputer { host }));
    };
    if let Some(bytes) = suggested.download_bytes {
        let setting = std::env::var_os("OLLAMA_MODELS");
        if let Some(folder) = own::ollama_models_folder(home, setting.as_deref()) {
            super::disk::room_at(&folder, kalamu_core::disk::room_to_write(bytes))
                .map_err(PullRefused::Room)?;
        }
    }
    Ok((address, suggested))
}
